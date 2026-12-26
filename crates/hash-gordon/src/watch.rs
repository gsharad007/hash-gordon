use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, DirEntry, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use hash_gordon_core::{Algorithm, Moment, Record, Settings, Stamp, Tracker, unfinished};

use crate::places::places;
use crate::watch_args::Watching;
use crate::{Outcome, Outside, Report, Request, clock, files, plan, report, verify};

struct Watch<'a> {
    wanted: &'a Watching,
    outside: &'a Outside<'a>,
    history: PathBuf,
    tracker: Tracker,
    settings: Settings,
    trouble: String,
}

fn startable(
    wanted: &Watching,
    history: &Path,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Settings, String> {
    let settings = plan::planned(wanted, history)?;
    let given = wanted.folders.iter().all(|folder| folder.is_dir());
    let any = !places(&settings, env).is_empty();
    let missing = || "no such folder to watch: give --folder".to_owned();
    (given && any).then_some(settings).ok_or_else(missing)
}

pub(crate) fn watch(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, String> {
    let history = files::history_place(wanted.history.as_deref(), outside.env)?;
    let settings = startable(wanted, &history, outside.env)?;
    let _alone = alone(&history.with_file_name("watch.lock"))?;
    let tracker = remembered(&history.with_file_name("watch.tsv"))?;
    let trouble = String::new();
    let mut watch = Watch { wanted, outside, history, tracker, settings, trouble };
    watch.rounds()
}

struct Alone(File);

impl Drop for Alone {
    fn drop(&mut self) {
        // WHY: a child being spawned holds a copy of the file, which closing would leave locked
        drop(self.0.unlock());
    }
}

fn alone(place: &Path) -> Result<Alone, String> {
    let lock = files::opened(place)?;
    match lock.try_lock() {
        Ok(()) => Ok(Alone(lock)),
        Err(TryLockError::WouldBlock) => Err("a watcher is already running".to_owned()),
        Err(TryLockError::Error(error)) => Err(error.to_string()),
    }
}

fn remembered(log: &Path) -> Result<Tracker, String> {
    let text = files::text_or_empty(log)?;
    let damaged = |line| format!("{}: line {line} of the log is damaged", log.display());
    Tracker::read(&text).map_err(|bad| damaged(bad.0))
}

impl Watch<'_> {
    fn rounds(&mut self) -> Result<Report, String> {
        let rounds = if self.wanted.once { 2 } else { u64::MAX };
        let mut report = Report { code: 0, text: String::new() };
        self.repeat(rounds, &mut report)?;
        Ok(report)
    }

    fn repeat(&mut self, mut left: u64, report: &mut Report) -> Result<(), String> {
        self.round(report)?;
        while left > 1 && self.goes_on() {
            left -= 1;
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
            Err(why) => return self.complain(why),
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

    fn round(&mut self, report: &mut Report) -> Result<(), String> {
        let ready = if self.replan() { self.ready() } else { Vec::new() };
        report.code = report.code.max(u8::from(!self.trouble.is_empty()));
        for stamp in ready {
            self.check(stamp, report)?;
        }
        Ok(())
    }

    fn ready(&mut self) -> Vec<Stamp> {
        let places = places(&self.settings, self.outside.env);
        let found = places.iter().flat_map(|(_, folder)| scan(folder)).collect();
        let moment = Moment { now: clock::seconds(), settle: self.settings.settle };
        self.tracker.observe(moment, found)
    }

    fn check(&self, stamp: Stamp, report: &mut Report) -> Result<(), String> {
        let (record, alarm) = self.examined(stamp);
        files::append(&self.history.with_file_name("watch.tsv"), &record.line())?;
        if let Some(alarm) = alarm {
            (self.outside.alert)(&alarm);
            report.code = 1;
        }
        report.text.push_str(&record.line());
        Ok(())
    }

    fn examined(&self, stamp: Stamp) -> (Record, Option<String>) {
        let outcome = verify(&self.request(&stamp), self.outside.env, self.outside.fetch);
        let at = clock::seconds();
        match outcome {
            Ok(outcome) => checked(at, stamp, &outcome),
            Err(why) => unchecked(at, stamp, &why),
        }
    }

    fn request(&self, stamp: &Stamp) -> Request {
        Request {
            file: PathBuf::from(&stamp.path),
            history: Some(self.history.clone()),
            online: self.settings.online,
            key: self.settings.key.as_ref().map(PathBuf::from),
            signature_optional: true,
            ..Request::default()
        }
    }
}

fn checked(at: u64, stamp: Stamp, outcome: &Outcome) -> (Record, Option<String>) {
    let (word, reason) = report::described(outcome.verdict);
    let word = if outcome.flagged() { "MALWARE" } else { word };
    let alarm = (outcome.code() == 1).then(|| format!("{word} {}: {reason}", stamp.path));
    let sha256 = outcome.file.hex(Algorithm::Sha256);
    (Record { at, word: word.to_owned(), sha256, stamp }, alarm)
}

fn unchecked(at: u64, stamp: Stamp, why: &str) -> (Record, Option<String>) {
    let alarm = Some(format!("ERROR {}: {why}", stamp.path));
    let (word, sha256) = ("ERROR".to_owned(), "-".to_owned());
    (Record { at, word, sha256, stamp }, alarm)
}

fn scan(folder: &Path) -> Vec<Stamp> {
    let entries: Vec<DirEntry> = fs::read_dir(folder).into_iter().flatten().flatten().collect();
    let names = entries.iter().map(|entry| entry.file_name().to_string_lossy().into_owned());
    let names: BTreeSet<String> = names.collect();
    let finished = |entry: &&DirEntry| !unfinished(&entry.file_name().to_string_lossy(), &names);
    entries.iter().filter(finished).filter_map(stamp).collect()
}

fn stamp(entry: &DirEntry) -> Option<Stamp> {
    let data = entry.metadata().ok().filter(fs::Metadata::is_file)?;
    let since = data.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let path = entry.path().to_string_lossy().replace(char::is_control, "?");
    Some(Stamp { path, size: data.len(), modified: since.as_secs() })
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests {
    use super::alone;

    #[test]
    fn the_lock_is_given_up_even_while_a_copy_of_the_file_is_open() {
        let folder = tempfile::tempdir().expect("a folder");
        let place = folder.path().join("watch.lock");
        let held = alone(&place).expect("alone");
        let copy = held.0.try_clone().expect("copied");
        drop(held);
        assert!(alone(&place).is_ok(), "released");
        drop(copy);
    }
}
