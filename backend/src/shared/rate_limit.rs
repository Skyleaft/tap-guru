use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

use crate::shared::error::{AppError, AppResult};

#[derive(Debug, Clone)]
struct Bucket {
    count: u32,
    window_start: Instant,
}

#[derive(Debug)]
pub struct RateLimiter {
    buckets: RwLock<HashMap<String, Bucket>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            buckets: RwLock::new(HashMap::new()),
        }
    }

    pub async fn check(&self, key: &str, limit: u32, window: Duration) -> AppResult<()> {
        let now = Instant::now();
        let mut map = self.buckets.write().await;

        // Opportunistic cleanup to avoid unbounded growth
        if map.len() > 10_000 {
            map.retain(|_, b| now.duration_since(b.window_start) < window * 2);
        }

        let entry = map.entry(key.to_string()).or_insert(Bucket {
            count: 0,
            window_start: now,
        });

        if now.duration_since(entry.window_start) >= window {
            entry.count = 1;
            entry.window_start = now;
            return Ok(());
        }

        if entry.count >= limit {
            return Err(AppError::too_many_requests(
                "Terlalu banyak permintaan. Silakan coba lagi beberapa saat.",
            ));
        }

        entry.count += 1;
        Ok(())
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}
