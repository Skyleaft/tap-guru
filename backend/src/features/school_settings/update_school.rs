use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::school_settings;
use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::school_settings::dto::{SchoolSettingsResponse, UpdateSchoolProfileRequest};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;
use crate::shared::storage::{detect_magic_mime, validate_logo_bytes};

fn clean_opt(val: Option<String>) -> Option<String> {
    val.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub async fn update_school_profile(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<UpdateSchoolProfileRequest>,
) -> AppResult<Json<SchoolSettingsResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let school_name = payload.school_name.trim().to_string();
    if school_name.is_empty() || school_name.len() > 200 {
        return Err(AppError::bad_request(
            "INVALID_SCHOOL_NAME",
            "Nama sekolah wajib diisi (maks 200 karakter).",
        ));
    }

    let txn = state.db.begin().await?;
    let existing = load_school_settings(&txn).await?;

    let before = json!({
        "school_name": existing.school_name,
        "npsn": existing.npsn,
        "accreditation": existing.accreditation,
        "address": existing.address,
        "city": existing.city,
        "province": existing.province,
        "postal_code": existing.postal_code,
        "phone": existing.phone,
        "email": existing.email,
        "website": existing.website,
        "principal_name": existing.principal_name,
        "principal_nip": existing.principal_nip,
    });

    let mut active: school_settings::ActiveModel = existing.into();
    active.school_name = Set(school_name);
    active.npsn = Set(clean_opt(payload.npsn));
    active.accreditation = Set(clean_opt(payload.accreditation));
    active.address = Set(payload.address.trim().to_string());
    active.city = Set(payload.city.trim().to_string());
    active.province = Set(payload.province.trim().to_string());
    active.postal_code = Set(clean_opt(payload.postal_code));
    active.phone = Set(clean_opt(payload.phone));
    active.email = Set(clean_opt(payload.email));
    active.website = Set(clean_opt(payload.website));
    active.principal_name = Set(clean_opt(payload.principal_name));
    active.principal_nip = Set(clean_opt(payload.principal_nip));
    active.updated_by = Set(Some(user.id));
    active.updated_at = Set(Utc::now().fixed_offset());

    let updated = active.update(&txn).await?;

    let after = json!({
        "school_name": updated.school_name,
        "npsn": updated.npsn,
        "accreditation": updated.accreditation,
        "address": updated.address,
        "city": updated.city,
        "province": updated.province,
        "postal_code": updated.postal_code,
        "phone": updated.phone,
        "email": updated.email,
        "website": updated.website,
        "principal_name": updated.principal_name,
        "principal_nip": updated.principal_nip,
    });

    write_audit_log(
        &txn,
        Some(user.id),
        "UPDATE_SCHOOL_PROFILE",
        Some("school_settings"),
        None,
        json!({ "before": before, "after": after }),
    )
    .await?;

    txn.commit().await?;

    Ok(Json(SchoolSettingsResponse::from_model(
        updated,
        state.config.operator_can_toggle_geofence,
    )))
}

pub async fn upload_school_logo(
    State(state): State<AppState>,
    user: CurrentUser,
    mut multipart: Multipart,
) -> AppResult<Json<SchoolSettingsResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::Admin])?;

    let mut file_bytes = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::bad_request("INVALID_MULTIPART", format!("Gagal membaca unggahan: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        if name == "logo" || name == "file" {
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::bad_request("INVALID_FILE", format!("Gagal membaca berkas: {e}")))?;
            file_bytes = Some(data);
            break;
        }
    }

    let bytes = file_bytes.ok_or_else(|| {
        AppError::bad_request("MISSING_LOGO", "Field multipart 'logo' wajib disertakan.")
    })?;

    let mime = validate_logo_bytes(&bytes)?;
    let new_key = format!("school/logo-{}.{}", Uuid::now_v7(), mime.extension());
    state.storage.put_bytes(&new_key, bytes).await?;

    let txn = state.db.begin().await?;
    let existing = load_school_settings(&txn).await?;
    let old_key = existing.logo_key.clone();

    let mut active: school_settings::ActiveModel = existing.into();
    active.logo_key = Set(Some(new_key.clone()));
    active.updated_by = Set(Some(user.id));
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "UPDATE_SCHOOL_LOGO",
        Some("school_settings"),
        None,
        json!({ "old_logo_key": old_key, "new_logo_key": new_key }),
    )
    .await?;

    txn.commit().await?;

    if let Some(prev) = old_key {
        state.storage.clone().delete_async(prev);
    }

    Ok(Json(SchoolSettingsResponse::from_model(
        updated,
        state.config.operator_can_toggle_geofence,
    )))
}

pub async fn serve_stored_file(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> AppResult<Response> {
    let clean_key = key.trim_start_matches('/');
    if clean_key.contains("..") {
        return Err(AppError::bad_request("INVALID_KEY", "Path berkas tidak valid."));
    }
    let data = state.storage.get_bytes(clean_key).await?;
    let content_type = detect_magic_mime(&data)
        .map(|m| m.content_type())
        .unwrap_or("application/octet-stream");

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=3600")
        .body(Body::from(data))
        .unwrap())
}
