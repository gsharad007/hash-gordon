use crate::Origin;

#[doc = include_str!("../docs/api/verdict.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    #[doc = include_str!("../docs/api/verdict_verified.md")]
    Verified(Proof),
    #[doc = include_str!("../docs/api/verdict_corroborated.md")]
    Corroborated,
    #[doc = include_str!("../docs/api/verdict_matches.md")]
    Matches(Origin),
    #[doc = include_str!("../docs/api/verdict_unverified.md")]
    Unverified(Why),
    #[doc = include_str!("../docs/api/verdict_failed.md")]
    Failed(Fault),
}

impl Verdict {
    #[doc = include_str!("../docs/api/verdict_is_failure.md")]
    #[must_use]
    pub const fn is_failure(self) -> bool {
        matches!(self, Self::Failed(_))
    }
}

#[doc = include_str!("../docs/api/proof.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    #[doc = include_str!("../docs/api/proof_signed_file.md")]
    SignedFile,
    #[doc = include_str!("../docs/api/proof_signed_list.md")]
    SignedList,
}

#[doc = include_str!("../docs/api/why.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    #[doc = include_str!("../docs/api/why_first_seen.md")]
    FirstSeen,
    #[doc = include_str!("../docs/api/why_unchanged.md")]
    Unchanged,
    #[doc = include_str!("../docs/api/why_not_listed.md")]
    NotListed,
    #[doc = include_str!("../docs/api/why_change_accepted.md")]
    ChangeAccepted,
    #[doc = include_str!("../docs/api/why_weak_only.md")]
    WeakOnly,
}

#[doc = include_str!("../docs/api/fault.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    #[doc = include_str!("../docs/api/fault_mismatch.md")]
    Mismatch,
    #[doc = include_str!("../docs/api/fault_changed.md")]
    Changed,
    #[doc = include_str!("../docs/api/fault_bad_signature.md")]
    BadSignature,
    #[doc = include_str!("../docs/api/fault_known_malicious.md")]
    KnownMalicious,
}
