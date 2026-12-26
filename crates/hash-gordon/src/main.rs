#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let report = hash_gordon::run(&args, &|name| std::env::var_os(name), &hash_gordon::web);
    let written = if report.code == 3 {
        std::io::stderr().write_all(report.text.as_bytes())
    } else {
        std::io::stdout().write_all(report.text.as_bytes())
    };
    ExitCode::from(if written.is_ok() { report.code } else { 3 })
}
