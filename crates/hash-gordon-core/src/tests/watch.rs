use std::collections::BTreeSet;

use crate::{Moment, Record, Stamp, Tracker, desktop_entry, run_value, unfinished};

fn stamp(path: &str, size: u64) -> Stamp {
    Stamp { path: path.to_owned(), size, modified: 7 }
}

fn at(now: u64) -> Moment {
    Moment { now, settle: 10 }
}

#[test]
fn partial_hidden_and_awaited_files_are_left_alone() {
    let folder: BTreeSet<String> = ["app".to_owned(), "app.part".to_owned()].into();
    for name in ["app", "app.part", "x.CRDOWNLOAD", "x.partial", "x.tmp", "x.download", ".hidden"] {
        assert!(unfinished(name, &folder), "{name}");
    }
    assert!(!unfinished("done.iso", &folder), "done");
}

#[test]
fn a_file_aria2_is_still_writing_is_left_alone_with_its_control_file() {
    let folder: BTreeSet<String> = ["a.iso".to_owned(), "a.iso.aria2".to_owned()].into();
    assert!(unfinished("a.iso", &folder), "half written under its final name");
    assert!(unfinished("a.iso.aria2", &folder), "the control file");
    assert!(!unfinished("b.iso", &folder), "another file");
}

#[test]
fn a_file_is_ready_once_after_staying_still() {
    let mut tracker = Tracker::default();
    assert_eq!(tracker.observe(at(100), vec![stamp("a", 1)]), [], "first sight");
    assert_eq!(tracker.observe(at(109), vec![stamp("a", 1)]), [], "not long enough");
    assert_eq!(tracker.observe(at(110), vec![stamp("a", 1)]), [stamp("a", 1)], "still");
    assert_eq!(tracker.observe(at(500), vec![stamp("a", 1)]), [], "once");
}

#[test]
fn a_change_starts_the_wait_again() {
    let mut tracker = Tracker::default();
    tracker.observe(at(100), vec![stamp("a", 1)]);
    assert_eq!(tracker.observe(at(200), vec![stamp("a", 2)]), [], "grew");
    assert_eq!(tracker.observe(at(210), vec![stamp("a", 2)]), [stamp("a", 2)], "still");
    tracker.observe(at(300), vec![stamp("a", 3)]);
    assert_eq!(tracker.observe(at(310), vec![stamp("a", 3)]), [stamp("a", 3)], "again");
}

#[test]
fn the_log_reads_back_and_errors_are_not_dealt_with() {
    let record = |word: &str, path| {
        let (word, sha256) = (word.to_owned(), "-".to_owned());
        Record { at: 5, word, sha256, stamp: stamp(path, 1) }
    };
    let (good, failed) = (record("MATCHES", "a\tb"), record("ERROR", "c"));
    assert_eq!(Record::read(&good.line()), Some(good.clone()), "reads back");
    let log = [good.line(), failed.line(), "half".to_owned()].concat();
    let mut tracker = Tracker::read(&log).expect("readable");
    assert_eq!(tracker.checked("a\tb"), Some(&good.stamp), "kept");
    assert_eq!(tracker.checked("c"), None, "an error is not dealt with");
    let both = [good.stamp, failed.stamp.clone()];
    tracker.observe(at(100), both.to_vec());
    assert_eq!(tracker.observe(at(110), both.to_vec()), [failed.stamp], "only the error again");
    assert_eq!(Tracker::read("junk\n").map(drop), Err(crate::BadLine(1)), "damaged");
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn startup_entries_quote_each_word_or_are_refused() {
    let command = words(&["/a b/watch", "--folder", "/d"]);
    let entry = desktop_entry(&command).expect("quotable");
    assert!(entry.starts_with("[Desktop Entry]\nType=Application\n"), "{entry}");
    assert!(entry.ends_with("Exec=\"/a b/watch\" \"--folder\" \"/d\"\n"), "{entry}");
    for bad in ["a\"b", "a\\b", "$x", "`x`", "a%b", "a\nb"] {
        assert_eq!(desktop_entry(&words(&[bad])), None, "{bad:?}");
    }
    let windows = words(&["C:\\Tools\\watch.exe", "--once"]);
    assert_eq!(run_value(&windows), Some("\"C:\\Tools\\watch.exe\" \"--once\"".to_owned()), "run");
    for bad in ["C:\\d\\", "a\"b", "a\nb"] {
        assert_eq!(run_value(&words(&[bad])), None, "{bad:?}");
    }
}

#[test]
fn what_is_skipped_is_ready_only_once_it_changes() {
    let stamp = |size| Stamp { path: "a".to_owned(), size, modified: 1 };
    let mut tracker = Tracker::default();
    tracker.skip(&[stamp(1)]);
    let moment = Moment { now: 9, settle: 0 };
    for look in 0..2 {
        assert!(tracker.observe(moment, vec![stamp(1)]).is_empty(), "seen, look {look}");
    }
    assert!(tracker.observe(moment, vec![stamp(2)]).is_empty(), "settling");
    assert_eq!(tracker.observe(moment, vec![stamp(2)]), [stamp(2)], "changed");
}

#[test]
fn a_path_whose_last_line_is_an_error_has_failed() {
    let line = |word: &str, path: &str| format!("1\t{word}\t-\t1\t1\t{path}\n");
    let log = [line("ERROR", "a"), line("ERROR", "b"), line("UNVERIFIED", "b")].concat();
    let tracker = Tracker::read(&log).expect("read");
    assert!(tracker.failed("a") && !tracker.failed("b") && !tracker.failed("c"));
}

#[test]
fn a_stamp_is_decided_by_an_answer_that_says_more_than_unverified() {
    let line = |word: &str, path: &str| format!("1\t{word}\t-\t1\t1\t{path}\n");
    let words = ["MATCHES", "FAILED", "UNVERIFIED", "ERROR"];
    let log: String = words.iter().map(|word| line(word, word)).collect();
    let tracker = Tracker::read(&[log, line("UNVERIFIED", "FAILED")].concat()).expect("read");
    let stamp = |path: &str, size| Stamp { path: path.to_owned(), size, modified: 1 };
    assert!(tracker.decided(&stamp("MATCHES", 1)), "said");
    assert!(!tracker.decided(&stamp("MATCHES", 2)), "another file now");
    for open in ["FAILED", "UNVERIFIED", "ERROR", "none"] {
        assert!(!tracker.decided(&stamp(open, 1)), "{open}");
    }
}
