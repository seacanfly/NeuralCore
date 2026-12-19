//! Health capability contract.

use crate::domain::HealthReport;

/// A component that can report its readiness without exposing implementation
/// details to its caller.
pub trait HealthCheck {
    /// Return a snapshot of the component's current health.
    fn health(&self) -> HealthReport;
}
