#![doc = include_str!("../docs/targets/program.md")]
#![cfg(unix)]

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

fn tray(folder: &Path, args: &[&str]) -> io::Result<Option<i32>> {
    let fakes = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let paths = std::iter::once(fakes.into()).chain(std::env::split_paths(&path));
    let done = Command::new(env!("CARGO_BIN_EXE_hash-gordon-tray"))
        .current_dir(folder)
        .env("PATH", std::env::join_paths(paths).map_err(io::Error::other)?)
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
        .args(args)
        .output()?;
    Ok(done.status.code())
}

#[test]
fn without_a_desktop_it_still_watches() {
    let folder = tempfile::tempdir().expect("a folder");
    fs::create_dir(folder.path().join("in")).expect("made");
    fs::write(folder.path().join("in/app"), "abc").expect("written");
    // WHY: online checking is on unless turned off, and a test must not call real servers
    fs::write(folder.path().join("settings.json"), "{\"online\":false}").expect("chosen");
    let args = ["--folder", "in", "--history", "history.tsv"];
    let args = [&args[..], &["--once", "--settle", "0", "--interval", "0"]].concat();
    assert_eq!(tray(folder.path(), &args).expect("run"), Some(0));
    let log = fs::read_to_string(folder.path().join("watch.tsv")).expect("a log");
    assert!(log.contains("UNVERIFIED"), "{log}");
    let alerts = fs::read_to_string(folder.path().join("alerts")).expect("told");
    assert!(alerts.contains("no taskbar icon"), "{alerts}");
}

#[test]
fn what_stops_it_from_starting_is_told_to_the_desktop() {
    let folder = tempfile::tempdir().expect("a folder");
    assert_eq!(tray(folder.path(), &["--frob", "1"]).expect("run"), Some(3));
    let alerts = fs::read_to_string(folder.path().join("alerts")).expect("told");
    assert!(alerts.contains("unknown option"), "{alerts}");
}
