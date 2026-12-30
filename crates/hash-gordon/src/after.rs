use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::Path;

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
    if then.record {
        recorded(file, outcome, &mut said);
    }
    said
}

fn recorded(file: &Path, outcome: &Outcome, said: &mut Said) {
    match written(file, &text(file, outcome, said), said.mark) {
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

fn written(file: &Path, text: &str, mark: Mark) -> io::Result<()> {
    let name = file.file_name().and_then(|name| name.to_str());
    let name = name.ok_or(io::ErrorKind::InvalidFilename)?;
    for other in Mark::ALL.into_iter().filter(|&other| other != mark) {
        gone(&file.with_file_name(other.record(name)))?;
    }
    replaced(&file.with_file_name(mark.record(name)), text)
}

fn gone(place: &Path) -> io::Result<()> {
    let absent = |error: &io::Error| error.kind() == io::ErrorKind::NotFound;
    fs::remove_file(place).or_else(|error| absent(&error).then_some(()).ok_or(error))
}

// WHY: a download folder may hold a link planted under either name, which must not be followed
fn replaced(place: &Path, text: &str) -> io::Result<()> {
    let mut fresh = place.as_os_str().to_owned();
    fresh.push(".part");
    let fresh = Path::new(&fresh);
    gone(fresh)?;
    File::options().write(true).create_new(true).open(fresh)?.write_all(text.as_bytes())?;
    fs::rename(fresh, place)
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
