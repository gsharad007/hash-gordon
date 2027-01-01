use std::collections::BTreeMap;

use crate::{Mark, Record};

const RECENT_SECONDS: u64 = 86_400;

#[doc = include_str!("../docs/api/status.md")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    #[doc = include_str!("../docs/api/status_idle.md")]
    #[default]
    Idle,
    #[doc = include_str!("../docs/api/status_verified.md")]
    Verified,
    #[doc = include_str!("../docs/api/status_matched.md")]
    Matched,
    #[doc = include_str!("../docs/api/status_unverified.md")]
    Unverified,
    #[doc = include_str!("../docs/api/status_failed.md")]
    Failed,
    #[doc = include_str!("../docs/api/status_verifying.md")]
    Verifying,
    #[doc = include_str!("../docs/api/status_paused.md")]
    Paused,
}

impl Status {
    #[doc = include_str!("../docs/api/status_all.md")]
    pub const ALL: [Self; 7] = [
        Self::Idle,
        Self::Verified,
        Self::Matched,
        Self::Unverified,
        Self::Failed,
        Self::Verifying,
        Self::Paused,
    ];

    #[doc = include_str!("../docs/api/status_recent.md")]
    #[must_use]
    pub fn recent(log: &str, now: u64) -> Self {
        let since = now.saturating_sub(RECENT_SECONDS);
        let records = log.split_inclusive('\n').filter_map(Record::read);
        let newest: BTreeMap<String, Self> = records
            .filter(|record| record.at >= since)
            .map(|record| (record.stamp.path, Self::said(&record.word)))
            .collect();
        newest.into_values().max().unwrap_or_default()
    }

    fn said(word: &str) -> Self {
        match word {
            "VERIFIED" => Self::Verified,
            "MATCHES" | "CORROBORATED" => Self::Matched,
            "UNVERIFIED" => Self::Unverified,
            "FAILED" | "MALWARE" | "ERROR" => Self::Failed,
            _ => Self::Idle,
        }
    }
}

impl From<Mark> for Status {
    fn from(mark: Mark) -> Self {
        match mark {
            Mark::Verified => Self::Verified,
            Mark::Matched => Self::Matched,
            Mark::Unverified => Self::Unverified,
            Mark::Failed => Self::Failed,
        }
    }
}
