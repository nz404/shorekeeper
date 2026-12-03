//! Public data and error types for this integration.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SnmpError {
    #[error("SNMP CLI execution failed: {0}")]
    Cli(String),

    #[error("SNMP parsing error: {0}")]
    Parse(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone)]
pub struct SnmpMetrics {
    pub sys_name: String,
    pub sys_descr: Option<String>,
    pub uptime: String,
    pub cpu_percent: Option<u8>,
    pub memory_percent: Option<u8>,
    pub rx_mbps: Option<f64>,
    pub tx_mbps: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct SnmpConnectionParams {
    pub id: i32,
    pub host: String,
    pub port: i32,
    pub version: String, // "v2c" or "v3"
    pub community: String,
    pub v3_user: String,
    pub auth_protocol: String, // "sha" or "sha256"
    pub auth_key: String,
    pub priv_protocol: String, // "aes" or "aes256"
    pub priv_key: String,
}
