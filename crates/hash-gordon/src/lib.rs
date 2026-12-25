#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod args;
mod files;

use std::ffi::OsString;
use std::path::Path;

use hash_gordon_core::{Claim, Digest, Fault, Fingerprint, Name, Verdict, Why, listed};

use args::{Command, USAGE, Verify};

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
pub fn run(args: &[OsString], env: &dyn Fn(&str) -> Option<OsString>) -> Report {
    let outcome = args::parse(args).and_then(|command| match command {
        Command::Help => Ok(Report { code: 0, text: USAGE.to_owned() }),
        Command::Verify(wanted) => verify(&wanted, env),
    });
    outcome.unwrap_or_else(|why| Report { code: 3, text: format!("ERROR: {why}\n") })
}

fn verify(wanted: &Verify, env: &dyn Fn(&str) -> Option<OsString>) -> Result<Report, String> {
    let claim = claim(wanted)?;
    let place = files::history_place(wanted.history.as_deref(), env)?;
    let file = files::fingerprint(&wanted.file)?;
    let verdict = files::Store::open(place)?.settle(&claim, &file)?;
    Ok(report(&claim.name, &file, verdict))
}

fn claim(wanted: &Verify) -> Result<Claim, String> {
    let name = name_of(wanted)?;
    let published = published(wanted, &name)?;
    Ok(Claim { name, published, accept_change: wanted.accept_change })
}

fn name_of(wanted: &Verify) -> Result<Name, String> {
    let own = || wanted.file.file_name().map(Path::new);
    let chosen = wanted.name.as_deref().or_else(own);
    let name = chosen.and_then(Path::to_str).and_then(Name::new);
    name.ok_or_else(|| "the file has no usable name: give one with --name".to_owned())
}

fn published(wanted: &Verify, name: &Name) -> Result<Option<Vec<Digest>>, String> {
    let read = |path| from_list(path, name);
    let list = wanted.checksums.as_deref().map(read).transpose()?;
    let Some(expected) = &wanted.expect else { return Ok(list) };
    let value = expected.to_str().and_then(Digest::parse);
    let value = value.ok_or("--expect wants 64 or 128 hex digits")?;
    Ok(Some(list.into_iter().flatten().chain([value]).collect()))
}

fn from_list(path: &Path, name: &Name) -> Result<Vec<Digest>, String> {
    let text = files::text(path)?;
    let found = listed(&text, name.text());
    found.map_err(|bad| format!("{}: line {} is not a checksum", path.display(), bad.0))
}

fn report(name: &Name, file: &Fingerprint, verdict: Verdict) -> Report {
    let (code, word, reason) = described(verdict);
    let text = format!("{word} {}: {reason}\nsha256 {}\n", name.text(), file.sha256_hex());
    Report { code, text }
}

const fn described(verdict: Verdict) -> (u8, &'static str, &'static str) {
    match verdict {
        Verdict::Verified => (0, "VERIFIED", "matches the published checksum"),
        Verdict::Failed(fault) => (1, "FAILED", failed(fault)),
        Verdict::Unverified(why) => (2, "UNVERIFIED", unverified(why)),
    }
}

const fn failed(fault: Fault) -> &'static str {
    match fault {
        Fault::Mismatch => "does not match the published checksum",
        Fault::Changed => "changed since it was last seen (--accept-change if you expected that)",
    }
}

const fn unverified(why: Why) -> &'static str {
    match why {
        Why::FirstSeen => "no checksum given; seen for the first time and now remembered",
        Why::Unchanged => "no checksum given; unchanged since it was last seen",
        Why::NotListed => "the checksum list does not name it",
        Why::ChangeAccepted => "no checksum given; the change was accepted",
    }
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
