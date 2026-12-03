/// Generates traffic charts from time-series datapoints.
pub mod traffic_chart;

pub use traffic_chart::{generate_traffic_chart, ChartError, TrafficDataPoint};
