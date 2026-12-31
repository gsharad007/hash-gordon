use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;

use super::{Scan, Scanner, came_to, judged, ran, scanners};

fn program(program: &str) -> Scanner {
    Scanner { name: "av", program: program.into(), args: &[], flagged: 1 }
}

#[test]
fn the_exit_status_says_what_was_found() {
    let av = || "av".to_owned();
    let file = Path::new("x");
    assert_eq!(ran(&program("/bin/true"), file), Some(Scan::Passed(av())));
    assert_eq!(ran(&program("/bin/false"), file), Some(Scan::Flagged(av())));
    assert_eq!(ran(&program("/nonexistent/av"), file), None, "not installed");
    assert_eq!(judged(&program("x"), Some(2), ""), Scan::Failed(av()), "an error");
    assert_eq!(judged(&program("x"), None, ""), Scan::Failed(av()), "killed");
}

fn printing(script: &'static [&'static str]) -> Option<Scan> {
    ran(&Scanner { args: script, flagged: 2, ..program("/bin/sh") }, Path::new("x"))
}

// WHY: Defender exits with the same status for a scan that failed as for a threat it found
#[test]
fn a_scan_that_says_it_failed_is_not_taken_for_a_threat() {
    let av = || "av".to_owned();
    let failed = printing(&["-c", "echo 'CmdTool: Failed with hr = 0x80508023'; exit 2"]);
    assert_eq!(failed, Some(Scan::Failed(av())));
    let found =
        printing(&["-c", "echo 'Threat : Eicar'; echo 'CmdTool: Failed with hr = 0x1'; exit 2"]);
    assert_eq!(found, Some(Scan::Flagged(av())), "a named threat is never dropped");
    assert_eq!(printing(&["-c", "exit 2"]), Some(Scan::Flagged(av())), "nothing said");
}

#[test]
fn a_scan_that_never_ends_is_a_failed_one_and_not_a_missing_scanner() {
    let ended = |kind: ErrorKind| came_to(&program("av"), Err(kind.into()));
    assert_eq!(ended(ErrorKind::TimedOut), Some(Scan::Failed("av".to_owned())));
    assert_eq!(ended(ErrorKind::NotFound), None);
}

#[test]
fn each_system_has_its_scanner() {
    let env = |name: &str| (name == "ProgramFiles").then(|| OsString::from("P"));
    let found = scanners(true, &env);
    let defender = found.first().expect("Defender");
    assert!(defender.program.ends_with("Windows Defender/MpCmdRun.exe"), "{:?}", defender.program);
    assert_eq!((defender.flagged, defender.args.last()), (2, Some(&"-File")));
    assert!(scanners(true, &|_| None).is_empty());
    let clam: Vec<_> = scanners(false, &env).into_iter().map(|one| one.program).collect();
    assert_eq!(clam, [Path::new("clamdscan"), Path::new("clamscan")]);
}
