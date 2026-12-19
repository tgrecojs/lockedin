//! A seeded random number generator for the tests and the fault simulator.
//!
//! **Not for security use.** Anyone who sees one output can predict all the rest.

/// SplitMix64 (Steele, Lea and Flood). The same seed gives the same numbers on every platform: it
/// uses only wrapping 64-bit integer arithmetic. Changing the algorithm would change what every
/// recorded seed replays, so the tests pin its output.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Any seed is fine, including zero.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..bound`, each equally likely.
    ///
    /// # Panics
    ///
    /// If `bound` is zero.
    pub fn below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "Rng::below needs a bound above zero");
        // 2^64 mod bound. Draws under this are thrown away, so that what is left divides evenly.
        let reject_under = bound.wrapping_neg() % bound;
        loop {
            let draw = self.next_u64();
            if draw >= reject_under {
                return draw % bound;
            }
        }
    }
}
