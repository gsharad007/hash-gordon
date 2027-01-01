use crate::Status;

fn line(at: u64, word: &str, path: &str) -> String {
    format!("{at}\t{word}\t-\t1\t2\t{path}\n")
}

const NOW: u64 = 1_000_000;

#[test]
fn the_worst_recent_answer_shows() {
    let log = [line(NOW, "FAILED", "a"), line(NOW, "VERIFIED", "b")].concat();
    assert_eq!(Status::recent(&log, NOW), Status::Failed, "a later pass hides no failure");
    let log = [line(NOW, "MATCHES", "a"), line(NOW, "VERIFIED", "b")].concat();
    assert_eq!(Status::recent(&log, NOW), Status::Matched);
    let log = [line(NOW, "CORROBORATED", "a"), line(NOW, "UNVERIFIED", "b")].concat();
    assert_eq!(Status::recent(&log, NOW), Status::Unverified);
    assert_eq!(Status::recent(&line(NOW, "VERIFIED", "a"), NOW), Status::Verified);
    for word in ["MALWARE", "ERROR"] {
        assert_eq!(Status::recent(&line(NOW, word, "a"), NOW), Status::Failed, "{word}");
    }
}

#[test]
fn only_the_last_day_and_the_newest_answer_of_a_file_count() {
    let log = [line(NOW, "FAILED", "a"), line(NOW, "VERIFIED", "a")].concat();
    assert_eq!(Status::recent(&log, NOW), Status::Verified, "checked again");
    let old = line(NOW - 86_401, "FAILED", "a");
    assert_eq!(Status::recent(&old, NOW), Status::Idle);
    assert_eq!(Status::recent(&line(NOW, "LIST", "a"), NOW), Status::Idle);
    assert_eq!(Status::recent("torn", NOW), Status::Idle);
}
