use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;

use super::Desk;
use super::desk::{env, heard, put, quoted};

pub(super) fn run_with(
    folder: &Desk,
    flags: &[&str],
    pause: &dyn Fn(std::time::Duration) -> bool,
) -> crate::Report {
    let (env, alert) = (env(folder), |_: &str| ());
    let history = folder.path("history.tsv");
    let args = [&["watch", "--history", &history], flags].concat();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    crate::run(&args, &heard(&env, &alert, pause))
}

pub(super) fn run_rounds(
    folder: &Desk,
    pause: &dyn Fn(std::time::Duration) -> bool,
) -> crate::Report {
    let chosen = folder.path("in");
    run_with(folder, &["--folder", &chosen, "--settle", "0", "--interval", "1"], pause)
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

pub(super) fn ancient(folder: &Desk, name: &str) {
    put(folder, name, name);
    let file = fs::File::options().write(true).open(folder.path(name)).expect("opened");
    file.set_modified(std::time::UNIX_EPOCH).expect("dated");
}

fn chosen(folder: &Desk, names: &[&str]) {
    let listed = names.iter().map(|name| format!("\"{}\"", quoted(&folder.path(name))));
    let listed: Vec<String> = listed.collect();
    put(folder, "settings.json", &format!("{{\"folders\":[{}]}}", listed.join(",")));
}

// WHY: an app makes its folder with its first download, and that folder was not there before it
#[test]
fn folders_that_appear_while_watching_have_their_new_downloads_checked() {
    let folder = Desk::new();
    put(&folder, "in/old.iso", "was there");
    chosen(&folder, &["in", "in/app", "other"]);
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 1 {
            std::thread::sleep(std::time::Duration::from_millis(1100));
            put(&folder, "in/app/first.iso", "arrived");
            ancient(&folder, "in/app/kept-date.iso");
            put(&folder, "other/fresh.iso", "arrived");
            ancient(&folder, "other/held.iso");
        }
        *rounds.borrow() < 6
    };
    let text = run_with(&folder, &["--settle", "0", "--interval", "1"], &pause).text;
    for name in ["first.iso", "kept-date.iso", "fresh.iso"] {
        assert!(text.contains(name), "{name}: {text}");
    }
    assert!(!text.contains("old.iso") && !text.contains("held.iso"), "{text}");
}

#[test]
fn a_check_that_ended_in_an_error_is_tried_again_at_the_next_start() {
    let folder = Desk::new();
    put(&folder, "in/locked.iso", "abc");
    // WHY: the log holds a path as the walk joins it, with the separator of the system
    let place = std::path::Path::new(&folder.path("in")).join("locked.iso");
    let line = format!("1\tERROR\t-\t3\t1\t{}\n", place.display());
    put(&folder, "watch.tsv", &line);
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        *rounds.borrow() < 4
    };
    let report = run_rounds(&folder, &pause);
    assert!(report.text.contains("locked.iso"), "{}", report.text);
}

// WHY: a file still being written would fail against its checksum before it is whole
#[test]
fn a_scan_of_everything_leaves_what_is_still_being_written_to_settle() {
    let folder = Desk::new();
    ancient(&folder, "in/old.iso");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 1 {
            put(&folder, "in/growing.iso", "half of it");
            put(&folder, "scan.now", "");
        }
        *rounds.borrow() < 4
    };
    let chosen = folder.path("in");
    let text = run_with(&folder, &["--folder", &chosen, "--interval", "1"], &pause).text;
    assert!(text.contains("old.iso") && !text.contains("growing.iso"), "{text}");
}
