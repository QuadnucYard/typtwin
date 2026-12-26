//! Command-line grammar. Only this module needs CLI-specific language values.

use std::path::PathBuf;

use clap::{Args, Parser, ValueEnum};
use typtwin::{Language, TypstFractionStyle};

/// Operations available from the typtwin executable.
#[derive(Parser)]
#[command(name = "typtwin", version, about = env!("CARGO_PKG_DESCRIPTION"))]
pub(crate) enum Cli {
    /// Translate a fragment, preview a project or export a fresh tree.
    Convert(Convert),
}

/// Select a source independently of the destination.
#[derive(Args)]
pub(crate) struct Convert {
    /// Read a UTF-8 file or use "-" for standard input.
    pub file: Option<PathBuf>,
    /// Select the source language. Required for stdin and unknown extensions.
    #[arg(long, value_enum)]
    pub from: Option<Source>,
    /// Select project files using a manifest. Omit --output to preview.
    #[arg(long, value_name="MANIFEST", requires="from", conflicts_with_all=["file","latex_compat","unsupported","typst_fraction_style"])]
    pub config: Option<PathBuf>,
    /// Write a new file or export a project to a fresh directory. Use "-" for stdout.
    #[arg(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,
    /// Prefer a project export over piped input when a default manifest exists.
    #[arg(long, value_name = "PATH", conflicts_with = "output")]
    pub out: Option<PathBuf>,
    /// Use template commands for absolute values, norms, floors, ceilings and rounding.
    #[arg(long)]
    pub latex_compat: bool,
    /// Choose the notation for each generated Typst fraction.
    #[arg(
        long,
        visible_alias = "fraction-style",
        value_enum,
        default_value = "auto"
    )]
    pub typst_fraction_style: FractionStyle,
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

/// Command-line values corresponding to the library's fraction policy.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum FractionStyle {
    /// Decide from the structure of the operands.
    Auto,
    /// Use frac calls throughout.
    Frac,
    /// Use slashes with grouping as needed.
    Slash,
}

impl From<FractionStyle> for TypstFractionStyle {
    fn from(style: FractionStyle) -> Self {
        match style {
            FractionStyle::Auto => Self::Auto,
            FractionStyle::Frac => Self::Frac,
            FractionStyle::Slash => Self::Slash,
        }
    }
}
