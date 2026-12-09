use std::collections::HashMap;

use axum::{
    extract::{Query, State},
    Json,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::db::entities::{leave_requests, users};
use crate::features::leaves::dto::{LeaveRequestDto, WebLeavesQuery};
use crate::shared::auth::CurrentUser;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

pub async fn list_mobile_leaves(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<LeaveRequestDto>>> {
    user.require_can_attend()?;

    let rows = leave_requests::Entity::find()
        .filter(leave_requests::Column::UserId.eq(user.id))
        .order_by_desc(leave_requests::Column::CreatedAt)
        .all(&state.db)
        .await?;

    let items = rows
        .into_iter()
        .map(|r| LeaveRequestDto::from_model(r, None, None, None))
        .collect();

    Ok(Json(items))
}

pub async fn list_web_leaves(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<WebLeavesQuery>,
) -> AppResult<Json<Vec<LeaveRequestDto>>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let mut q = leave_requests::Entity::find().order_by_desc(leave_requests::Column::CreatedAt);
    if let Some(status) = query.status {
        q = q.filter(leave_requests::Column::Status.eq(status));
    }

    let leaves = q.all(&state.db).await?;
    let user_ids: Vec<Uuid> = leaves.iter().map(|l| l.user_id).collect();

    let users_map: HashMap<Uuid, users::Model> = if user_ids.is_empty() {
        HashMap::new()
    } else {
        users::Entity::find()
            .filter(users::Column::Id.is_in(user_ids))
            .all(&state.db)
            .await?
            .into_iter()
            .map(|u| (u.id, u))
            .collect()
    };

    let items = leaves
        .into_iter()
        .map(|l| {
            let u = users_map.get(&l.user_id);
            LeaveRequestDto::from_model(
                l,
                u.map(|x| x.full_name.clone()),
                u.and_then(|x| x.nip.clone()),
                u.map(|x| x.email.clone()),
            )
        })
        .collect();

    Ok(Json(items))
}
