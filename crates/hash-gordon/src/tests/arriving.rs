use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;

use super::Desk;
use super::desk::{command, env, heard, put, quoted};
use crate::Report;

fn watched(folder: &Desk) -> Report {
    let (history, chosen) = (folder.path("history.tsv"), folder.path("in"));
    fs::create_dir_all(&chosen).expect("a folder");
    let args = ["watch", "--history", &history, "--folder", &chosen, "--once", "--settle", "0"];
    command(folder, &args)
}

#[test]
fn an_empty_placeholder_is_not_taken_for_the_download() {
    let folder = Desk::new();
    put(&folder, "in/image.iso", "");
    assert_eq!(watched(&folder).text, "", "nothing has arrived yet");
    put(&folder, "in/image.iso", "the whole image");
    let arrived = watched(&folder);
    assert!(arrived.code == 0 && arrived.text.contains("UNVERIFIED"), "{}", arrived.text);
}

#[test]
fn files_of_one_name_in_different_subfolders_are_told_apart() {
    let folder = Desk::new();
    put(&folder, "in/a/README.md", "project a");
    put(&folder, "in/b/README.md", "project b");
    let first = watched(&folder);
    assert!(first.code == 0 && !first.text.contains("FAILED"), "{}", first.text);
    put(&folder, "in/b/README.md", "project b, changed");
    let changed = watched(&folder);
    assert!(changed.code == 1 && changed.text.contains("FAILED"), "{}", changed.text);
}

#[test]
fn a_download_replaced_under_its_name_still_fails() {
    let folder = Desk::new();
    put(&folder, "in/setup.exe", "first");
    assert_eq!(watched(&folder).code, 0, "seen");
    put(&folder, "in/setup.exe", "something else");
    let replaced = watched(&folder);
    assert!(replaced.code == 1 && replaced.text.contains("FAILED"), "{}", replaced.text);
}

#[test]
fn a_download_at_the_top_of_a_watched_folder_is_remembered_by_its_name() {
    let folder = Desk::new();
    put(&folder, "in/setup.exe", "first");
    assert_eq!(watched(&folder).code, 0, "seen");
    let history = fs::read_to_string(folder.path("history.tsv")).expect("a history");
    assert!(history.ends_with("\tsetup.exe\n"), "{history}");
}

#[test]
fn the_log_is_there_to_open_before_anything_is_checked() {
    let folder = Desk::new();
    assert_eq!(watched(&folder).text, "", "nothing to check");
    assert!(fs::metadata(folder.path("watch.tsv")).is_ok(), "an empty log");
}

fn settings(folder: &Desk, chosen: &str) {
    let text = format!("{{\"folders\":[\"{}\"],\"settle\":0,\"interval\":1}}", quoted(chosen));
    put(folder, "settings.json", &text);
}

#[test]
fn a_chosen_folder_that_is_missing_is_told_once_and_waited_for() {
    let folder = Desk::new();
    settings(&folder, &folder.path("later"));
    let (alerts, rounds) = (RefCell::new(Vec::new()), RefCell::new(0));
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 2 {
            std::fs::create_dir_all(folder.path("later")).expect("plugged in");
        }
        if *rounds.borrow() == 4 {
            put(&folder, "later/new", "abc");
        }
        *rounds.borrow() < 9
    };
    let (env, alert) = (env(&folder), |text: &str| alerts.borrow_mut().push(text.to_owned()));
    let history = folder.path("history.tsv");
    let args: Vec<OsString> = ["watch", "--history", &history].map(OsString::from).into();
    let report = crate::run(&args, &heard(&env, &alert, &pause));
    assert!(report.text.contains("new"), "found once it was there: {}", report.text);
    let alerts = alerts.into_inner();
    let told = alerts.iter().filter(|one| one.starts_with("ERROR ")).count();
    assert_eq!(told, 1, "{alerts:?}");
}

#[cfg(unix)]
#[test]
fn a_chosen_folder_written_with_a_tilde_is_under_home() {
    let folder = Desk::new();
    settings(&folder, "~/stuff");
    put(&folder, "home/stuff/new", "abc");
    let history = folder.path("history.tsv");
    let text = command(&folder, &["watch", "--history", &history, "--once"]).text;
    assert!(text.contains("new"), "{text}");
}

#[cfg(unix)]
#[test]
fn the_download_folder_the_desktop_names_is_watched() {
    let folder = Desk::new();
    put(&folder, "config/user-dirs.dirs", "XDG_DOWNLOAD_DIR=\"$HOME/Herunterladen\"\n");
    put(&folder, "home/Herunterladen/neu", "abc");
    let history = folder.path("history.tsv");
    let args = ["watch", "--history", &history, "--once", "--settle", "0"];
    let text = command(&folder, &args).text;
    assert!(text.contains("neu"), "{text}");
}
