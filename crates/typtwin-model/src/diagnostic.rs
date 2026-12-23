//! Located errors and warnings tied to the authored source.

use crate::Span;

/// Whether a diagnostic prevents translation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// No verified output can be returned.
    Error,
    /// A successful translation includes a normalization or an explicit omission.
    Warning,
}

/// A machine-readable diagnostic with instructions for the author.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    /// Stable classification for callers.
    pub code: &'static str,
    /// Impact on the result.
    pub severity: Severity,
    /// Location in the authored input, including for failures on readback.
    pub primary: Span,
    /// Source path relative to its project root. Standalone and manifest
    /// diagnostics refer directly to the buffer supplied by the caller.
    pub path: Option<Box<str>>,
    /// Earlier declaration when a name collides.
    pub related: Option<Box<Related>>,
    /// Short explanation for display.
    pub message: &'static str,
    /// Suggested corrective action.
    pub help: &'static str,
}

/// A declaration related to a diagnostic in the same or an imported file.
#[derive(Clone, Debug)]
pub struct Related {
    /// Location in its own input snapshot.
    pub span: Span,
    /// Root-relative file path when different from the primary input.
    pub path: Option<String>,
}

impl Span {
    /// Report an unsupported construct without including the input in the message.
    pub fn unsupported(&self) -> Diagnostic {
        self.error(
            "E_UNSUPPORTED",
            "unsupported syntax",
            "use supported document markup",
        )
    }

    /// Attach a blocking error to this input location.
    pub fn error(
        &self,
        code: &'static str,
        message: &'static str,
        help: &'static str,
    ) -> Diagnostic {
        Diagnostic {
            severity: Severity::Error,
            code,
            primary: self.clone(),
            path: None,
            related: None,
            message,
            help,
        }
    }
}
