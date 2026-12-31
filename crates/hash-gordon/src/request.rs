use std::ffi::OsString;
use std::path::PathBuf;

use hash_gordon_core::{Fingerprint, Source, Verdict, flagged};

use crate::Error;
use crate::files::{self, Settled};
use crate::gather::{self, Gathered};

#[doc = include_str!("../docs/api/request.md")]
#[derive(Debug, Default)]
pub struct Request {
    #[doc = include_str!("../docs/api/request_file.md")]
    pub file: PathBuf,
    #[doc = include_str!("../docs/api/request_checksums.md")]
    pub checksums: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_expect.md")]
    pub expect: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_name.md")]
    pub name: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_known_as.md")]
    pub known_as: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_history.md")]
    pub history: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_accept_change.md")]
    pub accept_change: bool,
    #[doc = include_str!("../docs/api/request_url.md")]
    pub url: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_online.md")]
    pub online: bool,
    #[doc = include_str!("../docs/api/request_signature.md")]
    pub signature: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_key.md")]
    pub key: Option<PathBuf>,
    #[doc = include_str!("../docs/api/request_signature_optional.md")]
    pub signature_optional: bool,
}

#[doc = include_str!("../docs/api/outcome.md")]
#[derive(Debug)]
pub struct Outcome {
    #[doc = include_str!("../docs/api/outcome_name.md")]
    pub name: String,
    #[doc = include_str!("../docs/api/outcome_file.md")]
    pub file: Fingerprint,
    #[doc = include_str!("../docs/api/outcome_sources.md")]
    pub sources: Vec<Source>,
    #[doc = include_str!("../docs/api/outcome_verdict.md")]
    pub verdict: Verdict,
    #[doc = include_str!("../docs/api/outcome_replaced.md")]
    pub replaced: Option<String>,
    #[doc = include_str!("../docs/api/outcome_left.md")]
    pub left: Left,
}

#[doc = include_str!("../docs/api/left.md")]
#[derive(Clone, Copy, Debug)]
pub struct Left {
    #[doc = include_str!("../docs/api/outcome_unchecked.md")]
    pub signature: bool,
    #[doc = include_str!("../docs/api/outcome_unasked.md")]
    pub online: bool,
}

impl Outcome {
    #[doc = include_str!("../docs/api/outcome_flagged.md")]
    #[must_use]
    pub fn flagged(&self) -> bool {
        flagged(&self.sources)
    }

    #[doc = include_str!("../docs/api/outcome_code.md")]
    #[must_use]
    pub fn code(&self) -> u8 {
        let verdict = match self.verdict {
            Verdict::Verified(_) => 0,
            Verdict::Failed(_) => 1,
            _ => 2,
        };
        if self.flagged() { 1 } else { verdict }
    }
}

#[doc = include_str!("../docs/api/verify.md")]
pub fn verify(
    request: &Request,
    env: &dyn Fn(&str) -> Option<OsString>,
    fetch: &(dyn Fn(&str) -> Result<Option<String>, Error> + Sync),
) -> Result<Outcome, Error> {
    let place = files::history_place(request.history.as_deref(), env)?;
    let seen = gather::gather(request, fetch)?;
    let settled = files::Store::open(place)?.settle(&seen.claim, &seen.file)?;
    Ok(Outcome::of(seen, settled))
}

impl Outcome {
    fn of(seen: Gathered, settled: Settled) -> Self {
        Self {
            name: seen.claim.name.text().to_owned(),
            file: seen.file,
            sources: seen.claim.sources,
            verdict: settled.verdict,
            replaced: settled.replaced,
            left: seen.left,
        }
    }
}
