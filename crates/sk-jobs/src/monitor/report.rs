use sqlx::MySqlPool;

use sk_ai::persona::Teks;
use sk_config::AppConfig;
use sk_db::models::ServerAlias;
use sk_infra::ssh::SSHService;

use super::metrics::{get_server_metrics, safe_report_text};

pub async fn build_full_report(pool: &MySqlPool, ssh: &SSHService, config: &AppConfig) -> String {
    let monitor_list = sk_db::repo::alias::get_monitor_servers(pool)
        .await
        .unwrap_or_default();
    let snmp_devices = sk_db::repo::snmp::get_snmp_devices(pool)
        .await
        .unwrap_or_default();

    if monitor_list.is_empty() && snmp_devices.is_empty() {
        return Teks::monitor_tidak_ada(&config.admin_name);
    }

    let all_aliases = sk_db::repo::alias::get_all_aliases(pool)
        .await
        .unwrap_or_default();
    let valid_servers: Vec<ServerAlias> = all_aliases
        .into_iter()
        .filter(|a| monitor_list.contains(&a.alias))
        .collect();

    let mut report = String::from("*Laporan Monitor Server:*\n");

    if !monitor_list.is_empty() && valid_servers.is_empty() {
        report.push_str("\nWARNING: Server monitor tidak ditemukan di daftar alias SSH.\n");
    }

    for s in &valid_servers {
        let m = get_server_metrics(ssh, s).await;
        if let Some(ref err) = m.error {
            report.push_str(&format!(
                "\nError: *{}* — {}\n",
                safe_report_text(&m.alias),
                safe_report_text(err)
            ));
            continue;
        }
        report.push_str(&format!("\n*{}*\n", safe_report_text(&m.alias)));
        report.push_str(&format!(
            "- OS: {} — package manager: {}\n",
            safe_report_text(
                m.distribution
                    .as_deref()
                    .unwrap_or("Linux tidak teridentifikasi")
            ),
            m.package_manager.as_deref().unwrap_or("N/A")
        ));
        report.push_str(&format!(
            "- {} CPU: `{:.1}%`\n",
            if m.cpu > config.monitoring.cpu_threshold as f64 {
                "WARN"
            } else {
                "OK"
            },
            m.cpu
        ));
        report.push_str(&format!(
            "- {} RAM: `{}/{}MB ({}%)`\n",
            if m.ram_pct > config.monitoring.ram_threshold {
                "WARN"
            } else {
                "OK"
            },
            m.ram_used,
            m.ram_total,
            m.ram_pct
        ));
        if !m.disks.is_empty() {
            report.push_str("- Disk:\n");
            for d in &m.disks {
                report.push_str(&format!(
                    "  - {} `{}`: {}%\n",
                    if d.used_pct > config.monitoring.disk_threshold as u32 {
                        "WARN"
                    } else {
                        "OK"
                    },
                    d.mount,
                    d.used_pct
                ));
            }
        } else {
            report.push_str(&format!(
                "- Disk: {}\n",
                m.disk_error.as_deref().unwrap_or("data tidak tersedia")
            ));
        }
    }

    if !snmp_devices.is_empty() {
        report.push_str("\n*Perangkat SNMP / MikroTik:*\n");
        for dev in snmp_devices {
            let active = dev.monitor_enabled != 0;
            let status_str = match dev.status.as_str() {
                "up" => "UP: Online",
                "down" => "DOWN: Offline",
                _ => "UNKNOWN: Belum diperiksa",
            };
            let is_mikrotik = dev
                .sys_descr
                .as_deref()
                .map(|d| {
                    d.to_lowercase().contains("mikrotik") || d.to_lowercase().contains("routeros")
                })
                .unwrap_or(false);
            let dev_type = if is_mikrotik {
                "MikroTik / RouterOS"
            } else {
                "SNMP"
            };
            report.push_str(&format!(
                "\n{} — *{}* ({})\n",
                if active {
                    status_str
                } else {
                    "PAUSED: Monitor nonaktif"
                },
                safe_report_text(&dev.alias),
                dev_type
            ));
            if active {
                let cpu_s = dev
                    .cpu_percent
                    .map(|c| format!("{}%", c))
                    .unwrap_or_else(|| "N/A".into());
                let ram_s = dev
                    .memory_percent
                    .map(|r| format!("{}%", r))
                    .unwrap_or_else(|| "N/A".into());
                report.push_str(&format!("- CPU: {} — RAM: {}\n", cpu_s, ram_s));
            }
            report.push_str(&format!("- RX: {} TX: {}\n", dev.rx_rate, dev.tx_rate));
            if let Some(ref err) = dev.last_error {
                report.push_str(&format!("- Error: {}\n", safe_report_text(err)));
            } else {
                report.push_str(&format!("- Uptime: {}\n", dev.uptime));
            }
        }
    }

    report
}
