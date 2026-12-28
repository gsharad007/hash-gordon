use std::ffi::OsString;
use std::fs;
use std::path::Path;

use super::watching::{downloads, ran};

#[test]
fn autostart_is_written_on_request_and_removed_again() {
    let desk = downloads();
    let config = desk.path("config");
    let entry = desk.path("config/autostart/hash-gordon.desktop");
    let at = |args: &[&str]| {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let env = |name: &str| (name == "XDG_CONFIG_HOME").then(|| config.clone().into());
        ran(&args, &env, &|_| Ok(None))
    };
    let folder = desk.path("in");
    let on = ["autostart", "on", "--folder", &folder, "--online", "--key", "k.pub"];
    assert_eq!(at(&on).code, 0, "on");
    let written = fs::read_to_string(&entry).expect("written");
    assert!(!written.contains("--settle"), "an unset time is left to the settings: {written}");
    for part in ["\"/opt/hash-gordon-watch\" \"--folder\"", "\"--online\"", "/k.pub\""] {
        assert!(written.contains(part), "{part} in {written}");
    }
    assert_eq!(at(&["autostart", "off"]).code, 0, "off");
    assert!(!Path::new(&entry).exists(), "gone");
    assert_eq!(at(&["autostart", "off"]).code, 0, "off twice");
    assert_eq!(
        at(&["autostart", "on", "--folder", &folder, "--history", "a%b"]).code,
        3,
        "quoting"
    );
}

#[test]
fn an_entry_that_cannot_be_removed_is_an_error() {
    let desk = downloads();
    let config = desk.path("config");
    fs::create_dir_all(desk.path("config/autostart/hash-gordon.desktop/kept")).expect("made");
    let env = |name: &str| (name == "XDG_CONFIG_HOME").then(|| config.clone().into());
    let args: Vec<OsString> = ["autostart", "off"].iter().map(OsString::from).collect();
    assert_eq!(ran(&args, &env, &|_| Ok(None)).code, 3, "not removed");
}

#[test]
fn every_option_given_reaches_the_entry() {
    let desk = downloads();
    let config = desk.path("config");
    let env = |name: &str| (name == "XDG_CONFIG_HOME").then(|| config.clone().into());
    let folder = desk.path("in");
    let on =
        ["autostart", "on", "--folder", &folder, "--detect", "--interval", "7", "--settle", "9"];
    let args: Vec<OsString> = on.iter().map(OsString::from).collect();
    assert_eq!(ran(&args, &env, &|_| Ok(None)).code, 0, "on");
    let written =
        fs::read_to_string(desk.path("config/autostart/hash-gordon.desktop")).expect("it");
    for part in ["\"--detect\"", "\"--interval\" \"7\"", "\"--settle\" \"9\""] {
        assert!(written.contains(part), "{part} in {written}");
    }
    assert!(!written.contains("--online"), "{written}");
    assert!(written.contains(&format!("\"--folder\" \"{folder}\"")), "{written}");
}
