use crate::{Fault, Fingerprint, Origin, Proof, Source, Standing, Verdict, Why};

#[doc = include_str!("../docs/api/changed_here.md")]
pub const CHANGED_HERE: &str =
    "changed since it was last seen (accept the change if you expected that)";

#[doc = include_str!("../docs/api/source_line.md")]
#[must_use]
pub fn source_line(source: &Source, file: &Fingerprint) -> String {
    let signed = if source.signed { " (signed)" } else { "" };
    printable(&format!("source {}{signed}: {}", source.label, words(source.standing(file))))
}

fn words(standing: Standing<'_>) -> String {
    match standing {
        Standing::Agrees(one) => format!("agrees by {}", one.label()),
        Standing::Differs => "DIFFERS".to_owned(),
        Standing::Silent => "has nothing on it".to_owned(),
        Standing::Unavailable(why) => format!("unavailable: {why}"),
        Standing::Malicious => "KNOWS IT AS MALICIOUS".to_owned(),
    }
}

fn printable(line: &str) -> String {
    let shown = line.chars().map(|one| if one.is_control() { ' ' } else { one });
    shown.chain(['\n']).collect()
}

const AGREED: &str = "what you brought and the download agree, unsigned";

#[doc = include_str!("../docs/api/described.md")]
#[must_use]
pub const fn described(verdict: Verdict) -> (&'static str, &'static str) {
    match verdict {
        Verdict::Verified(proof) => ("VERIFIED", verified(proof)),
        Verdict::Corroborated => ("CORROBORATED", AGREED),
        Verdict::Matches(origin) => ("MATCHES", matched(origin)),
        Verdict::Failed(fault) => ("FAILED", failed(fault)),
        Verdict::Unverified(why) => ("UNVERIFIED", unverified(why)),
    }
}

// WHY: a browser has no --accept-change to offer
pub(crate) fn described_here(verdict: Verdict) -> (&'static str, &'static str) {
    let (word, reason) = described(verdict);
    (word, if verdict == Verdict::Failed(Fault::Changed) { CHANGED_HERE } else { reason })
}

const fn matched(origin: Origin) -> &'static str {
    match origin {
        Origin::Given => "matches the value you brought, which is not signed",
        Origin::Download => "matches only what came with the download",
        Origin::Independent => "a file this service knows, which is not proof",
    }
}

const fn verified(proof: Proof) -> &'static str {
    match proof {
        Proof::SignedFile => "signed by the key you gave",
        Proof::SignedList => "matches a checksum list signed by the key you gave",
    }
}

const fn failed(fault: Fault) -> &'static str {
    match fault {
        Fault::Mismatch => "a source gives a different hash",
        Fault::BadSignature => "a signature is not a good one from the key you gave",
        Fault::Changed => "changed since it was last seen (--accept-change if you expected that)",
    }
}

const fn unverified(why: Why) -> &'static str {
    match why {
        Why::FirstSeen => "nothing to compare with; seen for the first time and now remembered",
        Why::Unchanged => "nothing to compare with; unchanged since it was last seen",
        Why::NotListed => "the checksum lists do not name it",
        Why::ChangeAccepted => "nothing to compare with; the change was accepted",
        Why::WeakOnly => "only MD5 or SHA-1 agrees, and both can be forged",
    }
}
