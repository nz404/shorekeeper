//! SSH package maintenance configuration, execution, and scheduled jobs.

mod config;
mod execution;
mod job;

pub use config::{get_ssh_maintenance_config, save_ssh_maintenance_config, MaintenanceConfigDto};
pub use execution::start_ssh_package_upgrade;
pub use job::spawn_ssh_maintenance_job;
