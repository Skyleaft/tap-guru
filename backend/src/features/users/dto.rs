use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::db::entities::audit_logs;
use crate::db::entities::sea_orm_active_enums::{AuthProvider, UserRole};
use crate::db::entities::users;

#[derive(Debug, Serialize)]
pub struct UserItemDto {
    pub id: Uuid,
    pub nip: Option<String>,
    pub full_name: String,
    pub email: String,
    pub role: UserRole,
    pub auth_provider: AuthProvider,
    pub can_attend: bool,
    pub is_active: bool,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

impl From<users::Model> for UserItemDto {
    fn from(u: users::Model) -> Self {
        Self {
            id: u.id,
            nip: u.nip,
            full_name: u.full_name,
            email: u.email,
            role: u.role,
            auth_provider: u.auth_provider,
            can_attend: u.can_attend,
            is_active: u.is_active,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub nip: Option<String>,
    pub full_name: String,
    pub email: String,
    pub password: Option<String>,
    pub role: UserRole,
    pub can_attend: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub nip: Option<String>,
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
    pub role: Option<UserRole>,
    pub can_attend: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AuditLogDto {
    pub id: Uuid,
    pub actor_id: Option<Uuid>,
    pub actor_name: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<Uuid>,
    pub metadata: Value,
    pub created_at: DateTime<FixedOffset>,
}

impl AuditLogDto {
    pub fn from_model(m: audit_logs::Model, actor_name: Option<String>) -> Self {
        Self {
            id: m.id,
            actor_id: m.actor_id,
            actor_name,
            action: m.action,
            target_type: m.target_type,
            target_id: m.target_id,
            metadata: m.metadata,
            created_at: m.created_at,
        }
    }
}
