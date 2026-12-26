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
