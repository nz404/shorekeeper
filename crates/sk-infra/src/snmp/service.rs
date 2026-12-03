use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::process::Command;
use tokio::sync::Mutex;

use super::types::*;
struct TrafficSnapshot {
    rx_bytes: u64,
    tx_bytes: u64,
    at: Instant,
}

pub struct SnmpService {
    snapshots: Arc<Mutex<HashMap<i32, TrafficSnapshot>>>,
}

impl Default for SnmpService {
    fn default() -> Self {
        Self::new()
    }
}

impl SnmpService {
    pub fn new() -> Self {
        Self {
            snapshots: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn build_snmp_args(&self, params: &SnmpConnectionParams, oid: &str) -> Vec<String> {
        let mut args = Vec::new();
        let target = format!("{}:{}", params.host, params.port);

        if params.version == "v2c" {
            args.push("-v2c".to_string());
            args.push("-c".to_string());
            args.push(params.community.clone());
        } else {
            args.push("-v3".to_string());
            args.push("-l".to_string());
            args.push("authPriv".to_string());
            args.push("-u".to_string());
            args.push(params.v3_user.clone());

            args.push("-a".to_string());
            // net-snmp menolak "SHA256"; nama yang valid adalah "SHA-256".
            let auth_proto = if params.auth_protocol.eq_ignore_ascii_case("sha256") {
                "SHA-256"
            } else {
                "SHA"
            };
            args.push(auth_proto.to_string());
            args.push("-A".to_string());
            args.push(params.auth_key.clone());

            args.push("-x".to_string());
            let priv_proto = if params.priv_protocol.eq_ignore_ascii_case("aes256") {
                "AES-256"
            } else {
                "AES"
            };
            args.push(priv_proto.to_string());
            args.push("-X".to_string());
            args.push(params.priv_key.clone());
        }

        args.push("-t".to_string());
        args.push("5".to_string());
        args.push("-r".to_string());
        args.push("1".to_string());
        args.push(target);
        args.push(oid.to_string());

        args
    }

    async fn run_snmpget(
        &self,
        params: &SnmpConnectionParams,
        oid: &str,
    ) -> Result<String, SnmpError> {
        let args = self.build_snmp_args(params, oid);
        let output = Command::new("snmpget").args(&args).output().await?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(SnmpError::Cli(err.trim().to_string()));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.trim().to_string())
    }

    fn parse_value(raw: &str) -> String {
        if let Some(pos) = raw.find(" = ") {
            let val = &raw[pos + 3..];
            if let Some(colon) = val.find(": ") {
                val[colon + 2..].trim_matches('"').trim().to_string()
            } else {
                val.trim_matches('"').trim().to_string()
            }
        } else {
            raw.trim_matches('"').trim().to_string()
        }
    }

    pub async fn collect_metrics(
        &self,
        params: &SnmpConnectionParams,
    ) -> Result<SnmpMetrics, SnmpError> {
        let descr_raw = self
            .run_snmpget(params, "1.3.6.1.2.1.1.1.0")
            .await
            .unwrap_or_default();
        let name_raw = self
            .run_snmpget(params, "1.3.6.1.2.1.1.5.0")
            .await
            .unwrap_or_default();
        let uptime_raw = self
            .run_snmpget(params, "1.3.6.1.2.1.1.3.0")
            .await
            .unwrap_or_default();

        let sys_descr = Self::parse_value(&descr_raw);
        let sys_name = Self::parse_value(&name_raw);
        let uptime = Self::parse_value(&uptime_raw);

        let is_mikrotik = sys_descr.to_lowercase().contains("mikrotik")
            || sys_descr.to_lowercase().contains("routeros");

        // CPU percent
        let mut cpu_percent = None;
        if is_mikrotik {
            if let Ok(load_raw) = self
                .run_snmpget(params, "1.3.6.1.4.1.14988.1.1.3.10.0")
                .await
            {
                let load_str = Self::parse_value(&load_raw);
                if let Ok(val) = load_str.parse::<u8>() {
                    if val <= 100 {
                        cpu_percent = Some(val);
                    }
                }
            }
        }

        // Memory percent
        let mut memory_percent = None;
        if is_mikrotik {
            let total_res = self
                .run_snmpget(params, "1.3.6.1.4.1.14988.1.1.3.15.0")
                .await;
            let free_res = self
                .run_snmpget(params, "1.3.6.1.4.1.14988.1.1.3.16.0")
                .await;

            if let (Ok(tot_raw), Ok(free_raw)) = (total_res, free_res) {
                let total = Self::parse_value(&tot_raw).parse::<f64>().ok();
                let free = Self::parse_value(&free_raw).parse::<f64>().ok();
                if let (Some(t), Some(f)) = (total, free) {
                    if t > 0.0 && f <= t {
                        let used_pct = ((t - f) / t * 100.0).round() as u8;
                        memory_percent = Some(used_pct);
                    }
                }
            }
        }

        // Calculate traffic rate delta
        let (rx_mbps, tx_mbps) = self.calculate_traffic(params).await;

        Ok(SnmpMetrics {
            sys_name,
            sys_descr: if sys_descr.is_empty() {
                None
            } else {
                Some(sys_descr)
            },
            uptime: if uptime.is_empty() {
                "-".to_string()
            } else {
                uptime
            },
            cpu_percent,
            memory_percent,
            rx_mbps,
            tx_mbps,
        })
    }

    async fn calculate_traffic(&self, params: &SnmpConnectionParams) -> (Option<f64>, Option<f64>) {
        // Read interface octets (e.g. ether1 or first interface)
        // 64-bit counter: ifHCInOctets (1.3.6.1.2.1.31.1.1.1.6.1), ifHCOutOctets (1.3.6.1.2.1.31.1.1.1.10.1)
        let in_raw = self.run_snmpget(params, "1.3.6.1.2.1.31.1.1.1.6.1").await;
        let out_raw = self.run_snmpget(params, "1.3.6.1.2.1.31.1.1.1.10.1").await;

        let in_bytes = in_raw
            .ok()
            .and_then(|r| Self::parse_value(&r).parse::<u64>().ok());
        let out_bytes = out_raw
            .ok()
            .and_then(|r| Self::parse_value(&r).parse::<u64>().ok());

        if let (Some(rx), Some(tx)) = (in_bytes, out_bytes) {
            let mut snaps = self.snapshots.lock().await;
            let now = Instant::now();

            if let Some(prev) = snaps.get(&params.id) {
                let secs = now.duration_since(prev.at).as_secs_f64();
                if secs > 0.5 {
                    let rx_delta = rx.saturating_sub(prev.rx_bytes);
                    let tx_delta = tx.saturating_sub(prev.tx_bytes);

                    let rx_mbps = (rx_delta as f64 * 8.0) / secs / 1_000_000.0;
                    let tx_mbps = (tx_delta as f64 * 8.0) / secs / 1_000_000.0;

                    snaps.insert(
                        params.id,
                        TrafficSnapshot {
                            rx_bytes: rx,
                            tx_bytes: tx,
                            at: now,
                        },
                    );
                    return (Some(rx_mbps), Some(tx_mbps));
                }
            }

            snaps.insert(
                params.id,
                TrafficSnapshot {
                    rx_bytes: rx,
                    tx_bytes: tx,
                    at: now,
                },
            );
        }

        (None, None)
    }

    pub async fn reset_snapshot(&self, id: i32) {
        let mut snaps = self.snapshots.lock().await;
        snaps.remove(&id);
    }
}
