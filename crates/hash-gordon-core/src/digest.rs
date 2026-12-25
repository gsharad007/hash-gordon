use sha2::{Digest as _, Sha256, Sha512};

#[doc = include_str!("../docs/api/digest.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digest {
    #[doc = include_str!("../docs/api/digest_sha256.md")]
    Sha256([u8; 32]),
    #[doc = include_str!("../docs/api/digest_sha512.md")]
    Sha512([u8; 64]),
}

impl Digest {
    #[doc = include_str!("../docs/api/digest_parse.md")]
    #[must_use]
    pub fn parse(hex: &str) -> Option<Self> {
        match hex.len() {
            64 => bytes(hex).map(Self::Sha256),
            128 => bytes(hex).map(Self::Sha512),
            _ => None,
        }
    }
}

pub(crate) fn bytes<const N: usize>(hex: &str) -> Option<[u8; N]> {
    let (pairs, odd) = hex.as_bytes().as_chunks::<2>();
    if !odd.is_empty() {
        return None;
    }
    let read: Option<Vec<u8>> = pairs.iter().map(|&pair| byte(pair)).collect();
    read?.try_into().ok()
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub(crate) sha256: [u8; 32],
    sha512: [u8; 64],
}

impl Fingerprint {
    #[doc = include_str!("../docs/api/fingerprint_sha256.md")]
    #[must_use]
    pub fn sha256_hex(&self) -> String {
        hex(&self.sha256)
    }

    #[doc = include_str!("../docs/api/fingerprint_matches.md")]
    #[must_use]
    pub fn matches(&self, published: &Digest) -> bool {
        match published {
            Digest::Sha256(value) => *value == self.sha256,
            Digest::Sha512(value) => *value == self.sha512,
        }
    }
}

#[doc = include_str!("../docs/api/hasher.md")]
#[derive(Clone, Debug, Default)]
pub struct Hasher {
    sha256: Sha256,
    sha512: Sha512,
}

impl Hasher {
    #[doc = include_str!("../docs/api/hasher_update.md")]
    pub fn update(&mut self, piece: &[u8]) {
        self.sha256.update(piece);
        self.sha512.update(piece);
    }

    #[doc = include_str!("../docs/api/hasher_finish.md")]
    #[must_use]
    pub fn finish(self) -> Fingerprint {
        Fingerprint { sha256: self.sha256.finalize().into(), sha512: self.sha512.finalize().into() }
    }
}
