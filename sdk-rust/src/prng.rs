//! Bit-identical deterministic `SplitMix64` and `Xoshiro256**` PRNG streams shared across
//! `sdk-rust` and `sdk-moonbit` for zero host/guest procedural drift.

/// Deterministic 64-bit `SplitMix64` PRNG used to seed [`Xoshiro256StarStar`] and hash coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Creates a new [`SplitMix64`] stream initialized from `seed`.
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Advances the stream and returns the next deterministic `u64`.
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns a deterministic `f64` uniformly distributed in `[0.0, 1.0)`.
    #[allow(clippy::cast_precision_loss)]
    pub fn next_f64(&mut self) -> f64 {
        // Upper 53 bits map losslessly into IEEE-754 f64 significand.
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }
}

/// Deterministic `Xoshiro256**` PRNG for procedural star systems, planets, and loot tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Xoshiro256StarStar {
    s: [u64; 4],
}

impl Xoshiro256StarStar {
    /// Seeds a [`Xoshiro256StarStar`] generator deterministically via [`SplitMix64`].
    pub const fn from_seed(seed: u64) -> Self {
        let mut sm = SplitMix64::new(seed);
        let s0 = sm.next_u64();
        let s1 = sm.next_u64();
        let s2 = sm.next_u64();
        let s3 = sm.next_u64();
        Self {
            s: [s0, s1, s2, s3],
        }
    }

    /// Advances the generator and returns the next `u64`.
    pub const fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;

        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];

        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);

        result
    }

    /// Returns a deterministic `f64` in `[0.0, 1.0)`.
    #[allow(clippy::cast_precision_loss)]
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_vectors_match_moonbit_sdk() {
        let mut sm = SplitMix64::new(0x0000_0000_DEAD_BEEF);
        assert_eq!(sm.next_u64(), 0x4ADF_B90F_68C9_EB9B);
        assert_eq!(sm.next_u64(), 0xDE58_6A31_41A1_0922);

        let mut rng = Xoshiro256StarStar::from_seed(42);
        assert_eq!(rng.next_u64(), 0x1578_0B2E_0C2E_C716);
        assert_eq!(rng.next_u64(), 0x6104_D986_6D11_3A7E);
    }
}
