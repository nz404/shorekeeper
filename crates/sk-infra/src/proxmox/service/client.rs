use super::super::types::*;
use reqwest::Client;
use sk_config::ProxmoxConfig;
use tracing::warn;

pub struct ProxmoxClient {
    pub(super) http: Client,
}

impl ProxmoxClient {
    pub fn new(config: &ProxmoxConfig) -> Self {
        if config.tls_insecure {
            warn!("[Security] Proxmox TLS certificate verification is disabled by PROXMOX_TLS_INSECURE.");
        }

        let mut builder = Client::builder().timeout(std::time::Duration::from_secs(10));

        if config.tls_insecure {
            builder = builder.danger_accept_invalid_certs(true);
        }

        Self {
            http: builder.build().unwrap_or_default(),
        }
    }

    pub async fn test_connection(&self, cluster: &PveCluster) -> Result<String, ProxmoxError> {
        let secret = if !cluster.token_secret.is_empty() {
            &cluster.token_secret
        } else {
            &cluster.secret
        };

        let token_id = if !cluster.token_id.is_empty() {
            &cluster.token_id
        } else {
            "shorekeeper"
        };

        let url = format!(
            "https://{}:{}/api2/json/version",
            cluster.host, cluster.port
        );
        let auth_header = format!("PVEAPIToken={}!{}={}", cluster.user, token_id, secret);

        let res = self
            .http
            .get(&url)
            .header("Authorization", auth_header)
            .send()
            .await?;

        if !res.status().is_success() {
            return Err(ProxmoxError::ConnectionFailed(format!(
                "Status {}",
                res.status()
            )));
        }

        let data: serde_json::Value = res.json().await?;
        let ver = data
            .get("data")
            .and_then(|d| d.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        Ok(format!("Proxmox VE {ver}"))
    }

    pub async fn get_nodes_status(&self, clusters: &[PveCluster], admin_name: &str) -> String {
        if clusters.is_empty() {
            return "WARNING: Belum ada cluster Proxmox.\nTambahkan via menu *Proxmox / Kelola Cluster*."
                .to_string();
        }

        let multi = clusters.len() > 1;
        let mut sections = Vec::new();

        for cluster in clusters {
            let secret = if !cluster.token_secret.is_empty() {
                &cluster.token_secret
            } else {
                &cluster.secret
            };
            let token_id = if !cluster.token_id.is_empty() {
                &cluster.token_id
            } else {
                "shorekeeper"
            };
            let auth_header = format!("PVEAPIToken={}!{}={}", cluster.user, token_id, secret);

            let nodes_url = format!("https://{}:{}/api2/json/nodes", cluster.host, cluster.port);
            let nodes_res = match self
                .http
                .get(&nodes_url)
                .header("Authorization", &auth_header)
                .send()
                .await
            {
                Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.ok(),
                _ => None,
            };

            let Some(nodes_json) = nodes_res else {
                sections.push(format!(
                    "Error: *{}* ({}): Tidak dapat dihubungi",
                    cluster.name, cluster.host
                ));
                continue;
            };

            let nodes_array = nodes_json.get("data").and_then(|d| d.as_array());
            let Some(nodes) = nodes_array else {
                sections.push(format!(
                    "Error: *{}* ({}): Respon data node tidak valid",
                    cluster.name, cluster.host
                ));
                continue;
            };

            let label = if multi {
                format!("Cluster: *{}* ({})\n", cluster.name, cluster.host)
            } else {
                "Status Cluster Proxmox:\n".to_string()
            };

            let mut report = label;
            for node_val in nodes {
                let node_name = node_val
                    .get("node")
                    .and_then(|n| n.as_str())
                    .unwrap_or("unknown");
                let status_url = format!(
                    "https://{}:{}/api2/json/nodes/{}/status",
                    cluster.host, cluster.port, node_name
                );
                let status_res = match self
                    .http
                    .get(&status_url)
                    .header("Authorization", &auth_header)
                    .send()
                    .await
                {
                    Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.ok(),
                    _ => None,
                };

                let node_status = node_val
                    .get("status")
                    .and_then(|s| s.as_str())
                    .unwrap_or("");
                let is_online = node_status == "online";
                let status_label = if is_online {
                    "UP: Online"
                } else {
                    "DOWN: Offline"
                };

                report.push_str(&format!("\nNode: {}\n", node_name.to_uppercase()));
                report.push_str(&format!("- Status: {status_label}\n"));

                if let Some(s) = status_res.and_then(|v| v.get("data").cloned()) {
                    let cpu = s.get("cpu").and_then(|c| c.as_f64()).unwrap_or(0.0) * 100.0;
                    let mem_used = s
                        .get("memory")
                        .and_then(|m| m.get("used"))
                        .and_then(|u| u.as_f64())
                        .unwrap_or(0.0)
                        / (1024.0 * 1024.0 * 1024.0);
                    let mem_total = s
                        .get("memory")
                        .and_then(|m| m.get("total"))
                        .and_then(|t| t.as_f64())
                        .unwrap_or(0.0)
                        / (1024.0 * 1024.0 * 1024.0);
                    let uptime_days =
                        s.get("uptime").and_then(|u| u.as_f64()).unwrap_or(0.0) / 86400.0;

                    report.push_str(&format!("- CPU: {:.1}%\n", cpu));
                    report.push_str(&format!("- RAM: {:.2} / {:.2} GB\n", mem_used, mem_total));
                    report.push_str(&format!("- Uptime: {:.1} hari\n", uptime_days));
                } else {
                    report.push_str("- Detail status tidak dapat diambil\n");
                }
            }
            sections.push(report);
        }

        format!(
            "{}\n\nSemua cluster terpantau, Kak {admin_name}.",
            sections.join("\n\n")
        )
    }
}
