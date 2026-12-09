pub mod dto;
pub mod pdf;
pub mod query;
pub mod xlsx;

use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, StatusCode},
    response::Response,
    routing::get,
    Router,
};

use crate::db::entities::sea_orm_active_enums::UserRole;
use crate::features::recap::dto::RecapExportParams;
use crate::features::recap::pdf::render_recap_pdf;
use crate::features::recap::query::build_recap_data;
use crate::features::recap::xlsx::render_recap_xlsx;
use crate::features::school_settings::get_settings::load_school_settings;
use crate::shared::auth::CurrentUser;
use crate::shared::error::{AppError, AppResult};
use crate::shared::state::AppState;

async fn export_recap(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<RecapExportParams>,
) -> AppResult<Response> {
    user.require_roles(&[UserRole::Operator, UserRole::KepalaSekolah, UserRole::Admin])?;

    let settings = load_school_settings(&state.db).await?;
    let recap = build_recap_data(
        &state.db,
        params.start_date,
        params.end_date,
        params.user_id,
    )
    .await?;

    let fmt = params.format.trim().to_lowercase();
    tracing::info!(
        user_id = %user.id,
        format = %fmt,
        start_date = %params.start_date,
        end_date = %params.end_date,
        summary_rows = recap.summary.len(),
        daily_rows = recap.daily.len(),
        "Generating recap export"
    );
    match fmt.as_str() {
        "xlsx" => {
            let bytes = render_recap_xlsx(&settings, &recap)?;
            let filename = format!(
                "rekap-absensi-{}-sd-{}.xlsx",
                params.start_date, params.end_date
            );
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header(
                    header::CONTENT_TYPE,
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                )
                .header(
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{filename}\""),
                )
                .body(Body::from(bytes))
                .unwrap())
        }
        "pdf" => {
            let bytes = render_recap_pdf(&settings, &recap)?;
            let filename = format!(
                "rekap-absensi-{}-sd-{}.pdf",
                params.start_date, params.end_date
            );
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "application/pdf")
                .header(
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{filename}\""),
                )
                .body(Body::from(bytes))
                .unwrap())
        }
        _ => Err(AppError::bad_request(
            "INVALID_EXPORT_FORMAT",
            "Format ekspor harus xlsx atau pdf.",
        )),
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/web/recap", get(query::get_recap))
        .route("/web/recap/export", get(export_recap))
}
