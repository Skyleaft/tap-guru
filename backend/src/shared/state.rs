use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use chrono::{DateTime, FixedOffset};
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

use crate::config::AppConfig;
use crate::db::entities::sea_orm_active_enums::AttendanceStatus;
use crate::shared::rate_limit::RateLimiter;
use crate::shared::storage::StorageService;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceEvent {
    pub event_type: String,
    pub user_id: Uuid,
    pub full_name: String,
    pub status: AttendanceStatus,
    pub timestamp: DateTime<FixedOffset>,
    pub late_minutes: i32,
    pub geofence_bypassed: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwkKey {
    pub kid: String,
    pub kty: String,
    pub alg: Option<String>,
    pub n: String,
    pub e: String,
}

#[derive(Debug, Default)]
pub struct JwksCache {
    pub keys: HashMap<String, JwkKey>,
    pub fetched_at: Option<Instant>,
    pub max_age_secs: u64,
}

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: AppConfig,
    pub sse_tx: broadcast::Sender<AttendanceEvent>,
    pub http: reqwest::Client,
    pub jwks_cache: Arc<RwLock<JwksCache>>,
    pub storage: Arc<StorageService>,
    pub rate_limiter: Arc<RateLimiter>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: AppConfig) -> Self {
        let (sse_tx, _) = broadcast::channel(512);
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("reqwest client build");
        let storage = Arc::new(StorageService::from_config(&config));
        let rate_limiter = Arc::new(RateLimiter::new());

        Self {
            db,
            config,
            sse_tx,
            http,
            jwks_cache: Arc::new(RwLock::new(JwksCache::default())),
            storage,
            rate_limiter,
        }
    }
}
