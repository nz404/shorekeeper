use crate::ssh::{SSHService, SshConfig};
use regex::Regex;
use std::sync::OnceLock;

use super::types::*;
static CONTAINER_ID_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn validate_container_id(id: &str) -> bool {
    let re = CONTAINER_ID_REGEX.get_or_init(|| Regex::new(r"^[a-zA-Z0-9_.-]{1,128}$").unwrap());
    re.is_match(id.trim())
}

pub struct DockerService;

impl DockerService {
    pub async fn list_containers(
        ssh: &SSHService,
        config: &SshConfig,
        alias: &str,
    ) -> DockerServer {
        let cmd = "docker ps -a --format \"{{.ID}}|{{.Names}}|{{.Image}}|{{.Status}}|{{.Ports}}\" 2>/dev/null";
        let out = match ssh.run_remote_ssh(config, cmd, 30_000).await {
            Ok(res) => res.output,
            Err(e) => {
                return DockerServer {
                    alias: alias.to_string(),
                    containers: Vec::new(),
                    error: Some(e.to_string()),
                };
            }
        };

        if out.trim().is_empty() || out.contains("command not found") {
            return DockerServer {
                alias: alias.to_string(),
                containers: Vec::new(),
                error: Some("Docker tidak tersedia di server ini".to_string()),
            };
        }

        let containers: Vec<DockerContainer> = out
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split('|').collect();
                let id = parts
                    .first()
                    .unwrap_or(&"")
                    .chars()
                    .take(12)
                    .collect::<String>();
                let name = parts
                    .get(1)
                    .unwrap_or(&"")
                    .trim_start_matches('/')
                    .to_string();
                let image = parts.get(2).unwrap_or(&"").to_string();
                let status = parts.get(3).unwrap_or(&"").to_string();
                let running = status.to_lowercase().starts_with("up");
                let ports = parts.get(4).unwrap_or(&"").to_string();

                DockerContainer {
                    id,
                    name,
                    image,
                    status,
                    running,
                    ports,
                }
            })
            .collect();

        DockerServer {
            alias: alias.to_string(),
            containers,
            error: None,
        }
    }

    pub async fn control_container(
        ssh: &SSHService,
        config: &SshConfig,
        container_id: &str,
        action: &str,
    ) -> Result<String, DockerError> {
        let valid_actions = ["start", "stop", "restart", "pause", "unpause"];
        let act = action.trim().to_lowercase();
        if !valid_actions.contains(&act.as_str()) {
            return Err(DockerError::InvalidAction(action.to_string()));
        }

        let cid = container_id.trim();
        if !validate_container_id(cid) {
            return Err(DockerError::InvalidContainerId(container_id.to_string()));
        }

        let cmd = format!("docker {act} {cid} 2>&1");
        let res = ssh.run_remote_ssh(config, &cmd, 60_000).await?;
        Ok(res.output)
    }

    pub async fn get_container_logs(
        ssh: &SSHService,
        config: &SshConfig,
        container_id: &str,
        lines: u32,
    ) -> Result<String, DockerError> {
        let cid = container_id.trim();
        if !validate_container_id(cid) {
            return Err(DockerError::InvalidContainerId(container_id.to_string()));
        }

        let safe_lines = lines.clamp(1, 1000);
        let cmd = format!("docker logs --tail {safe_lines} {cid} 2>&1");
        let res = ssh.run_remote_ssh(config, &cmd, 20_000).await?;
        let output = res.output.trim().to_string();
        Ok(if output.is_empty() {
            "(tidak ada log)".to_string()
        } else {
            output
        })
    }

    pub async fn get_container_stats(
        ssh: &SSHService,
        config: &SshConfig,
        container_id: &str,
    ) -> Result<String, DockerError> {
        let cid = container_id.trim();
        if !validate_container_id(cid) {
            return Err(DockerError::InvalidContainerId(container_id.to_string()));
        }

        let cmd = format!(
            r#"docker stats --no-stream --format "CPU: {{.CPUPerc}} | RAM: {{.MemUsage}} | Net: {{.NetIO}}" {cid} 2>&1"#
        );
        let res = ssh.run_remote_ssh(config, &cmd, 15_000).await?;
        let output = res.output.trim().to_string();
        Ok(if output.is_empty() {
            "(tidak ada stats)".to_string()
        } else {
            output
        })
    }
}
