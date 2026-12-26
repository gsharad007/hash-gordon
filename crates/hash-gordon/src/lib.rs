#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod args;
mod clock;
mod files;
mod gather;
mod online;
mod report;
mod signature;
mod signing;

use std::ffi::OsString;

use args::{Command, USAGE, Verify};
use online::Fetch;

pub use online::web;

#[doc = include_str!("../docs/api/report.md")]
#[derive(Debug)]
pub struct Report {
    #[doc = include_str!("../docs/api/report_code.md")]
    pub code: u8,
    #[doc = include_str!("../docs/api/report_text.md")]
    pub text: String,
}

#[doc = include_str!("../docs/api/run.md")]
#[must_use]
pub fn run(args: &[OsString], env: &dyn Fn(&str) -> Option<OsString>, fetch: Fetch<'_>) -> Report {
    let outcome = args::parse(args).and_then(|command| match command {
        Command::Help => Ok(Report { code: 0, text: USAGE.to_owned() }),
        Command::Verify(wanted) => verify(&wanted, env, fetch),
    });
    outcome.unwrap_or_else(|why| Report { code: 3, text: format!("ERROR: {why}\n") })
}

fn verify(
    wanted: &Verify,
    env: &dyn Fn(&str) -> Option<OsString>,
    fetch: Fetch<'_>,
) -> Result<Report, String> {
    let place = files::history_place(wanted.history.as_deref(), env)?;
    let seen = gather::gather(wanted, fetch)?;
    let settled = files::Store::open(place)?.settle(&seen.claim, &seen.file)?;
    Ok(report::report(&seen, &settled))
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
