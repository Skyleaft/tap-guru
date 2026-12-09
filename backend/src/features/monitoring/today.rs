use std::collections::HashMap;

use axum::{extract::State, Json};
use chrono::{DateTime, FixedOffset, NaiveDate};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde::Serialize;
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::{
    AttendanceStatus, LeaveStatus, UserRole,
};
use crate::db::entities::{attendances, leave_requests, users};
use crate::features::attendance::validation::school_local_now;
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

#[derive(Debug, Serialize)]
pub struct MonitoringKpiDto {
    pub total_teachers: u32,
    pub hadir: u32,
    pub terlambat: u32,
    pub izin_cuti_sakit: u32,
    pub belum_absen: u32,
}

#[derive(Debug, Serialize)]
pub struct MonitoringTeacherRowDto {
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub full_name: String,
    pub email: String,
    pub status: Option<AttendanceStatus>,
    pub check_in_at: Option<DateTime<FixedOffset>>,
    pub check_out_at: Option<DateTime<FixedOffset>>,
    pub check_in_distance_m: Option<f64>,
    pub late_minutes: i32,
    pub geofence_bypassed: bool,
}

#[derive(Debug, Serialize)]
pub struct MonitoringTodayResponse {
    pub date: NaiveDate,
    pub timezone: String,
    pub geofence_enabled: bool,
    pub school_name: String,
    pub kpi: MonitoringKpiDto,
    pub records: Vec<MonitoringTeacherRowDto>,
}

pub async fn get_monitoring_today(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<MonitoringTodayResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let settings = load_school_settings(&state.db).await?;
    let local_now = school_local_now(&settings)?;
    let today = local_now.date_naive();

    let teachers = users::Entity::find()
        .filter(users::Column::IsActive.eq(true))
        .filter(users::Column::CanAttend.eq(true))
        .order_by_asc(users::Column::FullName)
        .all(&state.db)
        .await?;

    let att_map: HashMap<Uuid, attendances::Model> = attendances::Entity::find()
        .filter(attendances::Column::AttendanceDate.eq(today))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|a| (a.user_id, a))
        .collect();

    let leave_map: HashMap<Uuid, AttendanceStatus> = leave_requests::Entity::find()
        .filter(leave_requests::Column::Status.eq(LeaveStatus::Approved))
        .filter(leave_requests::Column::StartDate.lte(today))
        .filter(leave_requests::Column::EndDate.gte(today))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|l| (l.user_id, AttendanceStatus::from(l.leave_type)))
        .collect();

    let mut kpi = MonitoringKpiDto {
        total_teachers: teachers.len() as u32,
        hadir: 0,
        terlambat: 0,
        izin_cuti_sakit: 0,
        belum_absen: 0,
    };

    let mut records = Vec::with_capacity(teachers.len());
    for t in teachers {
        if let Some(att) = att_map.get(&t.id) {
            match att.status {
                AttendanceStatus::Hadir => kpi.hadir += 1,
                AttendanceStatus::Terlambat => kpi.terlambat += 1,
                AttendanceStatus::Izin | AttendanceStatus::Sakit | AttendanceStatus::Cuti => {
                    kpi.izin_cuti_sakit += 1;
                }
                AttendanceStatus::Alpha => kpi.belum_absen += 1,
            }
            records.push(MonitoringTeacherRowDto {
                user_id: t.id,
                nip: t.nip,
                full_name: t.full_name,
                email: t.email,
                status: Some(att.status),
                check_in_at: att.check_in_at,
                check_out_at: att.check_out_at,
                check_in_distance_m: att.check_in_distance_m,
                late_minutes: att.late_minutes,
                geofence_bypassed: att.geofence_bypassed,
            });
        } else if let Some(leave_status) = leave_map.get(&t.id) {
            kpi.izin_cuti_sakit += 1;
            records.push(MonitoringTeacherRowDto {
                user_id: t.id,
                nip: t.nip,
                full_name: t.full_name,
                email: t.email,
                status: Some(*leave_status),
                check_in_at: None,
                check_out_at: None,
                check_in_distance_m: None,
                late_minutes: 0,
                geofence_bypassed: false,
            });
        } else {
            kpi.belum_absen += 1;
            records.push(MonitoringTeacherRowDto {
                user_id: t.id,
                nip: t.nip,
                full_name: t.full_name,
                email: t.email,
                status: None,
                check_in_at: None,
                check_out_at: None,
                check_in_distance_m: None,
                late_minutes: 0,
                geofence_bypassed: false,
            });
        }
    }

    Ok(Json(MonitoringTodayResponse {
        date: today,
        timezone: settings.timezone,
        geofence_enabled: settings.geofence_enabled,
        school_name: settings.school_name,
        kpi,
        records,
    }))
}
