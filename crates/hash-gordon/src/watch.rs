use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use hash_gordon_core::{Moment, Settings, Stamp, Tracker};

use log::{LOG_MOST, remembered};

use crate::Error;
use crate::places::places;
use crate::watch_args::Watching;
use crate::{Change, Outside, Report, clock, files, plan};

mod check;
pub(crate) mod folder;
mod log;
mod names;
mod tell;

struct Watch<'a> {
    wanted: &'a Watching,
    outside: &'a Outside<'a>,
    history: PathBuf,
    tracker: Tracker,
    settings: Settings,
    trouble: String,
    running: clock::Stopwatch,
}

fn startable(
    wanted: &Watching,
    history: &Path,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Settings, Error> {
    let settings = plan::planned(wanted, history)?;
    let given = wanted.folders.iter().all(|folder| folder.is_dir());
    let any = !places(&settings, env).is_empty();
    (given && any).then_some(settings).ok_or(Error::NothingToWatch)
}

pub(crate) fn watch(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, Error> {
    let history = files::history_place(wanted.history.as_deref(), outside.env)?;
    let settings = startable(wanted, &history, outside.env)?;
    let _alone = alone(&history.with_file_name("watch.lock"))?;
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
        let (trouble, running) = (String::new(), clock::Stopwatch::start());
        Self { wanted, outside, history, tracker, settings, trouble, running }
    }

    fn rounds(&mut self) -> Result<Report, Error> {
        let rounds = if self.wanted.once { 2 } else { u64::MAX };
        let mut report = Report { code: 0, text: String::new() };
        self.repeat(rounds, &mut report)?;
        Ok(report)
    }

    fn repeat(&mut self, mut left: u64, report: &mut Report) -> Result<(), Error> {
        self.round(report)?;
        while left > 1 && self.goes_on() {
            left = left.saturating_sub(1);
            self.round(report)?;
        }
        Ok(())
    }

    fn goes_on(&self) -> bool {
        (self.outside.pause)(Duration::from_secs(self.settings.interval))
    }

    fn replan(&mut self) -> bool {
        match plan::planned(self.wanted, &self.history) {
            Ok(settings) => self.settings = settings,
            Err(why) => return self.complain(why.to_string()),
        }
        self.trouble.clear();
        !self.settings.paused
    }

    fn complain(&mut self, why: String) -> bool {
        if why != self.trouble {
            (self.outside.alert)(&format!("ERROR {why}"));
            self.trouble = why;
        }
        false
    }

    fn round(&mut self, report: &mut Report) -> Result<(), Error> {
        let ready = if self.replan() { self.ready() } else { Vec::new() };
        report.code = report.code.max(u8::from(!self.trouble.is_empty()));
        let passed = self.all(ready, report)?;
        self.trim()?;
        if self.settings.then.passes {
            tell::passes(&passed, self.outside.alert);
        }
        Ok(())
    }

    // WHY: a watcher left running for long would otherwise grow its log past what it can read
    fn trim(&self) -> Result<(), Error> {
        let log = self.history.with_file_name("watch.tsv");
        let grown = std::fs::metadata(&log).is_ok_and(|data| data.len() > LOG_MOST);
        grown.then(|| remembered(&log)).transpose().map(drop)
    }

    fn all(&self, ready: Vec<Stamp>, report: &mut Report) -> Result<Vec<String>, Error> {
        let paths: BTreeSet<String> = ready.iter().map(|stamp| stamp.path.clone()).collect();
        let mut passed = Vec::new();
        for stamp in ready {
            passed.extend(self.settled((stamp, &paths), report)?);
        }
        Ok(passed)
    }

    fn ready(&mut self) -> Vec<Stamp> {
        let places = places(&self.settings, self.outside.env);
        let folders = places.iter().map(|(_, folder)| folder.as_path());
        let found = folder::all(folders, self.settings.depth);
        let moment = Moment { now: self.running.seconds(), settle: self.settings.settle };
        self.tracker.observe(moment, found)
    }
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
