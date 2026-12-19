use std::time::Duration;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, FixedOffset, Utc};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, FromQueryResult, QueryFilter, Set, Statement,
    TransactionTrait,
};
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{NotificationType, UserRole};
use crate::db::entities::{notifications, users};
use crate::features::notifications::dto::{
    BroadcastHistoryItem, BroadcastRequest, BroadcastResponse, BroadcastTargetScope,
};
use crate::features::notifications::fcm_sender::spawn_fcm_push;
use crate::shared::audit::write_audit_log;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

pub async fn send_broadcast(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(payload): Json<BroadcastRequest>,
) -> AppResult<(StatusCode, Json<BroadcastResponse>)> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    state
        .rate_limiter
        .check(
            &format!("notif_broadcast:{}", user.id),
            10,
            Duration::from_secs(60),
        )
        .await?;

    let title = payload.title.trim().to_string();
    let body = payload.body.trim().to_string();
    if title.is_empty() || title.len() > 200 || body.is_empty() {
        return Err(AppError::bad_request(
            "INVALID_NOTIFICATION",
            "Judul (maks 200 karakter) dan isi pengumuman wajib diisi.",
        ));
    }

    let recipient_ids: Vec<Uuid> = match payload.target_scope {
        BroadcastTargetScope::AllGuru => {
            users::Entity::find()
                .filter(users::Column::IsActive.eq(true))
                .filter(users::Column::Role.eq(UserRole::Guru))
                .all(&state.db)
                .await?
                .into_iter()
                .map(|u| u.id)
                .collect()
        }
        BroadcastTargetScope::SelectedUsers => {
            let ids = payload.user_ids.unwrap_or_default();
            if ids.is_empty() {
                return Err(AppError::bad_request(
                    "EMPTY_RECIPIENTS",
                    "Pilih minimal satu penerima untuk broadcast terpilih.",
                ));
            }
            users::Entity::find()
                .filter(users::Column::IsActive.eq(true))
                .filter(users::Column::Id.is_in(ids))
                .all(&state.db)
                .await?
                .into_iter()
                .map(|u| u.id)
                .collect()
        }
    };

    if recipient_ids.is_empty() {
        return Err(AppError::bad_request(
            "NO_ACTIVE_RECIPIENTS",
            "Tidak ada penerima aktif yang ditemukan.",
        ));
    }

    let now = Utc::now().fixed_offset();
    let batch_id = Uuid::now_v7();
    let data = json!({
        "notif_type": "BROADCAST",
        "batch_id": batch_id.to_string(),
    });

    let txn = state.db.begin().await?;
    let models: Vec<notifications::ActiveModel> = recipient_ids
        .iter()
        .map(|uid| notifications::ActiveModel {
            id: Set(Uuid::now_v7()),
            user_id: Set(*uid),
            notif_type: Set(NotificationType::Broadcast),
            title: Set(title.clone()),
            body: Set(body.clone()),
            data: Set(data.clone()),
            is_read: Set(false),
            read_at: Set(None),
            created_by: Set(Some(user.id)),
            created_at: Set(now),
        })
        .collect();

    notifications::Entity::insert_many(models).exec(&txn).await?;

    write_audit_log(
        &txn,
        Some(user.id),
        "BROADCAST_NOTIFICATION",
        Some("notifications"),
        Some(batch_id),
        json!({
            "title": title,
            "recipients_count": recipient_ids.len(),
        }),
    )
    .await?;

    txn.commit().await?;

    let recipients_count = recipient_ids.len();
    tracing::info!(
        batch_id = %batch_id,
        actor_id = %user.id,
        recipients_count,
        title = %title,
        "Broadcast notification queued"
    );
    spawn_fcm_push(
        state.clone(),
        recipient_ids,
        title.clone(),
        body.clone(),
        data,
    );

    Ok((
        StatusCode::CREATED,
        Json(BroadcastResponse {
            recipients_count,
            title,
            body,
        }),
    ))
}

#[derive(Debug, FromQueryResult)]
struct BroadcastHistoryRow {
    batch_id: Option<String>,
    title: String,
    body: String,
    recipients_count: i64,
    created_by_name: Option<String>,
    created_at: DateTime<FixedOffset>,
}

pub async fn list_broadcast_history(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<BroadcastHistoryItem>>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let sql = r#"
        SELECT
            n.data->>'batch_id' AS batch_id,
            n.title,
            n.body,
            COUNT(*)::BIGINT AS recipients_count,
            MAX(u.full_name) AS created_by_name,
            MAX(n.created_at) AS created_at
        FROM notifications n
        LEFT JOIN users u ON u.id = n.created_by
        WHERE n.notif_type = 'BROADCAST'
        GROUP BY n.data->>'batch_id', n.title, n.body
        ORDER BY created_at DESC
        LIMIT 50
    "#;

    let rows = BroadcastHistoryRow::find_by_statement(Statement::from_string(
        sea_orm::DatabaseBackend::Postgres,
        sql.to_string(),
    ))
    .all(&state.db)
    .await?;

    let items = rows
        .into_iter()
        .map(|r| BroadcastHistoryItem {
            batch_id: r.batch_id,
            title: r.title,
            body: r.body,
            recipients_count: r.recipients_count,
            created_by_name: r.created_by_name,
            created_at: r.created_at,
        })
        .collect();

    Ok(Json(items))
}

pub async fn delete_broadcast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(batch_id): Path<String>,
) -> AppResult<StatusCode> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let batch_id_trimmed = batch_id.trim().to_string();
    let batch_uuid = Uuid::parse_str(&batch_id_trimmed).map_err(|_| {
        AppError::bad_request("INVALID_BATCH_ID", "ID broadcast tidak valid.")
    })?;

    let txn = state.db.begin().await?;
    let res = txn
        .execute_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Postgres,
            "DELETE FROM notifications WHERE notif_type = 'BROADCAST' AND data->>'batch_id' = $1",
            vec![batch_id_trimmed.clone().into()],
        ))
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "BROADCAST_NOT_FOUND",
            "Riwayat broadcast tidak ditemukan.",
        ));
    }

    write_audit_log(
        &txn,
        Some(user.id),
        "DELETE_BROADCAST_NOTIFICATION",
        Some("notifications"),
        Some(batch_uuid),
        json!({
            "batch_id": batch_id_trimmed,
            "deleted_count": res.rows_affected(),
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
