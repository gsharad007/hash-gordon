#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod after;
mod antivirus;
mod args;
mod attend;
mod autostart;
mod browser;
mod clock;
mod desktop;
mod emblem;
mod entry;
mod files;
mod gather;
mod held;
mod icons;
mod lanes;
mod native;
mod online;
mod origin;
mod places;
mod plan;
mod registry;
mod report;
mod request;
mod signature;
mod signing;
mod site;
mod waits;
mod watch;
mod watch_args;

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use args::{Command, Setup, USAGE};
use hash_gordon_core::{Platform, Then};
use watch_args::Autostart;

pub use antivirus::{Scan, antivirus};
pub use attend::{Desk, Event, Hooks, attend};
pub use desktop::{alert, open, quiet};
pub use icons::file_icons;
pub use native::converse;
pub use request::{Left, Outcome, Request, verify};

#[doc = include_str!("../docs/api/report.md")]
#[derive(Debug)]
pub struct Report {
    #[doc = include_str!("../docs/api/report_code.md")]
    pub code: u8,
    #[doc = include_str!("../docs/api/report_text.md")]
    pub text: String,
}

#[doc = include_str!("../docs/api/outside.md")]
pub struct Outside<'a> {
    #[doc = include_str!("../docs/api/outside_env.md")]
    pub env: &'a dyn Fn(&str) -> Option<OsString>,
    #[doc = include_str!("../docs/api/outside_fetch.md")]
    pub fetch: &'a (dyn Fn(&str) -> Result<Option<String>, String> + Sync),
    #[doc = include_str!("../docs/api/outside_alert.md")]
    pub alert: &'a dyn Fn(&str),
    #[doc = include_str!("../docs/api/outside_pause.md")]
    pub pause: &'a dyn Fn(Duration) -> bool,
    #[doc = include_str!("../docs/api/outside_program.md")]
    pub program: &'a Path,
    #[doc = include_str!("../docs/api/outside_scan.md")]
    pub scan: &'a dyn Fn(&Path) -> Scan,
    #[doc = include_str!("../docs/api/outside_icons.md")]
    pub icons: &'a dyn Fn(bool) -> Result<String, String>,
}

#[doc = include_str!("../docs/api/run.md")]
#[must_use]
pub fn run(args: &[OsString], outside: &Outside<'_>) -> Report {
    let outcome = args::parse(args).and_then(|command| dispatch(command, outside));
    outcome.unwrap_or_else(|why| Report { code: 3, text: format!("ERROR: {why}\n") })
}

fn system_env(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

impl<'a> Outside<'a> {
    #[doc = include_str!("../docs/api/outside_system.md")]
    #[must_use]
    pub fn system(program: &'a Path) -> Self {
        let (env, fetch, alert) = (&system_env, &online::web, &desktop::alert);
        let (pause, scan, icons) = (&clock::pause, &antivirus::antivirus, &icons::file_icons);
        Self { env, fetch, alert, pause, program, scan, icons }
    }
}

#[doc = include_str!("../docs/api/host.md")]
#[must_use]
pub fn host(args: &[OsString], program: &Path) -> Report {
    run(args, &Outside::system(program))
}

fn usage() -> Report {
    Report { code: 0, text: USAGE.to_owned() }
}

fn dispatch(command: Command, outside: &Outside<'_>) -> Result<Report, String> {
    match command {
        Command::Help => Ok(usage()),
        Command::Verify(wanted, then) => verified(&wanted, then, outside),
        Command::Watch(wanted) => watch::watch(&wanted, outside),
        Command::Detect => Ok(found(outside)),
        Command::Setup(wanted) => set_up(wanted, outside),
    }
}

fn set_up(wanted: Setup, outside: &Outside<'_>) -> Result<Report, String> {
    match wanted {
        Setup::Autostart(wanted) => started(wanted, outside),
        Setup::Browser(install) => browsed(install, outside),
        Setup::Icons(install) => iconed(install, outside),
    }
}

fn found(outside: &Outside<'_>) -> Report {
    let platform = if cfg!(windows) { Platform::Windows } else { Platform::Linux };
    let places = places::detected(platform, outside.env);
    let lines = places.iter().map(|(app, folder)| format!("{app}\t{}\n", folder.display()));
    Report { code: 0, text: lines.collect() }
}

fn browsed(install: bool, outside: &Outside<'_>) -> Result<Report, String> {
    if install { browser::install(outside) } else { browser::remove(outside.env) }
}

fn iconed(install: bool, outside: &Outside<'_>) -> Result<Report, String> {
    (outside.icons)(install).map(|text| Report { code: 0, text })
}

fn verified(wanted: &Request, then: Then, outside: &Outside<'_>) -> Result<Report, String> {
    let outcome = verify(wanted, outside.env, outside.fetch)?;
    Ok(followed(outside, (&wanted.file, &outcome), then))
}

fn followed(outside: &Outside<'_>, checked: after::Checked<'_>, then: Then) -> Report {
    let said = after::after(outside, checked, then);
    reported(report::report(checked.1), said, checked.1.sources.len())
}

fn reported(mut report: Report, said: after::Said, already: usize) -> Report {
    report.text.extend(said.details.into_iter().skip(already));
    if said.alarm && report.code != 1 {
        report.code = 1;
        report.text = format!("{}{}: {}\n", report.text, said.word, said.reason);
    }
    report
}

fn started(wanted: Autostart, outside: &Outside<'_>) -> Result<Report, String> {
    match wanted {
        Autostart::On(wanted) => autostart::on(&wanted, outside),
        Autostart::Off => autostart::off(outside.env),
    }
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
