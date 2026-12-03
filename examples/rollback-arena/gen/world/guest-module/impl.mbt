//! Deterministic MoonBit gameplay component for Exit Gate 4.1 (`vane:game@0.1.0` `guest-module`).
//!
//! Tracks per-entity rollback-critical gameplay state (world seed, deterministic SplitMix64 PRNG
//! state, tick counter, boost capacitor, shield energy) in pure MoonBit, serializing an exact
//! 24-byte little-endian state snapshot per entity for zero-desync rollback replay.

priv struct EntityGameplayState {
  mut prng : UInt64
  mut last_tick : UInt
  mut capacitor : UInt
  mut shield : UInt
}

let world_seed_ref : Ref[UInt64] = { val: 0UL }
let entity_states : Map[UInt64, EntityGameplayState] = Map::new()

fn splitmix64_next(x : UInt64) -> UInt64 {
  let z0 = x + 0x9E3779B97F4A7C15UL
  let z1 = (z0 ^ (z0 >> 30)) * 0xBF58476D1CE4E5B9UL
  let z2 = (z1 ^ (z1 >> 27)) * 0x94D049BB133111EBUL
  z2 ^ (z2 >> 31)
}

fn ensure_entity(entity : UInt64) -> EntityGameplayState {
  match entity_states.get(entity) {
    Some(st) => st
    None => {
      let seeded = splitmix64_next(world_seed_ref.val ^ entity)
      let st : EntityGameplayState = {
        prng: seeded,
        last_tick: 0U,
        capacitor: 1000U,
        shield: 1000U,
      }
      entity_states.set(entity, st)
      st
    }
  }
}

fn write_u64_le(buf : FixedArray[Byte], off : Int, v : UInt64) -> Unit {
  for i = 0; i < 8; i = i + 1 {
    buf[off + i] = ((v >> (i * 8)) & 0xFFUL).to_byte()
  }
}

fn read_u64_le(buf : FixedArray[Byte], off : Int) -> UInt64 {
  let mut acc = 0UL
  for i = 0; i < 8; i = i + 1 {
    acc = acc | (buf[off + i].to_uint64() << (i * 8))
  }
  acc
}

fn write_u32_le(buf : FixedArray[Byte], off : Int, v : UInt) -> Unit {
  for i = 0; i < 4; i = i + 1 {
    buf[off + i] = ((v >> (i * 8)) & 0xFFU).to_byte()
  }
}

fn read_u32_le(buf : FixedArray[Byte], off : Int) -> UInt {
  let mut acc = 0U
  for i = 0; i < 4; i = i + 1 {
    acc = acc | (buf[off + i].to_uint() << (i * 8))
  }
  acc
}

///|
pub fn init_(world_seed : UInt64) -> Unit {
  world_seed_ref.val = world_seed
  entity_states.clear()
  // Pre-seed player entities 100 and 101 deterministically from world_seed.
  let _ = ensure_entity(100UL)
  let _ = ensure_entity(101UL)
}

///|
pub fn tick(tick_index : UInt, _dt_secs : Float) -> Unit {
  let ids : FixedArray[UInt64] = [100UL, 101UL]
  for i = 0; i < ids.length(); i = i + 1 {
    let st = ensure_entity(ids[i])
    st.prng = splitmix64_next(st.prng ^ tick_index.to_uint64())
    st.last_tick = tick_index
    // Deterministic boost capacitor oscillation + shield regen.
    let delta = (st.prng & 7UL).to_uint()
    st.capacitor = (st.capacitor + 3U + delta) % 1000U
    st.shield = if st.shield < 1000U { st.shield + 1U } else { 1000U }
  }
}

///|
pub fn save_rollback_state(entity : UInt64) -> FixedArray[Byte] {
  let st = ensure_entity(entity)
  let out = FixedArray::make(24, b'\x00')
  write_u64_le(out, 0, world_seed_ref.val)
  write_u64_le(out, 8, st.prng)
  write_u32_le(out, 16, st.last_tick)
  write_u32_le(out, 20, (st.capacitor << 16) | (st.shield & 0xFFFFU))
  out
}

///|
pub fn load_rollback_state(entity : UInt64, bytes : FixedArray[Byte]) -> Unit {
  if bytes.length() < 24 {
    return
  }
  world_seed_ref.val = read_u64_le(bytes, 0)
  let st = ensure_entity(entity)
  st.prng = read_u64_le(bytes, 8)
  st.last_tick = read_u32_le(bytes, 16)
  let packed = read_u32_le(bytes, 20)
  st.capacitor = packed >> 16
  st.shield = packed & 0xFFFFU
}
