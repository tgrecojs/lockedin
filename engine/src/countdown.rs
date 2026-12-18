//! Remaining time tracked against a monotonic clock, so wall-clock edits cannot shorten a block.
//!
//! Ported from `Sources/LockedInCore/Countdown.swift`. Timestamps are monotonic nanoseconds, passed
//! in by the caller: this module never reads a clock.
//!
//! One difference from Swift: the anchor never moves back, so a clock reading earlier than the anchor
//! is never recorded. While readings only move forward, the two give the same results.

const NS_PER_SECOND: f64 = 1_000_000_000.0;

/// Seconds left on a block, as of an anchor point on the monotonic clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Countdown {
    anchor_remaining: f64,
    anchor_monotonic_ns: u64,
}

impl Countdown {
    pub fn new(remaining: f64, now_ns: u64) -> Self {
        Self {
            anchor_remaining: remaining,
            anchor_monotonic_ns: now_ns,
        }
    }

    pub fn anchor_remaining(&self) -> f64 {
        self.anchor_remaining
    }

    pub fn anchor_monotonic_ns(&self) -> u64 {
        self.anchor_monotonic_ns
    }

    /// Seconds left at `now_ns`. Negative once the block is overdue. A `now_ns` before the anchor
    /// counts as no time passed.
    pub fn remaining(&self, now_ns: u64) -> f64 {
        match now_ns.checked_sub(self.anchor_monotonic_ns) {
            Some(elapsed_ns) => self.anchor_remaining - elapsed_ns as f64 / NS_PER_SECOND,
            None => self.anchor_remaining,
        }
    }

    /// Moves the anchor forward to `now_ns`. It never moves back: recording an earlier reading
    /// would subtract the time before the old anchor a second time once the clock is right again.
    ///
    /// To save a countdown, store `anchor_remaining` and `anchor_monotonic_ns` after calling this,
    /// never the raw clock reading.
    pub fn reanchor(&mut self, now_ns: u64) {
        self.anchor_remaining = self.remaining(now_ns);
        self.anchor_monotonic_ns = self.anchor_monotonic_ns.max(now_ns);
    }

    /// Adds `seconds` to the time left. The caller rejects values that are not positive.
    pub fn extend(&mut self, seconds: f64, now_ns: u64) {
        self.reanchor(now_ns);
        self.anchor_remaining += seconds;
    }

    /// The countdown to carry on with from a saved state. Within the same boot the engine's
    /// downtime is subtracted; after a reboot the saved value is used as is (a reboot never
    /// shortens a block). An empty boot ID means it is unknown, and is treated like a reboot.
    pub fn resume(
        saved_remaining: f64,
        saved_monotonic_ns: u64,
        saved_boot_id: &str,
        current_boot_id: &str,
        now_ns: u64,
    ) -> Self {
        if saved_boot_id.is_empty() || saved_boot_id != current_boot_id {
            return Self::new(saved_remaining, now_ns);
        }
        let mut countdown = Self::new(saved_remaining, saved_monotonic_ns);
        countdown.reanchor(now_ns);
        countdown
    }
}
