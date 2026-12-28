#![no_main]

use hash_gordon_core::{Hasher, queries};

libfuzzer_sys::fuzz_target!(|input: (&str, &str)| {
    for query in queries(Some(input.0), &Hasher::default().finish()) {
        let _found = query.answer(Some(input.1));
    }
});
