use std::ffi::OsString;
use std::fs;

use super::Report;
use watching::ran;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

struct Desk(tempfile::TempDir);

impl Desk {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a fresh folder");
        fs::write(folder.path().join("abc"), "abc").expect("written");
        Self(folder)
    }

    fn path(&self, name: &str) -> String {
        self.0.path().join(name).to_str().expect("a text path").to_owned()
    }

    fn verify(&self, more: &[&str]) -> Report {
        let (file, history) = (self.path("abc"), self.path("history.tsv"));
        called(&[&["verify", &file, "--history", &history], more].concat())
    }
}

fn called(args: &[&str]) -> Report {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    ran(&args, &|_| None, &|_| Ok(None))
}

#[test]
fn an_expected_value_verifies_or_fails() {
    let desk = Desk::new();
    assert_eq!(desk.verify(&["--expect", ABC]).code, 2, "right value, unsigned");
    assert_eq!(desk.verify(&["--expect", &"0".repeat(64)]).code, 1, "wrong value");
    assert_eq!(desk.verify(&["--expect", "abc"]).code, 3, "not a value");
}

#[test]
fn a_name_given_is_the_name_looked_up() {
    let desk = Desk::new();
    fs::write(desk.path("SUMS"), format!("{ABC}  app\n")).expect("written");
    let unlisted = desk.verify(&[]);
    assert!(unlisted.text.contains("do not name it"), "{}", unlisted.text);
    let listed = desk.verify(&["--name", "app"]);
    assert!(listed.text.starts_with("MATCHES"), "{}", listed.text);
    assert_eq!(listed.code, 2, "unsigned");
}

#[test]
fn a_half_written_history_from_an_interrupted_run_is_ignored() {
    let desk = Desk::new();
    assert_eq!(desk.verify(&[]).code, 2, "first run");
    fs::write(desk.path("history.tsv.new"), "half a li").expect("written");
    let again = desk.verify(&[]);
    assert!(again.text.contains("unchanged"), "{}", again.text);
}

#[test]
fn runs_at_the_same_time_lose_nothing() {
    let desk = Desk::new();
    std::thread::scope(|scope| {
        for n in 0..8 {
            let desk = &desk;
            scope.spawn(move || desk.verify(&["--name", &format!("file{n}")]));
        }
    });
    let history = fs::read_to_string(desk.path("history.tsv")).expect("written");
    assert_eq!(history.lines().count(), 8, "{history}");
}

#[test]
fn a_bad_command_line_is_an_error() {
    let history = ["verify", "a", "b"];
    let bad: [&[&str]; 6] = [
        &[],
        &["frob"],
        &["verify"],
        &history,
        &["verify", "a", "--name"],
        &["verify", "a", "--name", "x", "--name", "y"],
    ];
    for args in bad {
        assert_eq!(called(args).code, 3, "{args:?}");
    }
    assert_eq!(called(&["--help"]).code, 0, "help");
}

#[test]
fn what_cannot_be_read_or_placed_is_an_error() {
    let desk = Desk::new();
    assert_eq!(desk.verify(&["--checksums", &desk.path("none")]).code, 3, "no list");
    assert_eq!(called(&["verify", &desk.path("none")]).code, 3, "no home for the history");
    let missing = desk.path("none");
    assert_eq!(called(&["verify", &missing, "--history", &desk.path("h")]).code, 3, "no file");
}

#[test]
fn a_failure_says_why() {
    let desk = Desk::new();
    let wrong = desk.verify(&["--expect", &"0".repeat(64)]);
    assert!(wrong.text.contains("a different hash"), "{}", wrong.text);
    assert_eq!(desk.verify(&[]).code, 2, "remembered");
    fs::write(desk.path("abc"), "xyz").expect("written");
    let replaced = desk.verify(&[]);
    assert!(replaced.text.contains("changed since"), "{}", replaced.text);
}

#[test]
fn only_one_command_one_file_and_each_option_once() {
    let desk = Desk::new();
    let file = desk.path("abc");
    assert_eq!(called(&["frob", &file, "--history", &desk.path("h")]).code, 3, "not verify");
    assert_eq!(desk.verify(&["--name", "x", "--name", "y"]).code, 3, "option twice");
    assert_eq!(desk.verify(&[&file]).code, 3, "two files");
    assert_eq!(desk.verify(&["--accept-change", "--accept-change"]).code, 3, "flag twice");
}

#[test]
fn an_error_names_what_could_not_be_read() {
    let desk = Desk::new();
    let report = desk.verify(&["--checksums", &desk.path("no-such-list")]);
    assert!(report.text.contains("no-such-list"), "{}", report.text);
}

#[test]
fn an_unreadable_history_is_not_taken_as_empty() {
    let desk = Desk::new();
    fs::write(desk.path("history.tsv"), [0xff, 0xfe]).expect("written");
    assert_eq!(desk.verify(&[]).code, 3, "not text");
    let kept = fs::read(desk.path("history.tsv")).expect("still there");
    assert_eq!(kept, [0xff, 0xfe], "untouched");
}

#[test]
fn the_folder_for_the_history_is_made() {
    let desk = Desk::new();
    let history = desk.path("new/folder/history.tsv");
    let report = called(&["verify", &desk.path("abc"), "--history", &history]);
    assert_eq!(report.code, 2, "{}", report.text);
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_signature_needs_its_key() {
    let desk = Desk::new();
    let (signature, key) = (fixture("gordon.minisig"), fixture("publisher.pub"));
    assert_eq!(desk.verify(&["--signature", &signature]).code, 3, "no key");
    let none = desk.verify(&["--key", &key]);
    assert!(none.text.contains("no signature"), "{}", none.text);
}

#[test]
fn only_a_whole_good_signature_counts() {
    let good = |words: &[&str]| {
        let lines: Vec<String> = words.iter().map(|word| ["[GNUPG:]", word].join(" ")).collect();
        crate::signature::good(&lines.join("\n"))
    };
    assert!(good(&["NEWSIG", "GOODSIG", "VALIDSIG"]), "good");
    assert!(good(&["GOODSIG", "VALIDSIG", "ERRSIG"]), "beside a signer we do not know");
    for bad in [["GOODSIG", "NEWSIG"], ["VALIDSIG", "NEWSIG"], ["EXPKEYSIG", "VALIDSIG"]] {
        assert!(!good(&bad), "{bad:?}");
    }
    for spoiler in ["BADSIG", "EXPSIG", "EXPKEYSIG", "REVKEYSIG"] {
        assert!(!good(&["GOODSIG", "VALIDSIG", spoiler]), "{spoiler}");
    }
}

#[test]
fn a_damaged_key_or_signature_is_an_error_that_says_which() {
    let desk = Desk::new();
    let junk = desk.path("junk");
    fs::write(&junk, "untrusted comment: junk\n").expect("written");
    let (signature, key) = (fixture("gordon.minisig"), fixture("publisher.pub"));
    for (args, which) in [([&signature, &junk], "the key"), ([&junk, &key], "the signature")] {
        let report = desk.verify(&["--signature", args[0], "--key", args[1]]);
        assert!(report.code == 3 && report.text.contains(which), "{}", report.text);
    }
}

#[cfg(unix)]
mod autostart;
mod browser;
mod codes;
mod desk;
mod menu;
mod page;
mod rechecks;
mod records;
mod sources;
mod watching;
mod web;

#[cfg(unix)]
mod openpgp;
