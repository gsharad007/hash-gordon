use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use super::Desk;
use super::watching::downloads;
use crate::{Change, Outside, Report, Scan, run};

pub(super) struct Seen {
    pub(super) report: Report,
    alerts: Vec<String>,
    scanned: usize,
    icons: Vec<Change>,
}

fn heard(args: &[&str], scan: &Scan) -> Seen {
    let (alerts, scans, icons) = (RefCell::new(Vec::new()), RefCell::new(0), RefCell::new(vec![]));
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let outside = Outside {
        env: &|_| None,
        fetch: &|_| Ok(None),
        alert: &|text| alerts.borrow_mut().push(text.to_owned()),
        pause: &|_| true,
        program: Path::new("w"),
        scan: &|_| {
            *scans.borrow_mut() += 1;
            scan.clone()
        },
        icons: &|change| {
            icons.borrow_mut().push(change);
            Ok("done\n".to_owned())
        },
    };
    let report = run(&args, &outside);
    let (scanned, icons) = (scans.into_inner(), icons.into_inner());
    Seen { report, alerts: alerts.into_inner(), scanned, icons }
}

pub(super) fn watched(desk: &Desk, scan: &Scan) -> Seen {
    let (folder, history) = (desk.path("in"), desk.path("history.tsv"));
    let args = ["watch", "--folder", &folder, "--history", &history, "--settle", "0", "--once"];
    heard(&args, scan)
}

fn read(desk: &Desk, name: &str) -> String {
    fs::read_to_string(desk.path(name)).unwrap_or_default()
}

pub(super) fn report(mark: &str) -> String {
    format!("in/.app.hg-{mark}")
}

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn the_record_says_what_was_checked_and_is_not_itself_checked() {
    let desk = downloads();
    let seen = watched(&desk, &Scan::Passed("av".to_owned()));
    assert_eq!((seen.scanned, seen.icons), (1, vec![Change::Install]));
    let record = read(&desk, &report("unverified"));
    for part in ["# status: UNVERIFIED", "# antivirus av: nothing found", "\nSHA256 = ba78"] {
        assert!(record.contains(part), "{part} in {record}");
    }
    assert_eq!(watched(&desk, &Scan::Absent).report.text, "", "the record is not a download");
}

#[test]
fn a_record_left_over_for_a_logged_file_goes_at_the_next_start() {
    let desk = downloads();
    watched(&desk, &Scan::Absent);
    let old = desk.path("in/app.hg-failed");
    let file = fs::File::create(&old).expect("made");
    file.set_modified(std::time::UNIX_EPOCH).expect("dated");
    watched(&desk, &Scan::Absent);
    assert!(!Path::new(&old).exists(), "older than the one beside it");
    assert!(Path::new(&desk.path(&report("unverified"))).is_file());
}

#[test]
fn a_list_that_arrives_later_has_its_download_checked_again_and_marked() {
    let desk = downloads();
    watched(&desk, &Scan::Absent);
    fs::write(desk.path("in/app.sha256"), format!("{ABC}  app\n")).expect("written");
    let second = watched(&desk, &Scan::Absent);
    assert!(second.report.text.contains("\tLIST\t"), "{}", second.report.text);
    assert!(second.report.text.contains("\tMATCHES\t"), "{}", second.report.text);
    assert!(read(&desk, &report("matched")).contains("app.sha256: agrees"));
    assert!(!Path::new(&desk.path(&report("unverified"))).exists(), "replaced");
    assert!(!Path::new(&desk.path("in/app.sha256.hg-unverified")).exists(), "evidence only");
    assert_eq!(watched(&desk, &Scan::Absent).report.text, "", "settled");
}

#[test]
fn a_list_that_arrives_with_its_download_has_it_checked_once() {
    let desk = downloads();
    fs::write(desk.path("in/SHA256SUMS"), format!("{ABC}  app\n")).expect("written");
    let text = watched(&desk, &Scan::Absent).report.text;
    assert_eq!(text.lines().filter(|line| line.ends_with("app")).count(), 1, "{text}");
    fs::write(desk.path("in/other.txt"), "x").expect("written");
    let text = watched(&desk, &Scan::Absent).report.text;
    assert!(text.contains("\tUNVERIFIED\t") && !text.contains("LIST"), "{text}");
}

