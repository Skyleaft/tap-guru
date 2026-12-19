use std::collections::HashMap;

use chrono::Utc;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::entities::device_tokens;
use crate::shared::state::AppState;

#[derive(Debug, Deserialize)]
struct ServiceAccountKey {
    client_email: String,
    private_key: String,
    #[serde(default)]
    token_uri: Option<String>,
    #[serde(default)]
    project_id: Option<String>,
}

#[derive(Debug, Serialize)]
struct GoogleOAuthClaims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: i64,
    exp: i64,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
}

async fn fetch_fcm_access_token(
    http: &reqwest::Client,
    sa: &ServiceAccountKey,
) -> Result<String, String> {
    let token_uri = sa
        .token_uri
        .as_deref()
        .unwrap_or("https://oauth2.googleapis.com/token");
    let now = Utc::now().timestamp();
    let claims = GoogleOAuthClaims {
        iss: &sa.client_email,
        scope: "https://www.googleapis.com/auth/firebase.messaging",
        aud: token_uri,
        iat: now,
        exp: now + 3500,
    };

    let key = EncodingKey::from_rsa_pem(sa.private_key.as_bytes())
        .map_err(|e| format!("Invalid FCM service account private_key: {e}"))?;

    let assertion = encode(&Header::new(Algorithm::RS256), &claims, &key)
        .map_err(|e| format!("JWT assertion encode error: {e}"))?;

    let resp = http
        .post(token_uri)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", &assertion),
        ])
        .send()
        .await
        .map_err(|e| format!("OAuth token request failed: {e}"))?;

    if !resp.status().is_success() {
        let txt = resp.text().await.unwrap_or_default();
        return Err(format!("OAuth token error: {txt}"));
    }

    let parsed: OAuthTokenResponse = resp
        .json()
        .await
        .map_err(|e| format!("OAuth token decode error: {e}"))?;

    Ok(parsed.access_token)
}

fn value_to_string_map(data: &Value) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some(obj) = data.as_object() {
        for (k, v) in obj {
            let s = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out.insert(k.clone(), s);
        }
    }
    out
}

pub fn spawn_fcm_push(
    state: AppState,
    user_ids: Vec<Uuid>,
    title: String,
    body: String,
    data: Value,
) {
    tokio::spawn(async move {
        if user_ids.is_empty() {
            return;
        }
        let Some(sa_json) = state.config.fcm_service_account_json.as_deref() else {
            tracing::debug!("FCM_SERVICE_ACCOUNT_JSON not set; skipping push notification");
            return;
        };

        let sa: ServiceAccountKey = match serde_json::from_str(sa_json) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, "Invalid FCM_SERVICE_ACCOUNT_JSON");
                return;
            }
        };

        let Some(project_id) = state
            .config
            .fcm_project_id
            .clone()
            .or_else(|| sa.project_id.clone())
        else {
            tracing::warn!("FCM_PROJECT_ID missing; skipping push");
            return;
        };

        let tokens = match device_tokens::Entity::find()
            .filter(device_tokens::Column::UserId.is_in(user_ids))
            .all(&state.db)
            .await
        {
            Ok(t) => t,
            Err(err) => {
                tracing::warn!(error = ?err, "Failed to query device_tokens for FCM");
                return;
            }
        };

        if tokens.is_empty() {
            tracing::warn!("No registered FCM device_tokens found for target recipients; skipping push");
            return;
        }

        let access_token = match fetch_fcm_access_token(&state.http, &sa).await {
            Ok(tok) => tok,
            Err(err) => {
                tracing::warn!(error = %err, "Failed to obtain FCM OAuth access token");
                return;
            }
        };

        let fcm_url = format!(
            "https://fcm.googleapis.com/v1/projects/{project_id}/messages:send"
        );
        let mut string_data = value_to_string_map(&data);
        string_data
            .entry("title".to_string())
            .or_insert_with(|| title.clone());
        string_data
            .entry("body".to_string())
            .or_insert_with(|| body.clone());
        let mut sent_count = 0usize;
        let mut failed_count = 0usize;
        let mut stale_token_ids = Vec::new();

        for dt in tokens {
            let payload = json!({
                "message": {
                    "token": dt.fcm_token,
                    "notification": {
                        "title": title,
                        "body": body,
                    },
                    "data": string_data,
                    "android": {
                        "priority": "HIGH",
                        "ttl": "86400s",
                        "notification": {
                            "channel_id": "tapguru_alerts",
                            "sound": "default",
                            "default_vibrate_timings": true,
                            "notification_priority": "PRIORITY_HIGH",
                            "visibility": "PUBLIC",
                            "click_action": "FLUTTER_NOTIFICATION_CLICK"
                        }
                    },
                    "apns": {
                        "headers": {
                            "apns-priority": "10"
                        },
                        "payload": {
                            "aps": {
                                "alert": {
                                    "title": title,
                                    "body": body,
                                },
                                "sound": "default"
                            }
                        }
                    }
                }
            });

            match state
                .http
                .post(&fcm_url)
                .bearer_auth(&access_token)
                .json(&payload)
                .send()
                .await
            {
                Ok(resp) if !resp.status().is_success() => {
                    failed_count += 1;
                    let status = resp.status();
                    let body_txt = resp.text().await.unwrap_or_default();
                    if status.as_u16() == 404 || body_txt.contains("UNREGISTERED") {
                        stale_token_ids.push(dt.id);
                    }
                    tracing::warn!(%status, body = %body_txt, "FCM send returned non-2xx");
                }
                Err(err) => {
                    failed_count += 1;
                    tracing::warn!(error = %err, "FCM send request failed");
                }
                _ => {
                    sent_count += 1;
                }
            }
        }

        if !stale_token_ids.is_empty() {
            let count = stale_token_ids.len();
            if let Err(err) = device_tokens::Entity::delete_many()
                .filter(device_tokens::Column::Id.is_in(stale_token_ids))
                .exec(&state.db)
                .await
            {
                tracing::warn!(error = ?err, "Failed to prune unregistered FCM tokens");
            } else {
                tracing::info!(pruned_tokens = count, "Pruned unregistered FCM device tokens");
            }
        }

        tracing::info!(sent_count, failed_count, "FCM push dispatch finished");
    });
}
