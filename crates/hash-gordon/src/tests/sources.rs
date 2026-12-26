use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;

use super::{ABC, Desk, fixture};
use crate::{Report, run};

fn asking(desk: &Desk, more: &[&str], page: &str) -> (Report, Vec<String>) {
    let asked = RefCell::new(Vec::new());
    let (file, history) = (desk.path("abc"), desk.path("history.tsv"));
    let args = [&["verify", &file, "--history", &history], more].concat();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let report = run(&args, &|_| None, &|url| {
        asked.borrow_mut().push(url.to_owned());
        let answered = url.ends_with("/SHA256SUMS") && !page.is_empty();
        Ok(answered.then(|| page.to_owned()))
    });
    (report, asked.into_inner())
}

#[test]
fn every_hash_is_shown() {
    let desk = Desk::new();
    let report = desk.verify(&[]);
    for label in
        ["sha256", "sha512", "sha384", "sha3-256", "sha3-512", "blake2b", "blake3", "sha1", "md5"]
    {
        assert!(report.text.lines().any(|line| line.starts_with(label)), "{label}");
    }
}

#[test]
fn the_download_server_is_asked_and_reported() {
    let desk = Desk::new();
    let url = ["--url", "https://example.org/abc"];
    let (report, asked) = asking(&desk, &url, &format!("{ABC}  abc\n"));
    assert_eq!(asked.len(), 5, "{asked:?}");
    assert_eq!(report.code, 2, "only the download's server: {}", report.text);
    let line = "source https://example.org/SHA256SUMS: agrees by sha256";
    assert!(report.text.contains(line), "{}", report.text);
}

#[test]
fn a_value_brought_from_elsewhere_corroborates_the_server() {
    let desk = Desk::new();
    let more = ["--url", "https://example.org/abc", "--expect", ABC];
    let (report, _) = asking(&desk, &more, &format!("{ABC}  abc\n"));
    assert!(report.code == 0 && report.text.starts_with("CORROBORATED"), "{}", report.text);
}

#[test]
fn offline_asks_no_server() {
    let desk = Desk::new();
    let more = ["--offline", "--url", "https://example.org/abc"];
    let (report, asked) = asking(&desk, &more, "");
    assert!(asked.is_empty() && !report.text.contains("source"), "{}", report.text);
}

#[test]
fn only_https_is_asked() {
    let desk = Desk::new();
    let (report, asked) = asking(&desk, &["--url", "http://example.org/abc"], "");
    assert!(report.code == 3 && asked.is_empty(), "{}", report.text);
}

#[test]
fn a_list_brought_from_another_folder_is_trusted_as_given() {
    let (desk, elsewhere) = (Desk::new(), Desk::new());
    fs::write(elsewhere.path("SUMS"), format!("{ABC}  abc\n")).expect("written");
    let report = desk.verify(&["--offline", "--checksums", &elsewhere.path("SUMS")]);
    assert_eq!(report.code, 0, "{}", report.text);
}

#[test]
fn a_damaged_list_beside_the_file_is_reported_not_fatal() {
    let desk = Desk::new();
    fs::write(desk.path("abc.sha256"), "nonsense here").expect("written");
    let report = desk.verify(&[]);
    assert_eq!(report.code, 2, "{}", report.text);
    assert!(report.text.contains("unavailable: line 1"), "{}", report.text);
    let asked = desk.verify(&["--checksums", &desk.path("abc.sha256")]);
    assert_eq!(asked.code, 3, "a list asked for must be readable");
}

#[test]
fn a_list_too_large_to_be_one_is_left_alone() {
    let desk = Desk::new();
    let large = "#".repeat((1 << 20) + 1);
    fs::write(desk.path("SHA256SUMS"), large).expect("written");
    assert!(!desk.verify(&[]).text.contains("SHA256SUMS"), "not read");
    let limit = "#".repeat(1 << 20);
    fs::write(desk.path("SHA256SUMS"), limit).expect("written");
    assert!(desk.verify(&[]).text.contains("SHA256SUMS"), "read at the limit");
}

#[test]
fn a_signature_beside_the_file_is_pointed_out_until_a_key_checks_it() {
    let desk = Desk::new();
    assert!(!desk.verify(&[]).text.contains("--key"), "nothing beside it");
    fs::write(desk.path("abc"), "gordon").expect("written");
    fs::copy(fixture("gordon.minisig"), desk.path("abc.minisig")).expect("copied");
    let hint = desk.verify(&["--accept-change"]);
    assert!(hint.text.contains("give --key"), "{}", hint.text);
    let checked = desk.verify(&["--key", &fixture("publisher.pub")]);
    assert!(checked.code == 0 && !checked.text.contains("give --key"), "{}", checked.text);
}

#[test]
fn a_found_signature_for_another_kind_of_key_is_passed_over() {
    let desk = Desk::new();
    fs::write(desk.path("abc"), "gordon").expect("written");
    fs::write(desk.path("abc.minisig"), "not minisign").expect("written");
    fs::copy(fixture("gordon.minisig"), desk.path("abc.sig")).expect("copied");
    let report = desk.verify(&["--key", &fixture("publisher.pub")]);
    assert_eq!(report.code, 0, "{}", report.text);
}

#[test]
fn a_bad_signature_on_a_list_beside_the_file_fails() {
    let desk = Desk::new();
    fs::write(desk.path("abc.sha256"), format!("{ABC}  abc\n")).expect("written");
    fs::copy(fixture("SHA256SUMS.minisig"), desk.path("abc.sha256.minisig")).expect("copied");
    let report = desk.verify(&["--key", &fixture("publisher.pub")]);
    assert!(report.code == 1 && report.text.contains("signature"), "{}", report.text);
}

#[cfg(unix)]
#[test]
fn what_curl_says_is_read_by_its_status() {
    let desk = Desk::new();
    let script = desk.path("fake");
    for (body, expected) in [
        ("printf 'page\\n200'", Ok(Some("page".to_owned()))),
        ("printf 'gone\\n404'", Ok(None)),
        ("printf 'no\\n500'", Err("the server answered 500".to_owned())),
        ("echo broken >&2; exit 7", Err("broken".to_owned())),
        (":", Err("curl said nothing".to_owned())),
    ] {
        fs::write(&script, body).expect("written");
        let mut curl = std::process::Command::new("sh");
        curl.arg(&script);
        assert_eq!(crate::online::fetched(curl, "https://x"), expected, "{body}");
    }
}

#[test]
fn curl_is_held_to_https() {
    let refused = crate::web("http://example.invalid/");
    assert!(refused.is_err(), "{refused:?}");
}