#[test]
fn what_the_antivirus_flags_fails_whatever_the_hashes_say() {
    let desk = downloads();
    let seen = watched(&desk, &Scan::Flagged("av".to_owned()));
    assert_eq!(seen.report.code, 1, "{}", seen.report.text);
    assert!(seen.report.text.contains("\tMALWARE\t"));
    assert!(seen.alerts.iter().any(|one| one.starts_with("MALWARE ")), "{:?}", seen.alerts);
    assert!(read(&desk, &report("failed")).contains("av: DID NOT PASS IT"));
}

#[test]
fn records_scans_and_passing_notices_can_be_turned_off() {
    let desk = downloads();
    let quiet = r#"{"record":false,"scan":false,"passes":false}"#;
    fs::write(desk.path("settings.json"), quiet).expect("written");
    let seen = watched(&desk, &Scan::Flagged("av".to_owned()));
    assert_eq!((seen.scanned, seen.icons, seen.alerts.len()), (0, vec![], 0));
    assert!(!Path::new(&desk.path(&report("unverified"))).exists());
}

#[test]
fn verify_records_and_scans_only_when_asked() {
    let desk = downloads();
    let (file, history) = (desk.path("in/app"), desk.path("history.tsv"));
    let plain = ["verify", &file, "--history", &history];
    let seen = heard(&plain, &Scan::Flagged("av".to_owned()));
    assert_eq!((seen.report.code, seen.scanned), (2, 0));
    assert!(!Path::new(&desk.path(&report("unverified"))).exists());
    let args = [&plain[..], &["--record", "--scan"]].concat();
    let seen = heard(&args, &Scan::Flagged("av".to_owned()));
    assert_eq!(seen.report.code, 1, "{}", seen.report.text);
    assert!(seen.report.text.ends_with("MALWARE: av did not pass it\n"), "{}", seen.report.text);
    assert!(Path::new(&desk.path(&report("failed"))).is_file());
    let failed = heard(&args, &Scan::Failed("av".to_owned()));
    assert!(failed.report.text.ends_with("antivirus av: could not scan\n"));
}

#[test]
fn icons_are_installed_and_removed_on_request() {
    for (word, change) in [("install", Change::Install), ("remove", Change::Remove)] {
        let seen = heard(&["icons", word], &Scan::Absent);
        assert_eq!((seen.report.code, seen.icons), (0, vec![change]));
    }
    assert_eq!(heard(&["icons"], &Scan::Absent).report.code, 3);
}

#[test]
fn subfolders_are_watched_as_deep_as_set_and_hidden_ones_left_alone() {
    let desk = downloads();
    for folder in ["in/one/two", "in/.hidden", "in/half.part"] {
        fs::create_dir_all(desk.path(folder)).expect("folders");
        fs::write(desk.path(&format!("{folder}/file")), "x").expect("written");
    }
    let text = watched(&desk, &Scan::Absent).report.text;
    assert_eq!(text.lines().count(), 2, "app and one/two/file: {text}");
    assert!(Path::new(&desk.path("in/one/two/.file.hg-unverified")).is_file());
    fs::write(desk.path("in/one/two/new"), "y").expect("written");
    let (folder, history) = (desk.path("in"), desk.path("history.tsv"));
    let shallow = ["watch", "--folder", &folder, "--history", &history, "--settle", "0", "--once"];
    let seen = heard(&[&shallow[..], &["--depth", "1"]].concat(), &Scan::Absent);
    assert_eq!(seen.report.text, "", "too deep");
}

#[test]
fn a_folder_watched_twice_still_has_its_files_checked() {
    let desk = downloads();
    fs::create_dir(desk.path("in/sub")).expect("a folder");
    fs::write(desk.path("in/sub/file"), "x").expect("written");
    let (folder, sub, history) = (desk.path("in"), desk.path("in/sub"), desk.path("h.tsv"));
    let args = ["watch", "--folder", &folder, "--folder", &sub, "--history", &history];
    let text = heard(&[&args[..], &["--settle", "0", "--once"]].concat(), &Scan::Absent);
    assert_eq!(text.report.text.lines().count(), 2, "{}", text.report.text);
}

#[cfg(unix)]
#[test]
fn where_a_download_came_from_is_noted_and_asked_only_online() {
    let desk = downloads();
    let address = "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz?t=secret";
    xattr::set(desk.path("in/app"), "user.xdg.origin.url", address.as_bytes()).expect("marked");
    fs::write(desk.path("settings.json"), "{\"online\":false}").expect("chosen");
    watched(&desk, &Scan::Absent);
    let record = read(&desk, &report("unverified"));
    assert!(
        record.contains("# downloaded from https://registry.npmjs.org/left-pad/-/"),
        "{record}"
    );
    assert!(!record.contains("secret") && !record.contains("npm:"), "{record}");
}
