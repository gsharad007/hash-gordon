use std::cell::RefCell;
use std::ffi::OsString;
#[cfg(unix)]
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use super::Desk as Folder;
use super::desk::env;
use super::watching::downloads;
use crate::{Desk, Event, Hooks, Outside, Report, attend};

fn desk_of(folder: &Folder) -> Desk {
    let history = PathBuf::from(folder.path("history.tsv"));
    let program = PathBuf::from("/opt/hash-gordon-tray");
    Desk { history, program, page: "the-page".to_owned() }
}

struct Attended {
    opened: Vec<String>,
    alerts: Vec<String>,
    changes: usize,
    report: Report,
}

fn attended(folder: &Folder, send: impl FnOnce(Sender<Event>)) -> Attended {
    let (events, heard) = channel();
    send(events);
    let desk = desk_of(folder);
    let (opened, changes) = (RefCell::new(Vec::new()), RefCell::new(0));
    let alerts = RefCell::new(Vec::new());
    let env = env(folder);
    let outside = Outside {
        env: &env,
        fetch: &|_| Ok(None),
        alert: &|text| alerts.borrow_mut().push(text.to_owned()),
        pause: &|_| false,
        program: &desk.program,
        scan: &|_| crate::Scan::Absent,
        icons: &|_| Ok(String::new()),
    };
    let hooks = Hooks {
        open: &|target| opened.borrow_mut().push(target.to_owned()),
        changed: &|| *changes.borrow_mut() += 1,
    };
    let chosen = folder.path("in");
    let history = desk.history.display().to_string();
    let args = ["--folder", &chosen, "--history", &history, "--settle", "0", "--interval", "0"];
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let report = attend((&desk, &heard), &args, (&outside, &hooks));
    let (opened, alerts) = (opened.into_inner(), alerts.into_inner());
    Attended { opened, alerts, changes: changes.into_inner(), report }
}

#[cfg(unix)]
#[test]
fn menu_events_open_pause_and_switch_starting_at_login() {
    let folder = downloads();
    let all = [Event::Settings, Event::Log, Event::Scan, Event::Pause, Event::Autostart];
    let done = attended(&folder, |events| {
        for one in all.into_iter().chain([Event::Quit]) {
            events.send(one).expect("sent");
        }
    });
    assert_eq!(done.opened, ["the-page".to_owned(), folder.path("watch.tsv")]);
    assert_eq!(done.changes, 5, "every event but the last");
    assert_eq!(done.report.code, 0, "{}", done.report.text);
    let desk = desk_of(&folder);
    assert!(desk.paused(), "paused");
    let entry = folder.path("config/autostart/hash-gordon.desktop");
    let written = fs::read_to_string(&entry).expect("on");
    assert!(written.contains("\"/opt/hash-gordon-tray\" \"--history\""), "{written}");
    assert!(desk.autostarts(&env(&folder)), "on");
    let again = attended(&folder, |events| {
        for one in [Event::Pause, Event::Autostart] {
            events.send(one).expect("sent");
        }
    });
    assert!(!desk.paused() && !PathBuf::from(entry).exists(), "both back");
    assert!(!desk.autostarts(&env(&folder)), "off");
    assert_eq!(again.changes, 2, "then the channel closed, which ends it");
}

#[cfg(unix)]
#[test]
fn a_menu_choice_that_does_not_take_is_told() {
    let folder = downloads();
    fs::write(folder.path("config"), "a file where a folder has to go").expect("written");
    let done = attended(&folder, |events| {
        for one in [Event::Autostart, Event::Quit] {
            events.send(one).expect("sent");
        }
    });
    let told = |one: &&String| one.starts_with("ERROR: ") && one.contains("autostart");
    assert_eq!(done.alerts.iter().filter(told).count(), 1, "{:?}", done.alerts);
}

#[test]
fn it_looks_again_when_nothing_is_heard() {
    let folder = downloads();
    let arriving = folder.path("in/arrived");
    let done = attended(&folder, |events| {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::write(arriving, "abc").expect("arrived");
            std::thread::sleep(Duration::from_millis(300));
            events.send(Event::Quit).expect("sent");
        });
    });
    assert_eq!(done.report.text.matches("UNVERIFIED").count(), 1, "{}", done.report.text);
    assert_eq!((done.opened.len(), done.changes), (0, 0), "quit opens and changes nothing");
    assert!(!done.alerts.iter().any(|one| one.starts_with("ERROR")), "{:?}", done.alerts);
}

#[test]
fn menu_words_name_events() {
    let words = ["settings", "log", "scan", "pause", "autostart", "quit"];
    let events = words.map(Event::parse);
    let expected = [Event::Settings, Event::Log, Event::Scan, Event::Pause, Event::Autostart];
    assert_eq!(events[..5], expected.map(Some));
    assert_eq!((events[5], Event::parse("Quit")), (Some(Event::Quit), None));
}

#[test]
fn asking_for_a_scan_checks_what_was_there_already() {
    let folder = downloads();
    let done = attended(&folder, |events| {
        for one in [Event::Scan, Event::Quit] {
            events.send(one).expect("sent");
        }
    });
    assert_eq!(done.report.text.matches("UNVERIFIED").count(), 1, "{}", done.report.text);
}

// WHY: a scan that waits for the pause to end would otherwise look like a click that did nothing
#[test]
fn asking_for_a_scan_while_paused_says_when_it_will_run() {
    let folder = downloads();
    let done = attended(&folder, |events| {
        for one in [Event::Pause, Event::Scan, Event::Quit] {
            events.send(one).expect("sent");
        }
    });
    assert!(done.alerts.iter().any(|one| one.contains("resume")), "{:?}", done.alerts);
}
