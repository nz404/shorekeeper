//! SSH and Proxmox monitoring metrics, reports, and scheduled jobs.

mod job;
mod metrics;
mod report;

pub use job::spawn_monitor_job;
pub use metrics::{get_server_metrics, DiskMetric, ServerMetric};
pub use report::build_full_report;
