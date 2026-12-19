//! Health report domain values.

/// Readiness state for the M01 library context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthStatus {
    /// The context initialized and can answer the baseline health operation.
    Ready,
}

impl HealthStatus {
    /// Return a stable lowercase representation for CLI output and tooling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
        }
    }
}

/// Observable health information returned by a core context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthReport {
    /// Current readiness state.
    pub status: HealthStatus,
    /// User-configured context name.
    pub instance_name: String,
    /// Semantic package version.
    pub version: &'static str,
}
