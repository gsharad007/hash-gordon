use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use hash_gordon_core::{Mark, Note, Then, described, shown_address, source_line};

use crate::{Outcome, Outside, Scan, clock, emblem, origin};

pub(crate) struct Said {
    pub(crate) word: &'static str,
    pub(crate) reason: String,
    pub(crate) details: Vec<String>,
    pub(crate) mark: Mark,
    pub(crate) alarm: bool,
}

pub(crate) fn said(outcome: &Outcome) -> Said {
    let (word, reason) = described(outcome.verdict);
    let word = if outcome.flagged() { "MALWARE" } else { word };
    let details = outcome.sources.iter().map(|source| source_line(source, &outcome.file)).collect();
    let (alarm, reason) = (outcome.code() == 1, reason.to_owned());
    let mark = if alarm { Mark::Failed } else { Mark::of(outcome.verdict) };
    Said { word, reason, details, mark, alarm }
}

impl Said {
    fn scanned(&mut self, scan: Scan) {
        let line = match scan {
            Scan::Passed(who) => format!("antivirus {who}: nothing found"),
            Scan::Failed(who) => format!("antivirus {who}: could not scan"),
            Scan::Absent => "antivirus: none found on this computer".to_owned(),
            Scan::Flagged(who) => self.flagged(&who),
        };
        self.details.push(line + "\n");
    }

    fn flagged(&mut self, who: &str) -> String {
        (self.word, self.mark, self.alarm) = ("MALWARE", Mark::Failed, true);
        self.reason = format!("{who} did not pass it");
        format!("antivirus {who}: DID NOT PASS IT")
    }
}

fn noted(file: &Path, outcome: &Outcome) -> Said {
    let mut said = said(outcome);
    let line = |address: String| format!("downloaded from {}\n", shown_address(&address));
    said.details.extend(origin::of(file).map(line));
    said
}

pub(crate) type Checked<'a> = (&'a Path, &'a Outcome);

pub(crate) fn after(outside: &Outside<'_>, (file, outcome): Checked<'_>, then: Then) -> Said {
    let mut said = noted(file, outcome);
    if then.scan {
        said.scanned((outside.scan)(file));
    }
    if then.record.keep {
        recorded((file, then.record.hide), outcome, &mut said);
    }
    said
}

fn recorded((file, hide): (&Path, bool), outcome: &Outcome, said: &mut Said) {
    match written((file, hide), &text(file, outcome, said), said.mark) {
        Ok(()) => emblem::set(Path::new("gio"), file, said.mark),
        Err(error) => said.details.push(format!("record not written: {error}\n")),
    }
}

fn text(file: &Path, outcome: &Outcome, said: &Said) -> String {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let (word, reason, details) = (said.word, said.reason.as_str(), said.details.as_slice());
    let at = clock::seconds();
    Note { name: &name, word, reason, at, details, file: &outcome.file }.text()
}

// WHY: a leading dot hides the file on Linux, and marks it as one to leave alone on Windows too
fn named(record: String, hide: bool) -> String {
    if hide { format!(".{record}") } else { record }
}

// WHY: an earlier answer, or the same one under the other kind of name, would contradict this
fn cleared(file: &Path, name: &str, kept: &Path) -> io::Result<()> {
    records(file, name).filter(|place| place != kept).try_for_each(|place| gone(&place))
}

// WHY: an older program left its record under another name, which then contradicts the newer one
pub(crate) fn tidied(file: &Path) {
    let Some(name) = file.file_name().and_then(|name| name.to_str()) else { return };
    let mut found: Vec<_> = records(file, name).filter_map(dated_record).collect();
    found.sort();
    found.pop();
    for (_, place) in found {
        // WHY: one that cannot be removed is tried again at the next start
        drop(gone(&place));
    }
}

fn dated_record(place: PathBuf) -> Option<(SystemTime, PathBuf)> {
    let data = fs::symlink_metadata(&place).ok().filter(fs::Metadata::is_file)?;
    Some((data.modified().ok()?, place))
}

fn records<'a>(file: &'a Path, name: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    let records = Mark::ALL.into_iter().map(|mark| mark.record(name));
    let either = records.flat_map(|record| [format!(".{record}"), record]);
    either.map(|one| file.with_file_name(one))
}

fn written((file, hide): (&Path, bool), text: &str, mark: Mark) -> io::Result<()> {
    let name = file.file_name().and_then(|name| name.to_str());
    let name = name.ok_or(io::ErrorKind::InvalidFilename)?;
    let place = file.with_file_name(named(mark.record(name), hide));
    cleared(file, name, &place)?;
    replaced((&place, hide), text)
}

pub(crate) fn gone(place: &Path) -> io::Result<()> {
    let absent = |error: &io::Error| error.kind() == io::ErrorKind::NotFound;
    fs::remove_file(place).or_else(|error| absent(&error).then_some(()).ok_or(error))
}

// WHY: a download folder may hold a link planted under either name, which must not be followed
fn replaced((place, hide): (&Path, bool), text: &str) -> io::Result<()> {
    let mut fresh = place.as_os_str().to_owned();
    fresh.push(".part");
    let fresh = Path::new(&fresh);
    gone(fresh)?;
    created(fresh, hide)?.write_all(text.as_bytes())?;
    fs::rename(fresh, place)
}

fn created(place: &Path, hide: bool) -> io::Result<File> {
    let mut wanted = File::options();
    wanted.write(true).create_new(true);
    // WHY: the attribute Explorer leaves out of a folder unless hidden items are shown
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::attributes(&mut wanted, if hide { 2 } else { 0 });
    #[cfg(not(windows))]
    let _ = hide;
    wanted.open(place)
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
