use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

use cucumber::{given, then, when};

use super::Desk;

fn downloaded(name: String) -> String {
    [String::from("downloads"), name].join("/")
}

#[given(expr = "a download {word} holding {string}")]
fn a_download(desk: &mut Desk, name: String, text: String) {
    desk.put(downloaded(name), text.into_bytes());
}

#[given(expr = "a download list naming {word} as holding {string}")]
fn a_download_list(desk: &mut Desk, name: String, text: String) {
    let mut hasher = hash_gordon_core::Hasher::default();
    hasher.update(&text.into_bytes());
    let value = hasher.finish().hex(hash_gordon_core::Algorithm::Sha256);
    let line = [value, name].join("  ");
    desk.put(downloaded("SHA256SUMS".to_owned()), line.into_bytes());
}

#[given("the folder is scanned")]
#[when("the folder is scanned")]
fn scanned(desk: &mut Desk) -> io::Result<()> {
    desk.lay_out()?;
    watched(desk)?;
    assert_ne!(desk.code, Some(3), "the watcher ran");
    Ok(())
}

#[when("the folder is scanned before it exists")]
fn scanned_early(desk: &mut Desk) -> io::Result<()> {
    watched(desk)?;
    assert_eq!(desk.code, Some(3), "it could not start");
    Ok(())
}

// WHY: the notifier a scenario finds first writes down what it is told, and shows nothing
pub(super) fn stubbed_path() -> io::Result<OsString> {
    let tools = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/desktop"));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let paths = std::iter::once(tools).chain(std::env::split_paths(&path));
    std::env::join_paths(paths).map_err(io::Error::other)
}

fn watched(desk: &mut Desk) -> io::Result<()> {
    // WHY: online checking is on unless turned off, and a scenario must not call real servers
    fs::write(desk.folder.path().join("settings.json"), "{\"online\":false}")?;
    let done = Command::new(env!("CARGO_BIN_EXE_hash-gordon-watch"))
        .current_dir(desk.folder.path())
        .env("PATH", stubbed_path()?)
        .args(["--folder", "downloads", "--history", "history.tsv"])
        .args(["--once", "--interval", "0", "--settle", "0"])
        .output()?;
    desk.code = done.status.code();
    Ok(())
}

fn records(desk: &mut Desk, name: String) -> Vec<String> {
    desk.log = fs::read_to_string(desk.folder.path().join("watch.tsv")).ok();
    let name = std::ffi::OsString::from(name);
    let ends = |line: &&str| std::path::Path::new(line).file_name() == Some(name.as_os_str());
    let log = desk.log.take().unwrap_or_default();
    log.lines().filter(ends).map(str::to_owned).collect()
}

#[then(expr = "{word} is recorded as {word}")]
fn recorded_as(desk: &mut Desk, name: String, word: String) {
    let last = records(desk, name).pop().unwrap_or_default();
    let word = word.into_boxed_str();
    assert_eq!(last.split('\t').nth(1), Some(&*word), "{last}");
}

#[then(expr = "{word} is not recorded")]
fn not_recorded(desk: &mut Desk, name: String) {
    assert_eq!(records(desk, name), Vec::<String>::new(), "left alone");
}

#[then(expr = "{word} was recorded {int} times")]
fn recorded_times(desk: &mut Desk, name: String, times: usize) {
    assert_eq!(records(desk, name).len(), times, "lines");
}

#[then(expr = "the desktop is told about {word}")]
fn told(desk: &mut Desk, name: String) {
    desk.output = fs::read_to_string(desk.folder.path().join("alerts")).unwrap_or_default();
    let name = name.into_boxed_str();
    let word = if &*name == "folder" { "ERROR" } else { "FAILED" };
    let told = desk.output.contains(&*name) && desk.output.contains(word);
    assert!(told || cfg!(not(unix)), "{}", desk.output);
}

#[when("watching is turned on at login")]
fn turned_on(desk: &mut Desk) -> io::Result<()> {
    if cfg!(unix) {
        fs::create_dir_all(desk.folder.path().join("downloads"))?;
        let done = Command::new(env!("CARGO_BIN_EXE_hash-gordon"))
            .current_dir(desk.folder.path())
            .env("XDG_CONFIG_HOME", desk.folder.path().join("config"))
            .args(["autostart", "on", "--folder", "downloads"])
            .output()?;
        desk.code = done.status.code();
        assert_eq!(desk.code, Some(0), "turned on");
    }
    Ok(())
}

#[then("the startup entry runs the background app")]
fn entry_runs(desk: &mut Desk) {
    let entry = desk.folder.path().join("config/autostart/hash-gordon.desktop");
    desk.output = fs::read_to_string(entry).unwrap_or_default();
    let watcher = PathBuf::from(env!("CARGO_BIN_EXE_hash-gordon-watch"));
    let tray = watcher.with_file_name("hash-gordon-tray");
    let app = if tray.is_file() { tray } else { watcher };
    let runs = desk.output.contains(&app.to_string_lossy().into_owned());
    assert!(runs || cfg!(not(unix)), "{}", desk.output);
}

#[then("the desktop is told nothing")]
fn told_nothing(desk: &mut Desk) {
    desk.output = fs::read_to_string(desk.folder.path().join("alerts")).unwrap_or_default();
    assert_eq!(desk.output, "", "no alert");
}
