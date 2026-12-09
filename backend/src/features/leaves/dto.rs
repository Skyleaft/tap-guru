use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::leave_requests;
use crate::db::entities::sea_orm_active_enums::{LeaveStatus, LeaveType};

#[derive(Debug, Serialize)]
pub struct LeaveRequestDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub full_name: Option<String>,
    pub nip: Option<String>,
    pub email: Option<String>,
    pub leave_type: LeaveType,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub reason: String,
    pub attachment_url: Option<String>,
    pub status: LeaveStatus,
    pub reviewed_by: Option<Uuid>,
    pub review_note: Option<String>,
    pub reviewed_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
}

impl LeaveRequestDto {
    pub fn from_model(
        m: leave_requests::Model,
        full_name: Option<String>,
        nip: Option<String>,
        email: Option<String>,
    ) -> Self {
        let attachment_url = m
            .attachment_key
            .as_ref()
            .map(|k| format!("/api/v1/files/{}", k.trim_start_matches('/')));

        Self {
            id: m.id,
            user_id: m.user_id,
            full_name,
            nip,
            email,
            leave_type: m.leave_type,
            start_date: m.start_date,
            end_date: m.end_date,
            reason: m.reason,
            attachment_url,
            status: m.status,
            reviewed_by: m.reviewed_by,
            review_note: m.review_note,
            reviewed_at: m.reviewed_at,
            created_at: m.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct WebLeavesQuery {
    pub status: Option<LeaveStatus>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewLeaveRequest {
    pub status: LeaveStatus,
    pub review_note: Option<String>,
}
