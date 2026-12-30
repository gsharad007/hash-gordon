#![no_main]

use hash_gordon_core::{Record, Tracker};

libfuzzer_sys::fuzz_target!(|text: &str| {
    drop(Tracker::read(text));
    if let Some(record) = Record::read(text) {
        assert_eq!(Record::read(&record.line()), Some(record), "reads back");
    }
});
