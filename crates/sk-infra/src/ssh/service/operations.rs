use std::collections::HashMap;
use std::time::Duration;

use sqlx::MySqlPool;

use super::super::types::*;
use super::connection::{blocking_ssh_exec, tofu_check};

pub struct SSHService {
    pool: Option<MySqlPool>,
}

impl SSHService {
    pub fn new(pool: Option<MySqlPool>) -> Self {
        Self { pool }
    }

    /// Verifikasi host key menggunakan TOFU (Trust On First Use) jika pool database tersedia
    pub async fn verify_host_key_tofu(
        &self,
        host: &str,
        port: i32,
        fingerprint: &str,
    ) -> Result<(), SshError> {
        let Some(ref pool) = self.pool else {
            return Ok(());
        };

        tofu_check(pool, host, port, fingerprint).await?;
        Ok(())
    }

    pub async fn identify_linux_host(&self, config: &SshConfig) -> Result<LinuxHostInfo, SshError> {
        let cmd = "uname -s && (cat /etc/os-release 2>/dev/null || true)";
        let raw_output = self.run_raw_ssh(config, cmd, 15_000).await?;

        let lines: Vec<&str> = raw_output
            .lines()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let platform = lines.first().copied().unwrap_or("");

        if platform != "Linux" {
            let snippet = sk_config::truncate_utf8(&raw_output, 180);
            return Err(SshError::NotLinux(snippet.to_string()));
        }

        let mut release = HashMap::new();
        for line in &lines[1..] {
            if let Some(pos) = line.find('=') {
                let key = line[..pos].trim();
                let val = line[pos + 1..].trim().trim_matches('"').trim_matches('\'');
                release.insert(key.to_string(), val.to_string());
            }
        }

        let distribution_id = release
            .get("ID")
            .cloned()
            .unwrap_or_default()
            .to_lowercase();
        let version_id = release.get("VERSION_ID").cloned().unwrap_or_default();
        let id_like = release
            .get("ID_LIKE")
            .cloned()
            .unwrap_or_default()
            .to_lowercase();

        let mut ids = vec![distribution_id.clone()];
        ids.extend(id_like.split_whitespace().map(|s| s.to_string()));

        let package_manager = if ids.iter().any(|id| id == "debian" || id == "ubuntu") {
            "apt".to_string()
        } else if ids.iter().any(|id| id == "rhel" || id == "centos")
            && version_id.parse::<u32>().unwrap_or(0) < 8
        {
            "yum".to_string()
        } else if ids.iter().any(|id| {
            id == "fedora" || id == "rhel" || id == "centos" || id == "rocky" || id == "almalinux"
        }) {
            "dnf".to_string()
        } else if ids
            .iter()
            .any(|id| id == "opensuse" || id == "opensuse-leap" || id == "sles" || id == "suse")
        {
            "zypper".to_string()
        } else if ids.iter().any(|id| id == "alpine") {
            "apk".to_string()
        } else if ids.iter().any(|id| id == "arch" || id == "manjaro") {
            "pacman".to_string()
        } else {
            "tidak teridentifikasi".to_string()
        };

        let distribution = release.get("PRETTY_NAME").cloned().unwrap_or_else(|| {
            let name = release.get("NAME").cloned().unwrap_or_default();
            if !name.is_empty() && !version_id.is_empty() {
                format!("{name} {version_id}")
            } else {
                "Linux (distro tidak teridentifikasi)".to_string()
            }
        });

        Ok(LinuxHostInfo {
            platform: "Linux".to_string(),
            distribution,
            distribution_id,
            version_id,
            package_manager,
        })
    }

