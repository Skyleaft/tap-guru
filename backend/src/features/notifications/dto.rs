use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::db::entities::notifications;
use crate::db::entities::sea_orm_active_enums::NotificationType;

#[derive(Debug, Deserialize)]
pub struct RegisterDeviceTokenRequest {
    pub fcm_token: String,
    pub platform: String, // "ANDROID" | "IOS"
    pub device_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NotificationDto {
    pub id: Uuid,
    pub notif_type: NotificationType,
    pub title: String,
    pub body: String,
    pub data: Value,
    pub is_read: bool,
    pub read_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
}

impl From<notifications::Model> for NotificationDto {
    fn from(n: notifications::Model) -> Self {
        Self {
            id: n.id,
            notif_type: n.notif_type,
            title: n.title,
            body: n.body,
            data: n.data,
            is_read: n.is_read,
            read_at: n.read_at,
            created_at: n.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct NotificationsListResponse {
    pub unread_count: u64,
    pub items: Vec<NotificationDto>,
}

#[derive(Debug, Deserialize)]
pub struct NotificationsQuery {
    pub unread_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BroadcastTargetScope {
    AllGuru,
    SelectedUsers,
}

#[derive(Debug, Deserialize)]
pub struct BroadcastRequest {
    pub title: String,
    pub body: String,
    pub target_scope: BroadcastTargetScope,
    pub user_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct BroadcastResponse {
    pub recipients_count: usize,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize)]
pub struct BroadcastHistoryItem {
    pub batch_id: Option<String>,
    pub title: String,
    pub body: String,
    pub recipients_count: i64,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<FixedOffset>,
}
