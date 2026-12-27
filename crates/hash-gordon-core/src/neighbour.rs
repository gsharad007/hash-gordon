use std::collections::BTreeSet;

use crate::Algorithm;

#[doc = include_str!("../docs/api/is_signature.md")]
pub const SIGNATURE_ENDINGS: [&str; 4] = ["minisig", "sig", "asc", "gpg"];

#[doc = include_str!("../docs/api/lists.md")]
#[must_use]
pub fn lists(candidate: &str, name: &str) -> bool {
    let lower = candidate.to_ascii_lowercase();
    let own = candidate.strip_prefix(name).and_then(|rest| rest.strip_prefix('.'));
    own.is_some_and(names_an_algorithm) || shared(&lower)
}

fn names_an_algorithm(ending: &str) -> bool {
    let lower = ending.to_ascii_lowercase();
    let bare = lower.strip_suffix(".txt").unwrap_or(&lower);
    let bare = bare.strip_suffix("sum").unwrap_or(bare);
    Algorithm::named(bare).is_some() || bare == "b2" || bare == "b3"
}

fn shared(lower: &str) -> bool {
    let bare = lower.strip_suffix(".txt").unwrap_or(lower);
    bare.ends_with("sums") || bare.ends_with("checksums")
}

fn signs(candidate: &str, name: &str) -> bool {
    let ending = candidate.strip_prefix(name).and_then(|rest| rest.strip_prefix('.'));
    ending.is_some_and(|ending| SIGNATURE_ENDINGS.contains(&ending))
}

#[doc = include_str!("../docs/api/describes.md")]
#[must_use]
pub fn describes<'a>(candidate: &str, names: &'a BTreeSet<String>) -> BTreeSet<&'a str> {
    let about = |of: &str| {
        let covered = |name: &&String| *name != of && (lists(of, name) || signs(of, name));
        names.iter().filter(covered).map(String::as_str).collect::<Vec<&'a str>>()
    };
    let near = about(candidate);
    let far: Vec<&str> = near.iter().flat_map(|name| about(name)).collect();
    near.into_iter().chain(far).filter(|name| *name != candidate).collect()
}

#[doc = include_str!("../docs/api/may_describe.md")]
#[must_use]
pub fn may_describe(name: &str) -> bool {
    let ending = name.strip_suffix(".txt").unwrap_or(name).rsplit_once('.').map(|(_, end)| end);
    let signature = name.rsplit_once('.').is_some_and(|(_, end)| SIGNATURE_ENDINGS.contains(&end));
    signature || ending.is_some_and(names_an_algorithm) || shared(&name.to_ascii_lowercase())
}
