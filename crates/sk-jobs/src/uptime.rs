use chrono::Utc;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};

#[derive(Debug, Clone)]
pub struct UptimeSummary {
    pub alias: String,
    pub uptime_pct: f64,
    pub last_down: Option<chrono::NaiveDateTime>,
    pub is_online: Option<bool>,
    pub events: usize,
}

#[derive(Clone, Default)]
pub struct UptimeTracker {
    last_status: Arc<RwLock<HashMap<String, bool>>>,
}

impl UptimeTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn init_status(&self, alias: &str, is_online: bool) {
        let mut map = self.last_status.write().await;
        map.insert(alias.to_string(), is_online);
    }

    pub async fn is_online(&self, alias: &str) -> Option<bool> {
        let map = self.last_status.read().await;
        map.get(alias).copied()
    }

    pub async fn record_event(&self, pool: &MySqlPool, alias: &str, is_online: bool) {
        let prev = {
            let mut map = self.last_status.write().await;
            let p = map.get(alias).copied();
            if p == Some(is_online) {
                return;
            }
            map.insert(alias.to_string(), is_online);
            p
        };

        if prev.is_none() {
            return;
        }

        if let Err(e) = sk_db::repo::uptime::record_event(pool, alias, is_online).await {
            error!("record_uptime_event error untuk {}: {}", alias, e);
        } else {
            info!(
                "📊 Uptime event: {} -> {}",
                alias,
                if is_online { "🟢 UP" } else { "🔴 DOWN" }
            );
        }
    }

    pub async fn calculate_uptime_pct(&self, pool: &MySqlPool, alias: &str, days: i32) -> f64 {
        let events = match sk_db::repo::uptime::get_history(pool, alias, days).await {
            Ok(ev) => ev,
            Err(_) => return 0.0,
        };

        let current_up = self.is_online(alias).await;
        if events.is_empty() {
            return if current_up.unwrap_or(false) {
                100.0
            } else {
                0.0
            };
        }

        let period_ms = (days as i64) * 24 * 60 * 60 * 1000;
        let now_ms = Utc::now().timestamp_millis();
        let start_ms = now_ms - period_ms;

        let mut down_ms: i64 = 0;
        let mut prev_time = now_ms;
        let mut prev_status = current_up.unwrap_or(true);

        for event in &events {
            let event_time = event.occurred_at.and_utc().timestamp_millis();
            if event_time < start_ms {
                break;
            }
            if !prev_status {
                down_ms += prev_time - event_time;
            }
            prev_status = event.status == "up";
            prev_time = event_time;
        }

        if !prev_status && prev_time > start_ms {
            down_ms += prev_time - start_ms;
        }

        let uptime_pct = (((period_ms - down_ms) as f64) / (period_ms as f64)) * 100.0;
        let clamped = uptime_pct.clamp(0.0, 100.0);
        (clamped * 100.0).round() / 100.0
    }

    pub async fn get_summary(
        &self,
        pool: &MySqlPool,
        aliases: &[String],
        days: i32,
    ) -> Vec<UptimeSummary> {
        let mut results = Vec::with_capacity(aliases.len());
        for alias in aliases {
            let pct = self.calculate_uptime_pct(pool, alias, days).await;
            let events = sk_db::repo::uptime::get_history(pool, alias, days)
                .await
                .unwrap_or_default();
            let last_down = events
                .iter()
                .find(|e| e.status == "down")
                .map(|e| e.occurred_at);
            let is_online = self.is_online(alias).await;

            results.push(UptimeSummary {
                alias: alias.clone(),
                uptime_pct: pct,
                last_down,
                is_online,
                events: events.len(),
            });
        }
        results
    }
}
