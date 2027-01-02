use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hash_gordon_core::{Settings, Tracker};

use log::{paths, remembered, trim};

use crate::Error;
use crate::after::tidied;
use crate::places::places;
use crate::watch_args::Watching;
use crate::{Change, Outside, Report, clock, files, plan};

pub(crate) mod asked;
mod check;
pub(crate) mod folder;
pub(crate) mod log;
mod look;
pub(crate) mod names;
mod queue;
mod tell;

pub(crate) const SCAN_ASKED: &str = "scan.now";

struct Watch<'a> {
    wanted: &'a Watching,
    outside: &'a Outside<'a>,
    history: PathBuf,
    tracker: Tracker,
    settings: Settings,
    trouble: String,
    running: clock::Stopwatch,
    roots: Vec<PathBuf>,
    queue: queue::Queue,
}

fn startable(
    wanted: &Watching,
    history: &Path,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Settings, Error> {
    let settings = plan::planned(wanted, history)?;
    let given = wanted.folders.iter().all(|folder| folder.is_dir());
    // WHY: a folder chosen on the settings page may come later, and the page must stay reachable
    let any = !settings.folders.is_empty() || !places(&settings, env).is_empty();
    (given && any).then_some(settings).ok_or(Error::NothingToWatch)
}

pub(crate) fn watch(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, Error> {
    let history = files::history_place(wanted.history.as_deref(), outside.env)?;
    let settings = startable(wanted, &history, outside.env)?;
    let _alone = alone(&history.with_file_name("watch.lock"))?;
    // WHY: the menu opens the log, which has to be there before anything is in it
    files::opened(&history.with_file_name("watch.tsv"))?;
    let tracker = remembered(&history.with_file_name("watch.tsv"))?;
    prepared(&settings, &history.with_file_name("watch.tsv"), outside);
    Watch::new((wanted, outside), history, (tracker, settings)).rounds()
}

// WHY: a desktop that will not take the icons still gets the records
fn prepared(settings: &Settings, log: &Path, outside: &Outside<'_>) {
    if settings.then.record.keep {
        drop((outside.icons)(Change::Install));
        for path in paths(log) {
            tidied(&names::real(&path));
        }
    }
}

#[doc = include_str!("../docs/api/alone.md")]
#[derive(Debug)]
pub struct Alone(File);

impl Drop for Alone {
    fn drop(&mut self) {
        // WHY: a child being spawned holds a copy of the file, which closing would leave locked
        drop(self.0.unlock());
    }
}

pub(crate) fn alone(place: &Path) -> Result<Alone, Error> {
    let lock = files::opened(place)?;
    match lock.try_lock() {
        Ok(()) => Ok(Alone(lock)),
        Err(TryLockError::WouldBlock) => Err(Error::AlreadyWatching),
        Err(TryLockError::Error(error)) => Err(Error::at(place)(error)),
    }
}

#[doc = include_str!("../docs/api/only_tray.md")]
pub fn only_tray(history: &Path) -> Result<Alone, Error> {
    alone(&history.with_file_name("tray.lock"))
}

impl<'a> Watch<'a> {
    fn new(
        (wanted, outside): (&'a Watching, &'a Outside<'a>),
        history: PathBuf,
        (tracker, settings): (Tracker, Settings),
    ) -> Self {
        let (trouble, running, roots) = (String::new(), clock::Stopwatch::start(), Vec::new());
        let queue = queue::Queue::default();
        Self { wanted, outside, history, tracker, settings, trouble, running, roots, queue }
    }

    fn rounds(&mut self) -> Result<Report, Error> {
        let rounds = if self.wanted.once { 2 } else { u64::MAX };
        let mut report = Report { code: 0, text: String::new() };
        self.repeat(rounds, &mut report)?;
        Ok(report)
    }

    fn repeat(&mut self, mut left: u64, report: &mut Report) -> Result<(), Error> {
        self.round(report)?;
        while (left > 1 || self.queue.busy) && self.goes_on() {
            left = left.saturating_sub(1);
            self.round(report)?;
        }
        Ok(())
    }

    fn goes_on(&self) -> bool {
        let wait = if self.queue.busy { 0 } else { self.settings.interval };
        (self.outside.pause)(Duration::from_secs(wait))
    }

    fn replan(&mut self) -> bool {
        match self.planned() {
            Ok(settings) => self.settings = settings,
            Err(why) => return self.complain(why.to_string()),
        }
        self.trouble.clear();
        !self.settings.paused
    }

    fn planned(&self) -> Result<Settings, Error> {
        let settings = plan::planned(self.wanted, &self.history)?;
        let there = settings.paused || !places(&settings, self.outside.env).is_empty();
        there.then_some(settings).ok_or(Error::NothingToWatch)
    }

    fn complain(&mut self, why: String) -> bool {
        if why != self.trouble {
            (self.outside.alert)(&format!("ERROR {why}"));
            self.trouble = why;
        }
        false
    }

    // WHY: what arrives while not listening is new, though no look may have been taken yet
    fn listening(&mut self) -> bool {
        let listening = self.replan();
        if !listening {
            self.queue.began.get_or_insert_with(clock::seconds);
        }
        listening
    }

    fn round(&mut self, report: &mut Report) -> Result<(), Error> {
        let listening = self.listening();
        report.code = report.code.max(u8::from(!self.trouble.is_empty()));
        if listening {
            self.looked_over();
            self.next(report)?;
        }
        self.queue.busy = listening && !self.queue.batches.is_empty();
        trim(&self.history.with_file_name("watch.tsv"))
    }
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
