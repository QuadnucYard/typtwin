//! Publish the verified source without modifying its line endings.

use std::{
    io::{self, Write},
    path::Path,
};

use tempfile::NamedTempFile;

use crate::diagnostic::Failure;

/// Publish a verified fragment to stdout or a fresh destination. Stage the
/// complete file beside its destination so failed writes leave no partial
/// translation at the selected path.
pub(crate) fn write(destination: Option<&Path>, bytes: &[u8]) -> Result<(), Failure> {
    let Some(path) = destination.filter(|path| *path != Path::new("-")) else {
        return stdout(bytes);
    };
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fail = |error| Failure::io(path, error);
    let mut staged = NamedTempFile::new_in(parent).map_err(fail)?;
    staged.write_all(bytes).map_err(fail)?;
    staged.flush().map_err(fail)?;
    // A separate existence check would allow another writer to claim the
    // name between checking and publishing. Refuse existing links too.
    staged
        .persist_noclobber(path)
        .map_err(|err| fail(err.error))?;
    Ok(())
}

/// Flush explicitly so a failed final write affects the exit status.
fn stdout(bytes: &[u8]) -> Result<(), Failure> {
    let mut stream = io::stdout().lock();
    stream
        .write_all(bytes)
        .and_then(|()| stream.flush())
        .map_err(|error| Failure::io(Path::new("<stdout>"), error))
}
