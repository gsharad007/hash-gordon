use std::io::Read;
use std::path::Path;

use hash_gordon_core::{Claim, Digest, Fingerprint, Hasher, Name, Signed, listed};

use crate::args::Verify;
use crate::files;
use crate::signature::Signer;

struct List<'a> {
    path: &'a Path,
    bytes: Vec<u8>,
}

pub(crate) fn examine(wanted: &Verify) -> Result<(Claim, Fingerprint), String> {
    let signer = signer(wanted)?;
    let name = name_of(wanted)?;
    let list = wanted.checksums.as_deref().map(list).transpose()?;
    let (file, covered) = signed(wanted, signer.as_ref(), list.as_ref())?;
    let published = published(wanted, &name, list)?;
    Ok((Claim { name, published, accept_change: wanted.accept_change, signed: covered }, file))
}

fn signer(wanted: &Verify) -> Result<Option<Signer>, String> {
    match (&wanted.signature, &wanted.key, &wanted.expect) {
        (None, None, _) => Ok(None),
        (Some(signature), Some(key), None) => Signer::read(signature, key).map(Some),
        (Some(_), Some(_), Some(_)) => Err("--expect is not signed: leave it out".to_owned()),
        _ => Err("--signature and --key go together".to_owned()),
    }
}

fn list(path: &Path) -> Result<List<'_>, String> {
    Ok(List { path, bytes: files::bytes(path)? })
}

fn signed(
    wanted: &Verify,
    key: Option<&Signer>,
    list: Option<&List<'_>>,
) -> Result<(Fingerprint, Signed), String> {
    match (key, list) {
        (None, _) => Ok((files::fingerprint(&wanted.file)?, Signed::Nothing)),
        (Some(signer), Some(list)) => {
            let good = signer.check(&mut list.bytes.as_slice(), &mut |_| {})?;
            Ok((files::fingerprint(&wanted.file)?, verdict_of(good, Signed::List)))
        }
        (Some(signer), None) => signed_file(signer, &wanted.file),
    }
}

fn signed_file(signer: &Signer, path: &Path) -> Result<(Fingerprint, Signed), String> {
    let mut file: Box<dyn Read> = Box::new(files::open(path)?);
    let mut hasher = Hasher::default();
    let good = signer.check(&mut file, &mut |piece| hasher.update(piece))?;
    Ok((hasher.finish(), verdict_of(good, Signed::File)))
}

const fn verdict_of(good: bool, covered: Signed) -> Signed {
    if good { covered } else { Signed::Wrong }
}

fn name_of(wanted: &Verify) -> Result<Name, String> {
    let own = || wanted.file.file_name().map(Path::new);
    let chosen = wanted.name.as_deref().or_else(own);
    let name = chosen.and_then(Path::to_str).and_then(Name::new);
    name.ok_or_else(|| "the file has no usable name: give one with --name".to_owned())
}

fn published(
    wanted: &Verify,
    name: &Name,
    list: Option<List<'_>>,
) -> Result<Option<Vec<Digest>>, String> {
    let list = list.map(|list| from_list(list, name)).transpose()?;
    let Some(expected) = &wanted.expect else { return Ok(list) };
    let value = expected.to_str().and_then(Digest::parse);
    let value = value.ok_or("--expect wants 64 or 128 hex digits")?;
    Ok(Some(list.into_iter().flatten().chain([value]).collect()))
}

fn from_list(list: List<'_>, name: &Name) -> Result<Vec<Digest>, String> {
    let path = list.path.display();
    let text = String::from_utf8(list.bytes).map_err(|_| format!("{path}: not text"))?;
    let found = listed(&text, name.text());
    found.map_err(|bad| format!("{path}: line {} is not a checksum", bad.0))
}
