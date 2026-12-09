use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{LeaveStatus, NotificationType};
use crate::db::entities::{device_tokens, notifications};
use crate::features::notifications::dto::{
    NotificationDto, NotificationsListResponse, NotificationsQuery, RegisterDeviceTokenRequest,
};
use crate::features::notifications::fcm_sender::spawn_fcm_push;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn register_device_token(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<RegisterDeviceTokenRequest>,
) -> AppResult<StatusCode> {
    let fcm_token = payload.fcm_token.trim().to_string();
    if fcm_token.is_empty() {
        return Err(AppError::bad_request(
            "INVALID_FCM_TOKEN",
            "Token FCM tidak boleh kosong.",
        ));
    }

    let platform = payload.platform.trim().to_uppercase();
    if platform != "ANDROID" && platform != "IOS" {
        return Err(AppError::bad_request(
            "INVALID_PLATFORM",
            "Platform perangkat harus ANDROID atau IOS.",
        ));
    }

    let now = Utc::now().fixed_offset();
    if let Some(existing) = device_tokens::Entity::find()
        .filter(device_tokens::Column::FcmToken.eq(&fcm_token))
        .one(&state.db)
        .await?
    {
        let mut active: device_tokens::ActiveModel = existing.into();
        active.user_id = Set(user.id);
        active.platform = Set(platform);
        active.device_name = Set(payload.device_name);
        active.updated_at = Set(now);
        active.update(&state.db).await?;
    } else {
        let entry = device_tokens::ActiveModel {
            id: Set(Uuid::now_v7()),
            user_id: Set(user.id),
            fcm_token: Set(fcm_token),
            platform: Set(platform),
            device_name: Set(payload.device_name),
            updated_at: Set(now),
        };
        entry.insert(&state.db).await?;
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_mobile_notifications(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<NotificationsQuery>,
) -> AppResult<Json<NotificationsListResponse>> {
    let unread_count = notifications::Entity::find()
        .filter(notifications::Column::UserId.eq(user.id))
        .filter(notifications::Column::IsRead.eq(false))
        .count(&state.db)
        .await?;

    let mut q = notifications::Entity::find()
        .filter(notifications::Column::UserId.eq(user.id))
        .order_by_desc(notifications::Column::CreatedAt);

    if query.unread_only.unwrap_or(false) {
        q = q.filter(notifications::Column::IsRead.eq(false));
    }

    let items = q.all(&state.db).await?;

    Ok(Json(NotificationsListResponse {
        unread_count,
        items: items.into_iter().map(NotificationDto::from).collect(),
    }))
}

pub async fn mark_notification_read(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<NotificationDto>> {
    let notif = notifications::Entity::find_by_id(id)
        .filter(notifications::Column::UserId.eq(user.id))
        .one(&state.db)
        .await?
        .ok_or_else(|| {
            AppError::not_found("NOTIFICATION_NOT_FOUND", "Notifikasi tidak ditemukan.")
        })?;

    if notif.is_read {
        return Ok(Json(NotificationDto::from(notif)));
    }

    let mut active: notifications::ActiveModel = notif.into();
    active.is_read = Set(true);
    active.read_at = Set(Some(Utc::now().fixed_offset()));
    let updated = active.update(&state.db).await?;

    Ok(Json(NotificationDto::from(updated)))
}

pub async fn mark_all_notifications_read(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<StatusCode> {
    let now = Utc::now().fixed_offset();

    notifications::Entity::update_many()
        .col_expr(notifications::Column::IsRead, sea_orm::sea_query::Expr::value(true))
        .col_expr(notifications::Column::ReadAt, sea_orm::sea_query::Expr::value(Some(now)))
        .filter(notifications::Column::UserId.eq(user.id))
        .filter(notifications::Column::IsRead.eq(false))
        .exec(&state.db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn send_leave_review_notification(
    state: &AppState,
    teacher_id: Uuid,
    reviewer_id: Uuid,
    leave_id: Uuid,
    status: LeaveStatus,
    review_note: Option<&str>,
) -> AppResult<()> {
    let (status_label, status_code) = match status {
        LeaveStatus::Approved => ("Disetujui", "APPROVED"),
        LeaveStatus::Rejected => ("Ditolak", "REJECTED"),
        LeaveStatus::Pending => ("Menunggu", "PENDING"),
    };

    let title = format!("Pengajuan Cuti/Izin {status_label}");
    let body = match review_note.map(str::trim).filter(|s| !s.is_empty()) {
        Some(note) => format!("Pengajuan Anda telah {status_label}. Catatan: {note}"),
        None => format!("Pengajuan Anda telah {status_label}."),
    };
    let data = json!({
        "notif_type": "LEAVE_REVIEW",
        "leave_id": leave_id.to_string(),
        "status": status_code,
    });

    let notif = notifications::ActiveModel {
        id: Set(Uuid::now_v7()),
        user_id: Set(teacher_id),
        notif_type: Set(NotificationType::LeaveReview),
        title: Set(title.clone()),
        body: Set(body.clone()),
        data: Set(data.clone()),
        is_read: Set(false),
        read_at: Set(None),
        created_by: Set(Some(reviewer_id)),
        created_at: Set(Utc::now().fixed_offset()),
    };
    notif.insert(&state.db).await?;

    spawn_fcm_push(state.clone(), vec![teacher_id], title, body, data);
    Ok(())
}
