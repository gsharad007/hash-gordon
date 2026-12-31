use std::fs;
use std::path::Path;

use super::records::{report, watched};
use super::watching::downloads;
use crate::Scan;

#[test]
fn a_report_is_hidden_unless_it_is_asked_to_be_seen() {
    let desk = downloads();
    fs::write(desk.path("in/app.hg-failed"), "from before").expect("written");
    watched(&desk, &Scan::Absent);
    assert!(!Path::new(&desk.path("in/app.hg-failed")).exists(), "the old one goes");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        let kept = fs::metadata(desk.path("in/app.hg-unverified")).expect("kept");
        assert_eq!(kept.file_attributes() & 2, 2, "hidden");
    }
    let shown = downloads();
    fs::write(shown.path("settings.json"), "{\"hide\":false}").expect("chosen");
    watched(&shown, &Scan::Absent);
    assert!(Path::new(&shown.path("in/app.hg-unverified")).exists(), "seen");
    assert!(cfg!(windows) || !Path::new(&shown.path(&report("unverified"))).exists(), "once");
}
