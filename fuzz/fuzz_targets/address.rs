#![no_main]

use hash_gordon_core::{Format, Target, zone_address};

const FORMATS: [Format; 6] = [
    Format::UserDirs,
    Format::Mozilla,
    Format::Chromium,
    Format::QBittorrent,
    Format::Transmission,
    Format::Aria2,
];

libfuzzer_sys::fuzz_target!(|text: &str| {
    let _read = (Target::read(text), zone_address(text));
    for format in FORMATS {
        let _found = format.folders(text, "/home/user");
    }
});
