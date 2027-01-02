use std::collections::BTreeSet;
use std::path::{Path, PathBuf, absolute};

use hash_gordon_core::{Settings, Stamp, is_record};

use super::names::{shown, written};
use super::{Watch, folder, log, tell};
use crate::args::{Asked, What};
use crate::places::usual;
use crate::waits::QUICK;
use crate::watch_args::Watching;
use crate::{Error, Outside, Report, files, plan};

const MANY: usize = 3;

pub(crate) fn asked(wanted: &Asked, outside: &Outside<'_>) -> Result<Report, Error> {
    let history = files::history_place(wanted.history.as_deref(), outside.env)?;
    let mut report = Report { code: 0, text: String::new() };
    for path in &wanted.paths {
        let whole = absolute(path).map_err(Error::at(path))?;
        each_asked(wanted.what, (&whole, (&history, outside)), &mut report)?;
    }
    Ok(report)
}

type Here<'a, 'b> = (&'a Path, &'a Outside<'b>);

fn each_asked(
    what: What,
    (path, here): (&Path, Here<'_, '_>),
    report: &mut Report,
) -> Result<(), Error> {
    match what {
        What::Scan => scanned(path, here, report),
        What::Add => added(path, here, report),
    }
}

fn told(text: &str, outside: &Outside<'_>, report: &mut Report) {
    (outside.alert)(text);
    report.text.extend([text, "\n"]);
}

// WHY: someone asked, so each answer is told, whatever the settings say about passes
fn scanned(path: &Path, here: Here<'_, '_>, report: &mut Report) -> Result<(), Error> {
    let (history, outside) = here;
    let settings = plan::load(history)?;
    let found = found(path, settings.depth)?;
    let named = shown(&written(path));
    started(found.len(), &named, (outside, report));
    let answers = checked((here, settings), found, report)?;
    answered(&answers, &named, (outside, report));
    Ok(())
}

// WHY: many files take a while, and until the first answer nothing else says it began
fn started(count: usize, named: &str, (outside, report): Telling<'_, '_>) {
    if count > MANY {
        told(&format!("SCANNING {count} files in {named}"), outside, report);
    }
}

fn answered((passed, alarmed): &Answers, named: &str, (outside, report): Telling<'_, '_>) {
    if passed.is_empty() && !alarmed {
        told(&format!("NOTHING to check in {named}"), outside, report);
    }
    tell::passes(passed, outside.alert);
}

type Telling<'a, 'b> = (&'a Outside<'b>, &'a mut Report);

type Answers = (Vec<String>, bool);

fn checked(
    ((history, outside), settings): (Here<'_, '_>, Settings),
    found: Vec<Stamp>,
    report: &mut Report,
) -> Result<Answers, Error> {
    let wanted = Watching::default();
    let tracker = log::logged(&history.with_file_name("watch.tsv"));
    let mut watch = Watch::new((&wanted, outside), history.to_owned(), (tracker, settings));
    watch.roots = watch.rooted();
    watch.each(found, report)
}

fn found(path: &Path, depth: u64) -> Result<Vec<Stamp>, Error> {
    let data = std::fs::metadata(path).map_err(Error::at(path))?;
    if data.is_dir() {
        return Ok(folder::all(std::iter::once(path), depth));
    }
    let ours = path.file_name().is_some_and(|name| is_record(&name.to_string_lossy()));
    Ok((!ours).then(|| folder::single(path, &data)).flatten().into_iter().collect())
}

impl Watch<'_> {
    fn each(&self, found: Vec<Stamp>, report: &mut Report) -> Result<Answers, Error> {
        let batch: BTreeSet<String> = found.iter().map(|stamp| stamp.path.clone()).collect();
        let before = std::mem::take(&mut report.code);
        let passed: Result<Vec<_>, Error> =
            found.into_iter().map(|stamp| self.settled((stamp, &batch), report)).collect();
        let alarmed = report.code != 0;
        report.code = report.code.max(before);
        Ok((passed?.concat(), alarmed))
    }
}

// WHY: an empty list stands for the downloads folder, which naming another must not drop
fn with_folder(settings: &mut Settings, folder: String, usual: Option<PathBuf>) -> bool {
    if settings.folders.is_empty() {
        let usual = usual.and_then(|usual| usual.to_str().map(str::to_owned));
        settings.folders.extend(usual);
    }
    let new = !settings.folders.contains(&folder);
    settings.folders.extend(new.then_some(folder));
    new
}

fn added(path: &Path, here: Here<'_, '_>, report: &mut Report) -> Result<(), Error> {
    let missing = || Error::NoFolder(path.to_owned());
    let folder = path.is_dir().then_some(path).ok_or_else(missing)?;
    let folder = crate::autostart::text(folder)?;
    let said = if listed(&folder, here)? { "WATCHING" } else { "ALREADY watching" };
    told(&format!("{said} {folder}: new downloads there are checked"), here.1, report);
    Ok(())
}

// WHY: several folders chosen at once start as many programs, which take turns here
fn listed(folder: &str, (history, outside): Here<'_, '_>) -> Result<bool, Error> {
    let _turn = files::locked(&plan::settings_place(history), QUICK)?;
    let mut settings = plan::load(history)?;
    let new = with_folder(&mut settings, folder.to_owned(), usual(outside.env));
    if new {
        plan::save(history, &settings)?;
    }
    Ok(new)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use hash_gordon_core::Settings;

    use super::with_folder;

    #[test]
    fn the_first_added_folder_keeps_the_usual_one_and_none_is_added_twice() {
        let mut settings = Settings::default();
        let usual = Some(PathBuf::from("/h/Downloads"));
        assert!(with_folder(&mut settings, "/x".to_owned(), usual.clone()), "new");
        assert!(!with_folder(&mut settings, "/x".to_owned(), usual.clone()), "there");
        assert!(!with_folder(&mut settings, "/h/Downloads".to_owned(), usual), "usual");
        assert_eq!(settings.folders, ["/h/Downloads", "/x"]);
    }
}
