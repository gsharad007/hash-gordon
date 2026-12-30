use crate::said::described_here;
use crate::{Algorithm, flagged, listed, queries, source_line};
use crate::{
    Answer, Claim, Fingerprint, Found, History, Name, Origin, Query, Signed, Source, Verdict,
};

#[doc = include_str!("../docs/api/hashed.md")]
#[derive(Debug)]
pub struct Hashed {
    file: Fingerprint,
    name: Name,
    queries: Vec<Query>,
    sources: Vec<Source>,
}

impl Hashed {
    #[doc = include_str!("../docs/api/hashed_new.md")]
    #[must_use]
    pub const fn new(file: Fingerprint, name: Name) -> Self {
        Self { file, name, queries: Vec::new(), sources: Vec::new() }
    }

    #[doc = include_str!("../docs/api/hashed_ask.md")]
    pub fn ask(&mut self, url: Option<&str>) -> &[Query] {
        self.queries = queries(url, &self.file);
        &self.queries
    }

    #[doc = include_str!("../docs/api/hashed_answered.md")]
    pub fn answered(&mut self, number: usize, reply: Result<Option<&str>, &str>) {
        let Some(query) = self.queries.get(number) else { return };
        let unavailable = |why: &str| Found::Unavailable(why.to_owned());
        let found = reply.map_or_else(unavailable, |body| query.answer(body));
        let (label, origin) = (query.label(), query.origin());
        self.sources.push(Source { label, origin, signed: false, found });
    }

    #[doc = include_str!("../docs/api/hashed_listed.md")]
    pub fn listed(&mut self, label: &str, bytes: &[u8]) {
        let text = str::from_utf8(bytes).ok();
        let read = text.and_then(|text| listed(text, self.name.text()).ok());
        let unread = || Found::Unavailable("not a checksum list".to_owned());
        let found = read.map_or_else(unread, Found::Values);
        let origin = Origin::Download;
        self.sources.push(Source { label: label.to_owned(), origin, signed: false, found });
    }

    #[doc = include_str!("../docs/api/hashed_judge.md")]
    pub fn judge(self, history: &mut History) -> Answer {
        let Self { file, name, sources, .. } = self;
        let claim = Claim { name, sources, accept_change: false, signed: Signed::Nothing };
        let verdict = history.judge(&claim, &file);
        if !verdict.is_failure() {
            history.remember(claim.name.clone(), &file);
        }
        told(&claim, &file, verdict)
    }
}

fn told(claim: &Claim, file: &Fingerprint, verdict: Verdict) -> Answer {
    let harmful = flagged(&claim.sources);
    let (word, reason) = described_here(verdict);
    let word = if harmful { "MALWARE" } else { word }.to_owned();
    let sources = claim.sources.iter().map(|source| source_line(source, file)).collect();
    let (name, sha256) = (claim.name.text().to_owned(), file.hex(Algorithm::Sha256));
    let (reason, alarm) = (reason.to_owned(), harmful || verdict.is_failure());
    Answer { file: name, word, reason, sha256, sources, alarm }
}
