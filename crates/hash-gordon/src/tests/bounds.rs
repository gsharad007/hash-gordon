use std::fs::{self, File};
use std::path::Path;

use super::Desk;
#[cfg(unix)]
use super::called;
use crate::held;

fn sized(path: &str, size: u64) {
    File::create(path).expect("made").set_len(size).expect("sized");
}

#[test]
fn a_file_is_read_up_to_its_limit_and_refused_past_it() {
    let desk = Desk::new();
    fs::write(desk.path("four"), "1234").expect("written");
    let four = desk.path("four");
    assert_eq!(held::bytes(Path::new(&four), 4).expect("fits"), b"1234");
    let refused = held::bytes(Path::new(&four), 3).expect_err("too large");
    assert_eq!(refused.to_string(), "over 3 bytes");
    assert!(held::beside(Path::new(&desk.path(""))).is_err(), "a folder is not a list");
}

#[test]
fn a_list_brought_along_that_is_too_large_is_refused() {
    let desk = Desk::new();
    sized(&desk.path("huge"), held::LARGEST_GIVEN + 1);
    let report = desk.verify(&["--checksums", &desk.path("huge")]);
    assert!(report.code == 3 && report.text.contains("over 16777216 bytes"), "{}", report.text);
}

#[test]
fn a_history_grown_past_its_limit_is_reported() {
    let desk = Desk::new();
    sized(&desk.path("history.tsv"), held::LARGEST_KEPT + 1);
    let report = desk.verify(&[]);
    assert!(report.code == 3 && report.text.contains("over 67108864 bytes"), "{}", report.text);
}

#[cfg(unix)]
#[test]
fn a_device_has_no_end_and_is_not_read() {
    let desk = Desk::new();
    let report = called(&["verify", "/dev/null", "--history", &desk.path("history.tsv")]);
    assert!(report.code == 3 && report.text.contains("not a regular file"), "{}", report.text);
}

#[test]
fn a_list_found_beside_a_file_that_is_too_large_is_passed_over() {
    let desk = Desk::new();
    sized(&desk.path("SHA256SUMS"), held::LARGEST_LIST + 1);
    let report = desk.verify(&[]);
    assert!(report.code == 2 && !report.text.contains("SHA256SUMS"), "{}", report.text);
}
