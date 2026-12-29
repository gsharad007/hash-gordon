use serde_json::Value;

use crate::{Check, describes, forgotten};

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn abc() -> Check {
    let mut check = Check::new();
    check.update(b"a");
    check.update(b"bc");
    check.finish("a.bin");
    check
}

fn judged(check: Check) -> Value {
    let said = check.judge("").expect("judged");
    serde_json::from_str(&said).expect("JSON")
}

#[test]
fn the_pieces_are_one_file_that_is_remembered() {
    let said = judged(abc());
    assert_eq!(said["answer"]["sha256"], ABC);
    assert_eq!(said["answer"]["word"], "UNVERIFIED");
    assert_eq!(said["history"], format!("{ABC}\ta.bin\n"));
}

#[test]
fn lists_and_replies_reach_the_verdict() {
    let mut check = abc();
    let asked: Vec<String> = serde_json::from_str(&check.ask("")).expect("JSON");
    assert_eq!(asked.len(), 3, "by the hash alone");
    assert!(abc().ask("https://example.org/a.bin").contains("a.bin.sha256"), "beside it");
    check.answered(0, r#"{"KnownMalicious": 1}"#);
    check.absent(2);
    check.unanswered(1, "offline");
    check.listed("SHA256SUMS", format!("{ABC}  a.bin\n").as_bytes());
    let said = judged(check).to_string();
    let wanted = [
        "MALWARE",
        "unavailable: offline",
        "Software Heritage: has nothing",
        "SHA256SUMS: agrees by sha256",
    ];
    assert!(wanted.iter().all(|one| said.contains(one)), "{said}");
}

#[test]
fn nothing_happens_before_the_file_has_ended() {
    let mut check = Check::new();
    check.answered(0, "");
    check.absent(0);
    check.unanswered(0, "offline");
    check.listed("x", b"");
    assert_eq!(check.ask(""), "[]");
    assert!(check.judge("").is_err(), "not hashed");
}

#[test]
fn a_bad_name_or_history_is_refused() {
    let mut unnamed = Check::new();
    unnamed.finish("");
    assert!(unnamed.judge("").is_err(), "no name");
    let damaged = abc().judge("nonsense\n");
    assert_eq!(
        damaged.map_err(|why| why.to_string()),
        Err("line 1 of the history is damaged".to_owned())
    );
}

#[test]
fn a_changed_file_is_marked_and_can_be_forgotten() {
    let old = format!("{}\ta.bin\n", "0".repeat(64));
    let said: Value = serde_json::from_str(&abc().judge(&old).expect("judged")).expect("JSON");
    assert_eq!((&said["changed"], &said["answer"]["word"]), (&true.into(), &"FAILED".into()));
    assert_eq!(forgotten(&old, "a.bin"), Ok(String::new()));
    assert_eq!(forgotten(&old, ""), Ok(old.clone()), "no name, nothing forgotten");
    assert!(forgotten("nonsense\n", "a.bin").is_err(), "damaged");
    assert_eq!(judged(abc())["changed"], false);
}

#[test]
fn only_lists_describe_a_download() {
    assert!(describes("a.bin.sha256", "a.bin") && describes("SHA256SUMS", "a.bin"));
    assert!(!describes("b.txt", "a.bin"));
}
