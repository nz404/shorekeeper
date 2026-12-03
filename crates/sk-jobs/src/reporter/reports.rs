use chrono::Utc;
use chrono_tz::Tz;
use sqlx::MySqlPool;

use sk_ai::client::{AIService, ChatMessage};
use sk_ai::persona::shorekeeper_prompt;
use sk_db::models::ServerAlias;
use sk_infra::disk_usage::format_root_disk_usage;
use sk_infra::proxmox::ProxmoxClient;
use sk_infra::ssh::{SSHService, SshConfig};

use crate::log_aggregator::{analyze_logs_with_ai, collect_server_logs};
use crate::uptime::UptimeTracker;

async fn get_server_summary(ssh: &SSHService, server: &ServerAlias) -> String {
    let cfg = SshConfig::from_server_alias(server, Some(15_000));

    let cpu_cmd = "awk '/^cpu / {idle=$5; total=$2+$3+$4+$5+$6+$7+$8; printf \"%.1f\", 100-(idle/total*100)}' /proc/stat";
    let ram_cmd =
        "free | awk '/^Mem:/ {printf \"%.0f/%.0f MB (%.0f%%)\", $3/1024, $2/1024, $3/$2*100}'";
    let disk_cmd = "df -Pk /";
    let up_cmd = "uptime -p 2>/dev/null || uptime";

    let (cpu_res, ram_res, disk_res, up_res) = tokio::join!(
        ssh.run_raw_ssh(&cfg, cpu_cmd, 15_000),
        ssh.run_raw_ssh(&cfg, ram_cmd, 15_000),
        ssh.run_raw_ssh(&cfg, disk_cmd, 15_000),
        ssh.run_raw_ssh(&cfg, up_cmd, 15_000),
    );

    if cpu_res.is_err() && ram_res.is_err() {
        return format!("{}: Tidak dapat dihubungi", server.alias);
    }

    let cpu = cpu_res.unwrap_or_else(|_| "-".into());
    let ram = ram_res.unwrap_or_else(|_| "-".into());
    let disk = disk_res
        .map(|d| format_root_disk_usage(&d))
        .unwrap_or_else(|_| "-".into());
    let uptime = up_res.unwrap_or_else(|_| "-".into());

    format!(
        "{}\n  CPU: {}% | RAM: {}\n  Disk: {} | Uptime: {}",
        server.alias,
        cpu.trim(),
        ram.trim(),
        disk,
        uptime.trim()
    )
}

pub async fn build_daily_report(
    session: &str,
    pool: &MySqlPool,
    ssh: &SSHService,
    proxmox: &ProxmoxClient,
    ai: &AIService,
    admin_name: &str,
    tz: &Tz,
) -> String {
    let now_str = Utc::now()
        .with_timezone(tz)
        .format("%d %B %Y, %H:%M")
        .to_string();
    let sesi = if session == "pagi" {
        "Laporan Pagi"
    } else {
        "Laporan Malam"
    };

    let clusters: Vec<sk_infra::proxmox::PveCluster> = sk_db::repo::proxmox::get_all_clusters(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect();

    let proxmox_section = match tokio::join!(
        proxmox.get_resources(&clusters),
        proxmox.get_nodes_status(&clusters, admin_name)
    ) {
        (Ok(resources), node_status) => {
            let running = resources
                .iter()
                .filter(|r| r.status.as_deref() == Some("running"))
                .count();
            let stopped = resources.len() - running;
            format!(
                "PROXMOX CLUSTER\nVM/LXC Running: {}\nVM/LXC Stopped: {}\nTotal: {}\n\n{}",
                running,
                stopped,
                resources.len(),
                node_status
            )
        }
        _ => "PROXMOX: Tidak dapat dihubungi".to_string(),
    };

    let monitor_list = sk_db::repo::alias::get_monitor_servers(pool)
        .await
        .unwrap_or_default();
    let server_section = if monitor_list.is_empty() {
        "SERVER SSH: Belum ada server di daftar monitor.".to_string()
    } else {
        let all_aliases = sk_db::repo::alias::get_all_aliases(pool)
            .await
            .unwrap_or_default();
        let valid: Vec<ServerAlias> = all_aliases
            .into_iter()
            .filter(|a| monitor_list.contains(&a.alias))
            .collect();

        let mut summaries = Vec::new();
        let mut logs = Vec::new();
        for s in &valid {
            summaries.push(get_server_summary(ssh, s).await);
            logs.push(collect_server_logs(ssh, s).await);
        }

        let log_analysis = analyze_logs_with_ai(ai, pool, admin_name, &logs).await;
        format!(
            "STATUS SERVER\n{}\n\nANALISIS LOG 24 JAM TERAKHIR\n{}",
            summaries.join("\n\n"),
            log_analysis
        )
    };

    let raw_report = format!(
        "{} — {}\n\n{}\n\n{}",
        sesi, now_str, proxmox_section, server_section
    );
    let raw_slice = sk_config::truncate_utf8(&raw_report, 6000);

    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: shorekeeper_prompt(admin_name),
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "Buat ringkasan pembuka yang informatif untuk laporan {} infrastruktur kepada {} berdasarkan data berikut. Jangan menghilangkan, mengarang, atau mengulang angka. Data lengkap akan disertakan setelah ringkasan ini. Batasi ringkasan maksimal 3 kalimat.\n\n{}",
                session, admin_name, raw_slice
            ),
        },
    ];

    match ai.chat_completion(pool, &messages, 500).await {
        Ok(summary) if !summary.trim().is_empty() => {
            format!(
                "{} — {}\n\nRINGKASAN\n{}\n\nDATA LENGKAP\n{}\n\n{}",
                sesi,
                now_str,
                summary.trim(),
                proxmox_section,
                server_section
            )
        }
        _ => raw_report,
    }
}

