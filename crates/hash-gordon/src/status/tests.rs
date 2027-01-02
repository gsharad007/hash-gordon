use std::time::SystemTime;

use hash_gordon_core::Status;

use super::{STALE, checking, follow, fresh, live_icon, overview, status, tail, young};

#[test]
fn the_status_follows_the_log_the_marker_and_the_pause() {
    let folder = tempfile::tempdir().expect("a folder");
    let history = folder.path().join("history.tsv");
    assert_eq!(status(&history), Status::Idle);
    let now = crate::clock::seconds();
    let log = format!("{now}\tFAILED\t-\t1\t2\ta\n");
    std::fs::write(folder.path().join("watch.tsv"), log).expect("written");
    assert_eq!(status(&history), Status::Failed);
    let under_way = checking(&history);
    assert_eq!(status(&history), Status::Verifying);
    drop(under_way);
    assert_eq!(status(&history), Status::Failed, "the marker is gone");
    std::fs::write(folder.path().join("settings.json"), "{\"paused\":true}").expect("written");
    assert_eq!(status(&history), Status::Paused);
}

#[test]
fn following_goes_on_until_the_shower_is_gone() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut seen = Vec::new();
    follow(&folder.path().join("history.tsv"), &mut |status| {
        seen.push(status);
        seen.len() < 2
    });
    assert_eq!(seen, [Status::Idle, Status::Idle]);
}

#[test]
fn an_old_marker_is_a_crash_and_a_long_log_is_read_from_its_end() {
    let later = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(u64::from(u32::MAX));
    assert!(fresh(later), "written after the clock was read");
    assert!(!fresh(SystemTime::UNIX_EPOCH));
    assert!(!young(STALE), "the limit itself is too old");
    let folder = tempfile::tempdir().expect("a folder");
    let log = folder.path().join("watch.tsv");
    std::fs::write(&log, format!("{}end", "x".repeat(300 << 10))).expect("written");
    let read = tail(&log).expect("read");
    assert!(read.len() == 256 << 10 && read.ends_with("end"), "{}", read.len());
}

#[test]
fn the_live_icon_file_follows_the_status() {
    let folder = tempfile::tempdir().expect("a folder");
    let history = folder.path().join("history.tsv");
    let place = live_icon(&history, Status::Idle);
    let idle = std::fs::read(&place).expect("written");
    assert_eq!(live_icon(&history, Status::Failed), place);
    assert_ne!(std::fs::read(&place).expect("rewritten"), idle);
}

#[test]
fn the_overview_and_its_file_name_what_is_behind_the_status() {
    let folder = tempfile::tempdir().expect("a folder");
    let history = folder.path().join("history.tsv");
    let now = crate::clock::seconds();
    let log = format!("{now}\tUNVERIFIED\t-\t1\t2\tsetup.exe\n");
    std::fs::write(folder.path().join("watch.tsv"), log).expect("written");
    assert_eq!(overview(&history).headline(), "Unverified: setup.exe: nothing confirms it");
    let text = live_icon(&history, Status::Unverified).with_extension("txt");
    assert!(std::fs::read_to_string(&text).expect("written").contains("UNVERIFIED  setup.exe"));
    let _under_way = checking(&history);
    assert_eq!(overview(&history).status, Status::Verifying);
}
