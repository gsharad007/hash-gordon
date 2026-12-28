use crate::{Algorithm, Digest, Fingerprint};

#[doc = include_str!("../docs/api/origin.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    #[doc = include_str!("../docs/api/origin_given.md")]
    Given,
    #[doc = include_str!("../docs/api/origin_download.md")]
    Download,
    #[doc = include_str!("../docs/api/origin_independent.md")]
    Independent,
}

#[doc = include_str!("../docs/api/found.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    #[doc = include_str!("../docs/api/found_values.md")]
    Values(Vec<Digest>),
    #[doc = include_str!("../docs/api/found_unavailable.md")]
    Unavailable(String),
    #[doc = include_str!("../docs/api/found_malicious.md")]
    Malicious,
}

#[doc = include_str!("../docs/api/source.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    #[doc = include_str!("../docs/api/source_label.md")]
    pub label: String,
    #[doc = include_str!("../docs/api/source_origin.md")]
    pub origin: Origin,
    #[doc = include_str!("../docs/api/source_signed.md")]
    pub signed: bool,
    #[doc = include_str!("../docs/api/source_found.md")]
    pub found: Found,
}

#[doc = include_str!("../docs/api/standing.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing<'a> {
    #[doc = include_str!("../docs/api/standing_agrees.md")]
    Agrees(Algorithm),
    #[doc = include_str!("../docs/api/standing_differs.md")]
    Differs,
    #[doc = include_str!("../docs/api/standing_silent.md")]
    Silent,
    #[doc = include_str!("../docs/api/standing_unavailable.md")]
    Unavailable(&'a str),
    #[doc = include_str!("../docs/api/standing_malicious.md")]
    Malicious,
}

impl Source {
    #[doc = include_str!("../docs/api/source_standing.md")]
    #[must_use]
    pub fn standing(&self, file: &Fingerprint) -> Standing<'_> {
        match &self.found {
            Found::Values(values) => compared(values, file),
            Found::Unavailable(why) => Standing::Unavailable(why),
            Found::Malicious => Standing::Malicious,
        }
    }
}

fn compared(values: &[Digest], file: &Fingerprint) -> Standing<'static> {
    let matched: Option<Vec<Algorithm>> = values.iter().map(|value| file.matched(value)).collect();
    matched.map_or(Standing::Differs, |matched| {
        matched.into_iter().min().map_or(Standing::Silent, Standing::Agrees)
    })
}

#[doc = include_str!("../docs/api/flagged.md")]
#[must_use]
pub fn flagged(sources: &[Source]) -> bool {
    sources.iter().any(|source| source.found == Found::Malicious)
}