    pub async fn run_raw_ssh(
        &self,
        config: &SshConfig,
        command: &str,
        timeout_ms: u64,
    ) -> Result<String, SshError> {
        let cfg = config.clone();
        let cmd = command.to_string();
        let pool = self.pool.clone();
        let rt = tokio::runtime::Handle::current();

        let task = tokio::task::spawn_blocking(move || {
            blocking_ssh_exec(&cfg, &cmd, timeout_ms, pool, rt)
        });

        // Batas keras di sisi async (margin untuk connect + handshake); timeout libssh2 ada di dalam.
        match tokio::time::timeout(
            Duration::from_millis(timeout_ms.saturating_add(15_000)),
            task,
        )
        .await
        {
            Ok(Ok(result)) => result,
            Ok(Err(join_err)) => Err(SshError::ConnectionFailed(format!(
                "Task SSH berhenti tak terduga: {join_err}"
            ))),
            Err(_) => Err(SshError::Timeout(timeout_ms / 1000)),
        }
    }

    pub async fn run_remote_ssh(
        &self,
        config: &SshConfig,
        command: &str,
        timeout_ms: u64,
    ) -> Result<SshExecutionResult, SshError> {
        let host_info = self.identify_linux_host(config).await?;
        let output = self.run_raw_ssh(config, command, timeout_ms).await?;
        Ok(SshExecutionResult { host_info, output })
    }

    pub async fn run_debian_package_upgrade(
        &self,
        config: &SshConfig,
        exec_timeout_ms: u64,
    ) -> Result<SshMaintenanceResult, SshError> {
        self.identify_linux_host(config).await?;

        let command = [
            "set -eu",
            "if ! command -v apt-get >/dev/null 2>&1; then echo \"Preset ini hanya mendukung Debian/Ubuntu dengan apt-get.\" >&2; exit 2; fi",
            "if [ \"$(id -u)\" -eq 0 ]; then apt-get update && DEBIAN_FRONTEND=noninteractive apt-get upgrade -y; else sudo -n apt-get update && sudo -n env DEBIAN_FRONTEND=noninteractive apt-get upgrade -y; fi",
        ].join("; ");

        let res = self.run_raw_ssh(config, &command, exec_timeout_ms).await;
        match res {
            Ok(output) => {
                let trimmed = if output.len() > 20_000 {
                    format!(
                        "{}\n[Output dipotong]\nExit code: 0",
                        sk_config::truncate_utf8(&output, 20_000)
                    )
                } else {
                    format!("{output}\nExit code: 0")
                };
                Ok(SshMaintenanceResult {
                    ok: true,
                    output: trimmed,
                })
            }
            Err(e) => Ok(SshMaintenanceResult {
                ok: false,
                output: e.to_string(),
            }),
        }
    }

    pub async fn ssh_exec_multi(
        &self,
        config: &SshConfig,
        commands: &[String],
        total_timeout_ms: u64,
    ) -> String {
        if let Err(e) = self.identify_linux_host(config).await {
            return format!("Command diblokir: {}", e);
        }

        let start = std::time::Instant::now();
        let mut outputs = Vec::new();

        for cmd in commands {
            let elapsed = start.elapsed().as_millis() as u64;
            if elapsed >= total_timeout_ms {
                outputs.push("(timeout)".to_string());
                break;
            }
            let remaining = total_timeout_ms - elapsed;
            match self.run_raw_ssh(config, cmd, remaining).await {
                Ok(out) => outputs.push(out),
                Err(e) => outputs.push(format!("[ERROR] {cmd}: {e}")),
            }
        }

        outputs.join("\n").trim().to_string()
    }

    pub async fn ssh_exec_safe(
        &self,
        config: &SshConfig,
        command: &str,
        timeout_ms: u64,
    ) -> String {
        if self.identify_linux_host(config).await.is_err() {
            return "(host bukan Linux atau tidak dapat dihubungi)".to_string();
        }

        match self.run_raw_ssh(config, command, timeout_ms).await {
            Ok(out) => out,
            Err(SshError::Timeout(_)) => "(timeout)".to_string(),
            Err(_) => "(error)".to_string(),
        }
    }
}
