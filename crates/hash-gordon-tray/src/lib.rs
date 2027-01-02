#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod script;
#[cfg(target_os = "linux")]
mod sni;

use std::ffi::OsString;
use std::fmt::Display;
use std::path::PathBuf;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread;

use hash_gordon::{Desk, Error, Event, Hooks, Outside, Report};

type Refresh = Box<dyn Fn()>;

// WHY: more clicks than one wait can collect; what finds the queue full is dropped
pub(crate) const EVENTS: usize = 16;

#[doc = include_str!("../docs/api/start.md")]
#[must_use]
pub fn start(args: &[OsString]) -> Report {
    let program = std::env::current_exe().map_err(Error::Program);
    // WHY: the right-click menu starts this program, which alone opens no console on Windows
    if args.first().is_some_and(|first| first == "scan" || first == "add") {
        let ran = program.map(|program| hash_gordon::host(args, &program));
        return ran.unwrap_or_else(|why| failed(&why));
    }
    let done = program.and_then(|program| Desk::open(args, &program)).map(|desk| run(&desk, args));
    done.unwrap_or_else(|why| failed(&why))
}

fn failed(why: &Error) -> Report {
    Report { code: 3, text: format!("ERROR: {why}\n") }
}

fn run(desk: &Desk, args: &[OsString]) -> Report {
    // WHY: taken before any icon shows, so that a second start never puts up a second one
    match hash_gordon::only_tray(&desk.history) {
        Ok(_alone) => attended(desk, args),
        Err(why) => second(&why, &hash_gordon::alert),
    }
}

fn attended(desk: &Desk, args: &[OsString]) -> Report {
    let (events, heard) = sync_channel(EVENTS);
    let changed = shown(desk, events);
    let outside = Outside::system(&desk.program);
    let hooks = Hooks { open: &hash_gordon::open, changed: &*changed };
    hash_gordon::attend((desk, &heard), args, (&outside, &hooks))
}

fn second(why: &Error, alert: &dyn Fn(&str)) -> Report {
    if !matches!(why, Error::AlreadyWatching) {
        return Report { code: 3, text: format!("ERROR: {why}\n") };
    }
    alert("Hash Gordon is already running: look for its icon in the taskbar");
    Report { code: 0, text: String::new() }
}

fn shown(desk: &Desk, events: SyncSender<Event>) -> Refresh {
    #[cfg(target_os = "linux")]
    if let Some(refresh) = in_a_panel(desk, &events) {
        return refresh;
    }
    if cfg!(windows) {
        scripted(desk, &events, &hash_gordon::alert);
    }
    // WHY: with no icon nothing sends, and a closed channel would end the watching
    Box::new(move || drop(events.clone()))
}

fn scripted(desk: &Desk, events: &SyncSender<Event>, alert: &dyn Fn(&str)) {
    told(script::show(script::command(desk), events.clone()), alert);
    drawn(desk.history.clone());
}

// WHY: the script reads the file again when it changes, for as long as the program runs
fn drawn(history: PathBuf) {
    thread::spawn(move || {
        hash_gordon::follow(&history, &mut |status| {
            drop(hash_gordon::live_icon(&history, status));
            true
        });
    });
}

#[cfg(target_os = "linux")]
fn in_a_panel(desk: &Desk, events: &SyncSender<Event>) -> Option<Refresh> {
    paneled(|waiting| sni::show(desk, events.clone(), waiting), &hash_gordon::alert)
}

// WHY: at login the panel may start after this, so what finds none says so and then waits for one
#[cfg(any(target_os = "linux", test))]
fn paneled<T, E: Display>(show: impl Fn(bool) -> Result<T, E>, alert: &dyn Fn(&str)) -> Option<T> {
    told(show(false), alert).or_else(|| show(true).ok())
}

fn told<T>(icon: Result<T, impl Display>, alert: &dyn Fn(&str)) -> Option<T> {
    let say = |error: &_| alert(&format!("no taskbar icon, the watching goes on: {error}"));
    icon.inspect_err(say).ok()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::paneled;

    #[test]
    fn a_second_start_is_told_and_is_no_failure() {
        let said = RefCell::new(Vec::new());
        let alert = |text: &str| said.borrow_mut().push(text.to_owned());
        let report = super::second(&hash_gordon::Error::AlreadyWatching, &alert);
        assert_eq!((report.code, said.borrow().len()), (0, 1));
        assert_eq!(super::second(&hash_gordon::Error::NoHistoryPlace, &alert).code, 3);
        assert_eq!(said.borrow().len(), 1, "the caller tells of an error");
    }

    #[test]
    #[cfg(unix)]
    #[cfg_attr(miri, ignore)]
    fn the_script_s_icon_is_kept_drawn_though_there_is_no_script_here() {
        let folder = tempfile::tempdir().expect("a folder");
        let history = folder.path().join("history.tsv");
        let desk = hash_gordon::Desk { history, program: "tray".into(), page: String::new() };
        let icon = folder.path().join("icons/live.ico");
        let said = RefCell::new(Vec::new());
        let alert = |text: &str| said.borrow_mut().push(text.to_owned());
        super::scripted(&desk, &std::sync::mpsc::sync_channel(1).0, &alert);
        std::fs::remove_file(&icon).expect("drawn before the script starts");
        for _ in 0..100 {
            if icon.is_file() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(icon.is_file(), "drawn again while the program runs");
        assert_eq!(said.borrow().len(), 1, "{:?}", said.borrow());
    }

    #[test]
    fn a_panel_that_is_not_there_yet_is_told_of_and_waited_for() {
        let said = RefCell::new(Vec::new());
        let alert = |text: &str| said.borrow_mut().push(text.to_owned());
        let late = |waiting| if waiting { Ok("waiting") } else { Err("no panel") };
        assert_eq!(paneled(late, &alert), Some("waiting"));
        assert_eq!(said.borrow().len(), 1, "{:?}", said.borrow());
        assert_eq!(paneled(|_| Ok::<_, &str>("there"), &alert), Some("there"));
        assert_eq!(said.borrow().len(), 1, "nothing to tell");
        assert_eq!(paneled(|_| Err::<(), _>("no bus"), &alert), None);
        assert_eq!(said.borrow().len(), 2, "told once");
    }
}
