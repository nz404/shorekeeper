//! Public data and error types for this integration.

use serde::{Deserialize, Serialize};
use sk_db::models::ProxmoxCluster;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProxmoxError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Cluster Proxmox ID {0} tidak ditemukan")]
    NotFound(i32),

    #[error("Koneksi gagal: {0}")]
    ConnectionFailed(String),

    #[error("API Proxmox error: {0}")]
    Api(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PveCluster {
    pub id: i32,
    pub name: String,
    pub host: String,
    pub port: i32,
    pub user: String,
    pub token_id: String,
    pub secret: String,
    pub token_secret: String,
}

impl From<ProxmoxCluster> for PveCluster {
    fn from(cluster: ProxmoxCluster) -> Self {
        Self {
            id: cluster.id,
            name: cluster.name,
            host: cluster.host,
            port: cluster.port,
            user: cluster.user,
            token_id: cluster.token_id,
            secret: cluster.secret,
            token_secret: cluster.token_secret,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PveResource {
    pub vmid: Option<i64>,
    pub name: Option<String>,
    pub r#type: Option<String>,
    pub status: Option<String>,
    pub node: Option<String>,
    #[serde(rename = "clusterId")]
    pub cluster_id: i32,
    #[serde(rename = "clusterName")]
    pub cluster_name: String,
}
