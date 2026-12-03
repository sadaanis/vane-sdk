///|
/// Deterministic SplitMix64 PRNG — bit-identical to `sdk-rust::SplitMix64`.
pub struct SplitMix64 {
  mut state : UInt64
}

///|
/// Creates a new SplitMix64 PRNG stream from a 64-bit seed.
pub fn SplitMix64::new(seed : UInt64) -> SplitMix64 {
  { state: seed, }
}

///|
/// Advances the SplitMix64 stream and returns the next deterministic UInt64.
pub fn SplitMix64::next_u64(self : SplitMix64) -> UInt64 {
  self.state = self.state + 0x9E37_79B9_7F4A_7C15UL
  let mut z = self.state
  z = (z ^ (z >> 30)) * 0xBF58_476D_1CE4_E5B9UL
  z = (z ^ (z >> 27)) * 0x94D0_49BB_1331_11EBUL
  z ^ (z >> 31)
}

///|
/// Deterministic Xoshiro256** PRNG — bit-identical to `sdk-rust::Xoshiro256StarStar`.
pub struct Xoshiro256StarStar {
  mut s0 : UInt64
  mut s1 : UInt64
  mut s2 : UInt64
  mut s3 : UInt64
}

///|
fn rotl64(x : UInt64, k : Int32) -> UInt64 {
  (x << k) | (x >> (64 - k))
}

///|
/// Seeds Xoshiro256** deterministically via SplitMix64.
pub fn Xoshiro256StarStar::from_seed(seed : UInt64) -> Xoshiro256StarStar {
  let sm = SplitMix64::new(seed)
  let s0 = sm.next_u64()
  let s1 = sm.next_u64()
  let s2 = sm.next_u64()
  let s3 = sm.next_u64()
  { s0, s1, s2, s3, }
}

///|
/// Advances Xoshiro256** and returns the next deterministic UInt64.
pub fn Xoshiro256StarStar::next_u64(self : Xoshiro256StarStar) -> UInt64 {
  let result = rotl64(self.s1 * 5UL, 7) * 9UL
  let t = self.s1 << 17

  self.s2 = self.s2 ^ self.s0
  self.s3 = self.s3 ^ self.s1
  self.s1 = self.s1 ^ self.s2
  self.s0 = self.s0 ^ self.s3

  self.s2 = self.s2 ^ t
  self.s3 = rotl64(self.s3, 45)
  result
}
