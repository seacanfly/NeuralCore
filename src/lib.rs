//! NeuralCore public library entry point.
//!
//! M01 establishes an engineering baseline only. No neural simulation,
//! graph processing, learning algorithm, or hot-swap runtime is implemented.

#![forbid(unsafe_code)]

pub mod adapters;
pub mod contracts;
pub mod domain;
pub mod runtime;

/// Version of the NeuralCore package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
