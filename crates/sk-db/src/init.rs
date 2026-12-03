//! Database schema initialization and idempotent migrations.

use crate::error::DbError;
use sqlx::MySqlPool;
use tracing::info;

const TABLES: [(&str, &str); 21] = [
    (
        "telegram_authorized_users",
        include_str!("sql/telegram_authorized_users.sql"),
    ),
    (
        "alert_subscribers",
        include_str!("sql/alert_subscribers.sql"),
    ),
    (
        "report_subscribers",
        include_str!("sql/report_subscribers.sql"),
    ),
    ("telegram_groups", include_str!("sql/telegram_groups.sql")),
    ("chat_history", include_str!("sql/chat_history.sql")),
    ("server_aliases", include_str!("sql/server_aliases.sql")),
    ("monitor_servers", include_str!("sql/monitor_servers.sql")),
    ("reminders", include_str!("sql/reminders.sql")),
    ("ping_targets", include_str!("sql/ping_targets.sql")),
    ("ping_status", include_str!("sql/ping_status.sql")),
    ("uptime_events", include_str!("sql/uptime_events.sql")),
    ("settings", include_str!("sql/settings.sql")),
    (
        "ssh_maintenance_config",
        include_str!("sql/ssh_maintenance_config.sql"),
    ),
    (
        "ssh_maintenance_runs",
        include_str!("sql/ssh_maintenance_runs.sql"),
    ),
    ("proxmox_clusters", include_str!("sql/proxmox_clusters.sql")),
    ("notes", include_str!("sql/notes.sql")),
    ("mikrotik_devices", include_str!("sql/mikrotik_devices.sql")),
    ("mikrotik_stats", include_str!("sql/mikrotik_stats.sql")),
    ("snmp_devices", include_str!("sql/snmp_devices.sql")),
    ("ssh_host_keys", include_str!("sql/ssh_host_keys.sql")),
    ("ssh_audit_logs", include_str!("sql/ssh_audit_logs.sql")),
];

const COLUMN_EXISTS_SQL: &str = include_str!("sql/migration_column_exists.sql");

pub async fn init_database(pool: &MySqlPool) -> Result<(), DbError> {
    for (name, sql) in TABLES {
        sqlx::query(sql).execute(pool).await?;
        info!("Tabel '{name}' siap.");
    }

    // Cek information_schema agar migrasi idempoten berjalan di MySQL maupun MariaDB.
    let migrations: [(&str, &str, &str); 8] = [
        (
            "snmp_devices",
            "monitor_enabled",
            "TINYINT(1) NOT NULL DEFAULT 1",
        ),
        (
            "mikrotik_devices",
            "rx_rate",
            "VARCHAR(50) DEFAULT '0bps' AFTER status",
        ),
        (
            "mikrotik_devices",
            "tx_rate",
            "VARCHAR(50) DEFAULT '0bps' AFTER rx_rate",
        ),
        ("proxmox_clusters", "secret", "VARCHAR(500) NOT NULL"),
        (
            "proxmox_clusters",
            "token_id",
            "VARCHAR(100) NOT NULL DEFAULT 'shorekeeper'",
        ),
        (
            "proxmox_clusters",
            "token_secret",
            "VARCHAR(500) NOT NULL DEFAULT ''",
        ),
        (
            "ssh_maintenance_config",
            "interval_days",
            "INT NOT NULL DEFAULT 7",
        ),
        (
            "ssh_maintenance_config",
            "last_run_at",
            "DATETIME DEFAULT NULL",
        ),
    ];

    for (table, column, definition) in migrations {
        let exists: (i64,) = sqlx::query_as(COLUMN_EXISTS_SQL)
            .bind(table)
            .bind(column)
            .fetch_one(pool)
            .await?;

        if exists.0 == 0 {
            let ddl = format!("ALTER TABLE `{table}` ADD COLUMN `{column}` {definition}");
            match sqlx::query(&ddl).execute(pool).await {
                Ok(_) => info!("Migrasi: kolom {table}.{column} ditambahkan."),
                Err(e) => tracing::warn!("Migrasi kolom {table}.{column} gagal: {e}"),
            }
        }
    }

    let _ = sqlx::query(include_str!("sql/init_maintenance_config.sql"))
        .execute(pool)
        .await;
    let _ = sqlx::query(include_str!("sql/init_proxmox_token_secret.sql"))
        .execute(pool)
        .await;
    let _ = sqlx::query(include_str!("sql/init_proxmox_secret.sql"))
        .execute(pool)
        .await;

    info!("🛡️ Database Shorekeeper siap!");
    Ok(())
}
