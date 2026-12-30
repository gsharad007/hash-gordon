#![no_main]

use hash_gordon_core::Settings;

libfuzzer_sys::fuzz_target!(|text: &str| {
    if let Some(settings) = Settings::parse(text) {
        assert_eq!(Settings::parse(&settings.to_text()), Some(settings), "reads back");
    }
});
