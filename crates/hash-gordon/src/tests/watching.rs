use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::Desk;
use crate::{Outside, Report, Scan, run};

type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

pub(super) fn still(env: Env<'_>) -> Outside<'_> {
    Outside {
        env,
        fetch: &|_| Ok(None),
        alert: &|_| {},
        pause: &|_| false,
        program: Path::new("/opt/hash-gordon-watch"),
        scan: &|_| Scan::Absent,
        icons: &|_| Ok(String::new()),
    }
}

pub(super) fn ran(
    args: &[OsString],
    env: &dyn Fn(&str) -> Option<OsString>,
    fetch: &(dyn Fn(&str) -> Result<Option<String>, crate::Error> + Sync),
) -> Report {
    let outside = Outside { fetch, pause: &|_| true, ..still(env) };
    run(args, &outside)
}

struct Seen {
    report: Report,
    alerts: Vec<String>,
    pauses: Vec<u64>,
}

struct Session<'a> {
    desk: &'a Desk,
    rounds: usize,
}

impl Session<'_> {
    fn run(&self, args: &[&str]) -> Seen {
        let (alerts, pauses) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let outside = Outside {
            env: &|name| (name == "HOME").then(|| self.desk.path("home").into()),
            fetch: &|_| Ok(None),
            alert: &|text| alerts.borrow_mut().push(text.to_owned()),
            pause: &|how_long| self.paused(&pauses, how_long),
            program: Path::new("/opt/hash-gordon-watch"),
            scan: &|_| Scan::Absent,
            icons: &|_| Ok(String::new()),
        };
        let report = run(&args, &outside);
        Seen { report, alerts: alerts.into_inner(), pauses: pauses.into_inner() }
    }

    fn paused(&self, pauses: &RefCell<Vec<u64>>, how_long: Duration) -> bool {
        pauses.borrow_mut().push(how_long.as_secs());
        pauses.borrow().len() < self.rounds
    }

    fn watch(&self, more: &[&str]) -> Seen {
        let (folder, history) = (self.desk.path("in"), self.desk.path("history.tsv"));
        let args = ["watch", "--folder", &folder, "--history", &history, "--settle", "0"];
        self.run(&[&args, more].concat())
    }
}

pub(super) fn downloads() -> Desk {
    let desk = Desk::new();
    fs::create_dir(desk.path("in")).expect("a folder");
    fs::write(desk.path("in/app"), "abc").expect("written");
    desk
}

fn log(desk: &Desk) -> String {
    fs::read_to_string(desk.path("watch.tsv")).unwrap_or_default()
}

#[test]
fn a_download_is_recorded_once_across_restarts() {
    let desk = downloads();
    let session = Session { desk: &desk, rounds: 9 };
    let first = session.watch(&["--once"]);
    assert_eq!((first.report.code, first.pauses), (0, vec![5]), "{}", first.report.text);
    assert!(
        matches!(&*first.alerts, [one] if one.starts_with("UNVERIFIED ")),
        "{:?}",
        first.alerts
    );
    let dot = if cfg!(windows) { "" } else { "." };
    let record = desk.path(&format!("in/{dot}app.hg-unverified"));
    assert!(Path::new(&record).is_file(), "a record beside it");
    assert_eq!(session.watch(&["--once"]).report.text, "", "already dealt with");
    assert_eq!(log(&desk).lines().count(), 1, "one line");
}

#[test]
fn it_keeps_scanning_until_told_to_stop() {
    let desk = downloads();
    let seen = Session { desk: &desk, rounds: 4 }.watch(&["--interval", "7"]);
    assert_eq!(seen.pauses, [7, 7, 7, 7], "paused between rounds");
}

#[test]
fn a_file_waits_until_it_has_been_still_long_enough() {
    let desk = downloads();
    let session = Session { desk: &desk, rounds: 9 };
    let seen = session.watch(&["--once", "--settle", "3600"]);
    assert_eq!(seen.report.text, "", "too soon");
}

