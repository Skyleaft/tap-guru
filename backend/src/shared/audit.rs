use chrono::Utc;
use sea_orm::{ActiveModelTrait, ConnectionTrait, Set};
use serde_json::Value;
use uuid::Uuid;

use crate::db::entities::audit_logs;
use crate::shared::error::AppResult;

pub async fn write_audit_log<C: ConnectionTrait>(
    db: &C,
    actor_id: Option<Uuid>,
    action: &str,
    target_type: Option<&str>,
    target_id: Option<Uuid>,
    metadata: Value,
) -> AppResult<()> {
    let entry = audit_logs::ActiveModel {
        id: Set(Uuid::now_v7()),
        actor_id: Set(actor_id),
        action: Set(action.to_string()),
        target_type: Set(target_type.map(|s| s.to_string())),
        target_id: Set(target_id),
        metadata: Set(metadata),
        created_at: Set(Utc::now().fixed_offset()),
    };
    entry.insert(db).await?;
    Ok(())
}
