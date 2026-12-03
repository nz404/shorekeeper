//! Public data and error types for this integration.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PingError {
    #[error("Target tidak valid: {0}")]
    Validation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone)]
pub struct PingResult {
    pub is_up: bool,
    pub latency_ms: Option<i32>,
    pub status_code: Option<u16>,
}