#[test]
fn trouble_is_told_to_the_user_and_an_error_is_retried() {
    let desk = downloads();
    let session = Session { desk: &desk, rounds: 9 };
    fs::write(desk.path("history.tsv"), "junk\n").expect("written");
    let broken = session.watch(&["--once"]);
    assert!(broken.alerts.iter().any(|alert| alert.starts_with("ERROR ")), "{:?}", broken.alerts);
    assert_eq!(broken.report.code, 1, "attention");
    fs::remove_file(desk.path("history.tsv")).expect("removed");
    let mended = session.watch(&["--once"]);
    assert!(mended.report.text.contains("UNVERIFIED"), "{}", mended.report.text);
}

#[test]
fn a_malware_indication_is_recorded_and_told() {
    let desk = downloads();
    let history = desk.path("history.tsv");
    let folder = desk.path("in");
    let args = ["watch", "--folder", &folder, "--history", &history, "--settle", "0"];
    let args = [&args[..], &["--once", "--interval", "0", "--online"]].concat();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let harmful = |_: &str| Ok(Some(r#"{"KnownMalicious":"x"}"#.to_owned()));
    let report = ran(&args, &|_| None, &harmful);
    assert!(report.code == 1 && report.text.contains("\tMALWARE\t"), "{}", report.text);
}

#[test]
fn a_signed_download_is_verified_when_a_key_is_given() {
    let desk = downloads();
    fs::write(desk.path("in/app"), "gordon").expect("written");
    fs::write(desk.path("in/other"), "unsigned").expect("written");
    fs::copy(super::fixture("gordon.minisig"), desk.path("in/app.minisig")).expect("copied");
    let session = Session { desk: &desk, rounds: 9 };
    let seen = session.watch(&["--once", "--key", &super::fixture("publisher.pub")]);
    let text = seen.report.text;
    assert!(text.lines().any(|line| line.contains("\tVERIFIED\t")), "{text}");
    assert!(!text.contains("ERROR"), "an unsigned file is no error: {text}");
}

#[test]
fn only_one_watcher_runs_at_a_time() {
    let desk = downloads();
    let held = crate::files::opened(Path::new(&desk.path("watch.lock"))).expect("opened");
    held.lock().expect("locked");
    let refused = Session { desk: &desk, rounds: 9 }.watch(&["--once"]);
    assert!(refused.report.text.contains("already running"), "{}", refused.report.text);
}

#[test]
fn the_usual_download_folder_is_watched() {
    let desk = Desk::new();
    let session = Session { desk: &desk, rounds: 9 };
    let history = desk.path("history.tsv");
    let args = ["watch", "--history", &history, "--once", "--settle", "0"];
    assert_eq!(session.run(&args).report.code, 3, "there is none");
    fs::create_dir_all(desk.path("home/Downloads")).expect("made");
    fs::write(desk.path("home/Downloads/new"), "abc").expect("written");
    let seen = session.run(&args);
    assert!(seen.report.text.contains("Downloads"), "{}", seen.report.text);
}

#[test]
fn bad_watch_options_are_errors() {
    let desk = downloads();
    let session = Session { desk: &desk, rounds: 9 };
    for bad in [&["--frob", "1"][..], &["--interval", "soon"], &["--folder"], &["--once", "x"]] {
        assert_eq!(session.watch(bad).report.code, 3, "{bad:?}");
    }
    for bad in [&["autostart"][..], &["autostart", "off", "x"], &["autostart", "maybe"]] {
        assert_eq!(session.run(bad).report.code, 3, "{bad:?}");
    }
}

#[test]
fn a_damaged_log_is_an_error() {
    let desk = downloads();
    fs::write(desk.path("watch.tsv"), "junk\n").expect("written");
    let seen = Session { desk: &desk, rounds: 9 }.watch(&["--once"]);
    assert!(seen.report.code == 3 && seen.report.text.contains("line 1"), "{}", seen.report.text);
}
