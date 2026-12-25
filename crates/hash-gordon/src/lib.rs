#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod args;
mod examine;
mod files;
mod signature;

use std::ffi::OsString;

use hash_gordon_core::{Fault, Fingerprint, Name, Proof, Verdict, Why};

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
    let place = files::history_place(wanted.history.as_deref(), env)?;
    let (claim, file) = examine::examine(wanted)?;
    let verdict = files::Store::open(place)?.settle(&claim, &file)?;
    Ok(report(&claim.name, &file, verdict))
}

fn report(name: &Name, file: &Fingerprint, verdict: Verdict) -> Report {
    let (code, word, reason) = described(verdict);
    let text = format!("{word} {}: {reason}\nsha256 {}\n", name.text(), file.sha256_hex());
    Report { code, text }
}

const fn described(verdict: Verdict) -> (u8, &'static str, &'static str) {
    match verdict {
        Verdict::Verified(proof) => (0, "VERIFIED", verified(proof)),
        Verdict::Failed(fault) => (1, "FAILED", failed(fault)),
        Verdict::Unverified(why) => (2, "UNVERIFIED", unverified(why)),
    }
}

const fn verified(proof: Proof) -> &'static str {
    match proof {
        Proof::Checksum => "matches the published checksum",
        Proof::SignedFile => "signed by the key you gave",
        Proof::SignedList => "matches a checksum list signed by the key you gave",
    }
}

const fn failed(fault: Fault) -> &'static str {
    match fault {
        Fault::Mismatch => "does not match the published checksum",
        Fault::BadSignature => "the signature is not a good one from the key you gave",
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
