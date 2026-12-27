use std::ffi::OsString;
use std::path::Path;

use super::{Scan, Scanner, judged, ran, scanners};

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
    assert_eq!(judged(&program("x"), Some(2)), Scan::Failed(av()), "an error");
    assert_eq!(judged(&program("x"), None), Scan::Failed(av()), "killed");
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
