#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod address;
mod algorithm;
mod detect;
mod digest;
mod evidence;
mod form;
mod history;
mod http;
mod lanes;
mod list;
mod native;
mod neighbour;
mod online;
mod page;
mod reach;
mod settings;
mod startup;
mod verdict;
mod watch;

pub use address::queries;
pub use algorithm::Algorithm;
pub use detect::{App, Format, KNOWN_FOLDERS, Platform};
pub use digest::{Digest, Fingerprint, Hasher};
pub use evidence::{Found, Origin, Source, Standing, flagged};
pub use form::{Submitted, decoded};
pub use history::{Claim, History, Name, Signed};
pub use http::Head;
pub use list::{BadLine, listed};
pub use native::{Answer, EXTENSION_ID, Message, NATIVE_NAME, native_manifest};
pub use neighbour::{SIGNATURE_ENDINGS, lists};
pub use online::{Kind, Query};
pub use page::{Page, escaped};
pub use reach::{Target, public};
pub use settings::Settings;
pub use startup::{desktop_entry, run_value};
pub use verdict::{Fault, Proof, Verdict, Why};
pub use watch::{Moment, Record, Stamp, Tracker, unfinished};

#[cfg(test)]
mod tests;
