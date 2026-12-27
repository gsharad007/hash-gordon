#![doc = include_str!("../docs/targets/model.md")]
#![cfg(not(miri))]

use hash_gordon_core::{
    Algorithm, Claim, Digest, Fault, Fingerprint, Found, Hasher, History, Name, Origin, Proof,
    Signed, Source, Verdict, Why, flagged,
};

type Standing = fn(&Fingerprint) -> Found;

const ORIGINS: [Origin; 3] = [Origin::Given, Origin::Download, Origin::Independent];

const STANDINGS: [Standing; 6] = [strong, weak, differs, silent, unavailable, malicious];

fn value(file: &Fingerprint, algorithm: Algorithm) -> Found {
    Found::Values(Digest::of(algorithm, &file.hex(algorithm)).into_iter().collect())
}

fn strong(file: &Fingerprint) -> Found {
    value(file, Algorithm::Sha256)
}

fn weak(file: &Fingerprint) -> Found {
    value(file, Algorithm::Md5)
}

fn differs(_: &Fingerprint) -> Found {
    Found::Values(Digest::of(Algorithm::Sha256, &"0".repeat(64)).into_iter().collect())
}

const fn silent(_: &Fingerprint) -> Found {
    Found::Values(Vec::new())
}

fn unavailable(_: &Fingerprint) -> Found {
    Found::Unavailable("down".to_owned())
}

const fn malicious(_: &Fingerprint) -> Found {
    Found::Malicious
}

fn sources(file: &Fingerprint) -> Vec<Source> {
    let one = |origin, signed, found| Source { label: String::new(), origin, signed, found };
    let signed = |origin| [false, true].map(|signed| (origin, signed));
    let pairs = ORIGINS.into_iter().flat_map(signed);
    let each = |(origin, signed)| STANDINGS.map(|make| one(origin, signed, make(file)));
    pairs.flat_map(each).collect()
}

fn lists(every: &[Source]) -> Vec<Vec<Source>> {
    let ones = every.iter().map(|a| vec![a.clone()]);
    let pair = |a: &Source| every.iter().map(|b| vec![a.clone(), b.clone()]).collect::<Vec<_>>();
    let twos = every.iter().flat_map(pair);
    std::iter::once(Vec::new()).chain(ones).chain(twos).collect()
}

fn fingerprint(bytes: &[u8]) -> Fingerprint {
    let mut hasher = Hasher::default();
    hasher.update(bytes);
    hasher.finish()
}

struct World {
    name: Name,
    file: Fingerprint,
    histories: [History; 3],
}

impl World {
    fn new() -> Option<Self> {
        let name = Name::new("a")?;
        let file = fingerprint(b"abc");
        let histories = [None, Some(&file), Some(&fingerprint(b"old"))].map(|past| {
            let mut history = History::default();
            if let Some(past) = past {
                history.remember(name.clone(), past);
            }
            history
        });
        Some(Self { name, file, histories })
    }

    fn letters(&self, sources: &[Source]) -> impl Iterator<Item = char> {
        let signed = [Signed::Nothing, Signed::File, Signed::Wrong];
        signed.into_iter().flat_map(move |signed| self.after(sources, signed))
    }

    fn after(&self, sources: &[Source], signed: Signed) -> Vec<char> {
        let both = |past| [false, true].map(|accept| (past, accept));
        let cases = self.histories.iter().flat_map(both);
        cases.map(|case| self.outcome(case, (sources, signed))).collect()
    }

    fn outcome(&self, (past, accept): Seen<'_>, (sources, signed): Said<'_>) -> char {
        let name = self.name.clone();
        let claim = Claim { name, sources: sources.to_vec(), accept_change: accept, signed };
        let letter = letter(past.judge(&claim, &self.file));
        if flagged(sources) { letter.to_ascii_lowercase() } else { letter }
    }
}

type Seen<'a> = (&'a History, bool);

type Said<'a> = (&'a [Source], Signed);

const fn letter(verdict: Verdict) -> char {
    match verdict {
        Verdict::Verified(Proof::SignedFile) => 'V',
        Verdict::Verified(Proof::SignedList) => 'L',
        Verdict::Corroborated => 'C',
        Verdict::Matches(origin) => matched(origin),
        Verdict::Unverified(why) => unverified(why),
        Verdict::Failed(fault) => failed(fault),
    }
}

const fn matched(origin: Origin) -> char {
    match origin {
        Origin::Given => 'G',
        Origin::Download => 'D',
        Origin::Independent => 'I',
    }
}

const fn unverified(why: Why) -> char {
    match why {
        Why::FirstSeen => 'F',
        Why::Unchanged => 'U',
        Why::NotListed => 'N',
        Why::ChangeAccepted => 'A',
        Why::WeakOnly => 'W',
    }
}

const fn failed(fault: Fault) -> char {
    match fault {
        Fault::Mismatch => 'M',
        Fault::Changed => 'H',
        Fault::BadSignature => 'S',
    }
}

#[test]
fn the_code_judges_every_case_as_the_proved_model_does() {
    let world = World::new().expect("a name");
    let every = sources(&world.file);
    let judged: String = lists(&every).iter().flat_map(|list| world.letters(list)).collect();
    let model: String = include_str!("model/verdicts.txt").split_whitespace().collect();
    assert_eq!(judged.len(), model.len(), "the same cases");
    let first = judged.chars().zip(model.chars()).position(|(code, proved)| code != proved);
    assert_eq!(first, None, "the first case they disagree on");
}
