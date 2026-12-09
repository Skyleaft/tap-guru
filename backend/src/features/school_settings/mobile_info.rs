use axum::{extract::State, Json};

use crate::features::school_settings::dto::{MobileAppVersionDto, MobileSchoolDto};
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::AppResult;
use crate::shared::state::AppState;

pub async fn get_mobile_school(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<MobileSchoolDto>> {
    let m = load_school_settings(&state.db).await?;
    let logo_url = m
        .logo_key
        .as_ref()
        .map(|k| format!("/api/v1/files/{}", k.trim_start_matches('/')));

    Ok(Json(MobileSchoolDto {
        school_name: m.school_name,
        npsn: m.npsn,
        accreditation: m.accreditation,
        address: m.address,
        city: m.city,
        province: m.province,
        phone: m.phone,
        email: m.email,
        website: m.website,
        principal_name: m.principal_name,
        logo_url,
        check_in_start: m.check_in_start,
        check_in_deadline: m.check_in_deadline,
        check_out_start: m.check_out_start,
        timezone: m.timezone,
    }))
}

pub async fn get_mobile_app_version(
    State(state): State<AppState>,
) -> AppResult<Json<MobileAppVersionDto>> {
    let repo = state.config.github_releases_repo.trim_matches('/');
    Ok(Json(MobileAppVersionDto {
        min_supported_version: state.config.min_supported_app_version.clone(),
        github_releases_repo: repo.to_string(),
        github_releases_url: format!("https://github.com/{repo}/releases"),
        github_api_latest_url: format!("https://api.github.com/repos/{repo}/releases/latest"),
    }))
}
