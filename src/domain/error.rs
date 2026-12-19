//! Typed domain errors.

use std::fmt::{Display, Formatter};

/// Errors that can occur while creating or configuring a core context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreError {
    /// The configured instance name violates the documented constraints.
    InvalidInstanceName,
}

impl Display for CoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInstanceName => formatter.write_str(
                "instance name must contain 1 to 64 UTF-8 bytes and no control characters",
            ),
        }
    }
}

impl std::error::Error for CoreError {}
