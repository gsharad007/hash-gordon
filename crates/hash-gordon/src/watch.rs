use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hash_gordon_core::{Moment, Settings, Stamp, Tracker};

use log::{remembered, trim};

use crate::Error;
use crate::places::places;
use crate::watch_args::Watching;
use crate::{Change, Outside, Report, clock, files, plan};

mod check;
pub(crate) mod folder;
mod log;
pub(crate) mod names;
mod queue;
mod tell;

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
    prepared(&settings, outside);
    Watch::new((wanted, outside), history, (tracker, settings)).rounds()
}

// WHY: a desktop that will not take the icons still gets the records
fn prepared(settings: &Settings, outside: &Outside<'_>) {
    if settings.then.record {
        drop((outside.icons)(Change::Install));
    }
}

struct Alone(File);

impl Drop for Alone {
    fn drop(&mut self) {
        // WHY: a child being spawned holds a copy of the file, which closing would leave locked
        drop(self.0.unlock());
    }
}

fn alone(place: &Path) -> Result<Alone, Error> {
    let lock = files::opened(place)?;
    match lock.try_lock() {
        Ok(()) => Ok(Alone(lock)),
        Err(TryLockError::WouldBlock) => Err(Error::AlreadyWatching),
        Err(TryLockError::Error(error)) => Err(Error::at(place)(error)),
    }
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

    fn round(&mut self, report: &mut Report) -> Result<(), Error> {
        let listening = self.replan();
        report.code = report.code.max(u8::from(!self.trouble.is_empty()));
        if listening {
            self.looked_over();
            self.next(report)?;
        }
        self.queue.busy = listening && !self.queue.batches.is_empty();
        trim(&self.history.with_file_name("watch.tsv"))
    }

    // WHY: a walk over every folder between two files of a backlog would cost more than the files
    fn looked_over(&mut self) {
        let now = self.running.seconds();
        let due =
            self.queue.looked.is_none_or(|then| now.saturating_sub(then) >= self.settings.interval);
        if due || self.queue.batches.is_empty() {
            self.queue.looked = Some(now);
            let ready = self.ready();
            self.queue.batches.extend(queue::Batch::new(ready));
        }
    }

    fn ready(&mut self) -> Vec<Stamp> {
        let places = places(&self.settings, self.outside.env);
        self.roots = places.into_iter().map(|(_, folder)| folder).collect();
        let found = folder::all(self.roots.iter().map(PathBuf::as_path), self.settings.depth);
        let moment = Moment { now: self.running.seconds(), settle: self.settings.settle };
        self.tracker.observe(moment, found)
    }
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
