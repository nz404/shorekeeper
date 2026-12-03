//! Public data and error types for this integration.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ssh::SshError;

#[derive(Debug, Error)]
pub enum DockerError {
    #[error("SSH Error: {0}")]
    Ssh(#[from] SshError),

    #[error("Action container '{0}' tidak diizinkan. Hanya diizinkan: start, stop, restart, pause, unpause")]
    InvalidAction(String),

    #[error("Container ID '{0}' tidak valid. Harus alfanumerik, garis bawah, titik, atau tanda hubung (1-128 karakter)")]
    InvalidContainerId(String),

    #[error("Gagal menjalankan perintah docker: {0}")]
    ExecutionFailed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContainer {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub running: bool,
    pub ports: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerServer {
    pub alias: String,
    pub containers: Vec<DockerContainer>,
    pub error: Option<String>,
}
