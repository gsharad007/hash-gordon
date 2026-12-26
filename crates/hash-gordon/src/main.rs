#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

fn watcher() -> PathBuf {
    let name = ["hash-gordon-watch", std::env::consts::EXE_SUFFIX].concat();
    let beside = |own: PathBuf| own.with_file_name(name);
    std::env::current_exe().map_or_else(|_| PathBuf::new(), beside)
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let report = hash_gordon::host(&args, &watcher());
    let written = if report.code == 3 {
        std::io::stderr().write_all(report.text.as_bytes())
    } else {
        std::io::stdout().write_all(report.text.as_bytes())
    };
    ExitCode::from(if written.is_ok() { report.code } else { 3 })
}
