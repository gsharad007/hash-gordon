use crate::{Fault, Origin, Proof, Verdict, Why, described};

type Said = (Verdict, &'static str, &'static str);

const PASSED: [Said; 6] = [
    (Verdict::Verified(Proof::SignedFile), "VERIFIED", "signed by the key you gave"),
    (
        Verdict::Verified(Proof::SignedList),
        "VERIFIED",
        "matches a checksum list signed by the key you gave",
    ),
    (Verdict::Corroborated, "CORROBORATED", "what you brought and the download agree, unsigned"),
    (
        Verdict::Matches(Origin::Given),
        "MATCHES",
        "matches the value you brought, which is not signed",
    ),
    (Verdict::Matches(Origin::Download), "MATCHES", "matches only what came with the download"),
    (
        Verdict::Matches(Origin::Independent),
        "MATCHES",
        "a file this service knows, which is not proof",
    ),
];

const DOUBTED: [Said; 8] = [
    (Verdict::Failed(Fault::Mismatch), "FAILED", "a source gives a different hash"),
    (
        Verdict::Failed(Fault::BadSignature),
        "FAILED",
        "a signature is not a good one from the key you gave",
    ),
    (
        Verdict::Failed(Fault::Changed),
        "FAILED",
        "changed since it was last seen (--accept-change if you expected that)",
    ),
    (
        Verdict::Unverified(Why::FirstSeen),
        "UNVERIFIED",
        "nothing to compare with; seen for the first time and now remembered",
    ),
    (
        Verdict::Unverified(Why::Unchanged),
        "UNVERIFIED",
        "nothing to compare with; unchanged since it was last seen",
    ),
    (Verdict::Unverified(Why::NotListed), "UNVERIFIED", "the checksum lists do not name it"),
    (
        Verdict::Unverified(Why::ChangeAccepted),
        "UNVERIFIED",
        "nothing to compare with; the change was accepted",
    ),
    (
        Verdict::Unverified(Why::WeakOnly),
        "UNVERIFIED",
        "only MD5 or SHA-1 agrees, and both can be forged",
    ),
];

#[test]
fn every_verdict_has_its_word_and_reason() {
    for (verdict, word, reason) in PASSED.into_iter().chain(DOUBTED) {
        assert_eq!(described(verdict), (word, reason), "{verdict:?}");
    }
}
