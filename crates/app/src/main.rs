use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::Bot;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use sk_ai::client::AIService;
use sk_ai::mood::MoodState;
use sk_config::AppConfig;
use sk_infra::docker::DockerService;
use sk_infra::ping::PingChecker;
use sk_infra::proxmox::ProxmoxClient;
use sk_infra::snmp::SnmpService;
use sk_infra::ssh::SSHService;
use sk_jobs::autofix::create_fix_store;
use sk_jobs::monitor::spawn_monitor_job;
use sk_jobs::ping_monitor::{spawn_ping_monitor_job, PingMonitorState};
use sk_jobs::reminder::spawn_reminder_job;
use sk_jobs::reporter::{spawn_reporter_job, ReportSchedules};
use sk_jobs::snmp_monitor::spawn_snmp_monitor_job;
use sk_jobs::ssh_maintenance::spawn_ssh_maintenance_job;
use sk_jobs::uptime::UptimeTracker;
use sk_telegram::{start_bot, BotState};
use sk_web::{start_web_server, WebState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Arc::new(AppConfig::load_from_env()?);
    let pool = sk_db::create_connection_pool(&config.database).await?;
    sk_db::init_database(&pool).await?;

    let _ =
        sk_db::repo::telegram::ensure_alert_subscription(&pool, &config.telegram.primary_chat_id)
            .await;
    let _ =
        sk_db::repo::telegram::import_legacy_users(&pool, &config.telegram.allowed_user_ids).await;

    let ai = Arc::new(AIService::new(config.clone()));
    let ssh = Arc::new(SSHService::new(Some(pool.clone())));
    let proxmox = Arc::new(ProxmoxClient::new(&config.proxmox));
    let docker = Arc::new(DockerService);
    let snmp = Arc::new(SnmpService::new());
    let ping = Arc::new(PingChecker::new());
    let uptime = Arc::new(UptimeTracker::new());
    let fix_store = create_fix_store();
    let mood_state = Arc::new(RwLock::new(MoodState::default()));
    let report_schedules = Arc::new(RwLock::new(ReportSchedules::default()));
    let ping_state = PingMonitorState::new();

    let bot = Bot::new(&config.telegram.token);
    let cancel = CancellationToken::new();
    let tz: chrono_tz::Tz = config.timezone.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    let primary_chat_id_i64: i64 = config.telegram.primary_chat_id.parse().unwrap_or(0);

    // Start background jobs
    spawn_monitor_job(
        bot.clone(),
        pool.clone(),
        config.clone(),
        ssh.clone(),
        proxmox.clone(),
        ai.clone(),
        uptime.clone(),
        fix_store.clone(),
        mood_state.clone(),
        cancel.clone(),
    );

    spawn_snmp_monitor_job(
        bot.clone(),
        pool.clone(),
        config.telegram.alert_chat_ids.clone(),
        config.monitoring.enable_snmp,
        snmp.clone(),
        cancel.clone(),
    );

    spawn_reporter_job(
        bot.clone(),
        pool.clone(),
        config.telegram.primary_chat_id.clone(),
        report_schedules.clone(),
        ssh.clone(),
        proxmox.clone(),
        ai.clone(),
        uptime.clone(),
        config.admin_name.clone(),
        tz,
        cancel.clone(),
    );

    spawn_ping_monitor_job(
        bot.clone(),
        pool.clone(),
        config.telegram.alert_chat_ids.clone(),
        ping.clone(),
        ping_state,
        ai.clone(),
        config.admin_name.clone(),
        cancel.clone(),
    );

    spawn_ssh_maintenance_job(
        bot.clone(),
        pool.clone(),
        primary_chat_id_i64,
        ssh.clone(),
        tz,
        cancel.clone(),
    );

    spawn_reminder_job(
        bot.clone(),
        pool.clone(),
        primary_chat_id_i64,
        tz,
        cancel.clone(),
    );

    // Start Telegram Bot
    let bot_state = BotState {
        pool: pool.clone(),
        config: config.clone(),
        ai: ai.clone(),
        ssh: ssh.clone(),
        proxmox: proxmox.clone(),
        docker: docker.clone(),
        snmp: snmp.clone(),
        ping: ping.clone(),
        fix_store,
        uptime: uptime.clone(),
        mood_state: mood_state.clone(),
        report_schedules: report_schedules.clone(),
    };

    tokio::spawn(async move {
        start_bot(bot, bot_state).await;
    });

    // Start Web Server
    let web_state = WebState {
        pool,
        config,
        ai,
        ssh,
        proxmox,
        docker,
        snmp,
        ping,
        uptime,
        mood_state,
        report_schedules,
        sessions: Arc::new(RwLock::new(HashMap::new())),
    };

    let web_handle = tokio::spawn(async move {
        if let Err(e) = start_web_server(web_state).await {
            error!("Web server error: {}", e);
        }
    });

    info!("SK Aktif & Modular! 🚀");

    tokio::signal::ctrl_c().await?;
    info!("Menerima sinyal shutdown, menghentikan Shorekeeper...");
    cancel.cancel();
    web_handle.abort();

    Ok(())
}
