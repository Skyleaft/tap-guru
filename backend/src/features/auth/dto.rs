use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{AuthProvider, UserRole};
use crate::db::entities::users;

#[derive(Debug, Deserialize)]
pub struct GoogleSsoRequest {
    pub id_token: String,
    pub device_info: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub device_info: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthUserDto {
    pub id: Uuid,
    pub nip: Option<String>,
    pub full_name: String,
    pub email: String,
    pub role: UserRole,
    pub auth_provider: AuthProvider,
    pub can_attend: bool,
    pub is_active: bool,
}

impl From<users::Model> for AuthUserDto {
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
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: AuthUserDto,
}
