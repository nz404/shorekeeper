//! Proxmox API client and cluster/resource types.

mod service;
/// Exposes Proxmox cluster and resource types.
pub mod types;

pub use service::*;
pub use types::*;
