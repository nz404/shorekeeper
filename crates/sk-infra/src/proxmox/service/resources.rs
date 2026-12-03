use super::super::types::*;
use super::client::ProxmoxClient;
use tracing::warn;

impl ProxmoxClient {
    pub async fn get_resources(
        &self,
        clusters: &[PveCluster],
    ) -> Result<Vec<PveResource>, ProxmoxError> {
        let mut all = Vec::new();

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

            let url = format!(
                "https://{}:{}/api2/json/cluster/resources?type=vm",
                cluster.host, cluster.port
            );
            let res = match self
                .http
                .get(&url)
                .header("Authorization", auth_header)
                .send()
                .await
            {
                Ok(r) => r,
                Err(e) => {
                    warn!(
                        "Cluster Proxmox '{}' tidak dapat dihubungi: {}",
                        cluster.name, e
                    );
                    continue;
                }
            };

            if !res.status().is_success() {
                warn!(
                    "Cluster Proxmox '{}' membalas HTTP {}",
                    cluster.name,
                    res.status()
                );
                continue;
            }

            let data: serde_json::Value = match res.json().await {
                Ok(d) => d,
                Err(e) => {
                    warn!(
                        "Respons cluster Proxmox '{}' tidak valid: {}",
                        cluster.name, e
                    );
                    continue;
                }
            };
            if let Some(items) = data.get("data").and_then(|d| d.as_array()) {
                for item in items {
                    let vmid = item.get("vmid").and_then(|v| v.as_i64());
                    let name = item
                        .get("name")
                        .and_then(|n| n.as_str())
                        .map(|s| s.to_string());
                    let r#type = item
                        .get("type")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string());
                    let status = item
                        .get("status")
                        .and_then(|s| s.as_str())
                        .map(|s| s.to_string());
                    let node = item
                        .get("node")
                        .and_then(|n| n.as_str())
                        .map(|s| s.to_string());

                    all.push(PveResource {
                        vmid,
                        name,
                        r#type,
                        status,
                        node,
                        cluster_id: cluster.id,
                        cluster_name: cluster.name.clone(),
                    });
                }
            }
        }

        Ok(all)
    }

    pub async fn control_resource(
        &self,
        cluster: &PveCluster,
        node: &str,
        res_type: &str,
        vmid: i64,
        action: &str,
    ) -> Result<String, ProxmoxError> {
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

        let url = format!(
            "https://{}:{}/api2/json/nodes/{}/{}/{}/status/{}",
            cluster.host, cluster.port, node, res_type, vmid, action
        );

        let res = self
            .http
            .post(&url)
            .header("Authorization", auth_header)
            .send()
            .await?;

        if !res.status().is_success() {
            let err_text = res.text().await.unwrap_or_default();
            return Err(ProxmoxError::Api(err_text));
        }

        let emoji = match action {
            "start" => "▶️",
            "stop" => "🛑",
            "reboot" => "🔄",
            _ => "⚡",
        };

        Ok(format!(
            "{} {} untuk {} ID {} berhasil dikirim ke node {}.",
            emoji,
            action.to_uppercase(),
            res_type.to_uppercase(),
            vmid,
            node
        ))
    }
}
