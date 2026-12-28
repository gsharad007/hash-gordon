#![doc = include_str!("../../README.md")]
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let program = std::env::current_exe().unwrap_or_else(|_| PathBuf::new());
    let outside = hash_gordon::Outside::system(&program);
    let (mut input, mut output) = (std::io::stdin().lock(), std::io::stdout().lock());
    let done = hash_gordon::converse(&mut input, &mut output, &outside);
    if done.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
