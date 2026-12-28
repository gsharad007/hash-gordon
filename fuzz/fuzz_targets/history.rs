#![no_main]

use hash_gordon_core::History;

libfuzzer_sys::fuzz_target!(|text: &str| {
    if let Ok(history) = History::parse(text) {
        assert_eq!(History::parse(&history.to_text()), Ok(history), "reads back");
    }
});
