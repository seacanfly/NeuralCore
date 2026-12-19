//! Command-line adapter for the M01 engineering smoke operation.

use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::io::Write;

use crate::contracts::HealthCheck;
use crate::domain::CoreConfig;
use crate::runtime::NeuralCore;

/// Exit status used for invalid CLI syntax or configuration.
pub const USAGE_EXIT_CODE: u8 = 2;

/// Write a diagnostic and return the documented usage/error exit status.
///
/// If the diagnostic itself cannot be written, return the generic I/O failure
/// status instead.
fn write_cli_error<E, M>(errors: &mut E, message: M) -> u8
where
    E: Write,
    M: Display,
{
    if writeln!(errors, "{message}").is_ok() {
        USAGE_EXIT_CODE
    } else {
        1
    }
}

/// Execute the CLI with injectable arguments and output streams.
///
/// The CLI is a thin adapter: all context creation and health behavior are
/// implemented by the library API.
pub fn run<I, W, E>(arguments: I, output: &mut W, errors: &mut E) -> u8
where
    I: IntoIterator<Item = OsString>,
    W: Write,
    E: Write,
{
    let mut arguments = arguments.into_iter();
    let Some(command) = arguments.next() else {
        return write_cli_error(errors, "usage: neuralcore health [instance-name]");
    };

    if command.as_os_str() != OsStr::new("health") {
        return write_cli_error(
            errors,
            "unsupported command; usage: neuralcore health [instance-name]",
        );
    }

    let instance_name = arguments
        .next()
        .unwrap_or_else(|| OsString::from("default"));

    if arguments.next().is_some() {
        return write_cli_error(
            errors,
            "too many arguments; usage: neuralcore health [instance-name]",
        );
    }

    let Ok(instance_name) = instance_name.into_string() else {
        return write_cli_error(errors, "instance name must be valid UTF-8");
    };

    let config = match CoreConfig::new(instance_name) {
        Ok(config) => config,
        Err(error) => return write_cli_error(errors, error),
    };

    let core = NeuralCore::new(config);
    let report = core.health();

    if writeln!(
        output,
        "status={} instance={} version={}",
        report.status.as_str(),
        report.instance_name,
        report.version
    )
    .is_err()
    {
        return 1;
    }

    0
}
