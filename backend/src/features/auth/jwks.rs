use std::collections::HashMap;
use std::time::Instant;

use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use crate::shared::error::{AppError, AppResult};
use crate::shared::state::{AppState, JwkKey};

const GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";

#[derive(Debug, Deserialize)]
struct JwksResponse {
    keys: Vec<JwkKey>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleIdClaims {
    pub sub: String,
    pub email: String,
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub hd: Option<String>,
    pub aud: String,
    pub iss: String,
    pub exp: usize,
}

fn parse_max_age(cache_control: Option<&str>) -> u64 {
    cache_control
        .and_then(|cc| {
            cc.split(',').find_map(|part| {
                let trimmed = part.trim();
                trimmed
                    .strip_prefix("max-age=")
                    .and_then(|v| v.parse::<u64>().ok())
            })
        })
        .unwrap_or(3600)
}

async fn get_google_jwk(state: &AppState, kid: &str) -> AppResult<JwkKey> {
    {
        let cache = state.jwks_cache.read().await;
        if let Some(fetched_at) = cache.fetched_at {
            if fetched_at.elapsed().as_secs() < cache.max_age_secs {
                if let Some(key) = cache.keys.get(kid) {
                    return Ok(key.clone());
                }
            }
        }
    }

    let resp = state
        .http
        .get(GOOGLE_JWKS_URL)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Gagal mengambil Google JWKS: {e}")))?;

    let max_age = parse_max_age(
        resp.headers()
            .get(reqwest::header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
    );

    let jwks: JwksResponse = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Respon Google JWKS tidak valid: {e}")))?;

    let mut map = HashMap::new();
    for key in jwks.keys {
        map.insert(key.kid.clone(), key);
    }

    let found = map.get(kid).cloned();
    {
        let mut cache = state.jwks_cache.write().await;
        cache.keys = map;
        cache.fetched_at = Some(Instant::now());
        cache.max_age_secs = max_age;
    }

    found.ok_or_else(|| {
        AppError::unauthorized("INVALID_GOOGLE_TOKEN", "Key ID token Google tidak dikenal.")
    })
}

pub async fn verify_google_id_token(
    state: &AppState,
    id_token: &str,
) -> AppResult<GoogleIdClaims> {
    if state.config.google_client_id.trim().is_empty() {
        return Err(AppError::Internal(
            "GOOGLE_CLIENT_ID belum dikonfigurasi di server.".to_string(),
        ));
    }

    let header = decode_header(id_token).map_err(|_| {
        AppError::unauthorized("INVALID_GOOGLE_TOKEN", "Header ID Token Google tidak valid.")
    })?;

    let kid = header.kid.ok_or_else(|| {
        AppError::unauthorized("INVALID_GOOGLE_TOKEN", "Token Google tidak memiliki kid.")
    })?;

    let jwk = get_google_jwk(state, &kid).await?;
    if jwk.kty != "RSA" {
        return Err(AppError::unauthorized(
            "INVALID_GOOGLE_TOKEN",
            "Tipe kunci JWK bukan RSA.",
        ));
    }

    let decoding_key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e).map_err(|_| {
        AppError::unauthorized("INVALID_GOOGLE_TOKEN", "Komponen RSA JWKS tidak valid.")
    })?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[&state.config.google_client_id]);
    validation.set_issuer(&["https://accounts.google.com", "accounts.google.com"]);
    validation.validate_exp = true;

    let token_data = decode::<GoogleIdClaims>(id_token, &decoding_key, &validation).map_err(|_| {
        AppError::unauthorized(
            "INVALID_GOOGLE_TOKEN",
            "Verifikasi tanda tangan atau masa berlaku token Google gagal.",
        )
    })?;

    let claims = token_data.claims;
    if claims.email_verified != Some(true) {
        return Err(AppError::forbidden(
            "EMAIL_NOT_VERIFIED",
            "Email akun Google belum terverifikasi.",
        ));
    }

    let email_lower = claims.email.to_lowercase();
    let expected_suffix = format!("@{}", state.config.google_allowed_domain.to_lowercase());
    if !email_lower.ends_with(&expected_suffix) {
        return Err(AppError::forbidden(
            "DOMAIN_NOT_ALLOWED",
            format!(
                "Hanya akun dengan domain {} yang diizinkan.",
                expected_suffix
            ),
        ));
    }

    if let Some(expected_hd) = &state.config.google_allowed_hd {
        let hd_ok = claims
            .hd
            .as_deref()
            .map(|h| h.eq_ignore_ascii_case(expected_hd) || h.to_lowercase().ends_with(&format!(".{}", expected_hd.to_lowercase())))
            .unwrap_or(false);
        if !hd_ok {
            return Err(AppError::forbidden(
                "HOSTED_DOMAIN_MISMATCH",
                "Hosted domain (hd) akun belajar.id tidak sesuai.",
            ));
        }
    }

    Ok(claims)
}
