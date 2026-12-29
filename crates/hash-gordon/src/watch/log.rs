use std::collections::BTreeSet;
use std::path::Path;

use hash_gordon_core::{Record, Tracker};

use crate::{Error, files};

// WHY: well inside what is read back, so that a run has room to add to it
pub(super) const LOG_MOST: u64 = 16 << 20;
const LOG_KEPT: usize = 8 << 20;

// WHY: a line cut short by a crash would swallow the next one written after it
pub(super) fn remembered(log: &Path) -> Result<Tracker, Error> {
    let text = files::text_or_empty(log)?;
    let kept = tidied(&text);
    if kept != text {
        files::replace(log, &kept).map_err(Error::at(log))?;
    }
    let damaged = |line| Error::DamagedLog { path: log.to_owned(), line };
    Tracker::read(&kept).map_err(|bad| damaged(bad.0))
}

fn tidied(text: &str) -> String {
    let end = text.rfind('\n').map_or(0, |at| at.saturating_add(1));
    let whole = text.get(..end).unwrap_or_default();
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

#[cfg(test)]
mod tests {
    use super::{LOG_MOST, compacted, tidied};

    #[test]
    // WHY: a log past its limit is millions of steps to an interpreter, and holds nothing unsafe
    #[cfg_attr(miri, ignore)]
    fn a_log_is_cut_back_only_once_it_is_long() {
        let line = "1\tUNVERIFIED\t-\t1\t2\ta\n";
        assert_eq!(tidied(&format!("{line}{line}torn")), format!("{line}{line}"));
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
