use std::collections::BTreeMap;

use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{DateTime, FixedOffset, NaiveDate};
use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement, Value};
use uuid::Uuid;

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::attendance::validation::school_local_now;
use crate::features::recap::dto::{
    RecapDailyItem, RecapQueryParams, RecapResponse, RecapSummaryItem,
};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

#[derive(Debug, FromQueryResult)]
struct RawRecapRow {
    user_id: Uuid,
    nip: Option<String>,
    full_name: String,
    work_date: NaiveDate,
    effective_status: String,
    check_in_at: Option<DateTime<FixedOffset>>,
    check_out_at: Option<DateTime<FixedOffset>>,
    late_minutes: i32,
    geofence_bypassed: bool,
}

pub async fn build_recap_data(
    db: &DatabaseConnection,
    start_date: NaiveDate,
    end_date: NaiveDate,
    user_id: Option<Uuid>,
) -> AppResult<RecapResponse> {
    if end_date < start_date {
        return Err(AppError::bad_request(
            "INVALID_DATE_RANGE",
            "end_date harus sama atau setelah start_date.",
        ));
    }

    if (end_date - start_date).num_days() > 366 {
        return Err(AppError::bad_request(
            "RANGE_TOO_LARGE",
            "Rentang tanggal rekap maksimal 366 hari.",
        ));
    }

    let settings = load_school_settings(db).await?;
    let school_today = school_local_now(&settings)?.date_naive();
    let working_days = settings.working_days.clone();

    let (sql, values): (&str, Vec<Value>) = if let Some(uid) = user_id {
        (
            r#"
            WITH work_days AS (
                SELECT gs::date AS d
                FROM generate_series($1::date, $2::date, INTERVAL '1 day') AS gs
                WHERE EXTRACT(ISODOW FROM gs)::smallint = ANY($5)
                  AND NOT EXISTS (
                      SELECT 1 FROM holidays h WHERE h.holiday_date = gs::date
                  )
            ),
            target_users AS (
                SELECT u.id, u.nip, u.full_name
                FROM users u
                WHERE u.is_active = TRUE
                  AND u.can_attend = TRUE
                  AND u.id = $4::uuid
            )
            SELECT
                tu.id AS user_id,
                tu.nip,
                tu.full_name,
                wd.d AS work_date,
                COALESCE(
                    a.status::text,
                    lr.leave_type::text,
                    CASE WHEN wd.d <= $3::date THEN 'ALPHA' ELSE 'BELUM' END
                ) AS effective_status,
                a.check_in_at,
                a.check_out_at,
                COALESCE(a.late_minutes, 0) AS late_minutes,
                COALESCE(a.geofence_bypassed, FALSE) AS geofence_bypassed
            FROM target_users tu
            CROSS JOIN work_days wd
            LEFT JOIN attendances a
                ON a.user_id = tu.id AND a.attendance_date = wd.d
            LEFT JOIN LATERAL (
                SELECT l.leave_type
                FROM leave_requests l
                WHERE l.user_id = tu.id
                  AND l.status = 'APPROVED'
                  AND wd.d BETWEEN l.start_date AND l.end_date
                ORDER BY l.created_at DESC
                LIMIT 1
            ) lr ON TRUE
            ORDER BY tu.full_name ASC, wd.d ASC
            "#,
            vec![
                start_date.into(),
                end_date.into(),
                school_today.into(),
                uid.into(),
                working_days.into(),
            ],
        )
    } else {
        (
            r#"
            WITH work_days AS (
                SELECT gs::date AS d
                FROM generate_series($1::date, $2::date, INTERVAL '1 day') AS gs
                WHERE EXTRACT(ISODOW FROM gs)::smallint = ANY($4)
                  AND NOT EXISTS (
                      SELECT 1 FROM holidays h WHERE h.holiday_date = gs::date
                  )
            ),
            target_users AS (
                SELECT u.id, u.nip, u.full_name
                FROM users u
                WHERE u.is_active = TRUE
                  AND u.can_attend = TRUE
            )
            SELECT
                tu.id AS user_id,
                tu.nip,
                tu.full_name,
                wd.d AS work_date,
                COALESCE(
                    a.status::text,
                    lr.leave_type::text,
                    CASE WHEN wd.d <= $3::date THEN 'ALPHA' ELSE 'BELUM' END
                ) AS effective_status,
                a.check_in_at,
                a.check_out_at,
                COALESCE(a.late_minutes, 0) AS late_minutes,
                COALESCE(a.geofence_bypassed, FALSE) AS geofence_bypassed
            FROM target_users tu
            CROSS JOIN work_days wd
            LEFT JOIN attendances a
                ON a.user_id = tu.id AND a.attendance_date = wd.d
            LEFT JOIN LATERAL (
                SELECT l.leave_type
                FROM leave_requests l
                WHERE l.user_id = tu.id
                  AND l.status = 'APPROVED'
                  AND wd.d BETWEEN l.start_date AND l.end_date
                ORDER BY l.created_at DESC
                LIMIT 1
            ) lr ON TRUE
            ORDER BY tu.full_name ASC, wd.d ASC
            "#,
            vec![
                start_date.into(),
                end_date.into(),
                school_today.into(),
                working_days.into(),
            ],
        )
    };

    let rows = RawRecapRow::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        sql,
        values,
    ))
    .all(db)
    .await?;

    let mut summary_map: BTreeMap<(String, Uuid), RecapSummaryItem> = BTreeMap::new();
    let mut daily = Vec::with_capacity(rows.len());

    for r in rows {
        let key = (r.full_name.clone(), r.user_id);
        let entry = summary_map.entry(key).or_insert_with(|| RecapSummaryItem {
            user_id: r.user_id,
            nip: r.nip.clone(),
            full_name: r.full_name.clone(),
            effective_days: 0,
            hadir: 0,
            terlambat: 0,
            izin: 0,
            sakit: 0,
            cuti: 0,
            alpha: 0,
            total_late_minutes: 0,
        });

        if r.effective_status != "BELUM" {
            entry.effective_days += 1;
        }

        match r.effective_status.as_str() {
            "HADIR" => entry.hadir += 1,
            "TERLAMBAT" => {
                entry.terlambat += 1;
                entry.total_late_minutes += r.late_minutes as i64;
            }
            "IZIN" => entry.izin += 1,
            "SAKIT" => entry.sakit += 1,
            "CUTI" => entry.cuti += 1,
            "ALPHA" => entry.alpha += 1,
            _ => {}
        }

        daily.push(RecapDailyItem {
            user_id: r.user_id,
            nip: r.nip,
            full_name: r.full_name,
            work_date: r.work_date,
            effective_status: r.effective_status,
            check_in_at: r.check_in_at,
            check_out_at: r.check_out_at,
            late_minutes: r.late_minutes,
            geofence_bypassed: r.geofence_bypassed,
        });
    }

    Ok(RecapResponse {
        start_date,
        end_date,
        summary: summary_map.into_values().collect(),
        daily,
    })
}

pub async fn get_recap(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<RecapQueryParams>,
) -> AppResult<Json<RecapResponse>> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;
    let data = build_recap_data(
        &state.db,
        query.start_date,
        query.end_date,
        query.user_id,
    )
    .await?;
    Ok(Json(data))
}
