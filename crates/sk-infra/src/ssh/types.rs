//! Public data and error types for this integration.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use sk_db::models::ServerAlias;

#[derive(Debug, Error)]
pub enum SshError {
    #[error("Timeout setelah {0}s")]
    Timeout(u64),

    #[error("Koneksi gagal: {0}")]
    ConnectionFailed(String),

    #[error("Host bukan Linux: {0}")]
    NotLinux(String),

    #[error("SSH Host Key Mismatch untuk {0}:{1}! Potensi serangan Man-in-the-Middle atau host key berubah.")]
    HostKeyMismatch(String, i32),

    #[error("Command berisiko tinggi '{0}' diblokir tanpa konfirmasi eksplisit.")]
    DangerousCommandBlocked(String),

    #[error("Database error: {0}")]
    Db(#[from] sk_db::DbError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfig {
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
    pub ready_timeout_ms: Option<u64>,
}

impl SshConfig {
    pub fn from_server_alias(server: &ServerAlias, ready_timeout_ms: Option<u64>) -> Self {
        Self {
            host: server.host.clone(),
            port: server.port,
            username: server.username.clone(),
            password: server.password.clone(),
            ready_timeout_ms,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinuxHostInfo {
    pub platform: String,
    pub distribution: String,
    pub distribution_id: String,
    pub version_id: String,
    pub package_manager: String,
}

#[derive(Debug, Clone)]
pub struct SshExecutionResult {
    pub host_info: LinuxHostInfo,
    pub output: String,
}

#[derive(Debug, Clone)]
pub struct SshMaintenanceResult {
    pub ok: bool,
    pub output: String,
}
