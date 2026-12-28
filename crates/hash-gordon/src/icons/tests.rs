use std::ffi::OsString;
use std::path::Path;

use super::{changed, windows_icons};

fn home(folder: &Path) -> impl Fn(&str) -> Option<OsString> + '_ {
    |name| matches!(name, "HOME" | "LOCALAPPDATA").then(|| folder.as_os_str().to_owned())
}

#[test]
fn linux_gets_a_type_and_an_icon_for_each_mark_and_gives_them_up() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let data = folder.path().join(".local/share");
    let icon = data.join("icons/hicolor/scalable/mimetypes/application-x-hash-gordon-failed.svg");
    let package = data.join("mime/packages/hash-gordon.xml");
    changed((false, &env), true).expect("installed");
    assert!(icon.is_file() && package.is_file());
    let said = changed((false, &env), false).expect("removed");
    assert!(said.contains("removed") && !icon.exists() && !package.exists(), "{said}");
    assert!(changed((false, &|_| None), true).is_err(), "no home");
}

#[test]
fn windows_gets_icon_files_and_associations() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let (good, bad) = (Path::new("/bin/true"), Path::new("/bin/false"));
    let icon = folder.path().join("hash-gordon/icons/verified.ico");
    windows_icons(&env, good, true).expect("installed");
    assert!(icon.is_file());
    assert!(windows_icons(&env, bad, true).is_err(), "refused");
    windows_icons(&env, bad, false).expect("removing keys that are not there is no error");
    assert!(!icon.exists());
}

#[test]
fn removing_deletes_both_keys_of_every_mark() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let reg = folder.path().join("reg");
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/programs/reg");
    std::os::unix::fs::symlink(fake, &reg).expect("linked");
    windows_icons(&env, &reg, false).expect("removed");
    let said = std::fs::read_to_string(folder.path().join("reg.ran")).expect("run");
    assert_eq!(said.lines().filter(|line| line.starts_with("delete HKCU")).count(), 8, "{said}");
}
