/// Database error types shared by the persistence crate.
pub mod error;
/// Creates and migrates the database schema.
pub mod init;
/// Data transfer and database model types.
pub mod models;
/// SQL-backed repositories grouped by domain.
pub mod repo;

pub use error::DbError;
pub use init::init_database;
pub use models::*;

use sk_config::DatabaseConfig;
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use sqlx::MySqlPool;
use std::time::Duration;
use tracing::info;

pub async fn create_connection_pool(config: &DatabaseConfig) -> Result<MySqlPool, DbError> {
    info!(
        "Menghubungkan ke database {}:{}...",
        config.host, config.port
    );

    // Pakai connect options, bukan URL string: password yang mengandung @ # / : % dll
    // akan merusak parsing URL `mysql://user:pass@host/db`.
    let mut options = MySqlConnectOptions::new()
        .host(&config.host)
        .port(config.port)
        .username(config.user.as_deref().unwrap_or("root"))
        .database(&config.name);
    if let Some(pass) = config.password.as_deref().filter(|p| !p.is_empty()) {
        options = options.password(pass);
    }

    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(options)
        .await?;

    info!("Koneksi database berhasil.");
    Ok(pool)
}
