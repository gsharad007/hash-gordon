use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::zone_stream;

const ADDRESS: &str = "https://example.org/a";

fn download() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("a");
    fs::write(&file, "x").expect("written");
    (folder, file)
}

// WHY: NTFS takes this name as a stream of the file, and elsewhere it is a file of its own
fn zoned(file: &Path) {
    let zone = format!("[ZoneTransfer]\r\nZoneId=3\r\nHostUrl={ADDRESS}\r\n");
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    fs::write(stream, zone).expect("marked");
}

#[test]
fn the_mark_windows_puts_on_a_download_is_read() {
    let (_folder, file) = download();
    assert_eq!(zone_stream(&file), None);
    zoned(&file);
    assert_eq!(zone_stream(&file).as_deref(), Some(ADDRESS));
}

#[cfg(unix)]
#[test]
fn the_attribute_is_read_where_the_system_has_them() {
    let (_folder, file) = download();
    assert_eq!(super::attribute(&file), None);
    xattr::set(&file, "user.xdg.origin.url", ADDRESS.as_bytes()).expect("marked");
    assert_eq!(super::attribute(&file).as_deref(), Some(ADDRESS));
    xattr::set(&file, "user.xdg.origin.url", b"file:///etc/passwd").expect("marked");
    assert_eq!(super::attribute(&file), None, "not from the web");
}
