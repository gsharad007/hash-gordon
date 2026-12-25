#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod digest;
mod history;
mod list;
mod verdict;

pub use digest::{Digest, Fingerprint, Hasher};
pub use history::{Claim, History, Name, Signed};
pub use list::{BadLine, listed};
pub use verdict::{Fault, Proof, Verdict, Why};

#[cfg(test)]
mod tests;
