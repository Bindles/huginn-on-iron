//! Clean-room Rust ports of ten Ruby gems.
//!
//! Each module ports the public behaviour of a Ruby gem without copying Ruby
//! source. The README and `docs/` in this crate list the supported surface,
//! parity evidence and gaps for every module.

#![forbid(unsafe_code)]

mod html;

pub mod aasm;
pub mod dentaku;
pub mod diff_lcs;
pub mod friendly_id;
pub mod http_accept_language;
pub mod marcel;
pub mod pagy;
pub mod rack_attack;
pub mod redcarpet;
pub mod rinku;
