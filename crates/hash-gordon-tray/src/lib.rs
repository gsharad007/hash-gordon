#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod script;
#[cfg(target_os = "linux")]
mod sni;

use std::ffi::OsString;
use std::fmt::Display;
use std::sync::mpsc::{Sender, channel};

use hash_gordon::{Desk, Event, Hooks, Outside, Report};

type Refresh = Box<dyn Fn()>;

#[doc = include_str!("../docs/api/start.md")]
#[must_use]
pub fn start(args: &[OsString]) -> Report {
    let program = std::env::current_exe().map_err(|error| error.to_string());
    let done = program.and_then(|program| Desk::open(args, &program)).map(|desk| run(&desk, args));
    done.unwrap_or_else(|why| Report { code: 3, text: format!("ERROR: {why}\n") })
}

fn run(desk: &Desk, args: &[OsString]) -> Report {
    let (events, heard) = channel();
    let changed = shown(desk, events);
    let outside = Outside::system(&desk.program);
    let hooks = Hooks { open: &hash_gordon::open, changed: &*changed };
    hash_gordon::attend((desk, &heard), args, (&outside, &hooks))
}

fn shown(desk: &Desk, events: Sender<Event>) -> Refresh {
    #[cfg(target_os = "linux")]
    if let Some(refresh) = told(sni::show(desk, events.clone()), &hash_gordon::alert) {
        return refresh;
    }
    if cfg!(windows) {
        told(script::show(script::command(desk), events.clone()), &hash_gordon::alert);
    }
    // WHY: with no icon nothing sends, and a closed channel would end the watching
    Box::new(move || drop(events.clone()))
}

fn told<T>(icon: Result<T, impl Display>, alert: &dyn Fn(&str)) -> Option<T> {
    let say = |error: &_| alert(&format!("no taskbar icon, the watching goes on: {error}"));
    icon.inspect_err(say).ok()
}
