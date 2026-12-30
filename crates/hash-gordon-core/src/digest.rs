use std::collections::BTreeMap;

use crate::Algorithm;
use crate::lanes::{LANES, Start, State};

#[doc = include_str!("../docs/api/digest.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest {
    algorithm: Option<Algorithm>,
    bytes: Vec<u8>,
}

impl Digest {
    #[doc = include_str!("../docs/api/digest_parse.md")]
    #[must_use]
    pub fn parse(hex: &str) -> Option<Self> {
        let bytes = bytes(hex)?;
        let known = Algorithm::ALL.iter().any(|one| one.length() == bytes.len());
        known.then_some(Self { algorithm: None, bytes })
    }

    #[doc = include_str!("../docs/api/digest_of.md")]
    #[must_use]
    pub fn of(algorithm: Algorithm, hex: &str) -> Option<Self> {
        Self::raw(algorithm, bytes(hex)?)
    }

    #[doc = include_str!("../docs/api/digest_raw.md")]
    #[must_use]
    pub fn raw(algorithm: Algorithm, bytes: Vec<u8>) -> Option<Self> {
        let whole = bytes.len() == algorithm.length();
        whole.then_some(Self { algorithm: Some(algorithm), bytes })
    }
}

pub(crate) fn bytes(hex: &str) -> Option<Vec<u8>> {
    let (pairs, odd) = hex.as_bytes().as_chunks::<2>();
    if !odd.is_empty() {
        return None;
    }
    pairs.iter().map(|&pair| byte(pair)).collect()
}

fn byte([high, low]: [u8; 2]) -> Option<u8> {
    let digit = |one: u8| char::from(one).to_digit(16);
    let value = digit(high)?.checked_mul(16)?.checked_add(digit(low)?)?;
    u8::try_from(value).ok()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    let digit = |nibble: u8| char::from_digit(u32::from(nibble), 16);
    bytes.iter().flat_map(|&byte| [byte >> 4, byte & 15]).filter_map(digit).collect()
}

#[doc = include_str!("../docs/api/fingerprint.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint(BTreeMap<Algorithm, Vec<u8>>);

impl Fingerprint {
    #[doc = include_str!("../docs/api/fingerprint_join.md")]
    #[must_use]
    pub fn join(parts: impl IntoIterator<Item = Self>) -> Self {
        Self(parts.into_iter().flat_map(|part| part.0).collect())
    }

    #[doc = include_str!("../docs/api/fingerprint_hex.md")]
    #[must_use]
    pub fn hex(&self, algorithm: Algorithm) -> String {
        hex(self.value(algorithm))
    }

    pub(crate) fn value(&self, algorithm: Algorithm) -> &[u8] {
        self.0.get(&algorithm).map_or(&[], Vec::as_slice)
    }

    #[doc = include_str!("../docs/api/fingerprint_matched.md")]
    #[must_use]
    pub fn matched(&self, published: &Digest) -> Option<Algorithm> {
        let named = |one: &Algorithm| published.algorithm.is_none_or(|wanted| wanted == *one);
        let equal = |one: &Algorithm| self.value(*one) == published.bytes;
        Algorithm::ALL.into_iter().find(|one| named(one) && equal(one))
    }
}

#[doc = include_str!("../docs/api/hasher.md")]
#[derive(Clone, Debug)]
pub struct Hasher {
    lanes: Vec<Lane>,
}

// WHY: one algorithm's state each, so that they can be shared out between threads
#[derive(Debug)]
struct Lane {
    algorithm: Algorithm,
    cost: u32,
    state: Box<dyn State>,
}

impl Clone for Lane {
    fn clone(&self) -> Self {
        Self { state: self.state.copy(), ..*self }
    }
}

type Value = (Algorithm, Vec<u8>);

impl Default for Hasher {
    fn default() -> Self {
        let lane = |(algorithm, cost, start): Start| Lane { algorithm, cost, state: start() };
        Self { lanes: LANES.into_iter().map(lane).collect() }
    }
}

impl Hasher {
    #[doc = include_str!("../docs/api/hasher_update.md")]
    pub fn update(&mut self, piece: &[u8]) {
        for lane in &mut self.lanes {
            lane.state.feed(piece);
        }
    }

    #[doc = include_str!("../docs/api/hasher_split.md")]
    #[must_use]
    pub fn split(mut self, parts: usize) -> Vec<Self> {
        self.lanes.sort_by_key(|lane| std::cmp::Reverse(lane.cost));
        let count = parts.clamp(1, self.lanes.len().max(1));
        let mut shares: Vec<Self> = (0..count).map(|_| Self { lanes: Vec::new() }).collect();
        self.lanes.into_iter().for_each(|lane| lightest(&mut shares, lane));
        shares
    }

    #[doc = include_str!("../docs/api/hasher_finish.md")]
    #[must_use]
    pub fn finish(self) -> Fingerprint {
        Fingerprint(self.lanes.into_iter().map(Lane::finish).collect())
    }

    fn cost(&self) -> u32 {
        self.lanes.iter().map(|lane| lane.cost).sum()
    }
}

fn lightest(shares: &mut [Hasher], lane: Lane) {
    if let Some(share) = shares.iter_mut().min_by_key(|share| share.cost()) {
        share.lanes.push(lane);
    }
}

impl Lane {
    fn finish(self) -> Value {
        (self.algorithm, self.state.done())
    }
}
