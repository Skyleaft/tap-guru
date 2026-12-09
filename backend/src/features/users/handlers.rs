use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set, TransactionTrait,
};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{AuthProvider, UserRole};
use crate::db::entities::users;
use crate::features::users::dto::{
    CreateUserRequest, ListUsersQuery, UpdateUserRequest, UserItemDto,
};
use crate::shared::audit::write_audit_log;
use crate::shared::auth::{hash_password, CurrentUser};
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn list_users(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<ListUsersQuery>,
) -> AppResult<Json<Vec<UserItemDto>>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let mut q = users::Entity::find().order_by_asc(users::Column::FullName);
    if user.role == UserRole::Operator {
        q = q.filter(users::Column::Role.eq(UserRole::Guru));
    } else if let Some(role) = query.role {
        q = q.filter(users::Column::Role.eq(role));
    }

    if let Some(active) = query.is_active {
        q = q.filter(users::Column::IsActive.eq(active));
    }

    let list = q.all(&state.db).await?;
    Ok(Json(list.into_iter().map(UserItemDto::from).collect()))
}

pub async fn create_user(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<(StatusCode, Json<UserItemDto>)> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    if user.role == UserRole::Operator && payload.role != UserRole::Guru {
        return Err(AppError::forbidden(
            "FORBIDDEN",
            "Operator hanya dapat membuat akun dengan peran GURU.",
        ));
    }

    let email = payload.email.trim().to_lowercase();
    let full_name = payload.full_name.trim().to_string();
    if email.is_empty() || !email.contains('@') || full_name.is_empty() {
        return Err(AppError::bad_request(
            "INVALID_USER_DATA",
            "Nama lengkap dan email yang valid wajib diisi.",
        ));
    }

    if users::Entity::find()
        .filter(users::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .is_some()
    {
        return Err(AppError::conflict(
            "EMAIL_EXISTS",
            "Email sudah terdaftar di sistem.",
        ));
    }

    let (auth_provider, password_hash) = match payload.role {
        UserRole::Guru => (AuthProvider::GoogleSso, None),
        _ => {
            let pw = payload
                .password
                .as_deref()
                .filter(|s| s.len() >= 8)
                .ok_or_else(|| {
                    AppError::bad_request(
                        "PASSWORD_REQUIRED",
                        "Kata sandi minimal 8 karakter wajib diisi untuk akun portal web.",
                    )
                })?;
            (AuthProvider::Local, Some(hash_password(pw)?))
        }
    };

    let nip = payload
        .nip
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let now = Utc::now().fixed_offset();
    let new_id = Uuid::now_v7();
    let txn = state.db.begin().await?;

    let active = users::ActiveModel {
        id: Set(new_id),
        nip: Set(nip),
        full_name: Set(full_name),
        email: Set(email.clone()),
        password_hash: Set(password_hash),
        google_sub: Set(None),
        auth_provider: Set(auth_provider),
        role: Set(payload.role),
        can_attend: Set(payload.can_attend.unwrap_or(payload.role == UserRole::Guru)),
        is_active: Set(payload.is_active.unwrap_or(true)),
        created_by: Set(Some(user.id)),
        created_at: Set(now),
        updated_at: Set(now),
    };
    let created = active.insert(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "CREATE_USER",
        Some("users"),
        Some(new_id),
        json!({ "email": email, "role": payload.role }),
    )
    .await?;

    txn.commit().await?;
    Ok((StatusCode::CREATED, Json(UserItemDto::from(created))))
}

pub async fn update_user(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRequest>,
) -> AppResult<Json<UserItemDto>> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let existing = users::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::not_found("USER_NOT_FOUND", "Pengguna tidak ditemukan."))?;

    if user.role == UserRole::Operator {
        if existing.role != UserRole::Guru
            || payload.role.is_some_and(|r| r != UserRole::Guru)
        {
            return Err(AppError::forbidden(
                "FORBIDDEN",
                "Operator hanya dapat mengelola akun dengan peran GURU.",
            ));
        }
    }

    let txn = state.db.begin().await?;
    let before = json!({
        "full_name": existing.full_name,
        "role": existing.role,
        "can_attend": existing.can_attend,
        "is_active": existing.is_active,
    });

    let mut active: users::ActiveModel = existing.into();
    if let Some(nip) = payload.nip {
        let trimmed = nip.trim().to_string();
        active.nip = Set(if trimmed.is_empty() { None } else { Some(trimmed) });
    }
    if let Some(full_name) = payload.full_name {
        let trimmed = full_name.trim().to_string();
        if !trimmed.is_empty() {
            active.full_name = Set(trimmed);
        }
    }
    if let Some(email) = payload.email {
        let trimmed = email.trim().to_lowercase();
        if !trimmed.is_empty() {
            active.email = Set(trimmed);
        }
    }
    if let Some(pw) = payload.password.filter(|s| !s.is_empty()) {
        if pw.len() < 8 {
            return Err(AppError::bad_request(
                "WEAK_PASSWORD",
                "Kata sandi minimal 8 karakter.",
            ));
        }
        active.password_hash = Set(Some(hash_password(&pw)?));
    }
    if let Some(role) = payload.role {
        active.role = Set(role);
    }
    if let Some(can_attend) = payload.can_attend {
        active.can_attend = Set(can_attend);
    }
    if let Some(is_active) = payload.is_active {
        active.is_active = Set(is_active);
    }
    active.updated_at = Set(Utc::now().fixed_offset());

    let updated = active.update(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "UPDATE_USER",
        Some("users"),
        Some(id),
        json!({
            "before": before,
            "after": {
                "full_name": updated.full_name,
                "role": updated.role,
                "can_attend": updated.can_attend,
                "is_active": updated.is_active,
            }
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(Json(UserItemDto::from(updated)))
}
