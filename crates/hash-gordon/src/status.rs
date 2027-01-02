use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use hash_gordon_core::{Overview, Status, app_ico};

use crate::{clock, files, plan};

const MARKER: &str = "checking.";
// WHY: longer than the longest check, so only a marker left by a crash is ever this old
const STALE: Duration = Duration::from_mins(15);
// WHY: far more lines than a day of downloads, and quick to read twice a second
const TAIL: u64 = 256 << 10;
const EVERY: Duration = Duration::from_millis(500);

pub(crate) struct Checking(PathBuf);

impl Drop for Checking {
    fn drop(&mut self) {
        // WHY: a marker that stays is ignored once it is old
        drop(std::fs::remove_file(&self.0));
    }
}

// WHY: the app and the browser's helper check in processes of their own, so each leaves a file
pub(crate) fn checking(history: &Path) -> Checking {
    let place = history.with_file_name(format!("{MARKER}{}", std::process::id()));
    // WHY: with no marker the check goes on, and only the icon does not show it
    drop(files::replace(&place, ""));
    Checking(place)
}

#[doc = include_str!("../docs/api/status.md")]
#[must_use]
pub fn status(history: &Path) -> Status {
    if plan::load(history).is_ok_and(|settings| settings.paused) {
        return Status::Paused;
    }
    if busy(history) {
        return Status::Verifying;
    }
    recent(history).status
}

fn recent(history: &Path) -> Overview {
    let log = tail(&history.with_file_name("watch.tsv")).unwrap_or_default();
    Overview::of(&log, clock::seconds())
}

#[doc = include_str!("../docs/api/overview.md")]
#[must_use]
pub fn overview(history: &Path) -> Overview {
    let recent = recent(history);
    match status(history) {
        now @ (Status::Paused | Status::Verifying) => recent.instead(now),
        _ => recent,
    }
}

fn busy(history: &Path) -> bool {
    let folder = history.parent().unwrap_or(history);
    let Ok(entries) = std::fs::read_dir(folder) else { return false };
    let marked = entries
        .flatten()
        .filter(|one| one.file_name().to_str().is_some_and(|name| name.starts_with(MARKER)));
    marked.filter_map(|one| one.metadata().and_then(|data| data.modified()).ok()).any(fresh)
}

fn fresh(written: SystemTime) -> bool {
    written.elapsed().map_or(true, young)
}

fn young(age: Duration) -> bool {
    age < STALE
}

// WHY: a line cut at the start of the tail reads as no record, and is passed over
fn tail(log: &Path) -> io::Result<String> {
    let mut file = File::open(log)?;
    let from = file.metadata()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(from))?;
    let mut bytes = Vec::new();
    file.take(TAIL).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[doc = include_str!("../docs/api/follow.md")]
pub fn follow(history: &Path, show: &mut dyn FnMut(Status) -> bool) {
    while show(status(history)) {
        thread::sleep(EVERY);
    }
}

#[doc = include_str!("../docs/api/live_icon.md")]
#[must_use]
pub fn live_icon(history: &Path, status: Status) -> PathBuf {
    let place = history.with_file_name("icons").join("live.ico");
    changed(&place, &app_ico(status));
    changed(&place.with_extension("txt"), overview(history).text().as_bytes());
    place
}

// WHY: written only when it changes, which is what tells the tray to read it again
fn changed(place: &Path, drawn: &[u8]) {
    if std::fs::read(place).ok().as_deref() != Some(drawn) {
        written(place, drawn);
    }
}

// WHY: a window that finds no file keeps the system's own picture
fn written(place: &Path, drawn: &[u8]) {
    let folder = place.parent().unwrap_or(place);
    drop(std::fs::create_dir_all(folder).and_then(|()| std::fs::write(place, drawn)));
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
