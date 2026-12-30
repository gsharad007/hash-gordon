#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hash_gordon::Report;

fn watcher(own: &Path) -> PathBuf {
    let beside = |name| own.with_file_name([name, std::env::consts::EXE_SUFFIX].concat());
    let tray = beside("hash-gordon-tray");
    if tray.is_file() { tray } else { beside("hash-gordon-watch") }
}

fn hosted(args: &[OsString]) -> Report {
    let lost =
        |error| Report { code: 3, text: format!("ERROR: this program is not found: {error}\n") };
    std::env::current_exe().map_or_else(lost, |own| hash_gordon::host(args, &watcher(&own)))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let report = hosted(&args);
    let written = if report.code == 3 {
        std::io::stderr().write_all(report.text.as_bytes())
    } else {
        std::io::stdout().write_all(report.text.as_bytes())
    };
    ExitCode::from(if written.is_ok() { report.code } else { 3 })
}
