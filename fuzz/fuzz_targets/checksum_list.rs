#![no_main]

libfuzzer_sys::fuzz_target!(|input: (&str, &str)| {
    let _found = hash_gordon_core::listed(input.0, input.1);
});
