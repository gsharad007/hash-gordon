use crate::{Overview, Status};

fn line(at: u64, word: &str, path: &str) -> String {
    format!("{at}\t{word}\t-\t1\t2\t{path}\n")
}

const NOW: u64 = 1_000_000;

#[test]
fn it_names_the_file_behind_the_status_and_lists_the_newest_first() {
    let log = [
        line(NOW - 2, "UNVERIFIED", r"C:\d\setup.exe"),
        line(NOW - 1, "LIST", "/d/SHA256SUMS"),
        line(NOW, "MATCHES", "/d/pop.iso"),
    ];
    let seen = Overview::of(&log.concat(), NOW);
    assert_eq!(seen.status, Status::Unverified);
    assert_eq!(seen.headline(), "Unverified: setup.exe: nothing confirms it");
    assert_eq!(seen.recent, ["MATCHES  pop.iso", "UNVERIFIED  setup.exe"]);
}

#[test]
fn several_files_behind_one_status_are_counted_and_the_newest_is_named() {
    let log = [line(NOW - 1, "FAILED", "a"), line(NOW, "ERROR", "b")].concat();
    assert_eq!(Overview::of(&log, NOW).headline(), "Failed: b and 1 more: failed a check");
}

#[test]
fn no_more_than_eight_files_are_listed() {
    let log: String = (0..12).map(|one| line(NOW + one, "VERIFIED", &one.to_string())).collect();
    let recent = Overview::of(&log, NOW + 12).recent;
    assert_eq!((recent.len(), recent.first().map(String::as_str)), (8, Some("VERIFIED  11")));
}

#[test]
fn a_long_name_keeps_its_start_and_its_ending() {
    let name = format!("start-{}-end.iso", "x".repeat(60));
    let recent = Overview::of(&line(NOW, "MATCHES", &name), NOW).recent;
    let shown = recent.first().expect("listed");
    assert!(shown.starts_with("MATCHES  start-") && shown.ends_with("-end.iso"), "{shown}");
    assert_eq!(shown.chars().count(), "MATCHES  ".len() + 40);
}

#[test]
fn the_tooltip_fits_what_windows_takes() {
    let name = "\u{1f600}".repeat(40);
    let tooltip = Overview::of(&line(NOW, "UNVERIFIED", &name), NOW).tooltip();
    assert!(tooltip.starts_with("Hash Gordon: Unverified\n"), "{tooltip}");
    assert!(tooltip.encode_utf16().count() <= 63, "{tooltip}");
}

#[test]
fn a_pause_or_a_check_under_way_says_so_instead() {
    let seen = Overview::of(&line(NOW, "FAILED", "a"), NOW);
    let paused = seen.clone().instead(Status::Paused);
    assert_eq!(paused.headline(), "Paused: nothing is checked until you resume");
    assert_eq!(paused.recent, seen.recent);
    assert_eq!(
        seen.instead(Status::Verifying).headline(),
        "Verifying: a download is being checked"
    );
    let none = Overview::of("", NOW);
    assert_eq!(none.headline(), "Ready: no download checked in the last day");
}

#[test]
fn the_text_for_the_window_is_the_tooltip_the_headline_and_the_files() {
    let text = Overview::of(&line(NOW, "VERIFIED", "a"), NOW).text();
    let expected = "Hash Gordon: Verified\ta: signed and verified\n\
                    Verified: a: signed and verified\nVERIFIED  a\n";
    assert_eq!(text, expected);
}
