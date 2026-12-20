//! Phase 04A: bounded analysis of synthetic metadata supplied by the caller.
//! There is no acquisition, persistence, content verification or operation API.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod accounting;
mod analysis;
mod model;
mod policy;
mod results;

pub use accounting::{CandidateGroup, Summary, Totals};
pub use analysis::{MAX_DEPTH, MAX_ENTRIES, MAX_NAME_UNITS, MAX_NAMES_BYTES, analyze};
pub use model::*;
pub use policy::{LARGE_BYTES, OLD_SECONDS};
pub use results::*;
