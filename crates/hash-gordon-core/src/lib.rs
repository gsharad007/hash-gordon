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
mod verdict;

pub use address::queries;
pub use algorithm::Algorithm;
pub use digest::{Digest, Fingerprint, Hasher};
pub use evidence::{Found, Origin, Source, Standing};
pub use history::{Claim, History, Name, Signed};
pub use list::{BadLine, listed};
pub use neighbour::{SIGNATURE_ENDINGS, lists};
pub use online::{Kind, Query};
pub use verdict::{Fault, Proof, Verdict, Why};

#[cfg(test)]
mod tests;
