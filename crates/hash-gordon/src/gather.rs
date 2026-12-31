use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use hash_gordon_core::{Claim, Digest, Fingerprint, Found, Name, Origin, Source, listed, lists};

use crate::files;
use crate::held;
use crate::online::{self, Fetch};
use crate::signing;
use crate::{Error, Usage};
use crate::{Left, Request, Unreadable};

// WHY: each is read and reported, and a folder of thousands would be both slow and unreadable
const MOST_LISTS: usize = 32;

pub(crate) struct Gathered {
    pub(crate) claim: Claim,
    pub(crate) file: Fingerprint,
    pub(crate) left: Left,
}

pub(crate) struct List {
    pub(crate) path: PathBuf,
    pub(crate) bytes: Vec<u8>,
    asked: bool,
    pub(crate) signed: bool,
}

pub(crate) fn gather(wanted: &Request, fetch: Fetch<'_>) -> Result<Gathered, Error> {
    let name = name_of(wanted)?;
    online::permitted(wanted)?;
    let mut lists = found_lists(wanted)?;
    let checked = signing::check(wanted, &mut lists)?;
    let sources = sources((wanted, &name), (&lists, &checked.file), fetch)?;
    let (name, accept_change, signed) = (known(wanted, name), wanted.accept_change, checked.signed);
    let claim = Claim { name, sources, accept_change, signed };
    Ok(gathered(wanted, &lists, (claim, checked.file)))
}

fn gathered(wanted: &Request, lists: &[List], (claim, file): (Claim, Fingerprint)) -> Gathered {
    let signature = wanted.key.is_none() && signing::beside_any(wanted, lists);
    Gathered { claim, file, left: Left { signature, online: !wanted.online } }
}

fn name_of(wanted: &Request) -> Result<Name, Error> {
    let own = || wanted.file.file_name().map(Path::new);
    let chosen = wanted.name.as_deref().or_else(own);
    let name = chosen.and_then(Path::to_str).and_then(Name::new);
    name.ok_or(Error::NoName)
}

// WHY: lists still name the file as it is called, whatever the history knows it by
fn known(wanted: &Request, name: Name) -> Name {
    wanted.known_as.as_deref().and_then(Path::to_str).and_then(Name::new).unwrap_or(name)
}

fn folder_of(path: &Path) -> &Path {
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty());
    parent.unwrap_or_else(|| Path::new("."))
}

fn found_lists(wanted: &Request) -> Result<Vec<List>, Error> {
    let asked = wanted.checksums.as_deref().map(asked_list).transpose()?;
    let taken = asked.as_ref().and_then(|list| fs::canonicalize(&list.path).ok());
    let fresh = |path: &PathBuf| fs::canonicalize(path).ok() != taken;
    let beside = few_beside(&wanted.file)?.into_iter().filter(fresh).filter_map(found_list);
    Ok(asked.into_iter().chain(beside).collect())
}

fn few_beside(file: &Path) -> Result<Vec<PathBuf>, Error> {
    let found = beside(file);
    let few = found.len() <= MOST_LISTS;
    few.then_some(found).ok_or(Error::TooManyLists(MOST_LISTS))
}

fn asked_list(path: &Path) -> Result<List, Error> {
    Ok(List { path: path.to_owned(), bytes: files::bytes(path)?, asked: true, signed: false })
}

// WHY: a list that was only found beside the file is passed over when it cannot be one
fn found_list(path: PathBuf) -> Option<List> {
    let bytes = held::beside(&path).ok()?;
    Some(List { path, bytes, asked: false, signed: false })
}

fn beside(file: &Path) -> Vec<PathBuf> {
    let Some(name) = file.file_name().and_then(OsStr::to_str) else { return Vec::new() };
    // WHY: a folder that cannot be listed has no lists to offer, and the file is still checked
    let entries = fs::read_dir(folder_of(file)).into_iter().flatten().flatten();
    let mut found: Vec<PathBuf> = entries
        .filter(|entry| entry.file_name().to_str().is_some_and(|other| lists(other, name)))
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

type Seen<'a> = (&'a [List], &'a Fingerprint);

fn sources(
    (wanted, name): (&Request, &Name),
    (lists, file): Seen<'_>,
    fetch: Fetch<'_>,
) -> Result<Vec<Source>, Error> {
    let read = lists.iter().map(|list| from_list(list, name, &wanted.file));
    let mut said: Vec<Source> = read.collect::<Result<_, _>>()?;
    said.extend(wanted.expect.as_deref().map(expected).transpose()?);
    if wanted.online {
        said.extend(online::ask(wanted.url.as_deref(), file, fetch));
    }
    Ok(said)
}

fn from_list(list: &List, name: &Name, file: &Path) -> Result<Source, Error> {
    let label = list.path.display().to_string();
    let found =
        read_list(list, name).map_err(|why| Error::List { path: list.path.clone(), why })?;
    Ok(Source { label, origin: origin(&list.path, file), signed: list.signed, found })
}

fn read_list(list: &List, name: &Name) -> Result<Found, Unreadable> {
    let unavailable = |why: Unreadable| Found::Unavailable(why.to_string());
    let unreadable = |why| if list.asked { Err(why) } else { Ok(unavailable(why)) };
    entries(&list.bytes, name).map_or_else(unreadable, |found| Ok(Found::Values(found)))
}

fn origin(list: &Path, file: &Path) -> Origin {
    let folder = |path| fs::canonicalize(folder_of(path)).ok();
    if folder(list) == folder(file) { Origin::Download } else { Origin::Given }
}

fn entries(bytes: &[u8], name: &Name) -> Result<Vec<Digest>, Unreadable> {
    let text = std::str::from_utf8(bytes).map_err(|_| Unreadable::NotText)?;
    let found = listed(text, name.text());
    found.map_err(|bad| Unreadable::Line(bad.0))
}

fn expected(value: &Path) -> Result<Source, Error> {
    let digest = value.to_str().and_then(Digest::parse);
    let digest = digest.ok_or(Usage::Expect)?;
    let found = Found::Values(vec![digest]);
    Ok(Source { label: "--expect".to_owned(), origin: Origin::Given, signed: false, found })
}
