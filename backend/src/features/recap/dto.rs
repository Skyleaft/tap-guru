use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct RecapQueryParams {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct RecapExportParams {
    pub format: String, // "xlsx" | "pdf"
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecapDailyItem {
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub full_name: String,
    pub work_date: NaiveDate,
    pub effective_status: String,
    pub check_in_at: Option<DateTime<FixedOffset>>,
    pub check_out_at: Option<DateTime<FixedOffset>>,
    pub late_minutes: i32,
    pub geofence_bypassed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecapSummaryItem {
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub full_name: String,
    pub effective_days: u32,
    pub hadir: u32,
    pub terlambat: u32,
    pub izin: u32,
    pub sakit: u32,
    pub cuti: u32,
    pub alpha: u32,
    pub total_late_minutes: i64,
}

#[derive(Debug, Serialize)]
pub struct RecapResponse {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub summary: Vec<RecapSummaryItem>,
    pub daily: Vec<RecapDailyItem>,
}
