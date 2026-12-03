///|
/// Little-endian 4-byte-aligned command buffer builder for `vane:game@0.1.0`.
pub struct CommandBufferBuilder {
  buf : Array[Byte]
}

///|
pub fn CommandBufferBuilder::new() -> CommandBufferBuilder {
  { buf: [], }
}

///|
fn push_u16_le(buf : Array[Byte], v : UInt32) -> Unit {
  buf.push((v & 0xFFU).to_byte())
  buf.push(((v >> 8) & 0xFFU).to_byte())
}

///|
fn push_u32_le(buf : Array[Byte], v : UInt32) -> Unit {
  buf.push((v & 0xFFU).to_byte())
  buf.push(((v >> 8) & 0xFFU).to_byte())
  buf.push(((v >> 16) & 0xFFU).to_byte())
  buf.push(((v >> 24) & 0xFFU).to_byte())
}

///|
fn push_u64_le(buf : Array[Byte], v : UInt64) -> Unit {
  for i = 0; i < 8; i = i + 1 {
    buf.push(((v >> (i * 8)) & 0xFFUL).to_byte())
  }
}

///|
fn push_f32_le(buf : Array[Byte], v : Float) -> Unit {
  push_u32_le(buf, v.reinterpret_as_uint())
}

///|
/// Appends a single-entity transform batch (`0x0001`).
pub fn CommandBufferBuilder::push_transform(
  self : CommandBufferBuilder,
  entity_id : UInt64,
  px : Float,
  py : Float,
  pz : Float,
  rx : Float,
  ry : Float,
  rz : Float,
  rw : Float,
  sx : Float,
  sy : Float,
  sz : Float,
) -> Unit {
  push_u16_le(self.buf, 0x0001U)
  push_u16_le(self.buf, 0U)
  push_u32_le(self.buf, 48U)
  push_u64_le(self.buf, entity_id)
  push_f32_le(self.buf, px)
  push_f32_le(self.buf, py)
  push_f32_le(self.buf, pz)
  push_f32_le(self.buf, rx)
  push_f32_le(self.buf, ry)
  push_f32_le(self.buf, rz)
  push_f32_le(self.buf, rw)
  push_f32_le(self.buf, sx)
  push_f32_le(self.buf, sy)
  push_f32_le(self.buf, sz)
}

///|
/// Appends a sandboxed UI Z-order command (`0x0005`).
pub fn CommandBufferBuilder::push_ui_z_order(
  self : CommandBufferBuilder,
  node_id : UInt32,
  z_order : Int32,
) -> Unit {
  push_u16_le(self.buf, 0x0005U)
  push_u16_le(self.buf, 0U)
  push_u32_le(self.buf, 8U)
  push_u32_le(self.buf, node_id)
  push_u32_le(self.buf, z_order.reinterpret_as_uint())
}

///|
/// Returns the packed command buffer bytes.
pub fn CommandBufferBuilder::to_bytes(self : CommandBufferBuilder) -> Bytes {
  Bytes::from_array(self.buf)
}
