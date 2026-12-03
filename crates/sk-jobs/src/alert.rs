use sk_db::repo::telegram as tg_repo;
use sqlx::MySqlPool;
use std::collections::{HashMap, HashSet};
use teloxide::prelude::*;
use teloxide::types::{ChatId, ParseMode};
use tracing::error;

#[derive(Debug, Clone)]
pub struct AlertDestination {
    pub chat_id: String,
    pub enabled: bool,
    pub configured_in_env: bool,
    pub title: Option<String>,
}

pub async fn get_alert_destination_settings(
    pool: &MySqlPool,
    alert_chat_ids: &[String],
) -> Result<Vec<AlertDestination>, Box<dyn std::error::Error + Send + Sync>> {
    let rows = tg_repo::get_alert_subscribers_raw(pool).await?;
    let groups = tg_repo::get_groups(pool).await?;

    let configured: HashSet<String> = alert_chat_ids.iter().cloned().collect();
    let overrides: HashMap<String, bool> = rows.into_iter().map(|(id, en)| (id, en != 0)).collect();

    let mut active_groups = HashMap::new();
    let mut inactive_group_ids = HashSet::new();

    for g in groups {
        if g.active != 0 {
            active_groups.insert(g.chat_id.clone(), g);
        } else {
            inactive_group_ids.insert(g.chat_id);
        }
    }

    let mut all_ids = HashSet::new();
    all_ids.extend(configured.clone());
    all_ids.extend(overrides.keys().cloned());
    all_ids.extend(active_groups.keys().cloned());

    let destinations = all_ids
        .into_iter()
        .filter(|id| !inactive_group_ids.contains(id))
        .map(|id| {
            let enabled = overrides
                .get(&id)
                .copied()
                .unwrap_or_else(|| configured.contains(&id));
            let title = active_groups.get(&id).map(|g| g.title.clone());
            AlertDestination {
                chat_id: id.clone(),
                enabled,
                configured_in_env: configured.contains(&id),
                title,
            }
        })
        .collect();

    Ok(destinations)
}

pub async fn get_alert_subscribers(
    pool: &MySqlPool,
    alert_chat_ids: &[String],
) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
    let destinations = get_alert_destination_settings(pool, alert_chat_ids).await?;
    Ok(destinations
        .into_iter()
        .filter(|d| d.enabled)
        .map(|d| d.chat_id)
        .collect())
}

pub async fn send_alert_to_subscribers(
    bot: &Bot,
    pool: &MySqlPool,
    alert_chat_ids: &[String],
    message: &str,
    parse_mode: Option<ParseMode>,
) {
    let subscribers = match get_alert_subscribers(pool, alert_chat_ids).await {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to get alert subscribers: {}", e);
            return;
        }
    };

    for chat_id_str in subscribers {
        if let Ok(id) = chat_id_str.parse::<i64>() {
            let mut req = bot.send_message(ChatId(id), message);
            if let Some(pm) = parse_mode {
                req = req.parse_mode(pm);
            }
            if let Err(e) = req.await {
                error!(
                    "Gagal mengirim alert ke Telegram chat {}: {}",
                    chat_id_str, e
                );
            }
        }
    }
}
