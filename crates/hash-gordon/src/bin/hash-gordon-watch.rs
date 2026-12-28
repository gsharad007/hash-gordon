#![doc = include_str!("../../README.md")]
#![forbid(unsafe_code)]
#![windows_subsystem = "windows"]

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let own = std::env::args_os().skip(1);
    let args: Vec<OsString> = std::iter::once("watch".into()).chain(own).collect();
    let report = hash_gordon::host(&args, Path::new(""));
    if report.code == 3 {
        hash_gordon::alert(&report.text);
    }
    ExitCode::from(report.code)
}
