use super::{
    BadLine, Claim, Digest, Fault, Fingerprint, Hasher, History, Name, Proof, Signed, Verdict, Why,
    listed,
};

const ABC_256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const ABC_512: &str = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";

fn print(bytes: &[u8]) -> Fingerprint {
    let mut hasher = Hasher::default();
    hasher.update(bytes);
    hasher.finish()
}

fn digest(hex: &str) -> Digest {
    Digest::parse(hex).expect("a test digest is well formed")
}

fn name(text: &str) -> Name {
    Name::new(text).expect("a test name is usable")
}

#[test]
fn abc_has_the_published_nist_digests() {
    let file = print(b"abc");
    assert_eq!(file.sha256_hex(), ABC_256, "SHA-256 of abc");
    assert!(file.matches(&digest(ABC_256)), "SHA-256 matches");
    assert!(file.matches(&digest(ABC_512)), "SHA-512 matches");
    assert!(!print(b"xyz").matches(&digest(ABC_256)), "other bytes");
    assert!(!print(b"xyz").matches(&digest(ABC_512)), "other bytes");
}

#[test]
fn only_64_or_128_hex_digits_are_a_digest() {
    assert!(Digest::parse(&ABC_256.to_uppercase()).is_some(), "upper case");
    let short: String = ABC_256.chars().skip(1).collect();
    for bad in ["", "abc", &short, &format!("+{short}"), &"g".repeat(64)] {
        assert_eq!(Digest::parse(bad), None, "{bad:?}");
    }
    assert_eq!(Digest::parse(&"0".repeat(40)), None, "SHA-1 is refused");
}

#[test]
fn each_list_form_is_read() {
    let lists = [
        format!("{ABC_256}  abc\n"),
        format!("{ABC_256} *./abc\r\n"),
        format!("\u{feff}# made by hand\n\nSHA256 (abc) = {ABC_256}\n"),
        format!("{ABC_256}\n"),
    ];
    for list in lists {
        assert_eq!(listed(&list, "abc"), Ok(vec![digest(ABC_256)]), "{list:?}");
    }
    let tagged = format!("SHA512 (abc) = {ABC_512}");
    assert_eq!(listed(&tagged, "abc"), Ok(vec![digest(ABC_512)]), "BSD SHA-512");
}

#[test]
fn other_files_in_a_list_are_passed_over() {
    let list = format!("{ABC_256}  other\n");
    assert_eq!(listed(&list, "abc"), Ok(vec![]), "not listed");
}

#[test]
fn a_line_that_is_no_checksum_is_named() {
    for bad in [
        "hello",
        "SHA256 (abc) = 00",
        &format!("SHA512 (abc) = {ABC_256}"),
        &format!("{ABC_256} abc"),
    ] {
        let list = format!("# ok\n{bad}\n");
        assert_eq!(listed(&list, "abc"), Err(BadLine(2)), "{bad:?}");
    }
}

#[test]
fn a_name_is_not_empty_and_has_no_control_character() {
    assert_eq!(Name::new("a b").map(|n| n.text().to_owned()), Some("a b".to_owned()), "spaces");
    for bad in ["", "a\tb", "a\nb"] {
        assert_eq!(Name::new(bad), None, "{bad:?}");
    }
}

#[test]
fn a_damaged_history_is_refused() {
    let good = format!("{ABC_256}\tabc\n");
    assert!(History::parse(&good).is_ok(), "a whole line");
    let twice = format!("{good}{good}");
    let cut = format!("{good}{ABC_256}\tde");
    for (bad, line) in [(twice, 2), (cut, 2), ("junk\n".to_owned(), 1)] {
        assert_eq!(History::parse(&bad), Err(BadLine(line)), "{bad:?}");
    }
}

fn claim(published: Option<&[&str]>, accept_change: bool, signed: Signed) -> Claim {
    let published = published.map(|values| values.iter().map(|hex| digest(hex)).collect());
    Claim { name: name("abc"), published, accept_change, signed }
}

fn judged(history: &History, bytes: &[u8], published: Option<&[&str]>, accept: bool) -> Verdict {
    history.judge(&claim(published, accept, Signed::Nothing), &print(bytes))
}

fn holding_abc() -> History {
    let mut history = History::default();
    history.remember(name("abc"), &print(b"abc"));
    history
}

#[test]
fn a_new_name_is_unverified_unless_published() {
    let new = History::default();
    let first = Verdict::Unverified(Why::FirstSeen);
    assert_eq!(judged(&new, b"abc", None, false), first, "new");
    let unlisted = Verdict::Unverified(Why::NotListed);
    assert_eq!(judged(&new, b"abc", Some(&[]), false), unlisted, "unlisted");
}

#[test]
fn the_same_bytes_again_are_unchanged_or_verified() {
    let past = holding_abc();
    let same = Verdict::Unverified(Why::Unchanged);
    assert_eq!(judged(&past, b"abc", None, false), same, "same");
    let good = Some([ABC_256, ABC_512].as_slice());
    assert_eq!(judged(&past, b"abc", good, false), Verdict::Verified(Proof::Checksum), "published");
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
    assert!(!Verdict::Verified(Proof::Checksum).is_failure(), "verified");
    assert!(!Verdict::Unverified(Why::FirstSeen).is_failure(), "unverified");
}

fn signed(signed: Signed, published: Option<&[&str]>) -> Verdict {
    History::default().judge(&claim(published, false, signed), &print(b"abc"))
}

#[test]
fn a_good_signature_verifies_what_it_covers() {
    let file = Verdict::Verified(Proof::SignedFile);
    assert_eq!(signed(Signed::File, None), file, "signed file");
    let list = Verdict::Verified(Proof::SignedList);
    assert_eq!(signed(Signed::List, Some(&[ABC_256])), list, "signed list");
    let unlisted = Verdict::Unverified(Why::NotListed);
    assert_eq!(signed(Signed::List, Some(&[])), unlisted, "a signed list without it");
}

#[test]
fn a_wrong_signature_fails_whatever_else_agrees() {
    let bad = Verdict::Failed(Fault::BadSignature);
    assert_eq!(signed(Signed::Wrong, None), bad, "alone");
    assert_eq!(signed(Signed::Wrong, Some(&[ABC_256])), bad, "with a matching value");
}
