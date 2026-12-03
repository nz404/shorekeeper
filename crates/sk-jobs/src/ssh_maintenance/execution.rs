use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use sk_infra::ssh::{SSHService, SshConfig};
use sqlx::MySqlPool;

static RUN_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

pub async fn start_ssh_package_upgrade(
    pool: MySqlPool,
    ssh: Arc<SSHService>,
    aliases: Vec<String>,
) -> Result<String, String> {
    if RUN_IN_PROGRESS.swap(true, Ordering::SeqCst) {
        return Err("Maintenance SSH lain sedang berjalan.".to_string());
    }

    let mut seen = HashSet::new();
    let unique_aliases: Vec<String> = aliases
        .into_iter()
        .filter(|a| seen.insert(a.clone()))
        .collect();

    if unique_aliases.is_empty() || unique_aliases.len() > 20 {
        RUN_IN_PROGRESS.store(false, Ordering::SeqCst);
        return Err("Pilih antara 1 sampai 20 alias SSH.".to_string());
    }

    let run_id = uuid::Uuid::new_v4().to_string();
    for alias in &unique_aliases {
        if let Err(e) = sk_db::repo::maintenance::insert_run(&pool, &run_id, alias).await {
            RUN_IN_PROGRESS.store(false, Ordering::SeqCst);
            return Err(e.to_string());
        }
    }
    let _ = sk_db::repo::maintenance::touch_config_last_run(&pool).await;

    let run_id_clone = run_id.clone();
    tokio::spawn(async move {
        execute_ssh_package_upgrade(pool, ssh, run_id_clone, unique_aliases).await;
    });

    Ok(run_id)
}

async fn execute_ssh_package_upgrade(
    pool: MySqlPool,
    ssh: Arc<SSHService>,
    run_id: String,
    aliases: Vec<String>,
) {
    let runs = sk_db::repo::maintenance::get_runs(&pool, Some(&run_id), 50)
        .await
        .unwrap_or_default();

    for alias in aliases {
        let Some(run_row) = runs.iter().find(|r| r.alias == alias) else {
            continue;
        };
        let _ = sk_db::repo::maintenance::update_run_started(&pool, run_row.id).await;

        match sk_db::repo::alias::get_alias(&pool, &alias).await {
            Ok(Some(server)) => {
                let cfg = SshConfig::from_server_alias(&server, Some(15_000));
                match ssh.run_debian_package_upgrade(&cfg, 600_000).await {
                    Ok(res) => {
                        let _ = sk_db::repo::maintenance::update_run_finished(
                            &pool,
                            run_row.id,
                            res.ok,
                            &res.output,
                        )
                        .await;
                    }
                    Err(e) => {
                        let _ = sk_db::repo::maintenance::update_run_finished(
                            &pool,
                            run_row.id,
                            false,
                            &e.to_string(),
                        )
                        .await;
                    }
                }
            }
            Ok(None) => {
                let msg = format!("Alias SSH \"{}\" tidak ditemukan.", alias);
                let _ =
                    sk_db::repo::maintenance::update_run_finished(&pool, run_row.id, false, &msg)
                        .await;
            }
            Err(e) => {
                let _ = sk_db::repo::maintenance::update_run_finished(
                    &pool,
                    run_row.id,
                    false,
                    &e.to_string(),
                )
                .await;
            }
        }
    }

    RUN_IN_PROGRESS.store(false, Ordering::SeqCst);
}
