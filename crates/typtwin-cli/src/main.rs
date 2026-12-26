//! Start the CLI and translate command failures into process exit codes.

mod args;
mod convert;
mod diagnostic;
mod input;
mod output;
mod project;

use std::process::ExitCode;

use clap::Parser;

use crate::args::Cli;

/// Let clap handle usage errors and keep command failures on stderr.
fn main() -> ExitCode {
    let result = match Cli::parse() {
        Cli::Convert(args) => convert::run(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => error.report(),
    }
}
