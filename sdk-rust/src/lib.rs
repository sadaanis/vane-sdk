//! Project Vane Rust Guest SDK (MIT / Apache-2.0).
//!
//! Provides deterministic `SplitMix64` / `Xoshiro256**` PRNG streams, cross-platform
//! deterministic 3D gradient & Worley noise (bit-identical with `sdk-moonbit`), and a
//! zero-allocation-friendly little-endian command buffer builder for `vane:game@0.1.0`.

pub mod cmd_buffer;
pub mod noise;
pub mod prng;

pub use cmd_buffer::{CommandBufferBuilder, TransformEntry};
pub use noise::{gradient_noise_3d, worley_noise_3d};
pub use prng::{SplitMix64, Xoshiro256StarStar};
