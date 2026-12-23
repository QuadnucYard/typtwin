//! Command-line grammar. Only this module needs CLI-specific language values.

use std::path::PathBuf;

use clap::{Args, Parser, ValueEnum};
use typtwin::Language;

/// Operations available from the typtwin executable.
#[derive(Parser)]
#[command(name = "typtwin", version, about = env!("CARGO_PKG_DESCRIPTION"))]
pub(crate) enum Cli {
    /// Convert an editable fragment between Typst and LaTeX.
    Convert(Convert),
}

/// Select a source independently of the destination.
#[derive(Args)]
pub(crate) struct Convert {
    /// Read a UTF-8 file, or use stdin if omitted or set to "-".
    pub file: Option<PathBuf>,
    /// Select the source language. Required for stdin and unknown extensions.
    #[arg(long, value_enum)]
    pub from: Option<Source>,
    /// Write a new file. Omit this option or use "-" for stdout.
    #[arg(short, long, visible_alias = "out", value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Handle bounded unsupported content. Dropping content produces warnings.
    #[arg(long, value_enum, default_value = "error")]
    pub unsupported: Unsupported,
}

/// The caller must explicitly opt into a lossy translation.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Unsupported {
    /// Reject unsupported input without releasing any translated bytes.
    Error,
    /// Omit complete unsupported constructs and report each loss.
    Drop,
}

/// Accepted spellings of the source language on the command line.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Source {
    /// Read Typst.
    Typst,
    /// Read LaTeX.
    Latex,
}

impl From<Source> for Language {
    fn from(value: Source) -> Self {
        match value {
            Source::Typst => Self::Typst,
            Source::Latex => Self::Latex,
        }
    }
}
