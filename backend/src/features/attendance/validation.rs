use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use serde_json::json;

use crate::db::entities::school_settings;
use crate::db::entities::sea_orm_active_enums::AttendanceStatus;
use crate::features::attendance::dto::AttendanceCoordinateRequest;
use crate::shared::error::{AppError, AppResult};
use crate::shared::geo::haversine_distance_meters;

pub fn school_local_now(settings: &school_settings::Model) -> AppResult<DateTime<FixedOffset>> {
    let tz: Tz = settings
        .timezone
        .parse()
        .unwrap_or(chrono_tz::Asia::Jakarta);
    let now_tz = Utc::now().with_timezone(&tz);
    Ok(now_tz.fixed_offset())
}

pub fn validate_geofence(
    settings: &school_settings::Model,
    req: &AttendanceCoordinateRequest,
) -> AppResult<(f64, bool)> {
    if !(-90.0..=90.0).contains(&req.latitude) || !(-180.0..=180.0).contains(&req.longitude) {
        return Err(AppError::bad_request(
            "INVALID_COORDINATES",
            "Koordinat GPS tidak valid.",
        ));
    }

    let distance = haversine_distance_meters(
        req.latitude,
        req.longitude,
        settings.latitude,
        settings.longitude,
    );

    if settings.geofence_enabled {
        if req.is_mock_location {
            return Err(AppError::forbidden(
                "MOCK_LOCATION_DETECTED",
                "Lokasi palsu (Mock Location / Fake GPS) terdeteksi. Matikan aplikasi lokasi palsu.",
            ));
        }

        if req.accuracy_meters > 100.0 || req.accuracy_meters < 0.0 {
            return Err(AppError::with_details(
                axum::http::StatusCode::BAD_REQUEST,
                "LOW_GPS_ACCURACY",
                format!(
                    "Akurasi GPS terlalu rendah ({:.1}m, maks 100m). Pindah ke area terbuka.",
                    req.accuracy_meters
                ),
                json!({
                    "accuracy_meters": req.accuracy_meters,
                    "max_accuracy_meters": 100.0
                }),
            ));
        }

        let max_radius = settings.radius_meters as f64;
        if distance > max_radius {
            return Err(AppError::with_details(
                axum::http::StatusCode::BAD_REQUEST,
                "OUT_OF_RANGE",
                format!(
                    "Anda berada di luar radius lokasi sekolah (jarak: {:.0}m, maks: {}m).",
                    distance, settings.radius_meters
                ),
                json!({
                    "distance_meters": (distance * 10.0).round() / 10.0,
                    "max_radius_meters": settings.radius_meters
                }),
            ));
        }

        Ok((distance, false))
    } else {
        Ok((distance, true))
    }
}

pub fn compute_check_in_status(
    local_time: NaiveTime,
    deadline: NaiveTime,
) -> (AttendanceStatus, i32) {
    if local_time > deadline {
        let diff_mins = (local_time - deadline).num_minutes().max(1) as i32;
        (AttendanceStatus::Terlambat, diff_mins)
    } else {
        (AttendanceStatus::Hadir, 0)
    }
}

pub fn month_bounds(year: i32, month: u32) -> AppResult<(NaiveDate, NaiveDate)> {
    let start = NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(|| {
        AppError::bad_request("INVALID_MONTH_YEAR", "Bulan atau tahun tidak valid.")
    })?;
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or_else(|| AppError::bad_request("INVALID_MONTH_YEAR", "Bulan atau tahun tidak valid."))?;

    let end = next_month
        .pred_opt()
        .ok_or_else(|| AppError::bad_request("INVALID_MONTH_YEAR", "Tanggal akhir tidak valid."))?;
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_on_time_and_late_correctly() {
        let deadline = NaiveTime::from_hms_opt(7, 15, 0).unwrap();
        let on_time = NaiveTime::from_hms_opt(7, 10, 0).unwrap();
        assert_eq!(
            compute_check_in_status(on_time, deadline),
            (AttendanceStatus::Hadir, 0)
        );

        let exact = NaiveTime::from_hms_opt(7, 15, 0).unwrap();
        assert_eq!(
            compute_check_in_status(exact, deadline),
            (AttendanceStatus::Hadir, 0)
        );

        let late = NaiveTime::from_hms_opt(7, 27, 30).unwrap();
        assert_eq!(
            compute_check_in_status(late, deadline),
            (AttendanceStatus::Terlambat, 12)
        );
    }
}