pub async fn build_weekly_report(
    pool: &MySqlPool,
    proxmox: &ProxmoxClient,
    ai: &AIService,
    uptime: &UptimeTracker,
    admin_name: &str,
    tz: &Tz,
) -> String {
    let now_str = Utc::now()
        .with_timezone(tz)
        .format("%d %B %Y, %H:%M")
        .to_string();
    let monitor_list = sk_db::repo::alias::get_monitor_servers(pool)
        .await
        .unwrap_or_default();

    let mut uptime_lines = Vec::new();
    for alias in &monitor_list {
        let pct = uptime.calculate_uptime_pct(pool, alias, 7).await;
        let history = sk_db::repo::uptime::get_history(pool, alias, 7)
            .await
            .unwrap_or_default();
        let down_count = history.iter().filter(|h| h.status == "down").count();
        uptime_lines.push(format!(
            "{}: Uptime {:.1}% ({} kali down dalam 7 hari)",
            alias, pct, down_count
        ));
    }
    let uptime_analysis = uptime_lines.join("\n");

    let clusters: Vec<sk_infra::proxmox::PveCluster> = sk_db::repo::proxmox::get_all_clusters(pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect();

    let proxmox_analysis = match tokio::join!(
        proxmox.get_resources(&clusters),
        proxmox.get_nodes_status(&clusters, admin_name)
    ) {
        (Ok(resources), node_status) => {
            let running = resources
                .iter()
                .filter(|r| r.status.as_deref() == Some("running"))
                .count();
            format!(
                "Proxmox: {}/{} VM/LXC running. {}",
                running,
                resources.len(),
                node_status
            )
        }
        _ => "Proxmox: Tidak dapat dianalisis.".to_string(),
    };

    let raw_data = format!(
        "UPTIME TREN 7 HARI:\n{}\n\nPROXMOX STATUS:\n{}",
        uptime_analysis, proxmox_analysis
    );

    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: shorekeeper_prompt(admin_name),
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "SK membuat laporan mingguan analitik infrastruktur untuk {}.\n\nData Tren:\n{}\n\nAnalisis tren uptime, identifikasi pola masalah (misalnya server yang sering down), dan berikan rekomendasi preventif untuk meningkatkan stabilitas. Jangan gunakan Markdown.",
                admin_name, raw_data
            ),
        },
    ];

    match ai.chat_completion(pool, &messages, 1000).await {
        Ok(summary) if !summary.trim().is_empty() => {
            format!(
                "📊 Laporan Mingguan Analitik — {}\n\nRINGKASAN\n{}\n\nDATA LENGKAP\n{}",
                now_str,
                summary.trim(),
                raw_data
            )
        }
        _ => format!("📊 Laporan Mingguan Analitik — {}\n\n{}", now_str, raw_data),
    }
}
