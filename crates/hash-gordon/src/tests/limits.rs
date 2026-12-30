use std::fs;
use std::path::Path;
use std::time::Duration;

use super::watching::downloads;
use super::{Desk, called};
use crate::{Error, files, plan};

fn watched(desk: &Desk) -> crate::Report {
    let (folder, history) = (desk.path("in"), desk.path("history.tsv"));
    let args = ["watch", "--folder", &folder, "--history", &history, "--settle", "0", "--once"];
    called(&args)
}

fn log(desk: &Desk) -> String {
    fs::read_to_string(desk.path("watch.tsv")).unwrap_or_default()
}

#[cfg(unix)]
#[test]
fn a_name_that_is_not_plain_text_is_checked_all_the_same() {
    use std::os::unix::ffi::OsStrExt as _;
    let desk = Desk::new();
    fs::create_dir(desk.path("in")).expect("a folder");
    for name in [&b"a\nb"[..], b"x\xe9"] {
        let name = std::ffi::OsStr::from_bytes(name);
        fs::write(Path::new(&desk.path("in")).join(name), "abc").expect("written");
    }
    let report = watched(&desk);
    assert_eq!(report.code, 0, "{}", report.text);
    assert_eq!(report.text.matches("\tUNVERIFIED\t").count(), 2, "{}", report.text);
}

#[test]
fn a_log_line_cut_short_by_a_crash_is_dropped_before_the_next() {
    let desk = downloads();
    fs::write(desk.path("watch.tsv"), "1\tUNVER").expect("written");
    assert_eq!(watched(&desk).code, 0, "first");
    assert_eq!(watched(&desk).code, 0, "nothing is merged: {}", log(&desk));
    assert!(!log(&desk).contains("1\tUNVER1"), "{}", log(&desk));
}

#[test]
fn a_log_cut_inside_a_character_does_not_stop_the_watcher() {
    let desk = downloads();
    fs::write(desk.path("watch.tsv"), b"1\tUNVERIFIED\t-\t1\t2\tcaf\xc3").expect("written");
    let report = watched(&desk);
    assert_eq!(report.code, 0, "{}", report.text);
}

#[test]
fn settings_that_cannot_be_written_whole_are_left_as_they_were() {
    let desk = Desk::new();
    let history = desk.path("history.tsv");
    fs::write(desk.path("settings.json"), "{}").expect("written");
    fs::create_dir(desk.path("settings.json.new")).expect("in the way");
    let settings = plan::load(Path::new(&history)).expect("read");
    assert!(plan::save(Path::new(&history), &settings).is_err());
    assert_eq!(fs::read_to_string(desk.path("settings.json")).expect("kept"), "{}");
}

#[test]
fn a_history_held_too_long_by_another_is_reported() {
    let desk = Desk::new();
    let place = Path::new(&desk.path("history.tsv")).to_owned();
    let _held = files::locked(&place, Duration::ZERO).expect("free");
    assert!(matches!(files::locked(&place, Duration::ZERO), Err(Error::Busy(_))));
}

#[test]
fn a_file_is_never_written_past_what_can_be_read_back() {
    let desk = Desk::new();
    let place = Path::new(&desk.path("kept")).to_owned();
    files::kept(&place, "1234", 4).expect("fits");
    assert!(matches!(files::kept(&place, "12345", 4), Err(Error::Full { most: 4, .. })));
    assert_eq!(fs::read_to_string(&place).expect("kept"), "1234");
}

#[test]
fn more_lists_beside_a_file_than_are_read_is_an_error() {
    let desk = Desk::new();
    for number in 0..33 {
        fs::write(desk.path(&format!("part{number}.sha256sums")), "").expect("written");
    }
    let report = desk.verify(&[]);
    assert!(report.code == 3 && report.text.contains("checksum lists"), "{}", report.text);
}

#[test]
fn folders_are_walked_no_deeper_than_the_limit() {
    let desk = Desk::new();
    let mut folder = Path::new(&desk.path("in")).to_owned();
    for _ in 0..66 {
        folder.push("d");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("f"), "abc").expect("written");
    }
    assert_eq!(
        crate::watch::folder::all(std::iter::once(Path::new(&desk.path("in"))), u64::MAX).len(),
        64
    );
}
