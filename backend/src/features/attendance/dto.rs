use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::attendances;
use crate::db::entities::sea_orm_active_enums::AttendanceStatus;

#[derive(Debug, Deserialize)]
pub struct AttendanceCoordinateRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy_meters: f64,
    pub is_mock_location: bool,
}

#[derive(Debug, Serialize)]
pub struct AttendanceRecordDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub attendance_date: NaiveDate,
    pub check_in_at: Option<DateTime<FixedOffset>>,
    pub check_out_at: Option<DateTime<FixedOffset>>,
    pub check_in_distance_m: Option<f64>,
    pub check_out_distance_m: Option<f64>,
    pub status: AttendanceStatus,
    pub late_minutes: i32,
    pub geofence_bypassed: bool,
}

impl From<attendances::Model> for AttendanceRecordDto {
    fn from(a: attendances::Model) -> Self {
        Self {
            id: a.id,
            user_id: a.user_id,
            attendance_date: a.attendance_date,
            check_in_at: a.check_in_at,
            check_out_at: a.check_out_at,
            check_in_distance_m: a.check_in_distance_m,
            check_out_distance_m: a.check_out_distance_m,
            status: a.status,
            late_minutes: a.late_minutes,
            geofence_bypassed: a.geofence_bypassed,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TodayAttendanceResponse {
    pub today_date: NaiveDate,
    pub geofence_enabled: bool,
    pub school_lat: f64,
    pub school_lng: f64,
    pub radius_meters: i32,
    pub check_in_start: NaiveTime,
    pub check_in_deadline: NaiveTime,
    pub check_out_start: NaiveTime,
    pub timezone: String,
    pub attendance: Option<AttendanceRecordDto>,
}

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub month: Option<u32>,
    pub year: Option<i32>,
}

#[derive(Debug, Serialize, Default)]
pub struct MonthlySummaryDto {
    pub hadir: u32,
    pub terlambat: u32,
    pub izin: u32,
    pub sakit: u32,
    pub cuti: u32,
    pub alpha: u32,
}

#[derive(Debug, Serialize)]
pub struct MonthlyLogsResponse {
    pub month: u32,
    pub year: i32,
    pub summary: MonthlySummaryDto,
    pub records: Vec<AttendanceRecordDto>,
}
