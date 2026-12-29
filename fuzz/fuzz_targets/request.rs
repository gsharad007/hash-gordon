#![no_main]

use hash_gordon_core::{Head, Submitted, decoded};

libfuzzer_sys::fuzz_target!(|text: &str| {
    let _read = (Head::read(text), Submitted::read(text), decoded(text));
});
