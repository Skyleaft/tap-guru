use std::time::Duration as StdDuration;

use axum::{
    extract::{ConnectInfo, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait,
};
use std::net::SocketAddr;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::db::entities::{refresh_tokens, users};
use crate::features::auth::dto::{
    AuthResponse, AuthUserDto, LoginRequest, LogoutRequest, RefreshRequest,
};
use crate::features::auth::google_sso::google_sso;
use crate::shared::auth::{
    create_access_token, generate_refresh_token, hash_refresh_token, verify_password, CurrentUser,
    ACCESS_COOKIE_NAME, REFRESH_COOKIE_NAME,
};
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

fn build_auth_cookie(
    name: &'static str,
    value: String,
    max_age_secs: i64,
    secure: bool,
) -> Cookie<'static> {
    Cookie::build((name, value))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::seconds(max_age_secs))
        .build()
}

fn clear_auth_cookie(name: &'static str, secure: bool) -> Cookie<'static> {
    Cookie::build((name, ""))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::ZERO)
        .build()
}

pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<AuthResponse>)> {
    state
        .rate_limiter
        .check(
            &format!("auth_login:{}", addr.ip()),
            20,
            StdDuration::from_secs(60),
        )
        .await?;

    let email = payload.email.trim().to_lowercase();
    let user = users::Entity::find()
        .filter(users::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .ok_or_else(|| {
            AppError::unauthorized("INVALID_CREDENTIALS", "Email atau kata sandi salah.")
        })?;

    if !user.is_active {
        return Err(AppError::new(
            StatusCode::FORBIDDEN,
            "ACCOUNT_INACTIVE",
            "Akun Anda dinonaktifkan. Hubungi Administrator.",
        ));
    }

    if user.role == UserRole::Guru {
        return Err(AppError::forbidden(
            "WEB_LOGIN_NOT_ALLOWED",
            "Akun Guru login melalui Google SSO di Aplikasi Mobile.",
        ));
    }

    let hash = user.password_hash.as_deref().ok_or_else(|| {
        AppError::unauthorized("INVALID_CREDENTIALS", "Akun belum memiliki kata sandi lokal.")
    })?;

    if !verify_password(&payload.password, hash) {
        return Err(AppError::unauthorized(
            "INVALID_CREDENTIALS",
            "Email atau kata sandi salah.",
        ));
    }

    let now = Utc::now().fixed_offset();
    let raw_refresh = generate_refresh_token();
    let refresh_hash = hash_refresh_token(&raw_refresh);
    let refresh_ttl_secs = state.config.refresh_token_ttl_days * 86_400;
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
    rt.insert(&state.db).await?;

    let access_token = create_access_token(
        &user,
        &state.config.jwt_secret,
        state.config.access_token_ttl_secs,
    )?;

    tracing::info!(
        user_id = %user.id,
        email = %user.email,
        role = ?user.role,
        "Web local login succeeded"
    );

    let jar = jar
        .add(build_auth_cookie(
            ACCESS_COOKIE_NAME,
            access_token.clone(),
            state.config.access_token_ttl_secs,
            state.config.cookie_secure,
        ))
        .add(build_auth_cookie(
            REFRESH_COOKIE_NAME,
            raw_refresh.clone(),
            refresh_ttl_secs,
            state.config.cookie_secure,
        ));

    Ok((
        jar,
        Json(AuthResponse {
            access_token,
            refresh_token: raw_refresh,
            token_type: "Bearer",
            expires_in: state.config.access_token_ttl_secs,
            user: AuthUserDto::from(user),
        }),
    ))
}

pub async fn refresh(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    jar: CookieJar,
    payload: Option<Json<RefreshRequest>>,
) -> AppResult<(CookieJar, Json<AuthResponse>)> {
    state
        .rate_limiter
        .check(
            &format!("auth_refresh:{}", addr.ip()),
            30,
            StdDuration::from_secs(60),
        )
        .await?;

    let raw_token = payload
        .and_then(|Json(p)| p.refresh_token)
        .or_else(|| jar.get(REFRESH_COOKIE_NAME).map(|c| c.value().to_string()))
        .ok_or_else(|| {
            AppError::unauthorized("MISSING_REFRESH_TOKEN", "Refresh token tidak ditemukan.")
        })?;

    let token_hash = hash_refresh_token(&raw_token);
    let now = Utc::now().fixed_offset();

    let txn = state.db.begin().await?;

    let existing = refresh_tokens::Entity::find()
        .filter(refresh_tokens::Column::TokenHash.eq(&token_hash))
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::unauthorized("INVALID_REFRESH_TOKEN", "Refresh token tidak valid.")
        })?;

    if existing.revoked_at.is_some() || existing.expires_at <= now {
        return Err(AppError::unauthorized(
            "EXPIRED_REFRESH_TOKEN",
            "Refresh token telah kedaluwarsa atau dicabut.",
        ));
    }

    let user = users::Entity::find_by_id(existing.user_id)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::unauthorized("USER_NOT_FOUND", "Pengguna tidak ditemukan."))?;

    if !user.is_active {
        return Err(AppError::new(
            StatusCode::FORBIDDEN,
            "ACCOUNT_INACTIVE",
            "Akun Anda dinonaktifkan.",
        ));
    }

    // Rotate token: revoke existing & issue new
    let device_info = existing.device_info.clone();
    let mut revoked: refresh_tokens::ActiveModel = existing.into();
    revoked.revoked_at = Set(Some(now));
    revoked.update(&txn).await?;

    let new_raw_refresh = generate_refresh_token();
    let new_refresh_hash = hash_refresh_token(&new_raw_refresh);
    let refresh_ttl_secs = state.config.refresh_token_ttl_days * 86_400;
    let expires_at = now + Duration::days(state.config.refresh_token_ttl_days);

    let replacement = refresh_tokens::ActiveModel {
        id: Set(Uuid::now_v7()),
        user_id: Set(user.id),
        token_hash: Set(new_refresh_hash),
        device_info: Set(device_info),
        expires_at: Set(expires_at),
        revoked_at: Set(None),
        created_at: Set(now),
    };
    replacement.insert(&txn).await?;
    txn.commit().await?;

    let access_token = create_access_token(
        &user,
        &state.config.jwt_secret,
        state.config.access_token_ttl_secs,
    )?;

    tracing::debug!(user_id = %user.id, "Refresh token rotated");

    let jar = jar
        .add(build_auth_cookie(
            ACCESS_COOKIE_NAME,
            access_token.clone(),
            state.config.access_token_ttl_secs,
            state.config.cookie_secure,
        ))
        .add(build_auth_cookie(
            REFRESH_COOKIE_NAME,
            new_raw_refresh.clone(),
            refresh_ttl_secs,
            state.config.cookie_secure,
        ));

    Ok((
        jar,
        Json(AuthResponse {
            access_token,
            refresh_token: new_raw_refresh,
            token_type: "Bearer",
            expires_in: state.config.access_token_ttl_secs,
            user: AuthUserDto::from(user),
        }),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    payload: Option<Json<LogoutRequest>>,
) -> AppResult<(CookieJar, StatusCode)> {
    let raw_token = payload
        .and_then(|Json(p)| p.refresh_token)
        .or_else(|| jar.get(REFRESH_COOKIE_NAME).map(|c| c.value().to_string()));

    if let Some(token) = raw_token {
        let token_hash = hash_refresh_token(&token);
        if let Some(existing) = refresh_tokens::Entity::find()
            .filter(refresh_tokens::Column::TokenHash.eq(&token_hash))
            .one(&state.db)
            .await?
        {
            if existing.revoked_at.is_none() {
                let mut active: refresh_tokens::ActiveModel = existing.into();
                active.revoked_at = Set(Some(Utc::now().fixed_offset()));
                active.update(&state.db).await?;
            }
        }
    }

    let jar = jar
        .add(clear_auth_cookie(ACCESS_COOKIE_NAME, state.config.cookie_secure))
        .add(clear_auth_cookie(REFRESH_COOKIE_NAME, state.config.cookie_secure));

    Ok((jar, StatusCode::NO_CONTENT))
}

pub async fn me(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<AuthUserDto>> {
    let model = users::Entity::find_by_id(user.id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::unauthorized("USER_NOT_FOUND", "Pengguna tidak ditemukan."))?;
    Ok(Json(AuthUserDto::from(model)))
}

async fn sso_google_rate_limited(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    payload: Json<crate::features::auth::dto::GoogleSsoRequest>,
) -> AppResult<Json<AuthResponse>> {
    state
        .rate_limiter
        .check(
            &format!("auth_sso:{}", addr.ip()),
            20,
            StdDuration::from_secs(60),
        )
        .await?;
    google_sso(State(state), payload).await
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/sso/google", post(sso_google_rate_limited))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
}
