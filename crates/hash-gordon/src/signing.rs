use std::io::Read;
use std::path::{Path, PathBuf};

use hash_gordon_core::{Fingerprint, Hasher, SIGNATURE_ENDINGS, Signed};

use crate::Request;
use crate::files;
use crate::gather::List;
use crate::signature::Signer;

pub(crate) struct Checked {
    pub(crate) file: Fingerprint,
    pub(crate) signed: Signed,
}

#[derive(Default)]
struct Signing {
    lists: Vec<(usize, Signer)>,
    file: Option<Signer>,
}

fn with_ending(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(ending);
    name.into()
}

fn signatures_of(path: &Path) -> impl Iterator<Item = PathBuf> {
    let beside = SIGNATURE_ENDINGS.into_iter().map(|ending| with_ending(path, ending));
    beside.filter(|signature| signature.is_file())
}

pub(crate) fn beside_any(wanted: &Request, lists: &[List]) -> bool {
    let paths = lists.iter().map(|list| list.path.as_path()).chain([wanted.file.as_path()]);
    paths.flat_map(signatures_of).next().is_some()
}

pub(crate) fn check(wanted: &Request, lists: &mut [List]) -> Result<Checked, String> {
    let signing = signing(wanted, lists)?;
    let listed_well = check_lists(&signing, lists)?;
    let (file, mine) = read_file(&wanted.file, signing.file.as_ref())?;
    let signed = if listed_well { mine } else { Signed::Wrong };
    Ok(Checked { file, signed })
}

fn signing(wanted: &Request, lists: &[List]) -> Result<Signing, String> {
    match (&wanted.signature, &wanted.key) {
        (None, None) => Ok(Signing::default()),
        (Some(_), None) => Err("--signature needs --key".to_owned()),
        (Some(signature), Some(key)) => Ok(named(wanted, Signer::read(signature, key)?)),
        (None, Some(key)) => discovered(wanted, lists, key),
    }
}

fn named(wanted: &Request, signer: Signer) -> Signing {
    if wanted.checksums.is_some() {
        Signing { lists: vec![(0, signer)], file: None }
    } else {
        Signing { lists: Vec::new(), file: Some(signer) }
    }
}

fn discovered(wanted: &Request, lists: &[List], key: &Path) -> Result<Signing, String> {
    let signing = found(wanted, lists, key)?;
    let any = signing.file.is_some() || !signing.lists.is_empty();
    let enough = any || wanted.signature_optional;
    let missing = || "no signature for this key was found beside the file".to_owned();
    enough.then_some(signing).ok_or_else(missing)
}

fn found(wanted: &Request, lists: &[List], key: &Path) -> Result<Signing, String> {
    let mut signing = Signing { lists: Vec::new(), file: fitting(&wanted.file, key)? };
    for (index, list) in lists.iter().enumerate() {
        signing.lists.extend(fitting(&list.path, key)?.map(|signer| (index, signer)));
    }
    Ok(signing)
}

fn fitting(path: &Path, key: &Path) -> Result<Option<Signer>, String> {
    for signature in signatures_of(path) {
        let signer = Signer::read(&signature, key)?;
        if signer.fits() {
            return Ok(Some(signer));
        }
    }
    Ok(None)
}

fn check_lists(signing: &Signing, lists: &mut [List]) -> Result<bool, String> {
    let mut all_good = true;
    for (index, signer) in &signing.lists {
        let Some(list) = lists.get_mut(*index) else { continue };
        list.signed = signer.check(&mut list.bytes.as_slice(), &mut |_| {})?;
        all_good &= list.signed;
    }
    Ok(all_good)
}

fn read_file(path: &Path, signer: Option<&Signer>) -> Result<(Fingerprint, Signed), String> {
    let Some(signer) = signer else { return Ok((files::fingerprint(path)?, Signed::Nothing)) };
    let mut file: Box<dyn Read> = Box::new(files::open(path)?);
    let mut hasher = Hasher::default();
    let good = signer.check(&mut file, &mut |piece| hasher.update(piece))?;
    let covered = if good { Signed::File } else { Signed::Wrong };
    Ok((hasher.finish(), covered))
}
