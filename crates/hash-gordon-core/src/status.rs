use crate::{Mark, Overview};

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
        Overview::of(log, now).status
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
