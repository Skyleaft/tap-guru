use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    Json,
};
use bytes::Bytes;
use chrono::{NaiveDate, Utc};
use sea_orm::{ActiveModelTrait, Set};
use uuid::Uuid;

use crate::db::entities::leave_requests;
use crate::db::entities::sea_orm_active_enums::{LeaveStatus, LeaveType};
use crate::features::leaves::dto::LeaveRequestDto;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;
use crate::shared::storage::validate_leave_attachment_bytes;

fn parse_leave_type(raw: &str) -> AppResult<LeaveType> {
    match raw.trim().to_uppercase().as_str() {
        "CUTI" => Ok(LeaveType::Cuti),
        "IZIN" => Ok(LeaveType::Izin),
        "SAKIT" => Ok(LeaveType::Sakit),
        _ => Err(AppError::bad_request(
            "INVALID_LEAVE_TYPE",
            "Jenis pengajuan harus CUTI, IZIN, atau SAKIT.",
        )),
    }
}

pub async fn submit_leave(
    State(state): State<AppState>,
    user: CurrentUser,
    mut multipart: Multipart,
) -> AppResult<(StatusCode, Json<LeaveRequestDto>)> {
    user.require_can_attend()?;

    let mut leave_type_str: Option<String> = None;
    let mut start_date_str: Option<String> = None;
    let mut end_date_str: Option<String> = None;
    let mut reason_str: Option<String> = None;
    let mut attachment_bytes: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::bad_request("INVALID_MULTIPART", format!("Gagal membaca form: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "leave_type" => {
                leave_type_str = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::bad_request("INVALID_FIELD", format!("{e}")))?,
                );
            }
            "start_date" => {
                start_date_str = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::bad_request("INVALID_FIELD", format!("{e}")))?,
                );
            }
            "end_date" => {
                end_date_str = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::bad_request("INVALID_FIELD", format!("{e}")))?,
                );
            }
            "reason" => {
                reason_str = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::bad_request("INVALID_FIELD", format!("{e}")))?,
                );
            }
            "attachment" | "file" => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::bad_request("INVALID_FILE", format!("{e}")))?;
                if !bytes.is_empty() {
                    attachment_bytes = Some(bytes);
                }
            }
            _ => {}
        }
    }

    let leave_type = parse_leave_type(
        leave_type_str
            .as_deref()
            .ok_or_else(|| AppError::bad_request("MISSING_LEAVE_TYPE", "leave_type wajib diisi."))?,
    )?;

    let start_date = NaiveDate::parse_from_str(
        start_date_str
            .as_deref()
            .ok_or_else(|| AppError::bad_request("MISSING_START_DATE", "start_date wajib diisi."))?
            .trim(),
        "%Y-%m-%d",
    )
    .map_err(|_| AppError::bad_request("INVALID_DATE", "Format start_date harus YYYY-MM-DD."))?;

    let end_date = NaiveDate::parse_from_str(
        end_date_str
            .as_deref()
            .ok_or_else(|| AppError::bad_request("MISSING_END_DATE", "end_date wajib diisi."))?
            .trim(),
        "%Y-%m-%d",
    )
    .map_err(|_| AppError::bad_request("INVALID_DATE", "Format end_date harus YYYY-MM-DD."))?;

    if end_date < start_date {
        return Err(AppError::bad_request(
            "INVALID_DATE_RANGE",
            "Tanggal selesai harus sama atau setelah tanggal mulai.",
        ));
    }

    let reason = reason_str
        .unwrap_or_default()
        .trim()
        .to_string();
    if reason.is_empty() {
        return Err(AppError::bad_request(
            "MISSING_REASON",
            "Alasan pengajuan wajib diisi.",
        ));
    }

    let attachment_key = if let Some(bytes) = attachment_bytes {
        let mime = validate_leave_attachment_bytes(&bytes)?;
        let key = format!(
            "leaves/{}/{}.{}",
            user.id,
            Uuid::now_v7(),
            mime.extension()
        );
        state.storage.put_bytes(&key, bytes).await?;
        Some(key)
    } else {
        None
    };

    let model = leave_requests::ActiveModel {
        id: Set(Uuid::now_v7()),
        user_id: Set(user.id),
        leave_type: Set(leave_type),
        start_date: Set(start_date),
        end_date: Set(end_date),
        reason: Set(reason),
        attachment_key: Set(attachment_key),
        status: Set(LeaveStatus::Pending),
        reviewed_by: Set(None),
        review_note: Set(None),
        reviewed_at: Set(None),
        created_at: Set(Utc::now().fixed_offset()),
    };

    let inserted = model.insert(&state.db).await?;
    Ok((
        StatusCode::CREATED,
        Json(LeaveRequestDto::from_model(
            inserted,
            Some(user.full_name),
            None,
            Some(user.email),
        )),
    ))
}
