use std::collections::BTreeMap;

use blake2::Blake2b512;
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest as _, Sha256, Sha384, Sha512};
use sha3::{Sha3_256, Sha3_512};

use crate::Algorithm;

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
    let value = char::from(high).to_digit(16)? * 16 + char::from(low).to_digit(16)?;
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
#[derive(Clone, Debug, Default)]
pub struct Hasher {
    two: Two,
    three: Three,
    rest: Rest,
}

#[derive(Clone, Debug, Default)]
struct Two {
    sha256: Sha256,
    sha384: Sha384,
    sha512: Sha512,
}

#[derive(Clone, Debug, Default)]
struct Three {
    short: Sha3_256,
    long: Sha3_512,
}

#[derive(Clone, Debug, Default)]
struct Rest {
    blake2b: Blake2b512,
    blake3: Box<blake3::Hasher>,
    sha1: Sha1,
    md5: Md5,
}

type Value = (Algorithm, Vec<u8>);

impl Hasher {
    #[doc = include_str!("../docs/api/hasher_update.md")]
    pub fn update(&mut self, piece: &[u8]) {
        self.two.update(piece);
        self.three.short.update(piece);
        self.three.long.update(piece);
        self.rest.update(piece);
    }

    #[doc = include_str!("../docs/api/hasher_finish.md")]
    #[must_use]
    pub fn finish(self) -> Fingerprint {
        let values = self.two.finish().into_iter().chain(self.three.finish());
        Fingerprint(values.chain(self.rest.finish()).collect())
    }
}

impl Two {
    fn update(&mut self, piece: &[u8]) {
        self.sha256.update(piece);
        self.sha384.update(piece);
        self.sha512.update(piece);
    }

    fn finish(self) -> [Value; 3] {
        [
            (Algorithm::Sha256, self.sha256.finalize().to_vec()),
            (Algorithm::Sha384, self.sha384.finalize().to_vec()),
            (Algorithm::Sha512, self.sha512.finalize().to_vec()),
        ]
    }
}

impl Three {
    fn finish(self) -> [Value; 2] {
        [
            (Algorithm::Sha3x256, self.short.finalize().to_vec()),
            (Algorithm::Sha3x512, self.long.finalize().to_vec()),
        ]
    }
}

impl Rest {
    fn update(&mut self, piece: &[u8]) {
        self.blake2b.update(piece);
        self.blake3.update(piece);
        self.sha1.update(piece);
        self.md5.update(piece);
    }

    fn finish(self) -> [Value; 4] {
        [
            (Algorithm::Blake2b, self.blake2b.finalize().to_vec()),
            (Algorithm::Blake3, self.blake3.finalize().as_bytes().to_vec()),
            (Algorithm::Sha1, self.sha1.finalize().to_vec()),
            (Algorithm::Md5, self.md5.finalize().to_vec()),
        ]
    }
}
