use reqwest::Client;
use std::net::ToSocketAddrs;
use std::time::{Duration, Instant};
use tokio::process::Command;

use super::types::*;
pub struct PingChecker {
    http: Client,
}

impl Default for PingChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl PingChecker {
    pub fn new() -> Self {
        Self {
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .user_agent("Shorekeeper-Monitor/1.0")
                .redirect(reqwest::redirect::Policy::limited(5))
                .build()
                .unwrap_or_default(),
        }
    }

    pub fn validate_input(name: &str, target_type: &str, target: &str) -> Option<String> {
        let name_trimmed = name.trim();
        let target_trimmed = target.trim();

        if name_trimmed.is_empty() || name_trimmed.len() > 100 {
            return Some("Nama wajib diisi dan maksimal 100 karakter.".to_string());
        }

        if target_trimmed.is_empty() || target_trimmed.len() > 255 {
            return Some("Target wajib diisi dan maksimal 255 karakter.".to_string());
        }

        if target_type == "http" {
            if let Ok(url) = reqwest::Url::parse(target_trimmed) {
                if !["http", "https"].contains(&url.scheme()) || !url.username().is_empty() {
                    return Some(
                        "URL Web harus menggunakan http:// atau https:// yang valid.".to_string(),
                    );
                }
            } else {
                return Some(
                    "URL Web harus menggunakan http:// atau https:// yang valid.".to_string(),
                );
            }
            return None;
        }

        if target_type == "ip" {
            // Check if valid IP or hostname
            let socket_addr = format!("{target_trimmed}:80");
            if socket_addr.to_socket_addrs().is_err()
                && target_trimmed.parse::<std::net::IpAddr>().is_err()
            {
                return Some("Host harus berupa nama host atau alamat IP yang valid.".to_string());
            }
            return None;
        }

        Some("Tipe target harus Web atau Monitoring host.".to_string())
    }

    pub async fn check_http(&self, url: &str) -> PingResult {
        let start = Instant::now();
        match self.http.head(url).send().await {
            Ok(res) => {
                let latency_ms = start.elapsed().as_millis() as i32;
                let status_code = res.status().as_u16();
                let is_up = status_code < 500;
                PingResult {
                    is_up,
                    latency_ms: Some(latency_ms),
                    status_code: Some(status_code),
                }
            }
            Err(_) => PingResult {
                is_up: false,
                latency_ms: Some(start.elapsed().as_millis() as i32),
                status_code: None,
            },
        }
    }

    pub async fn check_ip(&self, host: &str) -> PingResult {
        let start = Instant::now();

        #[cfg(target_os = "windows")]
        let mut cmd = {
            let mut c = Command::new("ping");
            c.args(["-n", "1", "-w", "5000", host]);
            c
        };

        #[cfg(not(target_os = "windows"))]
        let mut cmd = {
            let mut c = Command::new("ping");
            c.args(["-c", "1", "-W", "5", host]);
            c
        };

        match cmd.output().await {
            Ok(output) => {
                let latency = start.elapsed().as_millis() as i32;
                PingResult {
                    is_up: output.status.success(),
                    latency_ms: Some(latency),
                    status_code: None,
                }
            }
            Err(_) => PingResult {
                is_up: false,
                latency_ms: Some(start.elapsed().as_millis() as i32),
                status_code: None,
            },
        }
    }

    pub async fn check_target(&self, target_type: &str, target: &str) -> PingResult {
        if target_type == "http" {
            self.check_http(target).await
        } else {
            self.check_ip(target).await
        }
    }
}
