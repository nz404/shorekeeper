//! HTTP and ICMP reachability checks and result types.

mod service;
/// Exposes ping result and error types.
pub mod types;

pub use service::*;
pub use types::*;
