use crate::Verdict;

#[doc = include_str!("../docs/api/mark.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    #[doc = include_str!("../docs/api/mark_verified.md")]
    Verified,
    #[doc = include_str!("../docs/api/mark_matched.md")]
    Matched,
    #[doc = include_str!("../docs/api/mark_unverified.md")]
    Unverified,
    #[doc = include_str!("../docs/api/mark_failed.md")]
    Failed,
}

const RECORD: &str = ".hg-";

impl Mark {
    #[doc = include_str!("../docs/api/mark_all.md")]
    pub const ALL: [Self; 4] = [Self::Verified, Self::Matched, Self::Unverified, Self::Failed];

    #[doc = include_str!("../docs/api/mark_of.md")]
    #[must_use]
    pub const fn of(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Verified(_) => Self::Verified,
            Verdict::Corroborated | Verdict::Matches(_) => Self::Matched,
            Verdict::Unverified(_) => Self::Unverified,
            Verdict::Failed(_) => Self::Failed,
        }
    }

    #[doc = include_str!("../docs/api/mark_key.md")]
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Matched => "matched",
            Self::Unverified => "unverified",
            Self::Failed => "failed",
        }
    }

    #[doc = include_str!("../docs/api/mark_record.md")]
    #[must_use]
    pub fn record(self, name: &str) -> String {
        [name, RECORD, self.key()].concat()
    }

    #[doc = include_str!("../docs/api/mark_emblem.md")]
    #[must_use]
    pub const fn emblem(self) -> Option<&'static str> {
        match self {
            Self::Verified | Self::Matched => Some("emblem-default"),
            Self::Unverified => None,
            Self::Failed => Some("emblem-important"),
        }
    }
}

#[doc = include_str!("../docs/api/is_record.md")]
#[must_use]
pub fn is_record(name: &str) -> bool {
    let split = name.rsplit_once(RECORD);
    split.is_some_and(|(_, key)| Mark::ALL.iter().any(|mark| mark.key() == key))
}
