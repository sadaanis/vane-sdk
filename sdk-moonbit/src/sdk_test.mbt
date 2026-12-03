test "prng_bit_identical_with_rust" {
  let sm = @sdk.SplitMix64::new(0x0000_0000_DEAD_BEEFUL)
  assert_eq(sm.next_u64(), 0x4ADF_B90F_68C9_EB9BUL)
  assert_eq(sm.next_u64(), 0xDE58_6A31_41A1_0922UL)

  let rng = @sdk.Xoshiro256StarStar::from_seed(42UL)
  assert_eq(rng.next_u64(), 0x1578_0B2E_0C2E_C716UL)
  assert_eq(rng.next_u64(), 0x6104_D986_6D11_3A7EUL)
}

test "noise_deterministic_bounds" {
  let g1 = @sdk.gradient_noise_3d(1337UL, 1.25, -2.5, 4.75)
  let g2 = @sdk.gradient_noise_3d(1337UL, 1.25, -2.5, 4.75)
  assert_eq(g1.reinterpret_as_uint64(), g2.reinterpret_as_uint64())
  assert_true(g1 >= -1.5 && g1 <= 1.5)

  let w1 = @sdk.worley_noise_3d(1337UL, 1.25, -2.5, 4.75)
  let w2 = @sdk.worley_noise_3d(1337UL, 1.25, -2.5, 4.75)
  assert_eq(w1.reinterpret_as_uint64(), w2.reinterpret_as_uint64())
  assert_true(w1 >= 0.0 && w1 <= 3.0)
}

test "command_buffer_encoding" {
  let cb = @sdk.CommandBufferBuilder::new()
  cb.push_transform(1UL, 1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0)
  cb.push_ui_z_order(7U, 999999)
  // 8+48 + 8+8 = 72 bytes
  assert_eq(cb.to_bytes().length(), 72)
}
