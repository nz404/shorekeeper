//! HTTP API routes grouped by functional domain.

mod auth;
mod chat;
mod docker;
mod health;
mod infrastructure;
mod mood;
mod notes;
mod ping;
mod proxmox;
mod reminders;
mod report_schedule;
mod snmp;
mod ssh_aliases;
mod ssh_maintenance;
mod uptime;
mod util;

use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::{auth as auth_middleware, state::WebState};

pub fn api_router(state: WebState) -> Router<WebState> {
    let protected_api = Router::new()
        .route("/dashboard", get(infrastructure::dashboard_summary_handler))
        .route("/aliases", get(ssh_aliases::list_aliases_handler))
        .route(
            "/aliases/{alias}",
            delete(ssh_aliases::delete_alias_handler),
        )
        .route("/proxmox/resources", get(proxmox::pve_resources_handler))
        .route("/snmp", get(snmp::list_snmp_handler))
        .route("/ping", get(ping::list_ping_handler))
        .route(
            "/maintenance/config",
            get(ssh_maintenance::get_maintenance_config_handler),
        )
        .route(
            "/maintenance/runs",
            get(ssh_maintenance::get_maintenance_runs_handler),
        )
        .route("/chat", post(chat::web_chat_handler))
        .route("/mood", get(mood::mood_handler))
        .route("/uptime", get(uptime::uptime_summary_handler))
        .route("/uptime/{alias}", get(uptime::uptime_alias_handler))
        .route("/ssh/aliases", post(ssh_aliases::add_ssh_alias_handler))
        .route(
            "/ssh/aliases/{alias}",
            delete(ssh_aliases::delete_ssh_alias_handler),
        )
        .route(
            "/monitoring/ping",
            get(ping::ping_dashboard_handler).post(ping::add_ping_handler),
        )
        .route(
            "/monitoring/ping/{id}",
            put(ping::update_ping_handler).delete(ping::delete_ping_handler),
        )
        .route(
            "/monitoring/infrastructure",
            get(infrastructure::infrastructure_handler),
        )
        .route(
            "/monitoring/servers",
            put(infrastructure::set_monitor_server_handler),
        )
        .route(
            "/reminders",
            get(reminders::list_reminders_handler).post(reminders::add_reminder_handler),
        )
        .route(
            "/reminders/{id}",
            put(reminders::update_reminder_handler).delete(reminders::delete_reminder_handler),
        )
        .route(
            "/notes",
            get(notes::list_notes_handler).post(notes::add_note_handler),
        )
        .route(
            "/notes/{id}",
            get(notes::get_note_handler)
                .put(notes::update_note_handler)
                .delete(notes::delete_note_handler),
        )
        .route(
            "/report-schedule",
            get(report_schedule::get_report_schedule_handler)
                .post(report_schedule::set_report_schedule_handler),
        )
        .route(
            "/proxmox/clusters",
            get(proxmox::list_pve_clusters_handler).post(proxmox::add_pve_cluster_handler),
        )
        .route(
            "/proxmox/clusters/test",
            post(proxmox::test_pve_cluster_handler),
        )
        .route(
            "/proxmox/clusters/{id}",
            delete(proxmox::delete_pve_cluster_handler),
        )
        .route("/docker/servers", get(docker::docker_servers_handler))
        .route(
            "/docker/containers",
            post(docker::docker_containers_handler),
        )
        .route("/docker/action", post(docker::docker_action_handler))
        .route("/docker/logs", post(docker::docker_logs_handler))
        .route("/monitoring/snmp", post(snmp::add_snmp_handler))
        .route(
            "/monitoring/snmp/{id}",
            put(snmp::toggle_snmp_handler).delete(snmp::delete_snmp_handler),
        )
        .route(
            "/ssh-maintenance",
            get(ssh_maintenance::maintenance_overview_handler),
        )
        .route(
            "/ssh-maintenance/config",
            put(ssh_maintenance::maintenance_save_config_handler),
        )
        .route(
            "/ssh-maintenance/run",
            post(ssh_maintenance::maintenance_run_handler),
        )
        .route(
            "/ssh-maintenance/runs",
            get(ssh_maintenance::maintenance_runs_handler),
        )
        .route(
            "/ssh-maintenance/runs/{run_id}",
            get(ssh_maintenance::maintenance_run_detail_handler),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware::require_auth,
        ));

    Router::new()
        .route("/health", get(health::health_handler))
        .route("/login", post(auth::login_handler))
        .route("/logout", post(auth::logout_handler))
        .route("/verify", get(auth::verify_handler))
        .route("/auth/login", post(auth::login_handler))
        .route("/auth/logout", post(auth::logout_handler))
        .route("/auth/status", get(auth::auth_status_handler))
        .merge(protected_api)
}
