#![no_main]

use hash_gordon_core::Message;

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| {
    let _read = Message::parse(bytes);
});
