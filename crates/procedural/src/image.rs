//! Raw pixel buffer plus the memory-corruption pass, the one effect every
//! texture goes through.

use crate::noise::{hash64, value_noise};

#[derive(Clone, PartialEq, Eq)]
pub struct PixelImage {
    pub width: u32,
    pub height: u32,
    /// RGBA8, row-major.
    pub pixels: Vec<[u8; 4]>,
}

impl std::fmt::Debug for PixelImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PixelImage({}x{})", self.width, self.height)
    }
}

impl PixelImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0, 255]; (width * height) as usize],
        }
    }

    pub fn square(size: u32) -> Self {
        Self::new(size, size)
    }

    /// Fully transparent buffer, for sprites that have a silhouette.
    pub fn new_transparent(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0, 0]; (width * height) as usize],
        }
    }

    /// Wrapping write, so generators can blend past the edges and still tile.
    pub fn set(&mut self, x: i32, y: i32, rgb: [u8; 3]) {
        self.set_rgba(x, y, [rgb[0], rgb[1], rgb[2], 255]);
    }

    /// Wrapping write including alpha. Vegetation and silhouettes need holes.
    pub fn set_rgba(&mut self, x: i32, y: i32, px: [u8; 4]) {
        let (w, h) = (self.width as i32, self.height as i32);
        let x = x.rem_euclid(w) as usize;
        let y = y.rem_euclid(h) as usize;
        self.pixels[y * self.width as usize + x] = px;
    }

    /// 1px line, used to draw stalks, leaves and limbs.
    pub fn line(&mut self, from: (i32, i32), to: (i32, i32), rgb: [u8; 3]) {
        let (dx, dy) = ((to.0 - from.0).abs(), -(to.1 - from.1).abs());
        let (sx, sy) = (
            if from.0 < to.0 { 1 } else { -1 },
            if from.1 < to.1 { 1 } else { -1 },
        );
        let (mut x, mut y, mut err) = (from.0, from.1, dx + dy);
        loop {
            self.set(x, y, rgb);
            if x == to.0 && y == to.1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        let (w, h) = (self.width as i32, self.height as i32);
        let x = x.rem_euclid(w) as usize;
        let y = y.rem_euclid(h) as usize;
        self.pixels[y * self.width as usize + x]
    }

    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        self.pixels.iter().flatten().copied().collect()
    }
}

/// Displace, split and decay an image by `amount` (0 = untouched memory,
/// 1 = collapsed). Deterministic for a given seed.
pub fn corrupt(img: &mut PixelImage, amount: f32, seed: u64) {
    let a = amount.clamp(0.0, 1.0);
    if a <= 0.001 {
        return;
    }

    let (w, h) = (img.width, img.height);
    let src = img.clone();
    let split = (a * a * w as f32 * 0.05) as i32;

    for y in 0..h as i32 {
        // Coarse horizontal shear, one offset per 4-pixel row band.
        let shear_noise = value_noise(0.0, (y / 4) as f32, seed ^ 0x51ed, 1, (h / 4).max(1));
        let shear = ((shear_noise - 0.5) * 2.0 * a * a * w as f32 * 0.10) as i32;

        for x in 0..w as i32 {
            let sx = x - shear;
            let alpha = src.get(sx, y)[3];
            let r = src.get(sx + split, y)[0];
            let g = src.get(sx, y)[1];
            let b = src.get(sx - split, y)[2];
            let mut c = [r, g, b];

            // Memory bleed: whole 4x4 blocks take colour from elsewhere.
            if a > 0.45 {
                let bx = x / 4;
                let by = y / 4;
                if hash64(seed ^ 0x817e ^ (bx as u64) << 20 ^ by as u64) % 100 < (a * 8.0) as u64 {
                    let far_y = (hash64(seed ^ bx as u64 ^ by as u64) % h as u64) as i32;
                    c = src.get(x, far_y)[..3].try_into().unwrap();
                }
            }

            // Dead and inverted pixels.
            let hpx = hash64(seed ^ 0xdead ^ (x as u64) << 32 ^ y as u64);
            if hpx % 1000 < (a * a * 8.0) as u64 {
                c = if hpx.is_multiple_of(4) {
                    [255, 240, 255]
                } else {
                    [0, 0, 0]
                };
            }

            // Drain saturation, drift violet: memory losing its colour.
            let luma = 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32;
            let mix = a * 0.55;
            let mut out = [
                c[0] as f32 * (1.0 - mix) + luma * mix * 0.9,
                c[1] as f32 * (1.0 - mix) + luma * mix,
                c[2] as f32 * (1.0 - mix) + (luma * 0.8 + 24.0) * mix,
            ];

            // Scanlines, then posterise as the structure falls apart.
            if y % 2 == 0 {
                for ch in &mut out {
                    *ch *= 1.0 - 0.18 * a;
                }
            }
            if a > 0.5 {
                let step = 1.0 + a * 5.0;
                for ch in &mut out {
                    *ch = (*ch / step).floor() * step;
                }
            }

            let px = [
                out[0].clamp(0.0, 255.0) as u8,
                out[1].clamp(0.0, 255.0) as u8,
                out[2].clamp(0.0, 255.0) as u8,
                alpha,
            ];
            img.pixels[(y as u32 * w + x as u32) as usize] = px;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checker(size: u32) -> PixelImage {
        let mut img = PixelImage::square(size);
        for y in 0..size as i32 {
            for x in 0..size as i32 {
                let v = if (x / 2 + y / 2) % 2 == 0 { 200 } else { 40 };
                img.set(x, y, [v, v, v]);
            }
        }
        img
    }

    #[test]
    fn clean_at_zero() {
        let mut img = checker(32);
        let before = img.clone();
        corrupt(&mut img, 0.0, 1);
        assert_eq!(img, before);
    }

    #[test]
    fn survives_full_collapse() {
        let mut img = checker(64);
        corrupt(&mut img, 1.0, 42);
        assert_eq!(img.width, 64);
        assert_eq!(img.pixels.len(), 64 * 64);
        assert!(
            img.pixels.iter().all(|p| p[3] == 255),
            "alpha must stay opaque"
        );
    }

    #[test]
    fn deterministic_per_seed() {
        let (mut a, mut b, mut c) = (checker(32), checker(32), checker(32));
        corrupt(&mut a, 0.7, 9);
        corrupt(&mut b, 0.7, 9);
        corrupt(&mut c, 0.7, 10);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn corruption_keeps_transparency() {
        let mut img = PixelImage::new_transparent(32, 32);
        for y in 0..16 {
            for x in 0..32 {
                img.set(x, y, [200, 120, 60]);
            }
        }
        corrupt(&mut img, 1.0, 5);
        assert_eq!(img.get(1, 28)[3], 0, "empty texels must stay empty");
        assert!(img.pixels.iter().any(|p| p[3] == 255));
    }

    #[test]
    fn wraps_writes() {
        let mut img = PixelImage::square(4);
        img.set(-1, -1, [1, 2, 3]);
        assert_eq!(img.get(3, 3), [1, 2, 3, 255]);
    }
}
