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

#[cfg(not(unix))]
const fn attribute(_: &Path) -> Option<String> {
    None
}

#[cfg(unix)]
fn attribute(file: &Path) -> Option<String> {
    let value = xattr::get(file, "user.xdg.origin.url").ok().flatten()?;
    String::from_utf8(value).ok().filter(|address| hash_gordon_core::web_address(address))
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests {
    use std::fs;

    use super::{attribute, zone_stream};

    #[test]
    fn each_systems_mark_of_where_a_file_came_from_is_read() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("a");
        fs::write(&file, "x").expect("written");
        assert_eq!((attribute(&file), zone_stream(&file)), (None, None));
        let address = "https://example.org/a";
        xattr::set(&file, "user.xdg.origin.url", address.as_bytes()).expect("marked");
        assert_eq!(attribute(&file).as_deref(), Some(address));
        let zone = format!("[ZoneTransfer]\r\nZoneId=3\r\nHostUrl={address}\r\n");
        fs::write(folder.path().join("a:Zone.Identifier"), zone).expect("written");
        assert_eq!(zone_stream(&file).as_deref(), Some(address));
        xattr::set(&file, "user.xdg.origin.url", b"file:///etc/passwd").expect("marked");
        assert_eq!(attribute(&file), None, "not from the web");
    }
}
