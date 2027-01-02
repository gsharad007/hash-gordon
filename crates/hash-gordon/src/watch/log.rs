use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use hash_gordon_core::{Record, Stamp, Tracker};

use super::names::written;
use crate::{Error, clock, files};

// WHY: well inside what is read back, so that a run has room to add to it
const LOG_MOST: u64 = 16 << 20;
const LOG_KEPT: usize = 8 << 20;

// WHY: a watcher left running for long would otherwise grow its log past what it can read
pub(super) fn trim(log: &Path) -> Result<(), Error> {
    let grown = std::fs::metadata(log).is_ok_and(|data| data.len() > LOG_MOST);
    grown.then(|| remembered(log)).transpose().map(drop)
}

// WHY: a line cut short by a crash would swallow the next one written after it
pub(super) fn remembered(log: &Path) -> Result<Tracker, Error> {
    let found = files::bytes_or_empty(log)?;
    let kept = tidied(whole(&found).map_err(Error::at(log))?);
    if kept.as_bytes() != found {
        files::replace(log, &kept).map_err(Error::at(log))?;
    }
    let damaged = |line| Error::DamagedLog { path: log.to_owned(), line };
    Tracker::read(&kept).map_err(|bad| damaged(bad.0))
}

// WHY: the log names every file that has a record, in watched folders and outside them
pub(super) fn paths(log: &Path) -> BTreeSet<String> {
    let found = files::bytes_or_empty(log).unwrap_or_default();
    let lines = whole(&found).unwrap_or_default().split_inclusive('\n');
    lines.filter_map(Record::read).map(|record| record.stamp.path).collect()
}

// WHY: read and nothing more, for the browser helper may be adding to it this moment
pub(super) fn logged(log: &Path) -> Tracker {
    let found = files::bytes_or_empty(log).unwrap_or_default();
    // WHY: a log that cannot be read holds no answer, and the file is checked
    Tracker::read(whole(&found).unwrap_or_default()).unwrap_or_default()
}

// WHY: the torn line is cut off before decoding, for it may end inside a character
fn whole(log: &[u8]) -> io::Result<&str> {
    let end = log.iter().rposition(|byte| *byte == b'\n').map_or(0, |at| at.saturating_add(1));
    let lines = log.get(..end).unwrap_or_default();
    std::str::from_utf8(lines).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn tidied(whole: &str) -> String {
    let long = u64::try_from(whole.len()).is_ok_and(|length| length > LOG_MOST);
    if long { compacted(whole, LOG_KEPT) } else { whole.to_owned() }
}

// WHY: only the newest line of a path says anything about what is there now
fn compacted(text: &str, most: usize) -> String {
    let read = |line| Record::read(line).map(|record| (line, record.stamp.path));
    let lines: Option<Vec<_>> = text.split_inclusive('\n').map(read).collect();
    lines.map_or_else(|| text.to_owned(), |lines| newest(lines, most))
}

fn newest(lines: Vec<(&str, String)>, most: usize) -> String {
    let mut seen = BTreeSet::new();
    let newest = lines.into_iter().rev().filter(|(_, path)| seen.insert(path.clone()));
    let kept = fitting(newest.map(|(line, _)| line), most);
    kept.into_iter().rev().collect()
}

fn fitting<'a>(newest: impl Iterator<Item = &'a str>, most: usize) -> Vec<&'a str> {
    let mut room = most;
    let fits = newest.map_while(|line| {
        room = room.checked_sub(line.len())?;
        Some(line)
    });
    fits.collect()
}

// WHY: what the browser asks about belongs in the same log, wherever it was saved
pub(crate) fn noted(history: &Path, file: &Path, (word, sha256): (&str, &str)) {
    let Ok(data) = std::fs::metadata(file) else { return };
    let since = data.modified().ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    let modified = since.map_or(0, |since| since.as_secs());
    let stamp = Stamp { path: written(file), size: data.len(), modified };
    let (word, sha256) = (word.to_owned(), sha256.to_owned());
    let line = Record { at: clock::seconds(), word, sha256, stamp }.line();
    added(&history.with_file_name("watch.tsv"), &line);
}

// WHY: the browser still gets its answer when the log fails, and may be all that ever adds to it
fn added(log: &Path, line: &str) {
    drop(files::append(log, line));
    drop(trim(log));
}

#[cfg(test)]
mod tests {
    use super::{LOG_MOST, compacted, tidied, trim, whole};

    const LINE: &str = "1\tUNVERIFIED\t-\t1\t2\ta\n";

    // WHY: whole lines adding up to the limit exactly, one path padded to make up the rest
    fn full() -> String {
        let most = usize::try_from(LOG_MOST).expect("fits");
        let lines = LINE.repeat(most / LINE.len() - 1);
        let rest = most - lines.len() - LINE.len();
        format!("{lines}{}{}\n", LINE.trim_end(), "a".repeat(rest))
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_log_of_exactly_its_limit_is_left_alone() {
        let folder = tempfile::tempdir().expect("a folder");
        let log = folder.path().join("watch.tsv");
        assert_eq!(tidied(&full()), full(), "whole lines up to the limit all stay");
        let torn = format!("{LINE}{}", "x".repeat(full().len() - LINE.len()));
        std::fs::write(&log, &torn).expect("written");
        trim(&log).expect("looked at");
        assert_eq!(std::fs::read_to_string(&log).expect("read"), torn, "not yet");
        std::fs::write(&log, format!("{torn}x")).expect("written");
        trim(&log).expect("trimmed");
        assert_eq!(std::fs::read_to_string(&log).expect("read"), LINE, "past the limit");
    }

    #[test]
    // WHY: a log past its limit is millions of steps to an interpreter, and holds nothing unsafe
    #[cfg_attr(miri, ignore)]
    fn a_log_is_cut_back_only_once_it_is_long() {
        let line = "1\tUNVERIFIED\t-\t1\t2\ta\n";
        let torn = [line.as_bytes(), line.as_bytes(), b"torn \xc3"].concat();
        assert_eq!(whole(&torn).expect("text"), format!("{line}{line}"));
        assert!(whole(b"\xc3\n").is_err(), "a whole line that is not text is damage");
        let many = line.repeat(usize::try_from(LOG_MOST).expect("fits") / line.len() + 1);
        assert_eq!(tidied(&many), line);
    }

    #[test]
    fn a_log_grown_long_keeps_the_newest_line_of_each_path() {
        let line = |at: u64, path: &str| format!("{at}\tUNVERIFIED\t-\t1\t2\t{path}\n");
        let text = [line(1, "a"), line(2, "b"), line(3, "a")].concat();
        assert_eq!(compacted(&text, 1000), [line(2, "b"), line(3, "a")].concat());
        assert_eq!(compacted(&text, line(3, "a").len()), line(3, "a"));
        assert_eq!(compacted("junk\n", 1000), "junk\n", "damage is not hidden");
    }
}
