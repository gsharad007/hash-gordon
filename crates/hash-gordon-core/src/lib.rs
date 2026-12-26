#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod address;
mod algorithm;
mod digest;
mod evidence;
mod history;
mod list;
mod neighbour;
mod online;
mod reach;
mod startup;
mod verdict;
mod watch;

pub use address::queries;
pub use algorithm::Algorithm;
pub use digest::{Digest, Fingerprint, Hasher};
pub use evidence::{Found, Origin, Source, Standing, flagged};
pub use history::{Claim, History, Name, Signed};
pub use list::{BadLine, listed};
pub use neighbour::{SIGNATURE_ENDINGS, lists};
pub use online::{Kind, Query};
pub use reach::{Target, public};
pub use startup::{desktop_entry, run_value};
pub use verdict::{Fault, Proof, Verdict, Why};
pub use watch::{Moment, Record, Stamp, Tracker, unfinished};

#[cfg(test)]
mod tests;
