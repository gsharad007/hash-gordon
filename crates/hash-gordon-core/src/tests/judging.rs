use super::{ABC, ABC_256, ABC_512, digest, name, print};
use crate::{
    Claim, Fault, Found, History, Origin, Proof, Signed, Source, Standing, Verdict, Why, flagged,
};

fn source(origin: Origin, signed: bool, values: &[&str]) -> Source {
    let found = Found::Values(values.iter().map(|hex| digest(hex)).collect());
    Source { label: "test".to_owned(), origin, signed, found }
}

fn claim(sources: Vec<Source>, accept_change: bool, signed: Signed) -> Claim {
    Claim { name: name("abc"), sources, accept_change, signed }
}

fn judged(history: &History, bytes: &[u8], values: Option<&[&str]>, accept: bool) -> Verdict {
    let sources = values.map(|values| source(Origin::Given, false, values));
    history.judge(&claim(sources.into_iter().collect(), accept, Signed::Nothing), &print(bytes))
}

fn holding_abc() -> History {
    let mut history = History::default();
    history.remember(name("abc"), &print(b"abc"));
    history
}

fn said(sources: Vec<Source>) -> Verdict {
    History::default().judge(&claim(sources, false, Signed::Nothing), &print(b"abc"))
}

#[test]
fn a_forgotten_name_is_new_again() {
    let mut history = holding_abc();
    history.forget(&name("abc"));
    assert_eq!(history, History::default());
}

#[test]
fn a_new_name_is_unverified_unless_something_speaks_for_it() {
    let new = History::default();
    let first = Verdict::Unverified(Why::FirstSeen);
    assert_eq!(judged(&new, b"abc", None, false), first, "new");
    let unlisted = Verdict::Unverified(Why::NotListed);
    assert_eq!(judged(&new, b"abc", Some(&[]), false), unlisted, "unlisted");
    let unknown = vec![source(Origin::Independent, false, &[])];
    assert_eq!(said(unknown), first, "a database that does not know it is no list");
}

#[test]
fn the_same_bytes_again_are_unchanged_or_matched() {
    let past = holding_abc();
    let same = Verdict::Unverified(Why::Unchanged);
    assert_eq!(judged(&past, b"abc", None, false), same, "same");
    let good = Some([ABC_256, ABC_512].as_slice());
    assert_eq!(judged(&past, b"abc", good, false), Verdict::Matches(Origin::Given), "published");
}

#[test]
fn a_wrong_published_value_fails_even_when_a_change_is_accepted() {
    let verdict = judged(&holding_abc(), b"xyz", Some(&[ABC_256]), true);
    assert_eq!(verdict, Verdict::Failed(Fault::Mismatch), "wrong");
}

#[test]
fn replaced_bytes_fail_until_accepted() {
    let past = holding_abc();
    let replaced = Verdict::Failed(Fault::Changed);
    assert_eq!(judged(&past, b"xyz", None, false), replaced, "replaced");
    assert_eq!(judged(&past, b"xyz", Some(&[]), false), replaced, "unlisted");
    let accepted = Verdict::Unverified(Why::ChangeAccepted);
    assert_eq!(judged(&past, b"xyz", None, true), accepted, "accepted");
}

#[test]
fn only_a_failure_is_a_failure() {
    assert!(Verdict::Failed(Fault::Changed).is_failure(), "failed");
    assert!(!Verdict::Corroborated.is_failure(), "corroborated");
    assert!(!Verdict::Unverified(Why::FirstSeen).is_failure(), "unverified");
}

#[test]
fn only_two_vouching_origins_corroborate() {
    let from = |origin| source(origin, false, &[ABC_256]);
    let twice = vec![from(Origin::Download), from(Origin::Download)];
    assert_eq!(said(twice), Verdict::Matches(Origin::Download), "one origin, twice");
    let known = vec![from(Origin::Download), from(Origin::Independent)];
    assert_eq!(said(known), Verdict::Matches(Origin::Download), "a known file is recognition");
    let alone = vec![from(Origin::Independent)];
    assert_eq!(said(alone), Verdict::Matches(Origin::Independent), "known only");
    let apart = vec![from(Origin::Given), from(Origin::Download)];
    assert_eq!(said(apart), Verdict::Corroborated, "two origins");
}

#[test]
fn one_source_that_differs_outweighs_any_that_agree() {
    let other = "0".repeat(64);
    let sources = vec![
        source(Origin::Given, true, &[ABC_256]),
        source(Origin::Independent, false, &[&other]),
    ];
    assert_eq!(said(sources), Verdict::Failed(Fault::Mismatch), "differs");
}

#[test]
fn a_forgeable_hash_never_confirms_a_file() {
    let (md5, sha1) = (ABC[8].1, ABC[7].1);
    let weak =
        vec![source(Origin::Given, true, &[md5]), source(Origin::Independent, false, &[sha1])];
    assert_eq!(said(weak), Verdict::Unverified(Why::WeakOnly), "md5 and sha1");
    let both = vec![source(Origin::Given, false, &[md5, ABC_256])];
    assert_eq!(said(both), Verdict::Matches(Origin::Given), "beside a strong one");
}

#[test]
fn a_malware_indication_is_apart_from_the_verdict() {
    let mut harmful = source(Origin::Independent, false, &[]);
    harmful.found = Found::Malicious;
    assert_eq!(harmful.standing(&print(b"abc")), Standing::Malicious, "standing");
    assert!(flagged(std::slice::from_ref(&harmful)), "flagged");
    assert!(!flagged(&[source(Origin::Independent, false, &[])]), "not flagged");
    assert_eq!(said(vec![harmful]), Verdict::Unverified(Why::FirstSeen), "integrity");
}

#[test]
fn a_replaced_file_names_what_was_there() {
    let past = holding_abc();
    assert_eq!(past.replaced(&name("abc"), &print(b"xyz")), Some(ABC_256.to_owned()), "replaced");
    assert_eq!(past.replaced(&name("abc"), &print(b"abc")), None, "same");
    assert_eq!(past.replaced(&name("new"), &print(b"abc")), None, "never seen");
}

#[test]
fn a_source_that_cannot_be_asked_decides_nothing() {
    let mut away = source(Origin::Independent, false, &[]);
    away.found = Found::Unavailable("offline".to_owned());
    assert_eq!(away.standing(&print(b"abc")), Standing::Unavailable("offline"), "standing");
    assert_eq!(said(vec![away]), Verdict::Unverified(Why::FirstSeen), "verdict");
}

#[test]
fn a_good_signature_verifies_what_it_covers() {
    let history = History::default();
    let file = history.judge(&claim(Vec::new(), false, Signed::File), &print(b"abc"));
    assert_eq!(file, Verdict::Verified(Proof::SignedFile), "signed file");
    let list = vec![source(Origin::Download, true, &[ABC_256])];
    assert_eq!(said(list), Verdict::Verified(Proof::SignedList), "signed list");
    let unlisted = vec![source(Origin::Download, true, &[])];
    assert_eq!(said(unlisted), Verdict::Unverified(Why::NotListed), "a signed list without it");
}

#[test]
fn a_wrong_signature_fails_whatever_else_agrees() {
    let sources = vec![source(Origin::Given, true, &[ABC_256])];
    let claim = claim(sources, false, Signed::Wrong);
    let verdict = History::default().judge(&claim, &print(b"abc"));
    assert_eq!(verdict, Verdict::Failed(Fault::BadSignature), "bad");
}
