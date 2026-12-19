//! Domain configuration, errors, and value types.

mod config;
mod error;
mod health;

pub use config::CoreConfig;
pub use error::CoreError;
pub use health::{HealthReport, HealthStatus};
