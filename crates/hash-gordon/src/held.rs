use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::Path;

pub(crate) const LARGEST_GIVEN: u64 = 16 << 20;
pub(crate) const LARGEST_KEPT: u64 = 64 << 20;
pub(crate) const LARGEST_LIST: u64 = 1 << 20;

pub(crate) fn bytes(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let mut all = Vec::new();
    File::open(path)?.take(most + 1).read_to_end(&mut all)?;
    let fits = u64::try_from(all.len()).is_ok_and(|size| size <= most);
    let larger = || io::Error::new(io::ErrorKind::FileTooLarge, format!("over {most} bytes"));
    fits.then_some(all).ok_or_else(larger)
}

pub(crate) fn text(path: &Path, most: u64) -> io::Result<String> {
    let all = bytes(path, most)?;
    String::from_utf8(all).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

// WHY: a pipe or a device beside a download would keep its reader waiting for ever
pub(crate) fn beside(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    bytes(path, LARGEST_LIST)
}
