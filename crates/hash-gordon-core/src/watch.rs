use std::collections::{BTreeMap, BTreeSet};

use crate::BadLine;

#[doc = include_str!("../docs/api/stamp.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    #[doc = include_str!("../docs/api/stamp_path.md")]
    pub path: String,
    #[doc = include_str!("../docs/api/stamp_size.md")]
    pub size: u64,
    #[doc = include_str!("../docs/api/stamp_modified.md")]
    pub modified: u64,
}

const UNFINISHED: [&str; 6] = [".part", ".crdownload", ".partial", ".tmp", ".download", ".aria2"];
// WHY: each is held beside a download under its final name until the whole of it is there
const BESIDE: [&str; 2] = [".part", ".aria2"];

#[doc = include_str!("../docs/api/unfinished.md")]
#[must_use]
pub fn unfinished(name: &str, folder: &BTreeSet<String>) -> bool {
    let lower = name.to_ascii_lowercase();
    let partial = UNFINISHED.iter().any(|ending| lower.ends_with(ending));
    let awaited = || BESIDE.iter().any(|ending| folder.contains(&[name, ending].concat()));
    name.starts_with('.') || partial || awaited()
}

#[doc = include_str!("../docs/api/moment.md")]
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    #[doc = include_str!("../docs/api/moment_now.md")]
    pub now: u64,
    #[doc = include_str!("../docs/api/moment_settle.md")]
    pub settle: u64,
}

#[doc = include_str!("../docs/api/tracker.md")]
#[derive(Clone, Debug, Default)]
pub struct Tracker {
    waiting: BTreeMap<String, (Stamp, u64)>,
    done: BTreeMap<String, Stamp>,
    failed: BTreeSet<String>,
    decided: BTreeMap<String, Stamp>,
}

impl Tracker {
    #[doc = include_str!("../docs/api/tracker_read.md")]
    pub fn read(log: &str) -> Result<Self, BadLine> {
        let mut tracker = Self::default();
        let whole = log.split_inclusive('\n').filter(|line| line.ends_with('\n'));
        for (index, line) in whole.enumerate() {
            let record = Record::read(line).ok_or_else(|| BadLine(index.saturating_add(1)))?;
            tracker.keep(record);
        }
        Ok(tracker)
    }

    fn keep(&mut self, record: Record) {
        if record.word == "ERROR" {
            self.failed.insert(record.stamp.path);
        } else {
            self.answered(&record.word, record.stamp);
        }
    }

    fn answered(&mut self, word: &str, stamp: Stamp) {
        self.failed.remove(&stamp.path);
        if word == "UNVERIFIED" {
            self.decided.remove(&stamp.path);
        } else {
            self.decided.insert(stamp.path.clone(), stamp.clone());
        }
        self.done.insert(stamp.path.clone(), stamp);
    }

    #[doc = include_str!("../docs/api/tracker_decided.md")]
    #[must_use]
    pub fn decided(&self, stamp: &Stamp) -> bool {
        self.decided.get(&stamp.path) == Some(stamp)
    }

    #[doc = include_str!("../docs/api/tracker_failed.md")]
    #[must_use]
    pub fn failed(&self, path: &str) -> bool {
        self.failed.contains(path)
    }

    #[doc = include_str!("../docs/api/tracker_skip.md")]
    pub fn skip(&mut self, found: &[Stamp]) {
        self.done.extend(found.iter().map(|stamp| (stamp.path.clone(), stamp.clone())));
    }

    #[doc = include_str!("../docs/api/tracker_checked.md")]
    #[must_use]
    pub fn checked(&self, path: &str) -> Option<&Stamp> {
        self.done.get(path)
    }

    #[doc = include_str!("../docs/api/tracker_observe.md")]
    pub fn observe(&mut self, moment: Moment, found: Vec<Stamp>) -> Vec<Stamp> {
        let mut before = std::mem::take(&mut self.waiting);
        let mut ready = Vec::new();
        for stamp in self.fresh(found) {
            let since = since(&stamp, before.remove(&stamp.path));
            ready.extend(self.wait(stamp, (since, moment)));
        }
        ready
    }

    fn fresh(&self, found: Vec<Stamp>) -> Vec<Stamp> {
        let fresh = |stamp: &Stamp| self.done.get(&stamp.path) != Some(stamp);
        found.into_iter().filter(fresh).collect()
    }

    fn wait(&mut self, stamp: Stamp, (since, moment): (Option<u64>, Moment)) -> Option<Stamp> {
        if since.is_some_and(|since| moment.now.saturating_sub(since) >= moment.settle) {
            self.done.insert(stamp.path.clone(), stamp.clone());
            return Some(stamp);
        }
        self.waiting.insert(stamp.path.clone(), (stamp, since.unwrap_or(moment.now)));
        None
    }
}

fn since(stamp: &Stamp, before: Option<(Stamp, u64)>) -> Option<u64> {
    before.filter(|(old, _)| old == stamp).map(|(_, since)| since)
}

#[doc = include_str!("../docs/api/record.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    #[doc = include_str!("../docs/api/record_at.md")]
    pub at: u64,
    #[doc = include_str!("../docs/api/record_word.md")]
    pub word: String,
    #[doc = include_str!("../docs/api/record_sha256.md")]
    pub sha256: String,
    #[doc = include_str!("../docs/api/record_stamp.md")]
    pub stamp: Stamp,
}

impl Record {
    #[doc = include_str!("../docs/api/record_line.md")]
    #[must_use]
    pub fn line(&self) -> String {
        let Stamp { path, size, modified } = &self.stamp;
        format!("{}\t{}\t{}\t{size}\t{modified}\t{path}\n", self.at, self.word, self.sha256)
    }

    #[doc = include_str!("../docs/api/record_read.md")]
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        let mut fields = line.strip_suffix('\n')?.splitn(6, '\t');
        let at = fields.next()?.parse().ok()?;
        let word = fields.next()?.to_owned();
        let sha256 = fields.next()?.to_owned();
        Some(Self { at, word, sha256, stamp: stamp(fields)? })
    }
}

fn stamp<'a>(mut fields: impl Iterator<Item = &'a str>) -> Option<Stamp> {
    let size = fields.next()?.parse().ok()?;
    let modified = fields.next()?.parse().ok()?;
    let path = fields.next()?.to_owned();
    Some(Stamp { path, size, modified })
}
