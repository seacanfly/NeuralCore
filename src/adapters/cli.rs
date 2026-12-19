//! Command-line adapter for the M01 engineering smoke operation.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use crate::contracts::HealthCheck;
use crate::domain::CoreConfig;
use crate::runtime::NeuralCore;

/// Exit status used for invalid CLI syntax or configuration.
pub const USAGE_EXIT_CODE: u8 = 2;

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
        let _ = writeln!(errors, "usage: neuralcore health [instance-name]");
        return USAGE_EXIT_CODE;
    };

    if command != "health" {
        let _ = writeln!(
            errors,
            "unsupported command; usage: neuralcore health [instance-name]"
        );
        return USAGE_EXIT_CODE;
    }

    let instance_name = arguments
        .next()
        .unwrap_or_else(|| OsString::from("default"));

    if arguments.next().is_some() {
        let _ = writeln!(
            errors,
            "too many arguments; usage: neuralcore health [instance-name]"
        );
        return USAGE_EXIT_CODE;
    }

    let Ok(instance_name) = instance_name.into_string() else {
        let _ = writeln!(errors, "instance name must be valid UTF-8");
        return USAGE_EXIT_CODE;
    };

    let config = match CoreConfig::new(instance_name) {
        Ok(config) => config,
        Err(error) => {
            let _ = writeln!(errors, "{error}");
            return USAGE_EXIT_CODE;
        }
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
        return ExitCode::FAILURE.to_string().parse::<u8>().unwrap_or(1);
    }

    0
}
