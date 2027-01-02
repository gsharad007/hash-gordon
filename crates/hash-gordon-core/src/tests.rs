use super::{Algorithm, BadLine, Digest, Fingerprint, Hasher, History, Name, listed, lists};

const ABC_256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const ABC_512: &str = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";

const ABC: [(Algorithm, &str); 9] = [
    (Algorithm::Sha256, ABC_256),
    (Algorithm::Sha512, ABC_512),
    (
        Algorithm::Sha384,
        "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7",
    ),
    (Algorithm::Sha3x256, "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"),
    (
        Algorithm::Sha3x512,
        "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e\
10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0",
    ),
    (
        Algorithm::Blake2b,
        "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d1\
7d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923",
    ),
    (Algorithm::Blake3, "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"),
    (Algorithm::Sha1, "a9993e364706816aba3e25717850c26c9cd0d89d"),
    (Algorithm::Md5, "900150983cd24fb0d6963f7d28e17f72"),
];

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
fn abc_has_the_published_digests() {
    let file = print(b"abc");
    for (algorithm, known) in ABC {
        assert_eq!(file.hex(algorithm), known, "{algorithm:?}");
        assert_eq!(file.matched(&digest(known)), Some(algorithm), "found by its length");
        assert_eq!(print(b"xyz").matched(&digest(known)), None, "other bytes");
    }
}

#[test]
fn only_hex_of_a_known_length_is_a_digest() {
    assert!(Digest::parse(&ABC_256.to_uppercase()).is_some(), "upper case");
    let short: String = ABC_256.chars().skip(1).collect();
    for bad in ["", "abc", &short, &format!("+{short}"), &"g".repeat(64)] {
        assert_eq!(Digest::parse(bad), None, "{bad:?}");
    }
    assert_eq!(Digest::parse(&"0".repeat(56)), None, "no SHA-224 here");
    assert_eq!(Digest::of(Algorithm::Sha512, ABC_256), None, "too short for SHA-512");
    let as_sha3 = Digest::of(Algorithm::Sha3x256, ABC_256).expect("the right length");
    assert_eq!(print(b"abc").matched(&as_sha3), None, "a named value is not matched as another");
}

#[test]
fn each_list_form_is_read() {
    let lists =
        [format!("{ABC_256}  abc\n"), format!("{ABC_256} *./abc\r\n"), format!("{ABC_256}\n")];
    for list in lists {
        assert_eq!(listed(&list, "abc"), Ok(vec![digest(ABC_256)]), "{list:?}");
    }
    let by_hand = format!("\u{feff}# made by hand\n\nSHA256 (abc) = {ABC_256}\n");
    let named = Digest::of(Algorithm::Sha256, ABC_256).expect("well formed");
    assert_eq!(listed(&by_hand, "abc"), Ok(vec![named]), "after a mark and comments");
    for (algorithm, known) in ABC {
        let tagged = format!("{} (abc) = {known}", algorithm.label().to_uppercase());
        let read = Digest::of(algorithm, known).expect("well formed");
        assert_eq!(listed(&tagged, "abc"), Ok(vec![read]), "{tagged}");
    }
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

#[test]
fn checksum_lists_are_known_by_name() {
    for good in [
        "app.iso.sha256",
        "app.iso.SHA512",
        "app.iso.b3",
        "app.iso.sha256sum",
        "app.iso.md5.txt",
        "SHA256SUMS",
        "B2SUMS",
        "checksums.txt",
        "tool_1.2_checksums.txt",
    ] {
        assert!(lists(good, "app.iso"), "{good}");
    }
    for bad in [
        "app.iso",
        "app.iso.part",
        "other.iso.sha256",
        "SHA256SUMS.asc",
        "SHA256SUMS.minisig",
        "notes.txt",
        "app.isosha256",
    ] {
        assert!(!lists(bad, "app.iso"), "{bad}");
    }
}

#[cfg(test)]
mod checking;
mod desk;
#[cfg(test)]
mod drawn;
#[cfg(test)]
mod judging;
#[cfg(test)]
mod marks;
#[cfg(test)]
mod online;
#[cfg(test)]
mod overview;
#[cfg(test)]
mod reach;
#[cfg(test)]
mod resource;
#[cfg(test)]
mod saying;
#[cfg(test)]
mod served;
mod status;
#[cfg(test)]
mod watch;
