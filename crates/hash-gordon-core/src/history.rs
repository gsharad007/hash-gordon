use std::collections::BTreeMap;

use crate::digest::{bytes, hex};
use crate::{BadLine, Digest, Fault, Fingerprint, Proof, Verdict, Why};

#[doc = include_str!("../docs/api/name.md")]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Name(String);

impl Name {
    #[doc = include_str!("../docs/api/name_new.md")]
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        let usable = !name.is_empty() && !name.chars().any(char::is_control);
        usable.then(|| Self(name.to_owned()))
    }

    #[doc = include_str!("../docs/api/name_text.md")]
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

#[doc = include_str!("../docs/api/claim.md")]
#[derive(Clone, Debug)]
pub struct Claim {
    #[doc = include_str!("../docs/api/claim_name.md")]
    pub name: Name,
    #[doc = include_str!("../docs/api/claim_published.md")]
    pub published: Option<Vec<Digest>>,
    #[doc = include_str!("../docs/api/claim_accept_change.md")]
    pub accept_change: bool,
    #[doc = include_str!("../docs/api/claim_signed.md")]
    pub signed: Signed,
}

#[doc = include_str!("../docs/api/signed.md")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Signed {
    #[default]
    #[doc = include_str!("../docs/api/signed_nothing.md")]
    Nothing,
    #[doc = include_str!("../docs/api/signed_file.md")]
    File,
    #[doc = include_str!("../docs/api/signed_list.md")]
    List,
    #[doc = include_str!("../docs/api/signed_wrong.md")]
    Wrong,
}

#[doc = include_str!("../docs/api/history.md")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History(BTreeMap<Name, [u8; 32]>);

impl History {
    #[doc = include_str!("../docs/api/history_parse.md")]
    pub fn parse(text: &str) -> Result<Self, BadLine> {
        let mut history = Self::default();
        for (index, line) in text.split_inclusive('\n').enumerate() {
            history.take(line).ok_or(BadLine(index + 1))?;
        }
        Ok(history)
    }

    fn take(&mut self, line: &str) -> Option<()> {
        let (name, value) = record(line)?;
        self.0.insert(name, value).is_none().then_some(())
    }

    #[doc = include_str!("../docs/api/history_to_text.md")]
    #[must_use]
    pub fn to_text(&self) -> String {
        let line = |(name, value): (&Name, &[u8; 32])| format!("{}\t{}\n", hex(value), name.0);
        self.0.iter().map(line).collect()
    }

    #[doc = include_str!("../docs/api/history_judge.md")]
    #[must_use]
    pub fn judge(&self, claim: &Claim, file: &Fingerprint) -> Verdict {
        let same = self.0.get(&claim.name).map(|value| *value == file.sha256);
        let passed = || passed(claim, same);
        fault(claim, file, same).map_or_else(passed, Verdict::Failed)
    }

    #[doc = include_str!("../docs/api/history_remember.md")]
    pub fn remember(&mut self, name: Name, file: &Fingerprint) {
        self.0.insert(name, file.sha256);
    }
}

fn fault(claim: &Claim, file: &Fingerprint, same: Option<bool>) -> Option<Fault> {
    let published = claim.published.as_deref().unwrap_or_default();
    let wrong = published.iter().any(|value| !file.matches(value));
    let replaced = same == Some(false) && !claim.accept_change;
    let forged = (claim.signed == Signed::Wrong).then_some(Fault::BadSignature);
    let differs = || wrong.then_some(Fault::Mismatch);
    forged.or_else(differs).or_else(|| replaced.then_some(Fault::Changed))
}

fn passed(claim: &Claim, same: Option<bool>) -> Verdict {
    match (claim.published.as_deref(), claim.signed) {
        (Some([]), _) => Verdict::Unverified(Why::NotListed),
        (Some(_), Signed::List) => Verdict::Verified(Proof::SignedList),
        (Some(_), _) => Verdict::Verified(Proof::Checksum),
        (None, Signed::File) => Verdict::Verified(Proof::SignedFile),
        (None, _) => Verdict::Unverified(unpublished(same)),
    }
}

const fn unpublished(same: Option<bool>) -> Why {
    match same {
        None => Why::FirstSeen,
        Some(true) => Why::Unchanged,
        Some(false) => Why::ChangeAccepted,
    }
}

fn record(line: &str) -> Option<(Name, [u8; 32])> {
    let (value, name) = line.strip_suffix('\n')?.split_once('\t')?;
    Some((Name::new(name)?, bytes(value)?))
}
