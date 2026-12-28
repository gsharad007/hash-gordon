use crate::{CHANGED_HERE, Hashed, Hasher, History, Name};

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn hashed() -> Hashed {
    let mut hasher = Hasher::default();
    hasher.update(b"abc");
    Hashed::new(hasher.finish(), name())
}

fn name() -> Name {
    Name::new("a.bin").expect("a usable name")
}

#[test]
fn a_first_sight_is_unverified_and_then_remembered() {
    let mut history = History::default();
    let answer = hashed().judge(&mut history);
    assert_eq!((answer.word.as_str(), answer.alarm), ("UNVERIFIED", false));
    assert_eq!((answer.file.as_str(), answer.sha256.as_str()), ("a.bin", ABC));
    assert!(answer.sources.is_empty() && history.to_text().contains(ABC));
}

#[test]
fn a_change_is_reported_without_a_flag_a_browser_lacks() {
    let mut history = History::parse(&format!("{}\ta.bin\n", "0".repeat(64))).expect("parsed");
    let answer = hashed().judge(&mut history);
    assert_eq!((answer.word.as_str(), answer.reason.as_str()), ("FAILED", CHANGED_HERE));
    assert!(!CHANGED_HERE.contains("--"), "{CHANGED_HERE}");
}

#[test]
fn a_list_that_disagrees_fails_and_is_not_remembered() {
    let (mut seen, mut history) = (hashed(), History::default());
    let wrong = format!("{}  a.bin\n", "0".repeat(64));
    seen.listed("SHA256SUMS", wrong.as_bytes());
    let answer = seen.judge(&mut history);
    assert_eq!((answer.word.as_str(), answer.alarm), ("FAILED", true));
    assert_eq!(answer.sources, ["source SHA256SUMS: DIFFERS\n"]);
    assert_eq!(history, History::default(), "a failure is not remembered");
}

#[test]
fn a_list_that_agrees_matches_and_one_that_is_not_a_list_says_so() {
    let mut seen = hashed();
    seen.listed("SHA256SUMS", format!("{ABC}  a.bin\n").as_bytes());
    seen.listed("odd", &[0xff]);
    let answer = seen.judge(&mut History::default());
    assert_eq!(answer.word, "MATCHES");
    assert_eq!(answer.sources[0], "source SHA256SUMS: agrees by sha256\n");
    assert_eq!(answer.sources[1], "source odd: unavailable: not a checksum list\n");
}

#[test]
fn replies_are_kept_under_the_question_they_answer() {
    let mut seen = hashed();
    assert_eq!(seen.ask(None).len(), 3, "asked by the hash alone");
    seen.answered(0, Ok(Some(r#"{"KnownMalicious": "yes"}"#)));
    seen.answered(1, Err("offline"));
    seen.answered(2, Ok(None));
    seen.answered(9, Ok(None));
    let answer = seen.judge(&mut History::default());
    assert_eq!((answer.word.as_str(), answer.alarm), ("MALWARE", true));
    let wanted = [
        "source CIRCL hashlookup: KNOWS IT AS MALICIOUS\n",
        "source deps.dev: unavailable: offline\n",
        "source Software Heritage: has nothing on it\n",
    ];
    assert_eq!(answer.sources, wanted);
}
