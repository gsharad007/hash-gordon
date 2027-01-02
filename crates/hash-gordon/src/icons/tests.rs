use std::ffi::OsString;
use std::path::Path;

use hash_gordon_core::Platform;

use super::{app_place, changed, windows_icons};
use crate::Change;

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
    changed((Platform::Linux, &env), Change::Install).expect("installed");
    let app = data.join("icons/hicolor/scalable/apps/hash-gordon.svg");
    assert!(icon.is_file() && package.is_file() && app.is_file());
    let said = changed((Platform::Linux, &env), Change::Remove).expect("removed");
    assert!(said.contains("removed") && !icon.exists() && !package.exists(), "{said}");
    assert!(changed((Platform::Linux, &|_| None), Change::Install).is_err(), "no home");
}

#[test]
fn windows_gets_icon_files_and_associations() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let (good, bad) = (Path::new("/bin/true"), Path::new("/bin/false"));
    let icon = folder.path().join("hash-gordon/icons/verified.ico");
    let app = folder.path().join("hash-gordon/icons/hash-gordon.ico");
    windows_icons(&env, good, Change::Install).expect("installed");
    assert!(icon.is_file() && app.is_file());
    assert_eq!(app_place(&folder.path().join("hash-gordon/history.tsv")), app);
    assert!(windows_icons(&env, bad, Change::Install).is_err(), "refused");
    windows_icons(&env, bad, Change::Remove).expect("removing keys that are not there is no error");
    assert!(!icon.exists());
}

#[test]
fn removing_deletes_both_keys_of_every_mark() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let reg = folder.path().join("reg");
    let fake = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/programs/reg");
    std::os::unix::fs::symlink(fake, &reg).expect("linked");
    windows_icons(&env, &reg, Change::Remove).expect("removed");
    let said = std::fs::read_to_string(folder.path().join("reg.ran")).expect("run");
    assert_eq!(said.lines().filter(|line| line.starts_with("delete HKCU")).count(), 8, "{said}");
}

#[test]
fn what_the_taskbar_icon_shows_stays_over_an_install_and_goes_with_a_removal() {
    let folder = tempfile::tempdir().expect("a folder");
    let env = home(folder.path());
    let live =
        ["live.ico", "live.txt"].map(|name| folder.path().join("hash-gordon/icons").join(name));
    std::fs::create_dir_all(folder.path().join("hash-gordon/icons")).expect("made");
    for one in &live {
        std::fs::write(one, "x").expect("written");
    }
    windows_icons(&env, Path::new("/bin/true"), Change::Install).expect("installed");
    assert!(live.iter().all(|one| one.is_file()));
    windows_icons(&env, Path::new("/bin/true"), Change::Remove).expect("removed");
    assert!(!live.iter().any(|one| one.exists()));
}
