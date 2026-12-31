use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::desktop::quiet;
use crate::waits::{self, SCAN};

#[doc = include_str!("../docs/api/scan.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scan {
    #[doc = include_str!("../docs/api/scan_passed.md")]
    Passed(String),
    #[doc = include_str!("../docs/api/scan_flagged.md")]
    Flagged(String),
    #[doc = include_str!("../docs/api/scan_failed.md")]
    Failed(String),
    #[doc = include_str!("../docs/api/scan_absent.md")]
    Absent,
}

struct Scanner {
    name: &'static str,
    program: PathBuf,
    args: &'static [&'static str],
    flagged: i32,
}

#[doc = include_str!("../docs/api/antivirus.md")]
#[must_use]
pub fn antivirus(file: &Path) -> Scan {
    let env = |name: &str| std::env::var_os(name);
    let found = scanners(cfg!(windows), &env).into_iter().filter_map(|one| ran(&one, file));
    found.into_iter().next().unwrap_or(Scan::Absent)
}

fn scanners(windows: bool, env: &dyn Fn(&str) -> Option<OsString>) -> Vec<Scanner> {
    if windows { env("ProgramFiles").map(defender).into_iter().collect() } else { clam() }
}

// WHY: without remediation the exit status tells a detection from a clean file
fn defender(programs: OsString) -> Scanner {
    let program = PathBuf::from(programs).join("Windows Defender").join("MpCmdRun.exe");
    let args = &["-Scan", "-ScanType", "3", "-DisableRemediation", "-File"];
    Scanner { name: "Microsoft Defender", program, args, flagged: 2 }
}

// WHY: the daemon has its signatures loaded, so it is asked first
fn clam() -> Vec<Scanner> {
    let daemon: &[&str] = &["--no-summary", "--fdpass", "--"];
    [("clamdscan", daemon), ("clamscan", &["--no-summary", "--"])].map(clamav).into()
}

fn clamav((program, args): (&str, &'static [&'static str])) -> Scanner {
    Scanner { name: "ClamAV", program: program.into(), args, flagged: 1 }
}

fn ran(scanner: &Scanner, file: &Path) -> Option<Scan> {
    let mut command = Command::new(&scanner.program);
    let command = quiet(&mut command).args(scanner.args).arg(file);
    let ended = waits::output(command, SCAN);
    let said = |out: &[u8]| String::from_utf8_lossy(out).into_owned();
    came_to(scanner, ended.map(|done| (done.status.code(), said(&done.stdout))))
}

// WHY: a scanner that cannot be started is not installed, one that never ends did run
fn came_to(scanner: &Scanner, ended: io::Result<(Option<i32>, String)>) -> Option<Scan> {
    match ended {
        Ok((code, said)) => Some(judged(scanner, code, &said)),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => Some(judged(scanner, None, "")),
        Err(_) => None,
    }
}

// WHY: Defender's status for a threat is also its status for a scan that failed
fn only_failed(said: &str) -> bool {
    let starts = |start| said.lines().any(|line| line.trim_start().starts_with(start));
    starts("CmdTool: Failed") && !starts("Threat ")
}

fn judged(scanner: &Scanner, code: Option<i32>, said: &str) -> Scan {
    let name = scanner.name.to_owned();
    match code {
        Some(0) => Scan::Passed(name),
        Some(code) if code == scanner.flagged && !only_failed(said) => Scan::Flagged(name),
        _ => Scan::Failed(name),
    }
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests;
