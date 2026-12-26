//! Read selected source bytes without replacing malformed UTF-8.

use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use crate::diagnostic::Failure;

/// Open a standalone document or manifest under the name given by the user.
pub(crate) fn file(path: &Path) -> Result<String, Failure> {
    let file = File::open(path).map_err(|err| Failure::io(path, err))?;
    read(path, file)
}

/// Decode a complete input before parsing. Project readers pass the already
/// opened handle so the alias check uses the same file as this read.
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

/// Inspect the descriptor without consuming input. A null device in a
/// noninteractive process is distinct from a real pipe, even an empty pipe.
#[cfg(unix)]
pub(crate) fn redirected() -> Result<bool, Failure> {
    use std::os::{fd::AsFd, unix::fs::FileTypeExt};

    let metadata = io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .and_then(|fd| File::from(fd).metadata())
        .map_err(|err| Failure::io(Path::new("<stdin>"), err))?;
    let kind = metadata.file_type();
    Ok(kind.is_fifo() || kind.is_socket() || kind.is_file())
}

/// On other platforms check for available redirected content without losing
/// the first bytes. A console or a null handle selects the default manifest.
#[cfg(not(unix))]
pub(crate) fn redirected() -> Result<bool, Failure> {
    use std::io::{BufRead, IsTerminal};
    let mut stream = io::stdin().lock();
    if stream.is_terminal() {
        return Ok(false);
    }
    stream
        .fill_buf()
        .map(|bytes| !bytes.is_empty())
        .map_err(|err| Failure::io(Path::new("<stdin>"), err))
}
