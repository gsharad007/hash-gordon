use std::collections::{BTreeMap, BTreeSet};

use crate::digest::{bytes, hex};
use crate::{
    Algorithm, BadLine, Fault, Fingerprint, Origin, Proof, Source, Standing, Verdict, Why,
};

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
    #[doc = include_str!("../docs/api/claim_sources.md")]
    pub sources: Vec<Source>,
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
    #[doc = include_str!("../docs/api/signed_wrong.md")]
    Wrong,
}

#[doc = include_str!("../docs/api/history.md")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History(BTreeMap<Name, Vec<u8>>);

impl History {
    #[doc = include_str!("../docs/api/history_parse.md")]
    pub fn parse(text: &str) -> Result<Self, BadLine> {
        let mut history = Self::default();
        for (index, line) in text.split_inclusive('\n').enumerate() {
            history.take(line).ok_or_else(|| BadLine(index.saturating_add(1)))?;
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
        let line = |(name, value): (&Name, &Vec<u8>)| format!("{}\t{}\n", hex(value), name.0);
        self.0.iter().map(line).collect()
    }

    #[doc = include_str!("../docs/api/history_judge.md")]
    #[must_use]
    pub fn judge(&self, claim: &Claim, file: &Fingerprint) -> Verdict {
        let past = self.0.get(&claim.name);
        let same = past.map(|value| value == file.value(Algorithm::Sha256));
        let passed = || passed(claim, file, same);
        fault(claim, file, same).map_or_else(passed, Verdict::Failed)
    }

    #[doc = include_str!("../docs/api/history_replaced.md")]
    #[must_use]
    pub fn replaced(&self, name: &Name, file: &Fingerprint) -> Option<String> {
        let past = self.0.get(name).filter(|past| *past != file.value(Algorithm::Sha256));
        past.map(|past| hex(past))
    }

    #[doc = include_str!("../docs/api/history_forget.md")]
    pub fn forget(&mut self, name: &Name) {
        self.0.remove(name);
    }

    #[doc = include_str!("../docs/api/history_remember.md")]
    pub fn remember(&mut self, name: Name, file: &Fingerprint) {
        self.0.insert(name, file.value(Algorithm::Sha256).to_vec());
    }
}

fn fault(claim: &Claim, file: &Fingerprint, same: Option<bool>) -> Option<Fault> {
    let forged = (claim.signed == Signed::Wrong).then_some(Fault::BadSignature);
    let replaced = same == Some(false) && !claim.accept_change;
    let differs = |source: &Source| source.standing(file) == Standing::Differs;
    let spoken = || claim.sources.iter().any(differs).then_some(Fault::Mismatch);
    forged.or_else(spoken).or_else(|| replaced.then_some(Fault::Changed))
}

fn passed(claim: &Claim, file: &Fingerprint, same: Option<bool>) -> Verdict {
    let strong = |source: &&Source| matches!(source.standing(file), Standing::Agrees(one) if !one.is_forgeable());
    let strong: Vec<&Source> = claim.sources.iter().filter(strong).collect();
    let by_file = (claim.signed == Signed::File).then_some(Proof::SignedFile);
    let by_list = || strong.iter().any(|source| source.signed).then_some(Proof::SignedList);
    let proven = by_file.or_else(by_list).map(Verdict::Verified);
    let unproven = || Verdict::Unverified(why(&claim.sources, file, same));
    proven.or_else(|| agreed(&strong)).unwrap_or_else(unproven)
}

fn agreed(strong: &[&Source]) -> Option<Verdict> {
    let origins: BTreeSet<Origin> = strong.iter().map(|source| source.origin).collect();
    let vouching = origins.iter().filter(|origin| **origin != Origin::Independent).count();
    let first = *origins.first()?;
    Some(if vouching > 1 { Verdict::Corroborated } else { Verdict::Matches(first) })
}

fn why(sources: &[Source], file: &Fingerprint, same: Option<bool>) -> Why {
    let weak = |source: &Source| matches!(source.standing(file), Standing::Agrees(_));
    let unnamed = || sources.iter().any(|source| unnamed(source, file)).then_some(Why::NotListed);
    let found = sources.iter().any(weak).then_some(Why::WeakOnly);
    found.or_else(unnamed).unwrap_or_else(|| unpublished(same))
}

fn unnamed(source: &Source, file: &Fingerprint) -> bool {
    source.origin != Origin::Independent && source.standing(file) == Standing::Silent
}

const fn unpublished(same: Option<bool>) -> Why {
    match same {
        None => Why::FirstSeen,
        Some(true) => Why::Unchanged,
        Some(false) => Why::ChangeAccepted,
    }
}

fn record(line: &str) -> Option<(Name, Vec<u8>)> {
    let (value, name) = line.strip_suffix('\n')?.split_once('\t')?;
    let value = bytes(value).filter(|value| value.len() == Algorithm::Sha256.length())?;
    Some((Name::new(name)?, value))
}
