use std::ffi::OsString;
use std::fs;
use std::sync::Mutex;

use super::{ABC, Desk, fixture, ran};
use crate::Report;

fn asking(desk: &Desk, more: &[&str], page: &str) -> (Report, Vec<String>) {
    let asked = Mutex::new(Vec::new());
    let (file, history) = (desk.path("abc"), desk.path("history.tsv"));
    let args = [&["verify", &file, "--history", &history], more].concat();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let report = ran(&args, &|_| None, &|url| {
        asked.lock().expect("noted").push(url.to_owned());
        let answered = url.ends_with("/SHA256SUMS") && !page.is_empty();
        Ok(answered.then(|| page.to_owned()))
    });
    (report, asked.into_inner().expect("read"))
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
    let url = ["--online", "--url", "https://example.org/abc"];
    let (report, asked) = asking(&desk, &url, &format!("{ABC}  abc\n"));
    assert_eq!(asked.len(), 7, "{asked:?}");
    assert_eq!(report.code, 2, "only the download's server: {}", report.text);
    let line = "source https://example.org/SHA256SUMS: agrees by sha256";
    assert!(report.text.contains(line), "{}", report.text);
}

#[test]
fn a_value_brought_from_elsewhere_corroborates_the_server() {
    let desk = Desk::new();
    let more = ["--online", "--url", "https://example.org/abc", "--expect", ABC];
    let (report, _) = asking(&desk, &more, &format!("{ABC}  abc\n"));
    assert!(report.code == 2 && report.text.starts_with("CORROBORATED"), "{}", report.text);
}

#[test]
fn nothing_is_asked_without_online() {
    let desk = Desk::new();
    let (report, asked) = asking(&desk, &[], "");
    assert!(asked.is_empty() && report.text.contains("not asked"), "{}", report.text);
    let (refused, asked) = asking(&desk, &["--url", "https://example.org/abc"], "");
    assert!(refused.code == 3 && asked.is_empty(), "{}", refused.text);
    let (online, asked) = asking(&desk, &["--online"], "");
    assert_eq!(asked.len(), 3, "those asked by the hash alone");
    assert!(!online.text.contains("not asked"), "{}", online.text);
}

#[test]
fn only_a_plain_https_address_is_taken_and_none_is_echoed() {
    let desk = Desk::new();
    for url in ["http://example.org/abc", "https://user:secret@example.org/abc"] {
        let (report, asked) = asking(&desk, &["--online", "--url", url], "");
        assert!(report.code == 3 && asked.is_empty(), "{}", report.text);
        assert!(!report.text.contains("secret"), "{}", report.text);
    }
}

#[test]
fn a_malware_indication_holds_the_file() {
    let desk = Desk::new();
    let args = ["verify", &desk.path("abc"), "--history", &desk.path("h"), "--online"];
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let report = ran(&args, &|_| None, &|_| Ok(Some(r#"{"KnownMalicious":"x"}"#.to_owned())));
    assert_eq!(report.code, 1, "{}", report.text);
    assert!(report.text.starts_with("UNVERIFIED"), "integrity is apart: {}", report.text);
    assert!(report.text.contains("MALWARE INDICATOR"), "{}", report.text);
    assert!(!desk.verify(&[]).text.contains("MALWARE"), "only when found");
}

#[test]
fn an_accepted_change_is_noted_and_logged() {
    let desk = Desk::new();
    assert!(!desk.verify(&[]).text.contains("history:"), "nothing replaced");
    fs::write(desk.path("abc"), "xyz").expect("written");
    let refused = desk.verify(&[]);
    assert!(!refused.text.contains("accepted and logged"), "{}", refused.text);
    let accepted = desk.verify(&["--accept-change"]);
    assert!(accepted.text.contains(&format!("replaced {ABC}")), "{}", accepted.text);
    let log = fs::read_to_string(desk.path("history.tsv.log")).expect("logged");
    let at: u64 = log.split('\t').next().and_then(|at| at.parse().ok()).expect("a time");
    assert!(at > 1_700_000_000 && log.lines().count() == 1, "{log}");
}

#[test]
fn a_list_brought_from_another_folder_is_matched_as_brought() {
    let (desk, elsewhere) = (Desk::new(), Desk::new());
    fs::write(elsewhere.path("SUMS"), format!("{ABC}  abc\n")).expect("written");
    let report = desk.verify(&["--checksums", &elsewhere.path("SUMS")]);
    let given = report.text.contains("the value you brought");
    assert!(report.code == 2 && given, "{}", report.text);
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
