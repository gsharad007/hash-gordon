use core::net::IpAddr;

use crate::{Target, public};

fn read(url: &str) -> Option<(String, u16)> {
    Target::read(url).map(|target| (target.host, target.port))
}

#[test]
fn a_plain_https_address_names_its_server() {
    let cases = [
        ("https://example.org/a?b#c", "example.org", 443),
        ("https://example.org:8443", "example.org", 8443),
        ("https://[2606:4700::1111]/a", "2606:4700::1111", 443),
        ("https://[::1]:9/a", "::1", 9),
    ];
    for (url, host, port) in cases {
        assert_eq!(read(url), Some((host.to_owned(), port)), "{url}");
    }
}

#[test]
fn credentials_and_oddities_are_refused() {
    for url in [
        "http://example.org/a",
        "https://user:secret@example.org/a",
        "https://user@example.org",
        "https://example.org\\@evil.example/",
        "https://exa mple.org/",
        "https://%6c/",
        "https:///a",
        "https://example.org:x/",
        "https://[::1]x/",
    ] {
        assert_eq!(read(url), None, "{url}");
    }
}

#[test]
fn only_public_addresses_are_public() {
    for good in ["1.1.1.1", "100.128.0.1", "198.20.0.1", "2606:4700::1111", "::ffff:8.8.8.8"] {
        assert!(public(good.parse().expect("an address")), "{good}");
    }
    for bad in [
        [127, 0, 0, 1],
        [10, 1, 2, 3],
        [172, 16, 0, 1],
        [192, 168, 1, 1],
        [169, 254, 169, 254],
        [0, 0, 0, 0],
        [100, 64, 0, 1],
        [100, 127, 255, 255],
        [198, 18, 0, 1],
        [198, 19, 0, 1],
        [192, 0, 0, 8],
        [224, 0, 0, 1],
        [192, 0, 2, 1],
        [255, 255, 255, 255],
        [240, 0, 0, 1],
    ] {
        assert!(!public(IpAddr::from(bad)), "{bad:?}");
    }
    for bad in [
        "::1",
        "::",
        "fe80::1",
        "fc00::1",
        "ff02::1",
        "::ffff:127.0.0.1",
        "64:ff9b::7f00:1",
        "2002:7f00:1::",
        "2001:db8::1",
        "2001::1",
    ] {
        assert!(!public(bad.parse().expect("an address")), "{bad}");
    }
}
