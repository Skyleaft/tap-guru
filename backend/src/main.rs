use std::net::SocketAddr;
use std::time::Duration;

use chrono::Utc;
use migration::{Migrator, MigratorTrait};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, Database, EntityTrait, PaginatorTrait,
    QueryFilter, Set,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use uuid::Uuid;

use tapguru_backend::config::AppConfig;
use tapguru_backend::db::entities::sea_orm_active_enums::{AuthProvider, UserRole};
use tapguru_backend::db::entities::users;
use tapguru_backend::shared::auth::hash_password;
use tapguru_backend::shared::state::AppState;

async fn ensure_bootstrap_admin(db: &sea_orm::DatabaseConnection, config: &AppConfig) {
    let (Some(email), Some(password)) = (
        config.bootstrap_admin_email.as_deref(),
        config.bootstrap_admin_password.as_deref(),
    ) else {
        return;
    };

    let admin_count = match users::Entity::find()
        .filter(users::Column::Role.eq(UserRole::Admin))
        .count(db)
        .await
    {
        Ok(c) => c,
        Err(err) => {
            tracing::warn!(error = ?err, "Failed checking bootstrap admin count");
            return;
        }
    };

    if admin_count > 0 {
        return;
    }

    let password_hash = match hash_password(password) {
        Ok(h) => h,
        Err(err) => {
            tracing::error!(error = ?err, "Failed hashing bootstrap admin password");
            return;
        }
    };

    let now = Utc::now().fixed_offset();
    let admin = users::ActiveModel {
        id: Set(Uuid::now_v7()),
        nip: Set(None),
        full_name: Set(config.bootstrap_admin_name.clone()),
        email: Set(email.to_lowercase()),
        password_hash: Set(Some(password_hash)),
        google_sub: Set(None),
        auth_provider: Set(AuthProvider::Local),
        role: Set(UserRole::Admin),
        can_attend: Set(false),
        is_active: Set(true),
        created_by: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    };

    match admin.insert(db).await {
        Ok(_) => tracing::info!(email = %email, "Bootstrap ADMIN account created"),
        Err(err) => tracing::warn!(error = ?err, "Bootstrap ADMIN creation skipped"),
    }
}

#[tokio::main]
async fn main() {
    let cwd_env_res = dotenvy::dotenv();
    let manifest_env_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    let manifest_env_res = dotenvy::from_path(&manifest_env_path);
    let cwd_env_loaded = cwd_env_res.is_ok();
    let manifest_env_loaded = manifest_env_res.is_ok();
    let config = AppConfig::from_env();

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "tapguru_backend=info,tower_http=warn,sqlx=warn".into());

    if config.log_format == "json" {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(tracing_subscriber::fmt::layer().json().flatten_event(true))
            .init();
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .compact(),
            )
            .init();
    }

    tracing::info!(
        port = config.port,
        log_format = %config.log_format,
        cwd_env_loaded,
        manifest_env_loaded,
        run_migrations = config.run_migrations,
        storage_mode = if config.s3_endpoint.is_some() { "s3" } else { "local" },
        s3_endpoint = ?config.s3_endpoint,
        s3_access_key_set = config.s3_access_key.is_some(),
        s3_secret_key_set = config.s3_secret_key.is_some(),
        fcm_enabled = config.fcm_service_account_json.is_some(),
        google_domain = %config.google_allowed_domain,
        operator_can_toggle_geofence = config.operator_can_toggle_geofence,
        "Starting TapGuru backend"
    );

    if let Err(err) = &manifest_env_res {
        if !err.not_found() {
            tracing::warn!(path = %manifest_env_path.display(), error = %err, "Failed parsing manifest .env file");
        }
    }
    if let Err(err) = &cwd_env_res {
        if !err.not_found() {
            tracing::warn!(error = %err, "Failed parsing CWD .env file");
        }
    }
    if std::env::var("S3_ENDPOINT").is_ok_and(|v| v.trim().is_empty()) {
        tracing::warn!("S3_ENDPOINT is set to an empty string in the shell/process environment; dotenvy will not override it");
    }

    let mut opt = ConnectOptions::new(&config.database_url);
    opt.max_connections(20)
        .min_connections(2)
        .connect_timeout(Duration::from_secs(10))
        .sqlx_logging(false);

    let db = Database::connect(opt)
        .await
        .expect("Failed to connect to PostgreSQL");
    tracing::info!("PostgreSQL connection pool established");

    if config.run_migrations {
        tracing::info!("Running SeaORM database migrations...");
        Migrator::up(&db, None)
            .await
            .expect("Failed to run SeaORM migrations");
        tracing::info!("SeaORM database migrations completed");
    }

    ensure_bootstrap_admin(&db, &config).await;

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let state = AppState::new(db, config);
    let app = tapguru_backend::build_app_router(state);

    tracing::info!(%addr, "TapGuru backend listening");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Axum server exited unexpectedly");

    tracing::info!("TapGuru backend shut down cleanly");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("Received Ctrl+C signal"),
        _ = terminate => tracing::info!("Received SIGTERM signal"),
    }
}
