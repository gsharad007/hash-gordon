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

fn run_rounds(folder: &Desk, pause: &dyn Fn(std::time::Duration) -> bool) -> crate::Report {
    let (env, alert) = (env(folder), |_: &str| ());
    let (history, chosen) = (folder.path("history.tsv"), folder.path("in"));
    let flags = ["--settle", "0", "--interval", "1"];
    let args = [&["watch", "--history", &history, "--folder", &chosen][..], &flags].concat();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    crate::run(&args, &heard(&env, &alert, pause))
}

// WHY: a first look at a full folder takes long, and the menu and new downloads cannot wait for it
#[test]
fn a_long_backlog_is_checked_one_file_at_a_time_and_new_downloads_first() {
    let folder = Desk::new();
    for name in ["in/a", "in/b", "in/c", "in/d", "in/e"] {
        put(&folder, name, name);
    }
    put(&folder, "scan.now", "");
    let log = folder.path("watch.tsv");
    let seen = RefCell::new(Vec::new());
    let pause = |_| {
        let lines = fs::read_to_string(&log).map_or(0, |text| text.lines().count());
        if lines == 1 {
            put(&folder, "in/new", "new");
        }
        std::thread::sleep(std::time::Duration::from_millis(1100));
        seen.borrow_mut().push(lines);
        seen.borrow().len() < 8
    };
    let report = run_rounds(&folder, &pause);
    let seen = seen.into_inner();
    assert!(seen.windows(2).all(|two| two[1] <= two[0] + 1), "listened between files: {seen:?}");
    let last = report.text.lines().last().expect("checked");
    assert!(!last.ends_with("new"), "not left to the end: {}", report.text);
    assert_eq!(report.text.lines().count(), 6, "{}", report.text);
}

// WHY: a folder is full of files nobody just downloaded, and only a person can ask for those
#[test]
fn only_what_arrives_is_checked_until_a_scan_of_everything_is_asked_for() {
    let folder = Desk::new();
    put(&folder, "in/old.iso", "was there");
    let rounds = RefCell::new(0);
    let pause = |_| {
        let mut rounds = rounds.borrow_mut();
        *rounds += 1;
        match *rounds {
            2 => put(&folder, "in/new.iso", "arrived"),
            6 => put(&folder, "scan.now", ""),
            _ => {}
        }
        *rounds < 12
    };
    let report = run_rounds(&folder, &pause);
    let checked = |name: &str| report.text.lines().filter(|line| line.ends_with(name)).count();
    assert_eq!((checked("new.iso"), checked("old.iso")), (2, 1), "{}", report.text);
    assert!(
        report.text.lines().next().is_some_and(|line| line.ends_with("new.iso")),
        "not the old"
    );
    assert!(fs::metadata(folder.path("scan.now")).is_err(), "answered once");
}

// WHY: walking every folder again between two files of a backlog would cost more than the files
#[test]
fn folders_are_not_walked_again_before_the_time_between_looks_is_up() {
    let folder = Desk::new();
    for name in ["in/a", "in/b", "in/c", "in/d", "in/e"] {
        put(&folder, name, name);
    }
    put(&folder, "scan.now", "");
    put(&folder, "settings.json", "{\"interval\":3600}");
    let rounds = RefCell::new(0);
    let pause = |_| {
        let mut rounds = rounds.borrow_mut();
        *rounds += 1;
        if *rounds == 1 {
            put(&folder, "in/new", "new");
        }
        *rounds < 12
    };
    let report = run_rounds(&folder, &pause);
    let last = report.text.lines().last().expect("checked");
    assert!(last.ends_with("new"), "found only after the backlog: {}", report.text);
}
