//! Project Vane Starter Kit — Starter Sandbox (`vane:game@0.1.0` Component Model guest).
//!
//! Pure deterministic MoonBit starter world supporting solo `F5` and `Ctrl+F5` 2-client lab
//! verification with compact 24-byte per-entity rollback serialization.

priv struct SandboxEntity {
  mut prng : UInt64
  mut last_tick : UInt
  mut pos_mm : Int
  mut yaw_mrad : Int
}

let seed_ref : Ref[UInt64] = { val: 0UL }
let entities : Map[UInt64, SandboxEntity] = Map::from_array([])

fn splitmix64_next(x : UInt64) -> UInt64 {
  let z0 = x + 0x9E3779B97F4A7C15UL
  let z1 = (z0 ^ (z0 >> 30)) * 0xBF58476D1CE4E5B9UL
  let z2 = (z1 ^ (z1 >> 27)) * 0x94D049BB133111EBUL
  z2 ^ (z2 >> 31)
}

fn ensure_entity(id : UInt64) -> SandboxEntity {
  match entities.get(id) {
    Some(e) => e
    None => {
      let s = splitmix64_next(seed_ref.val ^ id)
      let e : SandboxEntity = {
        prng: s,
        last_tick: 0U,
        pos_mm: (id.to_int() & 0xFF) * 1000,
        yaw_mrad: 0,
      }
      entities.set(id, e)
      e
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
  seed_ref.val = world_seed
  entities.clear()
  let _ = ensure_entity(1UL)
  let _ = ensure_entity(2UL)
}

///|
pub fn tick(tick_index : UInt, _dt_secs : Float) -> Unit {
  let ids : FixedArray[UInt64] = [1UL, 2UL]
  for i = 0; i < ids.length(); i = i + 1 {
    let e = ensure_entity(ids[i])
    e.prng = splitmix64_next(e.prng ^ tick_index.to_uint64())
    e.last_tick = tick_index
    e.pos_mm = e.pos_mm + 25 + (e.prng & 15UL).to_int()
    e.yaw_mrad = (e.yaw_mrad + 12) % 6283
  }
}

///|
pub fn save_rollback_state(entity : UInt64) -> FixedArray[Byte] {
  let e = ensure_entity(entity)
  let out = FixedArray::make(24, b'\x00')
  write_u64_le(out, 0, seed_ref.val)
  write_u64_le(out, 8, e.prng)
  write_u32_le(out, 16, e.last_tick)
  write_u32_le(out, 20, e.pos_mm.reinterpret_as_uint())
  out
}

///|
pub fn load_rollback_state(entity : UInt64, bytes : FixedArray[Byte]) -> Unit {
  if bytes.length() < 24 {
    return
  }
  seed_ref.val = read_u64_le(bytes, 0)
  let e = ensure_entity(entity)
  e.prng = read_u64_le(bytes, 8)
  e.last_tick = read_u32_le(bytes, 16)
  e.pos_mm = read_u32_le(bytes, 20).reinterpret_as_int()
}
