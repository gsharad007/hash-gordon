use super::{ABC, ABC_256, ABC_512, digest, print};
use crate::{Algorithm, Digest, Found, Kind, Origin, Query, queries};

fn asked(url: Option<&str>) -> Vec<Query> {
    queries(url, &print(b"abc"))
}

fn published(url: &str) -> Query {
    let mut all = asked(Some(url));
    assert_eq!(all.len(), 4, "one registry beside the three asked by hash for {url}");
    all.pop().expect("the registry")
}

fn of(algorithm: Algorithm, hex: &str) -> Digest {
    Digest::of(algorithm, hex).expect("well formed")
}

#[test]
fn circl_is_always_asked_about_the_sha256() {
    let [circl, _, _] = asked(None).try_into().expect("three questions");
    assert_eq!(circl.url, format!("https://hashlookup.circl.lu/lookup/sha256/{ABC_256}"), "url");
    assert_eq!(
        (circl.label(), circl.origin()),
        ("CIRCL hashlookup".to_owned(), Origin::Independent)
    );
}

#[test]
fn each_registry_is_recognised_from_the_download_address() {
    let cases = [
        (
            "https://files.pythonhosted.org/packages/a/b/six-1.17.0-py2.py3-none-any.whl#sha256=0",
            "https://pypi.org/pypi/six/1.17.0/json",
            "PyPI",
        ),
        (
            "https://files.pythonhosted.org/packages/a/b/my-tool-2.0.tar.gz",
            "https://pypi.org/pypi/my-tool/2.0/json",
            "PyPI",
        ),
        (
            "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz",
            "https://registry.npmjs.org/left-pad/1.3.0",
            "npm",
        ),
        (
            "https://registry.npmjs.org/@a/b/-/b-1.0.0.tgz",
            "https://registry.npmjs.org/@a/b/1.0.0",
            "npm",
        ),
        (
            "https://static.crates.io/crates/sha2/sha2-0.10.8.crate",
            "https://crates.io/api/v1/crates/sha2/0.10.8",
            "crates.io",
        ),
        (
            "https://crates.io/api/v1/crates/sha2/0.10.8/download?x=1",
            "https://crates.io/api/v1/crates/sha2/0.10.8",
            "crates.io",
        ),
        (
            "https://github.com/o/r/releases/download/v1/app.iso",
            "https://api.github.com/repos/o/r/releases/tags/v1",
            "GitHub release",
        ),
    ];
    for (download, question, label) in cases {
        let query = published(download);
        assert_eq!((query.url.as_str(), query.label()), (question, label.to_owned()), "{download}");
        assert_eq!(query.origin(), Origin::Download, "its own server");
    }
}

#[test]
fn any_other_server_is_asked_for_the_usual_lists() {
    let asked = asked(Some("https://example.org/pub/app.iso"));
    let urls: Vec<&str> = asked.iter().skip(3).map(|query| query.url.as_str()).collect();
    let expected = [
        "https://example.org/pub/app.iso.sha256",
        "https://example.org/pub/app.iso.sha512",
        "https://example.org/pub/SHA256SUMS",
        "https://example.org/pub/SHA512SUMS",
    ];
    assert_eq!(urls, expected, "siblings");
    let list = asked.get(3).expect("a sibling");
    assert_eq!(list.label(), list.url, "named by its address");
    let line = format!("{ABC_256}  app.iso\n");
    assert_eq!(list.answer(Some(&line)), Found::Values(vec![digest(ABC_256)]), "read");
}

#[test]
fn an_address_that_names_no_file_is_not_asked() {
    for url in ["https://example.org/pub/", "http://example.org/app", "https://"] {
        assert_eq!(asked(Some(url)).len(), 3, "{url}");
    }
}

#[test]
fn no_page_means_nothing_known_and_nonsense_means_unavailable() {
    let query = Query { url: String::new(), kind: Kind::Circl };
    assert_eq!(query.answer(None), Found::Values(Vec::new()), "404");
    for body in ["<html>", "{}"] {
        assert!(matches!(query.answer(Some(body)), Found::Unavailable(_)), "{body}");
    }
}

fn answer(kind: Kind, body: &str) -> Found {
    Query { url: String::new(), kind }.answer(Some(body))
}

