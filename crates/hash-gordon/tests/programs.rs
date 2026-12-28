#![doc = include_str!("../docs/targets/programs.md")]
#![cfg(unix)]

use std::fs;
use std::io::{self, Write as _};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn status_asked() -> io::Result<(bool, String)> {
    let message = b"{\"type\":\"status\"}";
    let length = u32::try_from(message.len()).map_err(io::Error::other)?;
    let mut child = Command::new(env!("CARGO_BIN_EXE_hash-gordon-host"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().ok_or_else(|| io::Error::other("no pipe"))?;
    input.write_all(&length.to_ne_bytes())?;
    input.write_all(message)?;
    drop(input);
    let done = child.wait_with_output()?;
    Ok((done.status.success(), String::from_utf8_lossy(&done.stdout).into_owned()))
}

fn opened_by_a_copy_of_this_test() -> io::Result<String> {
    let folder = tempfile::tempdir()?;
    let opened = folder.path().join("opened");
    let fakes = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/desktop");
    Command::new(std::env::current_exe()?)
        .args(["--exact", "opening_runs_the_users_program"])
        .env("PATH", [fakes, "/usr/bin", "/bin"].join(":"))
        .env("HASH_GORDON_OPEN_NOW", "yes")
        .env("HASH_GORDON_OPENED", &opened)
        .stdout(Stdio::null())
        .status()?;
    let waited = (0..200).find_map(|_| {
        thread::sleep(Duration::from_millis(20));
        fs::read_to_string(&opened).ok().filter(|said| !said.is_empty())
    });
    Ok(waited.unwrap_or_default())
}

#[test]
fn the_helper_answers_over_its_pipes() {
    let (ended_well, said) = status_asked().unwrap_or_default();
    assert!(ended_well && said.contains("READY"), "{said}");
}

#[test]
fn opening_runs_the_users_program() {
    if std::env::var_os("HASH_GORDON_OPEN_NOW").is_some() {
        hash_gordon::open("the-page");
    } else {
        assert_eq!(opened_by_a_copy_of_this_test().unwrap_or_default(), "the-page\n");
    }
}

fn with_stand_ins(args: &[&str], folder: &std::path::Path) -> io::Result<(String, String)> {
    let fakes = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/programs");
    let ran = folder.join("ran");
    let mut command = Command::new(env!("CARGO_BIN_EXE_hash-gordon"));
    for set in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"] {
        command.env_remove(set);
    }
    let done = command
        .args(args)
        .env("PATH", [fakes, "/usr/bin", "/bin"].join(":"))
        .env("HOME", folder)
        .env("HASH_GORDON_RAN", &ran)
        .output()?;
    let said = String::from_utf8_lossy(&done.stdout).into_owned();
    Ok((said, fs::read_to_string(ran).unwrap_or_default()))
}

#[test]
fn installing_icons_tells_the_desktop_to_look_again() {
    let folder = tempfile::tempdir().expect("a folder");
    let (said, ran) = with_stand_ins(&["icons", "install"], folder.path()).expect("run");
    assert!(said.contains("record file icons installed: "), "{said}");
    assert!(ran.contains("update-mime-database ") && ran.contains("gtk-update-icon-cache "));
}

#[test]
fn a_record_puts_an_emblem_on_its_download() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("app");
    fs::write(&file, "abc").expect("written");
    let file = file.to_string_lossy();
    let (_, ran) = with_stand_ins(&["verify", &file, "--record"], folder.path()).expect("run");
    assert!(ran.contains(&format!("gio set -t unset {file} metadata::emblems")), "{ran}");
}
