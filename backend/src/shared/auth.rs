use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::extract::FromRequestParts;
use axum::http::{header, request::Parts};
use axum_extra::extract::CookieJar;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::db::entities::users;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub const ACCESS_COOKIE_NAME: &str = "tapguru_access_token";
pub const REFRESH_COOKIE_NAME: &str = "tapguru_refresh_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: Uuid,
    pub role: UserRole,
    pub can_attend: bool,
    pub email: String,
    pub full_name: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: Uuid,
    pub role: UserRole,
    pub can_attend: bool,
    pub email: String,
    pub full_name: String,
}

impl CurrentUser {
    pub fn require_roles(&self, allowed: &[UserRole]) -> AppResult<()> {
        if allowed.contains(&self.role) {
            Ok(())
        } else {
            Err(AppError::forbidden(
                "FORBIDDEN",
                "Anda tidak memiliki hak akses untuk tindakan ini.",
            ))
        }
    }

    pub fn require_can_attend(&self) -> AppResult<()> {
        if self.role == UserRole::Guru || self.can_attend {
            Ok(())
        } else {
            Err(AppError::forbidden(
                "FORBIDDEN",
                "Akun Anda tidak diizinkan melakukan absensi mobile.",
            ))
        }
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let bearer_token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer ").map(|t| t.trim().to_string()))
            .filter(|t| !t.is_empty());

        let token = if let Some(tok) = bearer_token {
            tok
        } else {
            let jar = CookieJar::from_headers(&parts.headers);
            jar.get(ACCESS_COOKIE_NAME)
                .map(|c| c.value().to_string())
                .ok_or_else(|| {
                    AppError::unauthorized("UNAUTHORIZED", "Sesi tidak ditemukan atau sudah berakhir.")
                })?
        };

        let claims = verify_access_token(&token, &state.config.jwt_secret)?;
        Ok(CurrentUser {
            id: claims.sub,
            role: claims.role,
            can_attend: claims.can_attend,
            email: claims.email,
            full_name: claims.full_name,
        })
    }
}

pub fn create_access_token(user: &users::Model, secret: &str, ttl_secs: i64) -> AppResult<String> {
    let now = Utc::now();
    let exp = now + Duration::seconds(ttl_secs);
    let claims = JwtClaims {
        sub: user.id,
        role: user.role,
        can_attend: user.can_attend,
        email: user.email.clone(),
        full_name: user.full_name.clone(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };

    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("JWT key error: {e}")))?;
    encode(&Header::new(Algorithm::HS256), &claims, &key)
        .map_err(|e| AppError::Internal(format!("JWT encode failed: {e}")))
}

pub fn verify_access_token(token: &str, secret: &str) -> AppResult<JwtClaims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let key = DecodingKey::from_secret(secret.as_bytes())
        .map_err(|_| AppError::Internal("JWT secret configuration error".to_string()))?;
    let data = decode::<JwtClaims>(token, &key, &validation)
        .map_err(|_| AppError::unauthorized("INVALID_TOKEN", "Token tidak valid atau kedaluwarsa."))?;

    Ok(data.claims)
}

pub fn generate_refresh_token() -> String {
    let mut bytes = [0u8; 64];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_refresh_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let mut salt_bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut salt_bytes);
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|e| AppError::Internal(format!("Salt encode error: {e}")))?;
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Argon2 hash error: {e}")))
}

pub fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_and_verify_roundtrip() {
        let hash = hash_password("SecretTapGuru123!").unwrap();
        assert!(verify_password("SecretTapGuru123!", &hash));
        assert!(!verify_password("WrongPassword", &hash));
    }

    #[test]
    fn refresh_token_hash_is_64_hex_chars() {
        let raw = generate_refresh_token();
        let digest = hash_refresh_token(&raw);
        assert_eq!(digest.len(), 64);
        assert_eq!(digest, hash_refresh_token(&raw));
    }
}
