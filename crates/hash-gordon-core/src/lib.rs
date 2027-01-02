#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
// WHY: these crates size and judge what strangers wrote, so no sum may wrap or panic
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]

mod address;
mod algorithm;
mod check;
mod detect;
mod digest;
mod evidence;
mod form;
mod history;
mod http;
mod icofile;
mod icon;
mod lanes;
mod list;
mod look;
mod mark;
mod native;
mod neighbour;
mod note;
mod online;
mod origin;
mod overview;
mod page;
mod raster;
mod reach;
mod resource;
mod said;
mod settings;
mod shape;
mod startup;
mod status;
mod verdict;
mod watch;

pub use address::queries;
pub use algorithm::Algorithm;
pub use check::Hashed;
pub use detect::{App, Format, KNOWN_FOLDERS, Platform};
pub use digest::{Digest, Fingerprint, Hasher};
pub use evidence::{Found, Origin, Source, Standing, flagged};
pub use form::{Submitted, decoded};
pub use history::{Claim, History, Name, Signed};
pub use http::Head;
pub use icon::{app_ico, app_pixels, app_svg, ico, mime_name, mime_package, svg};
pub use list::{BadLine, listed};
pub use mark::{Mark, is_record};
pub use native::{Answer, EXTENSION_ID, Message, NATIVE_NAME, native_manifest};
pub use neighbour::{SIGNATURE_ENDINGS, describes, lists, may_describe};
pub use note::{Note, dated};
pub use online::{Kind, Query};
pub use origin::{shown_address, web_address, zone_address};
pub use overview::Overview;
pub use page::{Page, escaped};
pub use reach::{Target, public};
pub use resource::app_res;
pub use said::{CHANGED_HERE, described, source_line};
pub use settings::{Records, Settings, Then};
pub use startup::{desktop_entry, exec_value, run_value};
pub use status::Status;
pub use verdict::{Fault, Proof, Verdict, Why};
pub use watch::{Moment, Record, Stamp, Tracker, unfinished};

#[cfg(test)]
mod tests;
