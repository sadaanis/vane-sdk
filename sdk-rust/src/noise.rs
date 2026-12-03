//! Deterministic cross-platform 3D gradient and Worley cellular noise using pure integer
//! hashing and IEEE-754 arithmetic (bit-identical between `sdk-rust` and `sdk-moonbit`).

/// Deterministic integer coordinate hash mixing `(seed, x, y, z)`.
#[inline]
#[allow(clippy::cast_sign_loss)]
pub const fn hash_coord_3d(seed: u64, x: i32, y: i32, z: i32) -> u64 {
    let mut h = seed
        ^ (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (z as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

#[inline]
fn grad_dot(hash: u64, dx: f64, dy: f64, dz: f64) -> f64 {
    // 12 canonical edge gradients of a cube (identical to Ken Perlin's improved table).
    match hash & 15 {
        0 => dx + dy,
        1 => -dx + dy,
        2 => dx - dy,
        3 => -dx - dy,
        4 => dx + dz,
        5 => -dx + dz,
        6 => dx - dz,
        7 => -dx - dz,
        8 | 12 => dy + dz,
        9 | 13 => -dy + dz,
        10 | 14 => dy - dz,
        _ => -dy - dz,
    }
}

/// Evaluates deterministic 3D gradient lattice noise in approximately `[-1.0, 1.0]`.
#[allow(clippy::cast_possible_truncation)]
pub fn gradient_noise_3d(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;

    let xf = x - f64::from(xi);
    let yf = y - f64::from(yi);
    let zf = z - f64::from(zi);

    let tx = fade(xf);
    let ty = fade(yf);
    let tz = fade(zf);

    let c000 = grad_dot(hash_coord_3d(seed, xi, yi, zi), xf, yf, zf);
    let c100 = grad_dot(hash_coord_3d(seed, xi + 1, yi, zi), xf - 1.0, yf, zf);
    let c010 = grad_dot(hash_coord_3d(seed, xi, yi + 1, zi), xf, yf - 1.0, zf);
    let c110 = grad_dot(
        hash_coord_3d(seed, xi + 1, yi + 1, zi),
        xf - 1.0,
        yf - 1.0,
        zf,
    );
    let c001 = grad_dot(hash_coord_3d(seed, xi, yi, zi + 1), xf, yf, zf - 1.0);
    let c101 = grad_dot(
        hash_coord_3d(seed, xi + 1, yi, zi + 1),
        xf - 1.0,
        yf,
        zf - 1.0,
    );
    let c011 = grad_dot(
        hash_coord_3d(seed, xi, yi + 1, zi + 1),
        xf,
        yf - 1.0,
        zf - 1.0,
    );
    let c111 = grad_dot(
        hash_coord_3d(seed, xi + 1, yi + 1, zi + 1),
        xf - 1.0,
        yf - 1.0,
        zf - 1.0,
    );

    let x00 = lerp(c000, c100, tx);
    let x10 = lerp(c010, c110, tx);
    let x01 = lerp(c001, c101, tx);
    let x11 = lerp(c011, c111, tx);

    let y0 = lerp(x00, x10, ty);
    let y1 = lerp(x01, x11, ty);

    lerp(y0, y1, tz)
}

/// Evaluates deterministic 3D Worley (Voronoi F1 squared distance) cellular noise in `[0.0, 3.0]`.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub fn worley_noise_3d(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;

    let mut min_dist_sq = 1e9_f64;
    let inv_20 = 1.0 / 1_048_576.0_f64;

    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let cx = xi + dx;
                let cy = yi + dy;
                let cz = zi + dz;
                let h = hash_coord_3d(seed, cx, cy, cz);
                let fx = f64::from(cx) + ((h & 0xF_FFFF) as f64) * inv_20;
                let fy = f64::from(cy) + (((h >> 20) & 0xF_FFFF) as f64) * inv_20;
                let fz = f64::from(cz) + (((h >> 40) & 0xF_FFFF) as f64) * inv_20;

                let ddx = fx - x;
                let ddy = fy - y;
                let ddz = fz - z;
                let dist_sq = ddx * ddx + ddy * ddy + ddz * ddz;
                if dist_sq < min_dist_sq {
                    min_dist_sq = dist_sq;
                }
            }
        }
    }
    min_dist_sq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_bounded_and_deterministic() {
        let g1 = gradient_noise_3d(1337, 1.25, -2.5, 4.75);
        let g2 = gradient_noise_3d(1337, 1.25, -2.5, 4.75);
        assert_eq!(g1.to_bits(), g2.to_bits());
        assert!((-1.5..=1.5).contains(&g1));

        let w1 = worley_noise_3d(1337, 1.25, -2.5, 4.75);
        let w2 = worley_noise_3d(1337, 1.25, -2.5, 4.75);
        assert_eq!(w1.to_bits(), w2.to_bits());
        assert!((0.0..=3.0).contains(&w1));
    }
}
