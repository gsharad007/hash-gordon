#[doc = include_str!("../docs/api/algorithm.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Algorithm {
    #[doc = include_str!("../docs/api/algorithm_sha256.md")]
    Sha256,
    #[doc = include_str!("../docs/api/algorithm_sha512.md")]
    Sha512,
    #[doc = include_str!("../docs/api/algorithm_sha384.md")]
    Sha384,
    #[doc = include_str!("../docs/api/algorithm_sha3_256.md")]
    Sha3x256,
    #[doc = include_str!("../docs/api/algorithm_sha3_512.md")]
    Sha3x512,
    #[doc = include_str!("../docs/api/algorithm_blake2b.md")]
    Blake2b,
    #[doc = include_str!("../docs/api/algorithm_blake3.md")]
    Blake3,
    #[doc = include_str!("../docs/api/algorithm_sha1.md")]
    Sha1,
    #[doc = include_str!("../docs/api/algorithm_md5.md")]
    Md5,
}

impl Algorithm {
    #[doc = include_str!("../docs/api/algorithm_all.md")]
    pub const ALL: [Self; 9] = [
        Self::Sha256,
        Self::Sha512,
        Self::Sha384,
        Self::Sha3x256,
        Self::Sha3x512,
        Self::Blake2b,
        Self::Blake3,
        Self::Sha1,
        Self::Md5,
    ];

    #[doc = include_str!("../docs/api/algorithm_label.md")]
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sha256 => "sha256",
            Self::Sha512 => "sha512",
            Self::Sha384 => "sha384",
            Self::Sha3x256 => "sha3-256",
            Self::Sha3x512 => "sha3-512",
            _ => self.other_label(),
        }
    }

    const fn other_label(self) -> &'static str {
        match self {
            Self::Blake2b => "blake2b",
            Self::Blake3 => "blake3",
            Self::Sha1 => "sha1",
            _ => "md5",
        }
    }

    #[doc = include_str!("../docs/api/algorithm_named.md")]
    #[must_use]
    pub fn named(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.label().eq_ignore_ascii_case(label))
    }

    #[doc = include_str!("../docs/api/algorithm_length.md")]
    #[must_use]
    pub const fn length(self) -> usize {
        match self {
            Self::Md5 => 16,
            Self::Sha1 => 20,
            Self::Sha384 => 48,
            Self::Sha256 | Self::Sha3x256 | Self::Blake3 => 32,
            Self::Sha512 | Self::Sha3x512 | Self::Blake2b => 64,
        }
    }

    #[doc = include_str!("../docs/api/algorithm_is_forgeable.md")]
    #[must_use]
    pub const fn is_forgeable(self) -> bool {
        matches!(self, Self::Sha1 | Self::Md5)
    }
}
