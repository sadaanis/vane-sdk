//! Guest-side little-endian 4-byte-aligned command buffer builder matching `vane-protocol`.

/// Single entity transform payload packed into `OP_SET_TRANSFORMS` (`0x0001`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformEntry {
    /// Target entity ID.
    pub entity_id: u64,
    /// Local position `(x, y, z)`.
    pub pos: [f32; 3],
    /// Unit quaternion `(x, y, z, w)`.
    pub rot: [f32; 4],
    /// Non-uniform scale `(x, y, z)`.
    pub scale: [f32; 3],
}

/// Zero-dependency guest builder producing flat command buffers for `submit-command-buffer`.
#[derive(Debug, Default)]
pub struct CommandBufferBuilder {
    buf: Vec<u8>,
}

impl CommandBufferBuilder {
    /// Creates a builder with pre-allocated byte capacity.
    pub fn with_capacity(bytes: usize) -> Self {
        Self {
            buf: Vec::with_capacity(bytes),
        }
    }

    /// Appends a batch of entity transforms (`<= 4096` per flush).
    pub fn push_transforms(&mut self, entries: &[TransformEntry]) {
        let payload_len = u32::try_from(entries.len() * 48).unwrap_or(0);
        self.write_header(0x0001, 0, payload_len);
        self.buf.reserve(payload_len as usize);
        for e in entries {
            self.buf.extend_from_slice(&e.entity_id.to_le_bytes());
            for f in e.pos {
                self.buf.extend_from_slice(&f.to_le_bytes());
            }
            for f in e.rot {
                self.buf.extend_from_slice(&f.to_le_bytes());
            }
            for f in e.scale {
                self.buf.extend_from_slice(&f.to_le_bytes());
            }
        }
    }

    /// Appends a UI Z-order mutation (`0x0005`).
    pub fn push_ui_z_order(&mut self, node_id: u32, z_order: i32) {
        self.write_header(0x0005, 0, 8);
        self.buf.extend_from_slice(&node_id.to_le_bytes());
        self.buf.extend_from_slice(&z_order.to_le_bytes());
    }

    /// Consumes the builder and returns the packed command buffer bytes.
    pub fn finish(self) -> Vec<u8> {
        self.buf
    }

    fn write_header(&mut self, opcode: u16, flags: u16, payload_len: u32) {
        self.buf.extend_from_slice(&opcode.to_le_bytes());
        self.buf.extend_from_slice(&flags.to_le_bytes());
        self.buf.extend_from_slice(&payload_len.to_le_bytes());
    }
}
