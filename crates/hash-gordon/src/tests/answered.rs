use std::cell::RefCell;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::Desk;
use super::desk::put;
use super::rounds::{ancient, run_rounds};

// WHY: a line as the browser helper leaves it, for the file as it is on disk now
fn answered(folder: &Desk, word: &str, name: &str) {
    let place = Path::new(&folder.path("in")).join(name);
    let data = fs::metadata(&place).expect("there");
    let since = data.modified().expect("dated").duration_since(UNIX_EPOCH).expect("dated");
    let (size, modified, path) = (data.len(), since.as_secs(), place.display());
    let log = fs::File::options().append(true).create(true).open(folder.path("watch.tsv"));
    writeln!(log.expect("opened"), "1\t{word}\t-\t{size}\t{modified}\t{path}").expect("logged");
}

fn lines_for(text: &str, name: &str) -> usize {
    text.lines().filter(|line| line.ends_with(name)).count()
}

// WHY: the browser may hold a pasted SHA-256, and a second check without it would say less
#[test]
fn what_the_browser_has_answered_for_is_not_checked_again() {
    let folder = Desk::new();
    put(&folder, "in/old", "there");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 1 {
            put(&folder, "in/answered.iso", "bytes");
            answered(&folder, "FAILED", "answered.iso");
            put(&folder, "in/open.iso", "bytes");
            answered(&folder, "UNVERIFIED", "open.iso");
        }
        *rounds.borrow() < 5
    };
    let text = run_rounds(&folder, &pause).text;
    assert_eq!((lines_for(&text, "open.iso"), lines_for(&text, "answered.iso")), (1, 0), "{text}");
}

#[test]
fn what_arrives_during_a_paused_start_is_checked_on_resume() {
    let folder = Desk::new();
    ancient(&folder, "in/old.iso");
    put(&folder, "settings.json", "{\"paused\":true}");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        match *rounds.borrow() {
            1 => put(&folder, "in/new.iso", "arrived"),
            2 => put(&folder, "settings.json", "{\"paused\":false}"),
            _ => {}
        }
        *rounds.borrow() < 6
    };
    let text = run_rounds(&folder, &pause).text;
    assert_eq!((lines_for(&text, "new.iso"), lines_for(&text, "old.iso")), (1, 0), "{text}");
}

#[test]
fn a_greater_depth_does_not_check_what_was_already_there() {
    let folder = Desk::new();
    ancient(&folder, "in/deep/old.iso");
    put(&folder, "settings.json", "{\"depth\":0}");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 2 {
            put(&folder, "settings.json", "{\"depth\":8}");
        }
        *rounds.borrow() < 6
    };
    let text = run_rounds(&folder, &pause).text;
    assert_eq!(lines_for(&text, "old.iso"), 0, "{text}");
}

#[test]
fn a_scan_of_everything_comes_back_for_what_was_still_changing() {
    let folder = Desk::new();
    put(&folder, "settings.json", "{\"settle\":3600}");
    put(&folder, "in/fresh.iso", "just now");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        match *rounds.borrow() {
            1 => put(&folder, "scan.now", ""),
            3 => put(&folder, "settings.json", "{\"settle\":0}"),
            _ => {}
        }
        *rounds.borrow() < 7
    };
    let chosen = folder.path("in");
    let flags = ["--folder", &chosen, "--interval", "1"];
    let text = super::rounds::run_with(&folder, &flags, &pause).text;
    assert_eq!(lines_for(&text, "fresh.iso"), 1, "{text}");
}

#[test]
fn a_file_written_again_while_it_waits_is_not_checked_half_written() {
    let folder = Desk::new();
    for name in ["in/queued-a", "in/queued-b", "in/queued-c"] {
        ancient(&folder, name);
    }
    put(&folder, "scan.now", "");
    let rounds = RefCell::new(0);
    let pause = |_| {
        *rounds.borrow_mut() += 1;
        if *rounds.borrow() == 1 {
            put(&folder, "in/queued-a", "");
            put(&folder, "in/queued-a.part", "half of it");
            put(&folder, "in/queued-b", "written again, and longer");
        }
        *rounds.borrow() < 9
    };
    let text = run_rounds(&folder, &pause).text;
    assert_eq!((lines_for(&text, "queued-a"), lines_for(&text, "queued-b")), (0, 1), "{text}");
}
