use std::fs::{self, OpenOptions};
use std::io::{self, Read as _};
use std::path::Path;

use super::LoadError;

pub(super) const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

pub(super) fn read(path: &Path) -> Result<Vec<u8>, LoadError> {
    if !fs::metadata(path)?.is_file() {
        return Err(LoadError::NotAFile);
    }

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;

        // A FIFO substituted after the path check must not block the worker in open().
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(LoadError::NotAFile);
    }
    let length = metadata.len();
    if length == 0 {
        return Err(LoadError::EmptyFile);
    }
    if length > MAX_FILE_BYTES {
        return Err(LoadError::FileTooLarge);
    }

    let length = usize::try_from(length).map_err(|_| LoadError::ResourceLimit)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| LoadError::ResourceLimit)?;
    bytes.resize(length, 0);
    file.read_exact(&mut bytes)?;
    match file.read_exact(&mut [0]) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(bytes),
        Err(error) => Err(error.into()),
        Ok(()) => Err(io::Error::other("the file grew while it was being read").into()),
    }
}
