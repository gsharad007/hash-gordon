#![doc = include_str!("../docs/targets/properties.md")]

use hash_gordon_core::{Claim, Digest, Hasher, History, Name, Proof, Signed, Verdict, listed};
use proptest::prelude::*;

fn print(pieces: &[&[u8]]) -> hash_gordon_core::Fingerprint {
    let mut hasher = Hasher::default();
    for piece in pieces {
        hasher.update(piece);
    }
    hasher.finish()
}

proptest! {
    #[test]
    fn how_a_file_is_cut_up_does_not_change_it(left: Vec<u8>, right: Vec<u8>) {
        let whole = [left.as_slice(), right.as_slice()].concat();
        prop_assert_eq!(print(&[&left, &right]), print(&[&whole]));
    }

    #[test]
    fn no_text_makes_a_parser_panic(text in ".*", name in ".*") {
        let _list = listed(&text, &name);
        let _history = History::parse(&text);
    }

    #[test]
    fn a_history_reads_back_as_written(entries in prop::collection::vec(("[^\\p{Cc}]{1,20}", any::<Vec<u8>>()), 0..8)) {
        let mut history = History::default();
        for (name, bytes) in &entries {
            let name = Name::new(name).expect("no control characters");
            history.remember(name, &print(&[bytes]));
        }
        prop_assert_eq!(History::parse(&history.to_text()), Ok(history));
    }

    #[test]
    fn a_wrong_published_value_never_verifies(bytes: Vec<u8>, value: [u8; 32], accept: bool) {
        let file = print(&[&bytes]);
        let published = [Digest::Sha256(value)];
        let name = Name::new("file").expect("usable");
        let claim = Claim { name, published: Some(published.to_vec()), accept_change: accept, signed: Signed::Nothing };
        let verdict = History::default().judge(&claim, &file);
        prop_assert_eq!(verdict == Verdict::Verified(Proof::Checksum), file.matches(&published[0]));
        prop_assert_eq!(verdict.is_failure(), !file.matches(&published[0]));
    }
}
