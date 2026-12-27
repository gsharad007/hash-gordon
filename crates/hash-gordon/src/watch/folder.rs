use std::collections::BTreeSet;
use std::fs::{self, DirEntry};
use std::path::Path;
use std::time::UNIX_EPOCH;

use hash_gordon_core::{Name, SIGNATURE_ENDINGS, Stamp, describes, is_record, listed, unfinished};

const LARGEST_LIST: u64 = 1 << 20;

// WHY: our own records are never checked, and never believed
fn entries(folder: &Path) -> Vec<DirEntry> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    all.filter(|entry| !is_record(&entry.file_name().to_string_lossy())).collect()
}

fn names(entries: &[DirEntry]) -> BTreeSet<String> {
    entries.iter().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
}

pub(super) fn scan(folder: &Path) -> Vec<Stamp> {
    let entries = entries(folder);
    let names = names(&entries);
    let finished = |entry: &&DirEntry| !unfinished(&entry.file_name().to_string_lossy(), &names);
    entries.iter().filter(finished).filter_map(stamp).collect()
}

fn stamp(entry: &DirEntry) -> Option<Stamp> {
    let data = entry.metadata().ok().filter(fs::Metadata::is_file)?;
    let since = data.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let path = entry.path().to_string_lossy().replace(char::is_control, "?");
    Some(Stamp { path, size: data.len(), modified: since.as_secs() })
}

// WHY: a checksum list or signature is evidence about other downloads rather than one to check
pub(super) fn covered(path: &Path) -> Vec<String> {
    let (Some(folder), Some(own)) = (path.parent(), path.file_name().and_then(|own| own.to_str()))
    else {
        return Vec::new();
    };
    let names = names(&entries(folder));
    let near = describes(own, &names).into_iter().filter(|other| speaks(path, own, other));
    near.map(|other| folder.join(other).to_string_lossy().into_owned()).collect()
}

fn speaks(path: &Path, own: &str, other: &str) -> bool {
    let signature = own.rsplit_once('.').is_some_and(|(_, end)| SIGNATURE_ENDINGS.contains(&end));
    signature || named(path, other)
}

fn named(list: &Path, other: &str) -> bool {
    let small = fs::metadata(list).is_ok_and(|data| data.len() <= LARGEST_LIST);
    let text = small.then(|| fs::read_to_string(list).ok()).flatten();
    let found = text.zip(Name::new(other)).map(|(text, name)| listed(&text, name.text()));
    found.is_some_and(|found| found.is_ok_and(|found| !found.is_empty()))
}
