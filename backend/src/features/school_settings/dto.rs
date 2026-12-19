use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::{holidays, school_settings};

#[derive(Debug, Serialize)]
pub struct SchoolProfileDto {
    pub school_name: String,
    pub npsn: Option<String>,
    pub accreditation: Option<String>,
    pub address: String,
    pub city: String,
    pub province: String,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub principal_name: Option<String>,
    pub principal_nip: Option<String>,
    pub logo_key: Option<String>,
    pub logo_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GeofenceConfigDto {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i32,
    pub geofence_enabled: bool,
    pub operator_can_toggle_geofence: bool,
}

#[derive(Debug, Serialize)]
pub struct ScheduleConfigDto {
    pub check_in_start: NaiveTime,
    pub check_in_deadline: NaiveTime,
    pub check_out_start: NaiveTime,
    pub timezone: String,
    pub working_days: Vec<i16>,
}

#[derive(Debug, Serialize)]
pub struct SchoolSettingsResponse {
    pub profile: SchoolProfileDto,
    pub geofence: GeofenceConfigDto,
    pub schedule: ScheduleConfigDto,
    pub updated_at: DateTime<FixedOffset>,
}

impl SchoolSettingsResponse {
    pub fn from_model(m: school_settings::Model, operator_can_toggle_geofence: bool) -> Self {
        let logo_url = m
            .logo_key
            .as_ref()
            .map(|k| format!("/api/v1/files/{}", k.trim_start_matches('/')));

        Self {
            profile: SchoolProfileDto {
                school_name: m.school_name,
                npsn: m.npsn,
                accreditation: m.accreditation,
                address: m.address,
                city: m.city,
                province: m.province,
                postal_code: m.postal_code,
                phone: m.phone,
                email: m.email,
                website: m.website,
                principal_name: m.principal_name,
                principal_nip: m.principal_nip,
                logo_key: m.logo_key,
                logo_url,
            },
            geofence: GeofenceConfigDto {
                latitude: m.latitude,
                longitude: m.longitude,
                radius_meters: m.radius_meters,
                geofence_enabled: m.geofence_enabled,
                operator_can_toggle_geofence,
            },
            schedule: ScheduleConfigDto {
                check_in_start: m.check_in_start,
                check_in_deadline: m.check_in_deadline,
                check_out_start: m.check_out_start,
                timezone: m.timezone,
                working_days: m.working_days,
            },
            updated_at: m.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateSchoolProfileRequest {
    pub school_name: String,
    pub npsn: Option<String>,
    pub accreditation: Option<String>,
    pub address: String,
    pub city: String,
    pub province: String,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub principal_name: Option<String>,
    pub principal_nip: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateGeofenceRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: i32,
    pub geofence_enabled: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateScheduleRequest {
    pub check_in_start: NaiveTime,
    pub check_in_deadline: NaiveTime,
    pub check_out_start: NaiveTime,
    pub timezone: String,
    pub working_days: Option<Vec<i16>>,
}

#[derive(Debug, Serialize)]
pub struct HolidayDto {
    pub id: Uuid,
    pub holiday_date: NaiveDate,
    pub description: String,
    pub created_at: DateTime<FixedOffset>,
}

impl From<holidays::Model> for HolidayDto {
    fn from(h: holidays::Model) -> Self {
        Self {
            id: h.id,
            holiday_date: h.holiday_date,
            description: h.description,
            created_at: h.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateHolidayRequest {
    pub holiday_date: NaiveDate,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct MobileSchoolDto {
    pub school_name: String,
    pub npsn: Option<String>,
    pub accreditation: Option<String>,
    pub address: String,
    pub city: String,
    pub province: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub principal_name: Option<String>,
    pub logo_url: Option<String>,
    pub check_in_start: NaiveTime,
    pub check_in_deadline: NaiveTime,
    pub check_out_start: NaiveTime,
    pub timezone: String,
    pub working_days: Vec<i16>,
}

#[derive(Debug, Serialize)]
pub struct MobileAppVersionDto {
    pub min_supported_version: String,
    pub github_releases_repo: String,
    pub github_releases_url: String,
    pub github_api_latest_url: String,
}
