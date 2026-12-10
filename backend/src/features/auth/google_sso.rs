use axum::{extract::State, http::StatusCode, Json};
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait,
};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{AuthProvider, UserRole};
use crate::db::entities::{refresh_tokens, users};
use crate::features::auth::dto::{AuthResponse, AuthUserDto, GoogleSsoRequest};
use crate::features::auth::jwks::verify_google_id_token;
use crate::shared::auth::{create_access_token, generate_refresh_token, hash_refresh_token};
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

fn domain_matches(domain: &str, allowed: &str) -> bool {
    let domain = domain.trim().to_lowercase();
    let allowed = allowed.trim().to_lowercase();
    if allowed.is_empty() {
        return false;
    }
    domain == allowed || domain.ends_with(&format!(".{allowed}"))
}

fn can_self_register_google_sso(
    email_normalized: &str,
    hd: Option<&str>,
    allowed_domain: &str,
    allowed_hd: Option<&str>,
) -> AppResult<()> {
    let email_domain = email_normalized
        .split_once('@')
        .map(|(_, d)| d)
        .unwrap_or("");

    let domain_ok =
        domain_matches(email_domain, "belajar.id") || domain_matches(email_domain, allowed_domain);

    if !domain_ok {
        return Err(AppError::forbidden(
            "ACCOUNT_NOT_REGISTERED",
            "Akun belum terdaftar. Hubungi Admin atau Operator untuk mendaftarkan email Anda, atau gunakan akun belajar.id.",
        ));
    }

    if let Some(expected_hd) = allowed_hd {
        let hd_ok = hd
            .map(|h| domain_matches(h, expected_hd))
            .unwrap_or(false);
        if !hd_ok {
            return Err(AppError::forbidden(
                "HOSTED_DOMAIN_MISMATCH",
                "Hosted domain (hd) akun belajar.id tidak sesuai.",
            ));
        }
    }

    Ok(())
}

pub async fn google_sso(
    State(state): State<AppState>,
    Json(payload): Json<GoogleSsoRequest>,
) -> AppResult<Json<AuthResponse>> {
    let claims = verify_google_id_token(&state, &payload.id_token).await?;
    let email_normalized = claims.email.trim().to_lowercase();
    let fallback_name = email_normalized
        .split('@')
        .next()
        .unwrap_or("Guru")
        .to_string();
    let full_name = claims
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&fallback_name)
        .to_string();

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;

    let user = if let Some(existing_by_sub) = users::Entity::find()
        .filter(users::Column::GoogleSub.eq(&claims.sub))
        .one(&txn)
        .await?
    {
        existing_by_sub
    } else if let Some(existing_by_email) = users::Entity::find()
        .filter(users::Column::Email.eq(&email_normalized))
        .one(&txn)
        .await?
    {
        let mut active: users::ActiveModel = existing_by_email.into();
        active.google_sub = Set(Some(claims.sub.clone()));
        active.auth_provider = Set(AuthProvider::GoogleSso);
        active.updated_at = Set(now);
        active.update(&txn).await?
    } else {
        can_self_register_google_sso(
            &email_normalized,
            claims.hd.as_deref(),
            &state.config.google_allowed_domain,
            state.config.google_allowed_hd.as_deref(),
        )?;

        let new_user = users::ActiveModel {
            id: Set(Uuid::now_v7()),
            nip: Set(None),
            full_name: Set(full_name),
            email: Set(email_normalized),
            password_hash: Set(None),
            google_sub: Set(Some(claims.sub)),
            auth_provider: Set(AuthProvider::GoogleSso),
            role: Set(UserRole::Guru),
            can_attend: Set(true),
            is_active: Set(true),
            created_by: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
        };
        new_user.insert(&txn).await?
    };

    if !user.is_active {
        return Err(AppError::new(
            StatusCode::FORBIDDEN,
            "ACCOUNT_INACTIVE",
            "Akun Anda dinonaktifkan. Hubungi Operator atau Admin sekolah.",
        ));
    }

    let raw_refresh = generate_refresh_token();
    let refresh_hash = hash_refresh_token(&raw_refresh);
    let expires_at = now + Duration::days(state.config.refresh_token_ttl_days);

    let rt = refresh_tokens::ActiveModel {
        id: Set(Uuid::now_v7()),
        user_id: Set(user.id),
        token_hash: Set(refresh_hash),
        device_info: Set(payload.device_info),
        expires_at: Set(expires_at),
        revoked_at: Set(None),
        created_at: Set(now),
    };
    rt.insert(&txn).await?;
    txn.commit().await?;

    let access_token = create_access_token(
        &user,
        &state.config.jwt_secret,
        state.config.access_token_ttl_secs,
    )?;

    tracing::info!(
        user_id = %user.id,
        email = %user.email,
        role = ?user.role,
        "Google SSO login succeeded"
    );

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: raw_refresh,
        token_type: "Bearer",
        expires_in: state.config.access_token_ttl_secs,
        user: AuthUserDto::from(user),
    }))
}

#[cfg(test)]
mod tests {
    use super::can_self_register_google_sso;

    #[test]
    fn allows_belajar_id_domains_for_self_registration() {
        assert!(
            can_self_register_google_sso("guru@belajar.id", None, "guru.sd.belajar.id", None)
                .is_ok()
        );
        assert!(can_self_register_google_sso(
            "guru@guru.sd.belajar.id",
            Some("guru.sd.belajar.id"),
            "guru.sd.belajar.id",
            None
        )
        .is_ok());
        assert!(can_self_register_google_sso(
            "guru@guru.smp.belajar.id",
            Some("guru.smp.belajar.id"),
            "guru.sd.belajar.id",
            None
        )
        .is_ok());
    }

    #[test]
    fn rejects_unregistered_gmail_for_self_registration() {
        let err = can_self_register_google_sso(
            "guru@gmail.com",
            None,
            "guru.sd.belajar.id",
            None,
        )
        .expect_err("gmail.com should not self-register");
        let msg = format!("{err:?}");
        assert!(msg.contains("ACCOUNT_NOT_REGISTERED"));
    }

    #[test]
    fn enforces_allowed_hd_when_configured() {
        assert!(can_self_register_google_sso(
            "guru@guru.sd.belajar.id",
            Some("guru.sd.belajar.id"),
            "guru.sd.belajar.id",
            Some("belajar.id")
        )
        .is_ok());

        let err = can_self_register_google_sso(
            "guru@guru.sd.belajar.id",
            None,
            "guru.sd.belajar.id",
            Some("belajar.id"),
        )
        .expect_err("missing hd should be rejected when GOOGLE_ALLOWED_HD is set");
        let msg = format!("{err:?}");
        assert!(msg.contains("HOSTED_DOMAIN_MISMATCH"));
    }
}
