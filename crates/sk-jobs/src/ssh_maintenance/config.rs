use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceConfigDto {
    pub enabled: bool,
    pub aliases: Vec<String>,
    pub interval_days: i32,
    pub last_run_at: Option<i64>,
}

pub async fn get_ssh_maintenance_config(pool: &MySqlPool) -> Result<MaintenanceConfigDto, String> {
    let row = sk_db::repo::maintenance::get_config(pool)
        .await
        .map_err(|e| e.to_string())?;

    let Some(cfg) = row else {
        return Ok(MaintenanceConfigDto {
            enabled: false,
            aliases: vec![],
            interval_days: 7,
            last_run_at: None,
        });
    };

    let aliases: Vec<String> = serde_json::from_str(&cfg.selected_aliases)
        .map_err(|_| "Konfigurasi maintenance SSH tidak dapat dibaca.".to_string())?;

    let interval_days = if (1..=365).contains(&cfg.interval_days) {
        cfg.interval_days
    } else {
        7
    };

    Ok(MaintenanceConfigDto {
        enabled: cfg.enabled != 0,
        aliases,
        interval_days,
        last_run_at: cfg.last_run_at.map(|dt| dt.and_utc().timestamp_millis()),
    })
}

pub async fn save_ssh_maintenance_config(
    pool: &MySqlPool,
    config: &MaintenanceConfigDto,
) -> Result<(), String> {
    if !(1..=365).contains(&config.interval_days) {
        return Err("Interval maintenance harus antara 1 sampai 365 hari.".to_string());
    }
    if config.aliases.len() > 20 || config.aliases.iter().any(|a| a.is_empty() || a.len() > 100) {
        return Err("Maintenance hanya mendukung maksimal 20 alias SSH yang valid.".to_string());
    }
    if config.enabled && config.aliases.is_empty() {
        return Err("Pilih minimal satu alias sebelum mengaktifkan jadwal.".to_string());
    }

    let aliases_json = serde_json::to_string(&config.aliases).map_err(|e| e.to_string())?;
    sk_db::repo::maintenance::save_config(pool, config.enabled, &aliases_json, config.interval_days)
        .await
        .map_err(|e| e.to_string())
}
