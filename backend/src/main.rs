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
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tapguru_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();

    let mut opt = ConnectOptions::new(&config.database_url);
    opt.max_connections(20)
        .min_connections(2)
        .connect_timeout(Duration::from_secs(10))
        .sqlx_logging(false);

    let db = Database::connect(opt)
        .await
        .expect("Failed to connect to PostgreSQL");

    if config.run_migrations {
        tracing::info!("Running SeaORM database migrations...");
        Migrator::up(&db, None)
            .await
            .expect("Failed to run SeaORM migrations");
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
    .await
    .expect("Axum server exited unexpectedly");
}
