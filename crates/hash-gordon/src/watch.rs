use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, DirEntry, File, TryLockError};
use std::path::{Path, PathBuf, absolute};
use std::time::{Duration, UNIX_EPOCH};

use hash_gordon_core::{Algorithm, Moment, Record, Stamp, Tracker, unfinished};

use crate::watch_args::Watching;
use crate::{Outcome, Outside, Report, Request, clock, files, report, verify};

struct Watch<'a> {
    wanted: &'a Watching,
    outside: &'a Outside<'a>,
    folders: Vec<PathBuf>,
    history: PathBuf,
    tracker: Tracker,
}

pub(crate) fn folders(
    wanted: &Watching,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Vec<PathBuf>, String> {
    let given: Vec<PathBuf> = wanted.folders.clone();
    let chosen = if given.is_empty() { usual(env).into_iter().collect() } else { given };
    let real = !chosen.is_empty() && chosen.iter().all(|folder| folder.is_dir());
    let missing = || "no such folder to watch: give --folder".to_owned();
    let chosen = real.then_some(chosen).ok_or_else(missing)?;
    chosen.iter().map(|folder| absolute(folder).map_err(|error| error.to_string())).collect()
}

fn usual(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let set = |name| env(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let home = || set("HOME").or_else(|| set("USERPROFILE"));
    set("XDG_DOWNLOAD_DIR").or_else(|| home().map(|home| home.join("Downloads")))
}

pub(crate) fn watch(wanted: &Watching, outside: &Outside<'_>) -> Result<Report, String> {
    let folders = folders(wanted, outside.env)?;
    let history = files::history_place(wanted.history.as_deref(), outside.env)?;
    let _alone = alone(&history.with_file_name("watch.lock"))?;
    let tracker = remembered(&history.with_file_name("watch.tsv"))?;
    let mut watch = Watch { wanted, outside, folders, history, tracker };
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
        let (wanted, outside) = (self.wanted, self.outside);
        let mut report = Report { code: 0, text: String::new() };
        for _ in (0..rounds).take_while(|&round| goes_on(wanted, outside, round)) {
            self.round(&mut report)?;
        }
        Ok(report)
    }

    fn round(&mut self, report: &mut Report) -> Result<(), String> {
        for stamp in self.ready() {
            self.check(stamp, report)?;
        }
        Ok(())
    }

    fn ready(&mut self) -> Vec<Stamp> {
        let found = self.folders.iter().flat_map(|folder| scan(folder)).collect();
        let moment = Moment { now: clock::seconds(), settle: self.wanted.settle };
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
            online: self.wanted.online,
            key: self.wanted.key.clone(),
            signature_optional: true,
            ..Request::default()
        }
    }
}

fn goes_on(wanted: &Watching, outside: &Outside<'_>, round: u64) -> bool {
    round == 0 || (outside.pause)(Duration::from_secs(wanted.interval))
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
