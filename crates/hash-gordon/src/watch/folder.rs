use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, DirEntry, Metadata};
use std::path::Path;
use std::time::UNIX_EPOCH;

use hash_gordon_core::{
    Name, SIGNATURE_ENDINGS, Stamp, describes, is_record, listed, may_describe, unfinished,
};

use super::names::{real, written};
use crate::held;

// WHY: deeper than any download folder goes, and shallow enough for the walk to recurse
const DEEPEST: u64 = 64;

// WHY: our own records are never checked, and never believed
fn entries(folder: &Path) -> Vec<DirEntry> {
    // WHY: what cannot be listed or has just gone is passed over, and looked at again next time
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    all.filter(|entry| !is_record(&entry.file_name().to_string_lossy())).collect()
}

fn named_in(entries: &[DirEntry]) -> BTreeSet<String> {
    entries.iter().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
}

// WHY: watched folders may hold one another, and a file seen twice would never be still
pub(crate) fn all<'a>(folders: impl Iterator<Item = &'a Path>, depth: u64) -> Vec<Stamp> {
    let found = folders.flat_map(|folder| scan(folder, depth.min(DEEPEST)));
    let once: BTreeMap<String, Stamp> = found.map(|stamp| (stamp.path.clone(), stamp)).collect();
    once.into_values().collect()
}

fn scan(folder: &Path, depth: u64) -> Vec<Stamp> {
    let entries = entries(folder);
    let names = named_in(&entries);
    let wanted = finished(&entries, &names);
    let files = wanted.iter().copied().filter_map(stamp);
    files.chain(below(&wanted, depth)).collect()
}

fn finished<'a>(entries: &'a [DirEntry], names: &BTreeSet<String>) -> Vec<&'a DirEntry> {
    let done = |entry: &&DirEntry| !unfinished(&entry.file_name().to_string_lossy(), names);
    entries.iter().filter(done).collect()
}

// WHY: the entry's own type is used, so that a link cannot lead the walk away or in circles
fn below(entries: &[&DirEntry], depth: u64) -> Vec<Stamp> {
    let Some(deeper) = depth.checked_sub(1) else { return Vec::new() };
    let folders = entries.iter().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
    folders.flat_map(|entry| scan(&entry.path(), deeper)).collect()
}

// WHY: what has gone or cannot be asked about is looked at again next time
fn stamp(entry: &DirEntry) -> Option<Stamp> {
    // WHY: a browser holds a download's name with an empty file until the whole of it has arrived
    let (size, modified) = measured(&entry.metadata().ok()?)?;
    Some(Stamp { path: written(&entry.path()), size, modified })
}

pub(super) fn single(path: &Path, data: &Metadata) -> Option<Stamp> {
    let (size, modified) = measured(data)?;
    Some(Stamp { path: written(path), size, modified })
}

fn measured(data: &Metadata) -> Option<(u64, u64)> {
    let since = data.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    (data.is_file() && data.len() > 0).then_some((data.len(), since.as_secs()))
}

// WHY: a file waiting its turn may be being written again, and is then found again once still
pub(super) fn unchanged(found: &Stamp) -> bool {
    let path = real(&found.path);
    let now = fs::symlink_metadata(&path).ok().and_then(|data| measured(&data));
    now == Some((found.size, found.modified)) && !awaited(&path)
}

fn awaited(path: &Path) -> bool {
    [".part", ".aria2"].iter().any(|ending| {
        let mut beside = path.as_os_str().to_owned();
        beside.push(ending);
        Path::new(&beside).exists()
    })
}

// WHY: a checksum list or signature is evidence about other downloads rather than one to check
pub(super) fn covered(path: &Path) -> Vec<String> {
    let Some((folder, own)) = listing(path) else { return Vec::new() };
    let names = named_in(&entries(folder));
    let near = describes(own, &names).into_iter().filter(|other| speaks(path, own, other));
    near.map(|other| written(&folder.join(other))).collect()
}

fn listing(path: &Path) -> Option<(&Path, &str)> {
    let own = path.file_name()?.to_str().filter(|own| may_describe(own))?;
    Some((path.parent()?, own))
}

fn speaks(path: &Path, own: &str, other: &str) -> bool {
    let signature = own.rsplit_once('.').is_some_and(|(_, end)| SIGNATURE_ENDINGS.contains(&end));
    signature || named(path, other)
}

fn named(list: &Path, other: &str) -> bool {
    // WHY: a list that cannot be read names nothing, and the download is waited for no longer
    let text = held::beside(list).ok().and_then(|bytes| String::from_utf8(bytes).ok());
    let found = text.zip(Name::new(other)).map(|(text, name)| listed(&text, name.text()));
    found.is_some_and(|found| found.is_ok_and(|found| !found.is_empty()))
}