#[test]
fn the_archives_are_asked_by_the_hash_and_are_never_the_publisher() {
    let [_, packages, archive] = asked(None).try_into().expect("three questions");
    let start = "https://api.deps.dev/v3/query?hash.type=SHA256&hash.value=";
    let sha256 = "ungWv48Bz%2BpBQUDeXa4iI7ADYaOWF3qctBD%2FYfIAFa0%3D";
    assert_eq!(packages.url, format!("{start}{sha256}"));
    let start = "https://archive.softwareheritage.org/api/1/content/sha256:";
    assert_eq!(archive.url, format!("{start}{ABC_256}/"));
    let labels = [packages.label(), archive.label()];
    assert_eq!(labels, ["deps.dev", "Software Heritage"]);
    assert_eq!([packages.origin(), archive.origin()], [Origin::Independent; 2]);
}

#[test]
fn a_hit_in_an_archive_gives_the_hash_and_a_miss_says_nothing() {
    let sha256 = Found::Values(vec![of(Algorithm::Sha256, ABC_256)]);
    let none = Found::Values(Vec::new());
    let deps = || Kind::DepsDev(ABC_256.to_owned());
    assert_eq!(answer(deps(), r#"{"results":[{"version":{}}]}"#), sha256);
    assert_eq!(answer(deps(), r#"{"results":[]}"#), none);
    let held = format!(r#"{{"checksums":{{"sha256":"{ABC_256}"}},"status":"visible"}}"#);
    assert_eq!(answer(Kind::SoftwareHeritage, &held), sha256);
    for (kind, body) in [(deps(), "{}"), (Kind::SoftwareHeritage, "{}")] {
        assert!(matches!(answer(kind, body), Found::Unavailable(_)), "{body}");
    }
}

#[test]
fn circl_gives_its_hashes_or_a_warning() {
    let (sha1, md5) = (ABC[7].1, ABC[8].1);
    let upper = ABC_512.to_uppercase();
    let body =
        format!(r#"{{"SHA-256":"{ABC_256}","SHA-512":"{upper}","SHA-1":"{sha1}","MD5":"{md5}"}}"#);
    let values = vec![
        of(Algorithm::Sha256, ABC_256),
        of(Algorithm::Sha512, ABC_512),
        of(Algorithm::Sha1, sha1),
        of(Algorithm::Md5, md5),
    ];
    assert_eq!(answer(Kind::Circl, &body), Found::Values(values), "known");
    let harmful = r#"{"KnownMalicious":"somewhere"}"#;
    assert_eq!(answer(Kind::Circl, harmful), Found::Malicious, "harmful");
}

#[test]
fn registries_give_the_hashes_of_the_named_file() {
    let body = format!(r#"{{"urls":[{{"filename":"a.whl","digests":{{"sha256":"{ABC_256}"}}}}]}}"#);
    let sha256 = Found::Values(vec![of(Algorithm::Sha256, ABC_256)]);
    assert_eq!(answer(Kind::Pypi("a.whl".to_owned()), &body), sha256, "PyPI");
    let none = Found::Values(Vec::new());
    assert_eq!(answer(Kind::Pypi("b.whl".to_owned()), &body), none, "another file");
    let version = format!(r#"{{"version":{{"checksum":"{ABC_256}"}}}}"#);
    assert_eq!(answer(Kind::Crates, &version), sha256, "crates.io");
    let assets = format!(r#"{{"assets":[{{"name":"a","digest":"sha256:{ABC_256}"}}]}}"#);
    assert_eq!(answer(Kind::Github("a".to_owned()), &assets), sha256, "GitHub");
    assert_eq!(answer(Kind::Github("b".to_owned()), &assets), none, "another asset");
}

#[test]
fn npm_gives_its_integrity_in_base64() {
    let integrity = "sha512-3a81oZNherrMQXNJriBBMRLm+k6JqX6iCp7u5ktV05ohkpkqJ0/BqDa6PCOj/uu9RU1EI2Q86A4qmslPpUyknw==";
    let body = format!(r#"{{"dist":{{"integrity":"{integrity}","shasum":"{}"}}}}"#, ABC[7].1);
    let values = vec![of(Algorithm::Sha512, ABC_512), of(Algorithm::Sha1, ABC[7].1)];
    assert_eq!(answer(Kind::Npm, &body), Found::Values(values), "npm");
}
