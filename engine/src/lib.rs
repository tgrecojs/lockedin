//! The portable part of LockedIn, with no dependencies and no direct calls to the system.
//!
//! The one rule from DESIGN.md applies here too: nothing ends a block early.

#![forbid(unsafe_code)]

pub mod countdown;
pub mod rng;

pub use countdown::Countdown;
pub use rng::Rng;
