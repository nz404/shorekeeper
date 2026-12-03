use regex::Regex;

use sk_db::models::ServerAlias;
use sk_infra::disk_usage::{is_persistent_disk, parse_disk_usage};
use sk_infra::ssh::{SSHService, SshConfig};

const LINUX_METRICS_COMMAND: &str = concat!(
    "cpu1=$(awk '/^cpu / {print $5+$6, $2+$3+$4+$5+$6+$7+$8+$9}' /proc/stat); ",
    "sleep 1; ",
    "cpu2=$(awk '/^cpu / {print $5+$6, $2+$3+$4+$5+$6+$7+$8+$9}' /proc/stat); ",
    "set -- $cpu1; idle1=$1; total1=$2; ",
    "set -- $cpu2; idle2=$1; total2=$2; ",
    "printf '__CPU__'; ",
    "awk -v idle1=\"$idle1\" -v total1=\"$total1\" -v idle2=\"$idle2\" -v total2=\"$total2\" 'BEGIN {delta=total2-total1; if (delta>0) printf \"%.1f\", 100*(1-(idle2-idle1)/delta); else print \"0\"}'; ",
    "printf '\\n__RAM__'; ",
    "awk '/^MemTotal:/ {total=$2} /^MemAvailable:/ {available=$2} /^MemFree:/ {free=$2} /^Buffers:/ {buffers=$2} /^Cached:/ {cached=$2} END {if (total>0) {if (available==\"\") available=free+buffers+cached; printf \"%d %d\", total-available, total}}' /proc/meminfo; ",
    "printf '\\n__DISK__\\n'; ",
    "df -Pk"
);

#[derive(Debug, Clone)]
pub struct DiskMetric {
    pub mount: String,
    pub used_pct: u32,
}

#[derive(Debug, Clone)]
pub struct ServerMetric {
    pub alias: String,
    pub cpu: f64,
    pub ram_used: u64,
    pub ram_total: u64,
    pub ram_pct: u8,
    pub disks: Vec<DiskMetric>,
    pub disk_error: Option<String>,
    pub distribution: Option<String>,
    pub package_manager: Option<String>,
    pub error: Option<String>,
}

pub(super) fn safe_report_text(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| {
            if matches!(c, '\r' | '\n' | '`' | '*' | '_') {
                ' '
            } else {
                c
            }
        })
        .collect();
    sk_config::truncate_utf8(&cleaned, 180).to_string()
}

pub async fn get_server_metrics(ssh: &SSHService, server: &ServerAlias) -> ServerMetric {
    let cfg = SshConfig::from_server_alias(server, Some(15_000));

    match ssh
        .run_remote_ssh(&cfg, LINUX_METRICS_COMMAND, 15_000)
        .await
    {
        Ok(res) => {
            let cpu_re = Regex::new(r"__CPU__([^\r\n]*)").unwrap();
            let ram_re = Regex::new(r"__RAM__([^\r\n]*)").unwrap();

            let cpu_out = cpu_re
                .captures(&res.output)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().trim())
                .unwrap_or("");
            let ram_out = ram_re
                .captures(&res.output)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().trim())
                .unwrap_or("");
            let disk_out = res.output.split("__DISK__").nth(1).unwrap_or("");

            let cpu = cpu_out.parse::<f64>().unwrap_or(0.0);
            let ram_parts: Vec<u64> = ram_out
                .split_whitespace()
                .filter_map(|s| s.parse::<u64>().ok())
                .collect();

            if ram_parts.len() < 2 || ram_parts[1] == 0 {
                return ServerMetric {
                    alias: server.alias.clone(),
                    cpu: 0.0,
                    ram_used: 0,
                    ram_total: 0,
                    ram_pct: 0,
                    disks: vec![],
                    disk_error: None,
                    distribution: Some(res.host_info.distribution),
                    package_manager: Some(res.host_info.package_manager),
                    error: Some("Data CPU/RAM dari host Linux tidak valid.".to_string()),
                };
            }

            let used_kb = ram_parts[0];
            let total_kb = ram_parts[1];
            let ram_used = used_kb / 1024;
            let ram_total = total_kb / 1024;
            let ram_pct = ((used_kb as f64 / total_kb as f64) * 100.0).round() as u8;

            let disks: Vec<DiskMetric> = parse_disk_usage(disk_out)
                .into_iter()
                .filter(is_persistent_disk)
                .map(|d| DiskMetric {
                    mount: d.mount,
                    used_pct: d.used_percent as u32,
                })
                .collect();

            let disk_error = if disks.is_empty() {
                Some("Data disk tidak tersedia".to_string())
            } else {
                None
            };

            ServerMetric {
                alias: server.alias.clone(),
                cpu,
                ram_used,
                ram_total,
                ram_pct,
                disks,
                disk_error,
                distribution: Some(res.host_info.distribution),
                package_manager: Some(res.host_info.package_manager),
                error: None,
            }
        }
        Err(e) => ServerMetric {
            alias: server.alias.clone(),
            cpu: 0.0,
            ram_used: 0,
            ram_total: 0,
            ram_pct: 0,
            disks: vec![],
            disk_error: None,
            distribution: None,
            package_manager: None,
            error: Some(e.to_string()),
        },
    }
}
