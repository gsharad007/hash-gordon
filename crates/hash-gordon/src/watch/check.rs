use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use hash_gordon_core::{Algorithm, Record, Stamp};

use super::names::{real, shown, written};
use super::{Watch, folder};
use crate::Error;
use crate::after::after;
use crate::status::checking;
use crate::{Outcome, Report, Request, clock, files, origin, verify};

struct Notice {
    text: String,
    alarm: bool,
}

impl Watch<'_> {
    pub(super) fn settled(
        &self,
        (stamp, batch): (Stamp, &BTreeSet<String>),
        report: &mut Report,
    ) -> Result<Vec<String>, Error> {
        let covered = folder::covered(&real(&stamp.path));
        if covered.is_empty() {
            return Ok(self.check(stamp, report)?.into_iter().collect());
        }
        self.log(&record(("LIST", "-".to_owned()), stamp), report)?;
        self.again(covered.iter().filter(|path| !batch.contains(*path)), report)
    }

    // WHY: what was checked before its list or signature arrived is checked against it now
    fn again<'b>(
        &self,
        covered: impl Iterator<Item = &'b String>,
        report: &mut Report,
    ) -> Result<Vec<String>, Error> {
        let mut passed = Vec::new();
        for stamp in covered.filter_map(|path| self.tracker.checked(path)) {
            passed.extend(self.check(stamp.clone(), report)?);
        }
        Ok(passed)
    }

    fn log(&self, record: &Record, report: &mut Report) -> Result<(), Error> {
        files::append(&self.history.with_file_name("watch.tsv"), &record.line())?;
        report.text.push_str(&record.line());
        Ok(())
    }

    fn check(&self, stamp: Stamp, report: &mut Report) -> Result<Option<String>, Error> {
        let (record, notice) = self.examined(stamp);
        self.log(&record, report)?;
        if notice.alarm {
            (self.outside.alert)(&notice.text);
            report.code = 1;
        }
        Ok((!notice.alarm).then_some(notice.text))
    }

    fn examined(&self, stamp: Stamp) -> (Record, Notice) {
        let _under_way = checking(&self.history);
        match verify(&self.request(&stamp), self.outside.env, self.outside.fetch) {
            Ok(outcome) => self.checked(stamp, &outcome),
            Err(why) => unchecked(stamp, &why.to_string()),
        }
    }

    fn checked(&self, stamp: Stamp, outcome: &Outcome) -> (Record, Notice) {
        let file = real(&stamp.path);
        let checked = (file.as_path(), outcome);
        let said = after(self.outside, checked, self.settings.then);
        let text = format!("{} {}: {}", said.word, shown(&stamp.path), said.reason);
        let sha256 = outcome.file.hex(Algorithm::Sha256);
        (record((said.word, sha256), stamp), Notice { text, alarm: said.alarm })
    }

    fn request(&self, stamp: &Stamp) -> Request {
        let online = self.settings.online;
        let file = real(&stamp.path);
        let url = asked_address(&file).filter(|_| online);
        let name = file.file_name().and_then(unclean);
        let known_as = self.nested(&file).then(|| PathBuf::from(&stamp.path));
        Request { file, name, known_as, url, online, ..self.asked() }
    }

    // WHY: one name in two unpacked folders is two files, so only what lies on top goes by name
    fn nested(&self, file: &Path) -> bool {
        !self.roots.iter().any(|root| file.parent() == Some(root.as_path()))
    }

    // WHY: a download without a signature of its own is no error to the watcher
    fn asked(&self) -> Request {
        let key = self.settings.key.as_ref().map(PathBuf::from);
        let history = Some(self.history.clone());
        Request { history, key, signature_optional: true, ..Request::default() }
    }
}

fn asked_address(path: &Path) -> Option<PathBuf> {
    origin::of(path).map(PathBuf::from)
}

// WHY: the history holds plain text, so another name is remembered by the way it is written here
fn unclean(name: &OsStr) -> Option<PathBuf> {
    let written = written(Path::new(name));
    (name != OsStr::new(&written)).then(|| written.into())
}

fn record((word, sha256): (&str, String), stamp: Stamp) -> Record {
    Record { at: clock::seconds(), word: word.to_owned(), sha256, stamp }
}

fn unchecked(stamp: Stamp, why: &str) -> (Record, Notice) {
    let text = format!("ERROR {}: {why}", shown(&stamp.path));
    (record(("ERROR", "-".to_owned()), stamp), Notice { text, alarm: true })
}
