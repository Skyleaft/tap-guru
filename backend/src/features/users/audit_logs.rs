use std::collections::HashMap;

use axum::{extract::State, Json};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::db::entities::{audit_logs, users};
use crate::features::users::dto::AuditLogDto;
use crate::shared::auth::CurrentUser;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

pub async fn list_audit_logs(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<AuditLogDto>>> {
    user.require_roles(&[UserRole::Admin])?;

    let logs = audit_logs::Entity::find()
        .order_by_desc(audit_logs::Column::CreatedAt)
        .limit(100)
        .all(&state.db)
        .await?;

    let actor_ids: Vec<Uuid> = logs.iter().filter_map(|l| l.actor_id).collect();
    let actor_map: HashMap<Uuid, String> = if actor_ids.is_empty() {
        HashMap::new()
    } else {
        users::Entity::find()
            .filter(users::Column::Id.is_in(actor_ids))
            .all(&state.db)
            .await?
            .into_iter()
            .map(|u| (u.id, u.full_name))
            .collect()
    };

    let items = logs
        .into_iter()
        .map(|l| {
            let name = l.actor_id.and_then(|aid| actor_map.get(&aid).cloned());
            AuditLogDto::from_model(l, name)
        })
        .collect();

    Ok(Json(items))
}
