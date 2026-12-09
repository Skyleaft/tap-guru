use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set, TransactionTrait,
};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::holidays;
use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::school_settings::dto::{CreateHolidayRequest, HolidayDto};
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn list_holidays(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<HolidayDto>>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let items = holidays::Entity::find()
        .order_by_asc(holidays::Column::HolidayDate)
        .all(&state.db)
        .await?;

    Ok(Json(items.into_iter().map(HolidayDto::from).collect()))
}

pub async fn create_holiday(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<CreateHolidayRequest>,
) -> AppResult<(StatusCode, Json<HolidayDto>)> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let description = payload.description.trim().to_string();
    if description.is_empty() || description.len() > 200 {
        return Err(AppError::bad_request(
            "INVALID_DESCRIPTION",
            "Keterangan hari libur wajib diisi (maks 200 karakter).",
        ));
    }

    let existing = holidays::Entity::find()
        .filter(holidays::Column::HolidayDate.eq(payload.holiday_date))
        .one(&state.db)
        .await?;
    if existing.is_some() {
        return Err(AppError::conflict(
            "HOLIDAY_EXISTS",
            "Tanggal libur tersebut sudah terdaftar.",
        ));
    }

    let txn = state.db.begin().await?;
    let id = Uuid::now_v7();
    let entry = holidays::ActiveModel {
        id: Set(id),
        holiday_date: Set(payload.holiday_date),
        description: Set(description.clone()),
        created_by: Set(Some(user.id)),
        created_at: Set(Utc::now().fixed_offset()),
    };
    let inserted = entry.insert(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "CREATE_HOLIDAY",
        Some("holiday"),
        Some(id),
        json!({ "holiday_date": payload.holiday_date.to_string(), "description": description }),
    )
    .await?;

    txn.commit().await?;
    Ok((StatusCode::CREATED, Json(HolidayDto::from(inserted))))
}

pub async fn delete_holiday(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let existing = holidays::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::not_found("HOLIDAY_NOT_FOUND", "Hari libur tidak ditemukan."))?;

    let txn = state.db.begin().await?;
    let date_str = existing.holiday_date.to_string();
    let desc = existing.description.clone();
    let active: holidays::ActiveModel = existing.into();
    active.delete(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "DELETE_HOLIDAY",
        Some("holiday"),
        Some(id),
        json!({ "holiday_date": date_str, "description": desc }),
    )
    .await?;

    txn.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
