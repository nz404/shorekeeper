//! Quick actions used by the dashboard WebSocket chat.

use crate::state::WebState;

/// Tombol aksi cepat di chat dashboard: status | proxmox | monitor | laporan | ssh.
/// Aksi troubleshoot dikirim frontend sebagai pesan chat biasa.
pub(super) async fn run_quick_action(state: &WebState, action: &str) -> String {
    match action {
        "status" => proxmox_text(state, false).await,
        "proxmox" => proxmox_text(state, true).await,
        "monitor" => {
            sk_jobs::monitor::build_full_report(&state.pool, &state.ssh, &state.config).await
        }
        "laporan" => {
            let tz: chrono_tz::Tz = state
                .config
                .timezone
                .parse()
                .unwrap_or(chrono_tz::Asia::Jakarta);
            let hour = chrono::Timelike::hour(&chrono::Utc::now().with_timezone(&tz));
            let session = if hour < 12 { "pagi" } else { "malam" };
            sk_jobs::reporter::build_daily_report(
                session,
                &state.pool,
                &state.ssh,
                &state.proxmox,
                &state.ai,
                &state.config.admin_name,
                &tz,
            )
            .await
        }
        "ssh" => match sk_db::repo::alias::get_all_aliases(&state.pool).await {
            Ok(list) if list.is_empty() => "Belum ada alias SSH.".to_string(),
            Ok(list) => {
                let mut text = format!("Alias SSH ({}):\n", list.len());
                for a in list {
                    text.push_str(&format!(
                        "• {} — {}@{}:{}\n",
                        a.alias, a.username, a.host, a.port
                    ));
                }
                text
            }
            Err(e) => format!("Gagal: {e}"),
        },
        _ => "Aksi tidak dikenal.".to_string(),
    }
}

async fn proxmox_text(state: &WebState, detail: bool) -> String {
    let clusters: Vec<sk_infra::proxmox::PveCluster> =
        sk_db::repo::proxmox::get_all_clusters(&state.pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();
    if clusters.is_empty() {
        return "Belum ada cluster Proxmox. Tambahkan lewat menu Proxmox di dashboard.".to_string();
    }

    let resources = match state.proxmox.get_resources(&clusters).await {
        Ok(r) => r,
        Err(e) => return format!("Gagal: {e}"),
    };

    let guests: Vec<_> = resources
        .iter()
        .filter(|r| matches!(r.r#type.as_deref(), Some("qemu") | Some("lxc")))
        .collect();
    let running = guests
        .iter()
        .filter(|r| r.status.as_deref() == Some("running"))
        .count();
    let mut text = format!(
        "Proxmox: {} VM/CT ({} berjalan, {} berhenti) di {} cluster\n",
        guests.len(),
        running,
        guests.len() - running,
        clusters.len()
    );
    if detail {
        for r in guests.iter().take(40) {
            let icon = if r.status.as_deref() == Some("running") {
                "UP"
            } else {
                "DOWN"
            };
            text.push_str(&format!(
                "{} {} {} {} ({}) — {}\n",
                icon,
                r.r#type.as_deref().unwrap_or("?"),
                r.vmid
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                r.name.as_deref().unwrap_or("-"),
                r.node.as_deref().unwrap_or("-"),
                r.cluster_name
            ));
        }
        if guests.len() > 40 {
            text.push_str(&format!("... dan {} lainnya\n", guests.len() - 40));
        }
    }
    text
}
