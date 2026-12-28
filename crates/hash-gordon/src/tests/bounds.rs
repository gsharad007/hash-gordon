use std::fs::{self, File};
use std::path::Path;

use super::Desk;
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
