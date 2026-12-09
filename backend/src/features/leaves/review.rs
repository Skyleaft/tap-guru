use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, EntityTrait, Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{LeaveStatus, UserRole};
use crate::db::entities::{leave_requests, users};
use crate::features::leaves::dto::{LeaveRequestDto, ReviewLeaveRequest};
use crate::features::notifications::inbox::send_leave_review_notification;
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn review_leave(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<ReviewLeaveRequest>,
) -> AppResult<Json<LeaveRequestDto>> {
    user.require_roles(&[UserRole::KepalaSekolah, UserRole::Admin])?;

    if !matches!(payload.status, LeaveStatus::Approved | LeaveStatus::Rejected) {
        return Err(AppError::bad_request(
            "INVALID_REVIEW_STATUS",
            "Status review harus APPROVED atau REJECTED.",
        ));
    }

    let txn = state.db.begin().await?;
    let existing = leave_requests::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::not_found("LEAVE_NOT_FOUND", "Pengajuan cuti/izin tidak ditemukan.")
        })?;

    if existing.status != LeaveStatus::Pending {
        return Err(AppError::conflict(
            "ALREADY_REVIEWED",
            "Pengajuan ini sudah ditinjau sebelumnya.",
        ));
    }

    let teacher_id = existing.user_id;
    let clean_note = payload
        .review_note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut active: leave_requests::ActiveModel = existing.into();
    active.status = Set(payload.status);
    active.reviewed_by = Set(Some(user.id));
    active.review_note = Set(clean_note.clone());
    active.reviewed_at = Set(Some(Utc::now().fixed_offset()));

    let updated = active.update(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "REVIEW_LEAVE",
        Some("leave_requests"),
        Some(id),
        json!({
            "teacher_id": teacher_id.to_string(),
            "status": payload.status,
            "review_note": clean_note,
        }),
    )
    .await?;

    txn.commit().await?;

    tracing::info!(
        leave_id = %updated.id,
        teacher_id = %teacher_id,
        reviewer_id = %user.id,
        status = ?updated.status,
        "Leave request reviewed"
    );

    if let Err(err) = send_leave_review_notification(
        &state,
        teacher_id,
        user.id,
        updated.id,
        updated.status,
        clean_note.as_deref(),
    )
    .await
    {
        tracing::warn!(error = ?err, "Failed to create leave review notification");
    }

    let teacher = users::Entity::find_by_id(teacher_id).one(&state.db).await?;
    Ok(Json(LeaveRequestDto::from_model(
        updated,
        teacher.as_ref().map(|t| t.full_name.clone()),
        teacher.as_ref().and_then(|t| t.nip.clone()),
        teacher.as_ref().map(|t| t.email.clone()),
    )))
}
