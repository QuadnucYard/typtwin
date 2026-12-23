//! Publish the verified source without modifying its line endings.

use std::{
    io::{self, Write},
    path::Path,
};

use crate::diagnostic::Failure;

/// Flush explicitly so a failed final write affects the exit status.
pub(crate) fn stdout(bytes: &[u8]) -> Result<(), Failure> {
    let mut stream = io::stdout().lock();
    stream
        .write_all(bytes)
        .and_then(|()| stream.flush())
        .map_err(|error| Failure::io(Path::new("<stdout>"), error))
}
