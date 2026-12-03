///|
/// Deterministic 3D gradient and Worley cellular noise — bit-identical to `sdk-rust`.
pub fn hash_coord_3d(seed : UInt64, x : Int32, y : Int32, z : Int32) -> UInt64 {
  let mut h = seed ^
    (x.to_int64().reinterpret_as_uint64() * 0x9E37_79B9_7F4A_7C15UL) ^
    (y.to_int64().reinterpret_as_uint64() * 0xBF58_476D_1CE4_E5B9UL) ^
    (z.to_int64().reinterpret_as_uint64() * 0x94D0_49BB_1331_11EBUL)
  h = (h ^ (h >> 30)) * 0xBF58_476D_1CE4_E5B9UL
  h = (h ^ (h >> 27)) * 0x94D0_49BB_1331_11EBUL
  h ^ (h >> 31)
}

///|
fn fade(t : Double) -> Double {
  t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

///|
fn lerp(a : Double, b : Double, t : Double) -> Double {
  a + t * (b - a)
}

///|
fn grad_dot(hash : UInt64, dx : Double, dy : Double, dz : Double) -> Double {
  match (hash & 15UL).to_int() {
    0 => dx + dy
    1 => -dx + dy
    2 => dx - dy
    3 => -dx - dy
    4 => dx + dz
    5 => -dx + dz
    6 => dx - dz
    7 => -dx - dz
    8 | 12 => dy + dz
    9 | 13 => -dy + dz
    10 | 14 => dy - dz
    _ => -dy - dz
  }
}

///|
/// Evaluates deterministic 3D gradient lattice noise in approximately `[-1.0, 1.0]`.
pub fn gradient_noise_3d(
  seed : UInt64,
  x : Double,
  y : Double,
  z : Double,
) -> Double {
  let xi = x.floor().to_int()
  let yi = y.floor().to_int()
  let zi = z.floor().to_int()

  let xf = x - xi.to_double()
  let yf = y - yi.to_double()
  let zf = z - zi.to_double()

  let u = fade(xf)
  let v = fade(yf)
  let w = fade(zf)

  let c000 = grad_dot(hash_coord_3d(seed, xi, yi, zi), xf, yf, zf)
  let c100 = grad_dot(hash_coord_3d(seed, xi + 1, yi, zi), xf - 1.0, yf, zf)
  let c010 = grad_dot(hash_coord_3d(seed, xi, yi + 1, zi), xf, yf - 1.0, zf)
  let c110 = grad_dot(
    hash_coord_3d(seed, xi + 1, yi + 1, zi),
    xf - 1.0,
    yf - 1.0,
    zf,
  )
  let c001 = grad_dot(hash_coord_3d(seed, xi, yi, zi + 1), xf, yf, zf - 1.0)
  let c101 = grad_dot(
    hash_coord_3d(seed, xi + 1, yi, zi + 1),
    xf - 1.0,
    yf,
    zf - 1.0,
  )
  let c011 = grad_dot(
    hash_coord_3d(seed, xi, yi + 1, zi + 1),
    xf,
    yf - 1.0,
    zf - 1.0,
  )
  let c111 = grad_dot(
    hash_coord_3d(seed, xi + 1, yi + 1, zi + 1),
    xf - 1.0,
    yf - 1.0,
    zf - 1.0,
  )

  let x00 = lerp(c000, c100, u)
  let x10 = lerp(c010, c110, u)
  let x01 = lerp(c001, c101, u)
  let x11 = lerp(c011, c111, u)

  let y0 = lerp(x00, x10, v)
  let y1 = lerp(x01, x11, v)

  lerp(y0, y1, w)
}

///|
/// Evaluates deterministic 3D Worley (Voronoi F1 squared distance) cellular noise in `[0.0, 3.0]`.
pub fn worley_noise_3d(
  seed : UInt64,
  x : Double,
  y : Double,
  z : Double,
) -> Double {
  let xi = x.floor().to_int()
  let yi = y.floor().to_int()
  let zi = z.floor().to_int()

  let mut min_dist_sq = 1.0e9
  let inv_20 = 1.0 / 1048576.0

  for dz = -1; dz <= 1; dz = dz + 1 {
    for dy = -1; dy <= 1; dy = dy + 1 {
      for dx = -1; dx <= 1; dx = dx + 1 {
        let cx = xi + dx
        let cy = yi + dy
        let cz = zi + dz
        let h = hash_coord_3d(seed, cx, cy, cz)
        let fx = cx.to_double() + (h & 0xF_FFFFUL).to_double() * inv_20
        let fy = cy.to_double() + ((h >> 20) & 0xF_FFFFUL).to_double() * inv_20
        let fz = cz.to_double() + ((h >> 40) & 0xF_FFFFUL).to_double() * inv_20

        let ddx = fx - x
        let ddy = fy - y
        let ddz = fz - z
        let dist_sq = ddx * ddx + ddy * ddy + ddz * ddz
        if dist_sq < min_dist_sq {
          min_dist_sq = dist_sq
        }
      }
    }
  }
  min_dist_sq
}
