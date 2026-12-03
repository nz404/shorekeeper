use sqlx::MySqlPool;
use std::sync::Arc;
use tokio::sync::RwLock;

use sk_ai::client::AIService;
use sk_ai::mood::MoodState;
use sk_config::AppConfig;
use sk_infra::docker::DockerService;
use sk_infra::ping::PingChecker;
use sk_infra::proxmox::ProxmoxClient;
use sk_infra::snmp::SnmpService;
use sk_infra::ssh::SSHService;
use sk_jobs::autofix::PendingFixStore;
use sk_jobs::reporter::SharedReportSchedules;
use sk_jobs::uptime::UptimeTracker;

#[derive(Clone)]
pub struct BotState {
    pub pool: MySqlPool,
    pub config: Arc<AppConfig>,
    pub ai: Arc<AIService>,
    pub ssh: Arc<SSHService>,
    pub proxmox: Arc<ProxmoxClient>,
    pub docker: Arc<DockerService>,
    pub snmp: Arc<SnmpService>,
    pub ping: Arc<PingChecker>,
    pub fix_store: PendingFixStore,
    pub uptime: Arc<UptimeTracker>,
    pub mood_state: Arc<RwLock<MoodState>>,
    pub report_schedules: SharedReportSchedules,
}
