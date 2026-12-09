use axum::{
    extract::{Query, State},
    Json,
};
use chrono::Datelike;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

use crate::db::entities::attendances;
use crate::db::entities::sea_orm_active_enums::AttendanceStatus;
use crate::features::attendance::dto::{
    AttendanceRecordDto, LogsQuery, MonthlyLogsResponse, MonthlySummaryDto,
    TodayAttendanceResponse,
};
use crate::features::attendance::validation::{month_bounds, school_local_now};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

pub async fn get_today(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<TodayAttendanceResponse>> {
    user.require_can_attend()?;

    let settings = load_school_settings(&state.db).await?;
    let local_now = school_local_now(&settings)?;
    let today = local_now.date_naive();

    let attendance = attendances::Entity::find()
        .filter(attendances::Column::UserId.eq(user.id))
        .filter(attendances::Column::AttendanceDate.eq(today))
        .one(&state.db)
        .await?
        .map(AttendanceRecordDto::from);

    Ok(Json(TodayAttendanceResponse {
        today_date: today,
        geofence_enabled: settings.geofence_enabled,
        school_lat: settings.latitude,
        school_lng: settings.longitude,
        radius_meters: settings.radius_meters,
        check_in_start: settings.check_in_start,
        check_in_deadline: settings.check_in_deadline,
        check_out_start: settings.check_out_start,
        timezone: settings.timezone,
        attendance,
    }))
}

pub async fn get_monthly_logs(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<LogsQuery>,
) -> AppResult<Json<MonthlyLogsResponse>> {
    user.require_can_attend()?;

    let settings = load_school_settings(&state.db).await?;
    let local_now = school_local_now(&settings)?;
    let today = local_now.date_naive();

    let month = query.month.unwrap_or_else(|| today.month());
    let year = query.year.unwrap_or_else(|| today.year());
    let (start_date, end_date) = month_bounds(year, month)?;

    let rows = attendances::Entity::find()
        .filter(attendances::Column::UserId.eq(user.id))
        .filter(attendances::Column::AttendanceDate.gte(start_date))
        .filter(attendances::Column::AttendanceDate.lte(end_date))
        .order_by_desc(attendances::Column::AttendanceDate)
        .all(&state.db)
        .await?;

    let mut summary = MonthlySummaryDto::default();
    for r in &rows {
        match r.status {
            AttendanceStatus::Hadir => summary.hadir += 1,
            AttendanceStatus::Terlambat => summary.terlambat += 1,
            AttendanceStatus::Izin => summary.izin += 1,
            AttendanceStatus::Sakit => summary.sakit += 1,
            AttendanceStatus::Cuti => summary.cuti += 1,
            AttendanceStatus::Alpha => summary.alpha += 1,
        }
    }

    Ok(Json(MonthlyLogsResponse {
        month,
        year,
        summary,
        records: rows.into_iter().map(AttendanceRecordDto::from).collect(),
    }))
}
