use hash_gordon_core::{Fault, Found, Hasher, Origin, Proof, Source, Verdict, Why};

use crate::{Left, Outcome};

#[test]
fn only_a_verified_file_that_nothing_flags_exits_zero() {
    let verdicts = [
        Verdict::Verified(Proof::SignedFile),
        Verdict::Corroborated,
        Verdict::Matches(Origin::Given),
        Verdict::Unverified(Why::FirstSeen),
        Verdict::Failed(Fault::Mismatch),
    ];
    let codes = |found: &Found| verdicts.map(|verdict| outcome(verdict, found.clone()).code());
    assert_eq!(codes(&Found::Values(Vec::new())), [0, 2, 2, 2, 1]);
    assert_eq!(codes(&Found::Malicious), [1; 5]);
}

fn outcome(verdict: Verdict, found: Found) -> Outcome {
    let source = Source { label: String::new(), origin: Origin::Given, signed: false, found };
    Outcome {
        name: String::new(),
        file: Hasher::default().finish(),
        sources: vec![source],
        verdict,
        replaced: None,
        left: Left { signature: false, online: false },
    }
}
