use std::fs;
use std::path::Path;

use hash_gordon_core::zone_address;

// WHY: browsers leave this mark on a download, as a named stream on NTFS and an attribute elsewhere
pub(crate) fn of(file: &Path) -> Option<String> {
    if cfg!(windows) { zone_stream(file) } else { attribute(file) }
}

fn zone_stream(file: &Path) -> Option<String> {
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    let zone = fs::read_to_string(stream).ok()?;
    zone_address(&zone).map(str::to_owned)
}

fn attribute(file: &Path) -> Option<String> {
    #[cfg(unix)]
    let value = xattr::get(file, "user.xdg.origin.url").ok().flatten();
    #[cfg(not(unix))]
    let value = file.to_str().and(None::<Vec<u8>>);
    String::from_utf8(value?).ok().filter(|address| hash_gordon_core::web_address(address))
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
