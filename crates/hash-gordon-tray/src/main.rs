#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![windows_subsystem = "windows"]

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let report = hash_gordon_tray::start(&args);
    if report.code == 3 {
        hash_gordon::alert(&report.text);
    }
    ExitCode::from(report.code)
}
