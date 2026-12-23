//! Read selected source bytes without replacing malformed UTF-8.

use std::{fs::File, io::Read, path::Path};

use crate::diagnostic::Failure;

/// Keep the original input name for both read errors and diagnostics.
pub(crate) fn file(path: &Path) -> Result<String, Failure> {
    let file = File::open(path).map_err(|err| Failure::io(path, err))?;
    read(path, file)
}

/// Decode the complete buffer before parsing so a broken suffix blocks output.
pub(crate) fn read(path: &Path, mut stream: impl Read) -> Result<String, Failure> {
    let mut bytes = Vec::new();
    stream
        .read_to_end(&mut bytes)
        .map_err(|err| Failure::io(path, err))?;
    String::from_utf8(bytes).map_err(|error| {
        let end = error.utf8_error().valid_up_to();
        let prefix = str::from_utf8(&error.as_bytes()[..end]).expect("valid UTF-8 prefix");
        Failure::encoding(path, prefix)
    })
}
