use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub log_format: String,
    pub database_url: String,
    pub run_migrations: bool,
    pub jwt_secret: String,
    pub access_token_ttl_secs: i64,
    pub refresh_token_ttl_days: i64,
    pub google_client_id: String,
    pub google_allowed_domain: String,
    pub google_allowed_hd: Option<String>,
    pub operator_can_toggle_geofence: bool,
    pub fe_internal_url: String,
    pub public_base_url: String,
    pub cookie_secure: bool,
    pub s3_endpoint: Option<String>,
    pub s3_region: String,
    pub s3_bucket: String,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
    pub local_storage_dir: String,
    pub fcm_project_id: Option<String>,
    pub fcm_service_account_json: Option<String>,
    pub github_releases_repo: String,
    pub min_supported_app_version: String,
    pub bootstrap_admin_email: Option<String>,
    pub bootstrap_admin_password: Option<String>,
    pub bootstrap_admin_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8080);

        let log_format = env::var("LOG_FORMAT")
            .unwrap_or_else(|_| "pretty".to_string())
            .trim()
            .to_lowercase();

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://tapguru:tapguru@localhost:5432/tapguru".to_string());

        let run_migrations = env::var("RUN_MIGRATIONS")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(true);

        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev-insecure-jwt-secret-change-me-in-production-32bytes".to_string());

        let access_token_ttl_secs = env::var("ACCESS_TOKEN_TTL_SECS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(900); // 15 minutes

        let refresh_token_ttl_days = env::var("REFRESH_TOKEN_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(30);

        let google_client_id = env::var("GOOGLE_CLIENT_ID").unwrap_or_default();
        let google_allowed_domain = env::var("GOOGLE_ALLOWED_DOMAIN")
            .unwrap_or_else(|_| "guru.sd.belajar.id".to_string());
        let google_allowed_hd = env::var("GOOGLE_ALLOWED_HD")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let operator_can_toggle_geofence = env::var("OPERATOR_CAN_TOGGLE_GEOFENCE")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(true);

        let fe_internal_url = env::var("FE_INTERNAL_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());

        let public_base_url = env::var("PUBLIC_BASE_URL")
            .unwrap_or_else(|_| format!("http://localhost:{port}"));

        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        let s3_endpoint = env::var("S3_ENDPOINT")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let s3_region = env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string());
        let s3_bucket = env::var("S3_BUCKET").unwrap_or_else(|_| "tapguru".to_string());
        let s3_access_key = env::var("S3_ACCESS_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let s3_secret_key = env::var("S3_SECRET_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let local_storage_dir = env::var("LOCAL_STORAGE_DIR")
            .unwrap_or_else(|_| "./storage".to_string());

        let fcm_project_id = env::var("FCM_PROJECT_ID")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let fcm_service_account_json = env::var("FCM_SERVICE_ACCOUNT_JSON")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let github_releases_repo = env::var("GITHUB_RELEASES_REPO")
            .unwrap_or_else(|_| "tapguru/tapguru-mobile".to_string());
        let min_supported_app_version = env::var("MIN_SUPPORTED_APP_VERSION")
            .unwrap_or_else(|_| "1.0.0".to_string());

        let bootstrap_admin_email = env::var("BOOTSTRAP_ADMIN_EMAIL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let bootstrap_admin_password = env::var("BOOTSTRAP_ADMIN_PASSWORD")
            .ok()
            .filter(|v| !v.is_empty());
        let bootstrap_admin_name = env::var("BOOTSTRAP_ADMIN_NAME")
            .unwrap_or_else(|_| "Administrator TapGuru".to_string());

        Self {
            port,
            log_format,
            database_url,
            run_migrations,
            jwt_secret,
            access_token_ttl_secs,
            refresh_token_ttl_days,
            google_client_id,
            google_allowed_domain,
            google_allowed_hd,
            operator_can_toggle_geofence,
            fe_internal_url,
            public_base_url,
            cookie_secure,
            s3_endpoint,
            s3_region,
            s3_bucket,
            s3_access_key,
            s3_secret_key,
            local_storage_dir,
            fcm_project_id,
            fcm_service_account_json,
            github_releases_repo,
            min_supported_app_version,
            bootstrap_admin_email,
            bootstrap_admin_password,
            bootstrap_admin_name,
        }
    }
}
