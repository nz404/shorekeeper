use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ChatHistoryEntry {
    pub id: i32,
    pub user_id: i64,
    pub role: String,
    pub message: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ServerAlias {
    pub alias: String,
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Reminder {
    pub id: i32,
    pub user_id: i64,
    pub message: String,
    pub remind_at: NaiveDateTime,
    pub repeat_type: String,
    pub active: i8,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Note {
    pub id: i32,
    pub user_id: i64,
    pub title: String,
    pub content: String,
    pub tag: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SettingEntry {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct MikrotikDevice {
    pub id: i32,
    pub alias: String,
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
    pub last_cpu: Option<i32>,
    pub last_uptime: Option<String>,
    pub status: Option<String>,
    pub rx_rate: Option<String>,
    pub tx_rate: Option<String>,
    pub last_check: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct MikrotikStat {
    pub id: i32,
    pub device_id: i32,
    pub rx_val: Option<f32>,
    pub tx_val: Option<f32>,
    pub cpu_val: Option<i32>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SnmpDevice {
    pub id: i32,
    pub alias: String,
    pub host: String,
    pub port: i32,
    pub version: String,
    pub community: String,
    pub v3_user: String,
    pub auth_protocol: String,
    pub auth_key: String,
    pub priv_protocol: String,
    pub priv_key: String,
    pub status: String,
    pub sys_name: String,
    pub sys_descr: Option<String>,
    pub uptime: String,
    pub cpu_percent: Option<u8>,
    pub memory_percent: Option<u8>,
    pub rx_rate: String,
    pub tx_rate: String,
    pub last_error: Option<String>,
    pub last_check: Option<NaiveDateTime>,
    pub monitor_enabled: i8,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ProxmoxCluster {
    pub id: i32,
    pub name: String,
    pub host: String,
    pub port: i32,
    pub user: String,
    pub token_id: String,
    pub secret: String,
    pub token_secret: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SshMaintenanceConfig {
    pub id: i8,
    pub enabled: i8,
    pub selected_aliases: String,
    pub interval_days: i32,
    pub last_run_at: Option<NaiveDateTime>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SshMaintenanceRun {
    pub id: i64,
    pub run_id: String,
    pub alias: String,
    pub status: String,
    pub output: Option<String>,
    pub started_at: Option<NaiveDateTime>,
    pub completed_at: Option<NaiveDateTime>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PingTarget {
    pub id: i32,
    pub name: String,
    pub r#type: String,
    pub target: String,
    pub active: i8,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PingStatus {
    pub id: i32,
    pub target_id: i32,
    pub is_up: i8,
    pub latency_ms: Option<i32>,
    pub checked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UptimeEvent {
    pub id: i32,
    pub alias: String,
    pub status: String,
    pub occurred_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TelegramAuthorizedUser {
    pub user_id: String,
    pub added_by: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TelegramGroup {
    pub chat_id: String,
    pub title: String,
    pub chat_type: String,
    pub active: i8,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SshHostKey {
    pub host: String,
    pub port: i32,
    pub fingerprint: String,
    pub first_seen_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SshAuditLog {
    pub id: i64,
    pub user_id: String,
    pub channel: String,
    pub alias: String,
    pub command: String,
    pub status: String,
    pub output_bytes: i32,
    pub executed_at: Option<DateTime<Utc>>,
}
