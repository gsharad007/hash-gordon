#![doc = include_str!("../docs/targets/properties.md")]

use hash_gordon_core::{
    Claim, Digest, Found, Hasher, History, Name, Origin, Signed, Source, Verdict, listed, queries,
};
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
    fn sharing_the_work_out_does_not_change_it(bytes: Vec<u8>, parts in 0..12_usize) {
        let shares = Hasher::default().split(parts);
        prop_assert!(shares.len() == parts.clamp(1, 9));
        let done = shares.into_iter().map(|mut share| {
            share.update(&bytes);
            share.finish()
        });
        prop_assert_eq!(hash_gordon_core::Fingerprint::join(done), print(&[&bytes]));
    }

    #[test]
    fn no_text_makes_a_parser_panic(text in ".*", name in ".*") {
        let _list = listed(&text, &name);
        let _history = History::parse(&text);
        let file = print(&[]);
        for query in queries(Some(&text), &file) {
            let _found = query.answer(Some(&name));
        }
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
        let parts: Vec<String> = value.iter().map(|byte| format!("{byte:02x}")).collect();
        let hex = parts.concat();
        let published = Digest::parse(&hex).expect("64 hex digits");
        let found = Found::Values(vec![published.clone()]);
        let source = Source { label: String::new(), origin: Origin::Given, signed: false, found };
        let name = Name::new("file").expect("usable");
        let claim = Claim { name, sources: vec![source], accept_change: accept, signed: Signed::Nothing };
        let verdict = History::default().judge(&claim, &file);
        let right = file.matched(&published).is_some();
        prop_assert_eq!(verdict == Verdict::Matches(Origin::Given), right);
        prop_assert_eq!(verdict.is_failure(), !right);
    }
}
