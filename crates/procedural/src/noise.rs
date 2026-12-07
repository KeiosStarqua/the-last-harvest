//! Deterministic randomness. No external crates: the whole engine must be
//! reproducible from a `u64` seed on any platform.

/// SplitMix64 finaliser. Stable, fast, good avalanche.
#[inline]
pub const fn hash64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[inline]
fn hash2(x: i64, y: i64, seed: u64) -> u64 {
    hash64(
        (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
            ^ seed,
    )
}

/// Small per-thread state, seeded from the generation seed.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    #[inline]
    pub const fn new(seed: u64) -> Self {
        Self(hash64(seed ^ 0x5dec_5eed_0f1e_1d00))
    }

    /// Uniform in `[0, 1)`.
    #[inline]
    pub fn f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (hash64(self.0) >> 40) as f32 / (1u32 << 24) as f32
    }

    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }

    /// Uniform in `[0, n)`.
    #[inline]
    pub fn below(&mut self, n: u32) -> u32 {
        (self.f32() * n as f32) as u32 % n.max(1)
    }
}

#[inline]
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Value noise on a lattice that wraps every `period_x` x `period_y` cells,
/// so textures built from it tile seamlessly.
pub fn value_noise(x: f32, y: f32, seed: u64, period_x: u32, period_y: u32) -> f32 {
    let px = i64::from(period_x.max(1));
    let py = i64::from(period_y.max(1));
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = smooth(x - x0);
    let fy = smooth(y - y0);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let (xa, xb) = (x0.rem_euclid(px), (x0 + 1).rem_euclid(px));
    let (ya, yb) = (y0.rem_euclid(py), (y0 + 1).rem_euclid(py));

    let at = |xi: i64, yi: i64| (hash2(xi, yi, seed) >> 40) as f32 / (1u32 << 24) as f32;
    let bottom = lerp(at(xa, ya), at(xb, ya), fx);
    let top = lerp(at(xa, yb), at(xb, yb), fx);
    lerp(bottom, top, fy)
}

/// Multi-octave value noise. Frequencies double per octave, so the wrap period
/// doubles with them and tiling is preserved.
pub fn fbm(x: f32, y: f32, seed: u64, octaves: u32, period_x: u32, period_y: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let (mut fx, mut fy) = (x, y);
    let (mut px, mut py) = (period_x, period_y);
    for o in 0..octaves {
        sum += amp * value_noise(fx, fy, seed.wrapping_add(o as u64 * 7919), px, py);
        norm += amp;
        amp *= 0.5;
        fx *= 2.0;
        fy *= 2.0;
        px *= 2;
        py *= 2;
    }
    sum / norm
}

/// `|2v-1|` style ridge, useful for cracks and fracture lines.
pub fn ridge(v: f32) -> f32 {
    1.0 - (2.0 * v - 1.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_wraps_at_period() {
        for &(x, y) in &[(0.3f32, 1.7f32), (5.9, 2.1), (13.25, 0.05)] {
            let a = value_noise(x, y, 7, 16, 16);
            let b = value_noise(x + 16.0, y, 7, 16, 16);
            let c = value_noise(x, y + 16.0, 7, 16, 16);
            assert!((a - b).abs() < 1e-5, "{a} vs {b}");
            assert!((a - c).abs() < 1e-5, "{a} vs {c}");
        }
    }

    #[test]
    fn noise_is_in_unit_range_and_varies() {
        let mut min = f32::MAX;
        let mut max = f32::MIN;
        for i in 0..1000 {
            let v = fbm(i as f32 * 0.37, i as f32 * 0.11, 42, 4, 8, 8);
            min = min.min(v);
            max = max.max(v);
        }
        assert!(min >= 0.0 && max <= 1.0, "{min}..{max}");
        assert!(max - min > 0.2, "noise is too flat: {min}..{max}");
    }
}
