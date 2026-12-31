use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use super::Desk as Folder;
use super::watching::{downloads, ran, still};
use crate::{Outside, Report};

pub(super) fn env(folder: &Folder) -> impl Fn(&str) -> Option<OsString> + '_ {
    |name| match name {
        "HOME" => Some(folder.path("home").into()),
        "XDG_CONFIG_HOME" => Some(folder.path("config").into()),
        "XDG_DATA_HOME" => Some(folder.path("data").into()),
        _ => None,
    }
}

pub(super) fn command(folder: &Folder, args: &[&str]) -> Report {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    ran(&args, &env(folder), &|_| Ok(None))
}

// WHY: only what is told and when it waits matter to a test that watches the rounds
pub(super) fn heard<'a>(
    env: &'a dyn Fn(&str) -> Option<OsString>,
    alert: &'a dyn Fn(&str),
    pause: &'a dyn Fn(std::time::Duration) -> bool,
) -> Outside<'a> {
    Outside { env, alert, pause, ..still(env) }
}

pub(super) fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\")
}

pub(super) fn put(folder: &Folder, name: &str, text: &str) {
    let place = PathBuf::from(folder.path(name));
    fs::create_dir_all(place.parent().expect("a parent")).expect("folders");
    fs::write(place, text).expect("written");
}

#[cfg(unix)]
pub(super) fn made(folder: &Folder, name: &str) -> String {
    let path = folder.path(name);
    fs::create_dir_all(&path).expect("folders");
    path
}

#[cfg(unix)]
#[test]
fn download_apps_are_found_with_where_they_save() {
    let folder = Folder::new();
    assert_eq!(command(&folder, &["detect"]).text, "", "nothing installed");
    let (saved, seed) = (made(&folder, "saved"), made(&folder, "seed"));
    let telegram = made(&folder, "home/Downloads/Telegram Desktop");
    let prefs = format!("user_pref(\"browser.download.dir\", \"{saved}\");\n");
    put(&folder, "home/.librewolf/abc.default/prefs.js", &prefs);
    put(
        &folder,
        "home/.config/qBittorrent/qBittorrent.conf",
        &format!("Downloads\\SavePath={seed}"),
    );
    put(&folder, "home/.aria2/aria2.conf", "dir=/nonexistent/folder");
    let found = command(&folder, &["detect"]).text;
    for line in [format!("LibreWolf\t{saved}"), format!("qBittorrent\t{seed}")] {
        assert!(found.contains(&line), "{line} in {found}");
    }
    assert!(found.contains(&format!("Telegram\t{telegram}")), "{found}");
    assert!(!found.contains("nonexistent"), "{found}");
}

#[cfg(unix)]
#[test]
fn detected_folders_are_watched_as_they_appear() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    let own = folder.path("in");
    let args = ["watch", "--history", &history, "--folder", &own, "--once", "--settle", "0"];
    let saved = made(&folder, "saved");
    put(&folder, "saved/seeded", "abc");
    let prefs = format!("user_pref(\"browser.download.dir\", \"{saved}\");\n");
    put(&folder, "home/.librewolf/p/prefs.js", &prefs);
    assert!(!command(&folder, &args).text.contains("seeded"), "not asked to detect");
    let text = command(&folder, &[&args[..], &["--detect"]].concat()).text;
    assert!(text.contains("seeded"), "{text}");
}

#[test]
fn settings_are_followed_and_pausing_stops_the_looking() {
    let folder = downloads();
    let history = folder.path("history.tsv");
    let chosen = quoted(&folder.path("in"));
    let args = ["watch", "--history", &history, "--once"];
    let settings = |paused| {
        format!("{{\"folders\":[\"{chosen}\"],\"settle\":0,\"interval\":1,\"paused\":{paused}}}")
    };
    put(&folder, "settings.json", &settings(true));
    assert_eq!(command(&folder, &args).text, "", "paused");
    put(&folder, "settings.json", &settings(false));
    assert!(command(&folder, &args).text.contains("UNVERIFIED"), "watched");
    put(&folder, "settings.json", "{\"onlin\":true}");
    let refused = command(&folder, &args);
    assert!(refused.code == 3 && refused.text.contains("not understood"), "{}", refused.text);
}

#[test]
fn settings_damaged_while_watching_are_told_once() {
    let folder = downloads();
    let (history, chosen) = (folder.path("history.tsv"), folder.path("in"));
    let args = ["watch", "--history", &history, "--folder", &chosen];
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let (alerts, rounds) = (RefCell::new(Vec::new()), RefCell::new(0));
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        put(&folder, "settings.json", "junk");
        *rounds.borrow() < 4
    };
    let (env, alert) = (env(&folder), |text: &str| alerts.borrow_mut().push(text.to_owned()));
    assert_eq!(crate::run(&args, &heard(&env, &alert, &pause)).code, 1, "attention");
    assert_eq!(alerts.borrow().len(), 1, "{:?}", alerts.borrow());
}
