//! Texture generators. Everything is built from seeded noise, colour ramps and
//! integer pixel sizes, so one seed reproduces the exact same tiles anywhere.

use crate::image::{PixelImage, corrupt};
use crate::noise::{Rng, fbm, hash64, ridge, value_noise};
use crate::palette::{self, CORN, Palette};

/// Memory and world state handed to every generator.
#[derive(Clone, Copy, Debug)]
pub struct GenerationContext {
    /// 0.0 = intact memory, 1.0 = collapse.
    pub corruption: f32,
    /// How old the remembered thing is; older fades to sepia.
    pub memory_age: f32,
    /// 0.0 = deep night, 1.0 = full day.
    pub time_of_day: f32,
    /// Edge length in pixels of the generated square.
    pub resolution: u32,
}

impl Default for GenerationContext {
    fn default() -> Self {
        Self {
            corruption: 0.0,
            memory_age: 0.0,
            time_of_day: 1.0,
            resolution: 32,
        }
    }
}

impl GenerationContext {
    /// Same world, different corruption. The chapter system uses this.
    pub fn with_corruption(mut self, corruption: f32) -> Self {
        self.corruption = corruption;
        self
    }
}

pub trait AssetGenerator {
    type Output;

    fn generate(&self, seed: u64, context: &GenerationContext) -> Self::Output;
}

/// What a generator can be asked for by name — used by the asset lab and by
/// material lookup in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextureKind {
    Wood,
    Grass,
    Dirt,
    Stone,
    Rift,
    /// A corn stalk on transparency, bottom-aligned.
    Corn,
    /// The Harvester: a tall silhouette on transparency.
    Harvester,
    /// The family photograph: the only tile that loses its people to memory.
    Photo,
}

impl TextureKind {
    pub const ALL: [Self; 8] = [
        Self::Wood,
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::Rift,
        Self::Corn,
        Self::Harvester,
        Self::Photo,
    ];

    /// Tileable, square materials — the ones the contact sheet shows.
    pub const SQUARE: [Self; 6] = [
        Self::Wood,
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::Rift,
        Self::Photo,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wood => "wood",
            Self::Grass => "grass",
            Self::Dirt => "dirt",
            Self::Stone => "stone",
            Self::Rift => "rift",
            Self::Corn => "corn",
            Self::Harvester => "harvester",
            Self::Photo => "photo",
        }
    }

    /// Sprites are two units tall so a stalk reads at a distance.
    pub fn dimensions(self, resolution: u32) -> (u32, u32) {
        match self {
            Self::Corn | Self::Harvester => (resolution, resolution * 2),
            _ => (resolution, resolution),
        }
    }

    pub fn generate(self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        match self {
            Self::Wood => WoodGenerator.generate(seed, ctx),
            Self::Grass => TerrainGenerator(Terrain::Grass).generate(seed, ctx),
            Self::Dirt => TerrainGenerator(Terrain::Dirt).generate(seed, ctx),
            Self::Stone => TerrainGenerator(Terrain::Stone).generate(seed, ctx),
            Self::Rift => RiftGenerator.generate(seed, ctx),
            Self::Corn => CornGenerator.generate(seed, ctx),
            Self::Harvester => HarvesterGenerator.generate(seed, ctx),
            Self::Photo => PhotoGenerator.generate(seed, ctx),
        }
    }
}

/// Paint a whole texture by mapping a scalar field through a ramp, grading for
/// memory time, then applying corruption.
fn field(
    seed: u64,
    ctx: &GenerationContext,
    out: &mut PixelImage,
    ramp: &Palette,
    mut value_at: impl FnMut(f32, f32, i32, i32) -> f32,
) {
    let size = ctx.resolution.max(4) as i32;
    debug_assert_eq!(out.width as i32, size);
    for y in 0..size {
        for x in 0..size {
            let t = value_at(x as f32 / size as f32, y as f32 / size as f32, x, y);
            out.set(
                x,
                y,
                palette::grade(ramp.ramp(t), ctx.memory_age, ctx.time_of_day),
            );
        }
    }
    corrupt(out, ctx.corruption, seed);
}

pub struct WoodGenerator;

impl AssetGenerator for WoodGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let size = ctx.resolution.max(4);
        let mut img = PixelImage::square(size);
        let plank_w = (size / 4).max(3) as i32;

        field(seed, ctx, &mut img, &palette::WOOD, |u, v, x, y| {
            let plank = x / plank_w;
            let local = x % plank_w;
            let tint = (hash64(seed ^ 0x9ad ^ plank as u64) >> 40) as f32 / (1u32 << 24) as f32;

            // Grain runs with the boards: high frequency across, low along.
            let grain = fbm(u * 20.0, v * 2.0, seed ^ 0x69e2_f041, 3, 20, 2);

            // Rot: soft dark blobs that grow with memory age.
            let rot = fbm(u * 6.0 + 13.0, v * 6.0, seed ^ 0x207, 3, 6, 6);

            let mut value = 0.18 + grain * 0.55 + tint * 0.20 - rot * ctx.memory_age * 0.25;

            if local == 0 || local == plank_w - 1 {
                value *= 0.25; // seam between boards
            }

            // Knots.
            let knot_x = (hash64(seed ^ 0x6b07 ^ plank as u64) % plank_w as u64) as i32;
            let knot_y = (hash64(seed ^ 0x7a9 ^ plank as u64) % size as u64) as i32;
            let d = (local - knot_x).pow(2) + (y - knot_y).pow(2);
            if d < 3 {
                value *= 0.4;
            }

            value.clamp(0.0, 1.0)
        });
        img
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Terrain {
    Grass,
    Dirt,
    Stone,
}

pub struct TerrainGenerator(pub Terrain);

impl AssetGenerator for TerrainGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let mut img = PixelImage::square(ctx.resolution.max(4));
        let ramp = match self.0 {
            Terrain::Grass => &palette::GRASS,
            Terrain::Dirt => &palette::DIRT,
            Terrain::Stone => &palette::STONE,
        };
        let kind = self.0;

        field(seed, ctx, &mut img, ramp, |u, v, _x, _y| match kind {
            Terrain::Grass => {
                let patches = fbm(u * 6.0, v * 6.0, seed, 4, 6, 6);
                let blades = value_noise(u * 48.0, v * 6.0, seed ^ 0x71a, 48, 6);
                (patches * 0.45 + blades * 0.55).clamp(0.0, 1.0)
            }
            Terrain::Dirt => {
                let clumps = fbm(u * 5.0, v * 5.0, seed, 4, 5, 5);
                let grit = value_noise(u * 32.0, v * 32.0, seed ^ 0x6917, 32, 32);
                (clumps * 0.55 + grit * 0.45).clamp(0.0, 1.0)
            }
            Terrain::Stone => {
                let body = fbm(u * 4.0, v * 4.0, seed, 5, 4, 4);
                let cracks = ridge(fbm(u * 3.0, v * 3.0, seed ^ 0xc4ac, 4, 3, 3));
                let grit = value_noise(u * 40.0, v * 40.0, seed ^ 0x517, 40, 40);
                let base = body * 0.7 + grit * 0.3;
                if cracks > 0.94 { base * 0.15 } else { base }
            }
        });
        img
    }
}

pub struct RiftGenerator;

impl AssetGenerator for RiftGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let mut img = PixelImage::square(ctx.resolution.max(4));

        field(seed, ctx, &mut img, &palette::RIFT, |u, v, _x, _y| {
            // Jagged fracture: ridges near 1.0 form the crack itself.
            let warp = fbm(u * 2.0, v * 2.0, seed ^ 0x3a1, 3, 2, 2) - 0.5;
            let line = ridge(fbm(u * 3.0 + warp, v * 3.0, seed ^ 0x11e, 4, 3, 3));
            let core = ((line - 0.88) / 0.12).clamp(0.0, 1.0);
            let halo = ((line - 0.70) / 0.30).clamp(0.0, 1.0);
            let void = fbm(u * 5.0, v * 5.0, seed ^ 0x901, 3, 5, 5);
            (void * 0.18 + halo * 0.42 + core * core * 1.3).clamp(0.0, 1.0)
        });
        img
    }
}

pub struct CornGenerator;

impl AssetGenerator for CornGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let (w, h) = TextureKind::Corn.dimensions(ctx.resolution.max(8));
        let (w, h) = (w as i32, h as i32);
        let mut img = PixelImage::new_transparent(w as u32, h as u32);
        let mut rng = Rng::new(seed ^ 0xc0a1);

        // Stalk: leans one way, thicker near the ground.
        let top = (h as f32 * 0.12) as i32;
        let lean = (rng.f32() - 0.5) * w as f32 * 0.3;
        let base_x = w as f32 * 0.5;
        let mut tip = (base_x as i32, top);
        for y in top..h {
            let t = (y - top) as f32 / (h - top) as f32;
            let x = base_x + lean * (1.0 - t);
            let c = CORN.ramp(0.2 + t * 0.2);
            img.set_rgba(x as i32, y, [c[0], c[1], c[2], 255]);
            if t > 0.55 {
                let c = CORN.ramp(0.15 + t * 0.2);
                img.set_rgba(x as i32 + 1, y, [c[0], c[1], c[2], 255]);
            }
            if y == top {
                tip = (x as i32, y);
            }
        }

        // Leaves: alternate sides, curve up and out, dry at the tip.
        for i in 0..7 {
            let t = 0.22 + i as f32 * 0.10;
            let y = top + (t * (h - top) as f32) as i32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let len = (0.28 + rng.f32() * 0.22) * w as f32;
            let x0 = tip.0 as f32 + lean * (1.0 - t);
            let mid = (x0 + side * len * 0.6, y as f32 - len * 0.25);
            let end = (x0 + side * len, y as f32 - len * 0.55);

            let root = CORN.ramp(0.35);
            img.line((x0 as i32, y), (mid.0 as i32, mid.1 as i32), root);
            let dry = CORN.ramp(0.75 + rng.f32() * 0.2);
            img.line(
                (mid.0 as i32, mid.1 as i32),
                (end.0 as i32, end.1 as i32),
                dry,
            );
        }

        // Tassel.
        for i in 0..3 {
            let dx = (i as f32 - 1.0) * w as f32 * 0.08;
            let tassel = CORN.ramp(0.85);
            img.line(
                tip,
                (tip.0 + dx as i32, top - (h as f32 * 0.06) as i32),
                tassel,
            );
        }

        corrupt(&mut img, ctx.corruption, seed);
        img
    }
}

/// The Harvester: brimmed hat, long coat, no face.
pub struct HarvesterGenerator;

impl AssetGenerator for HarvesterGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let (w, h) = TextureKind::Harvester.dimensions(ctx.resolution.max(8));
        let (w, h) = (w as i32, h as i32);
        let mut img = PixelImage::new_transparent(w as u32, h as u32);
        let cx = w as f32 * 0.5;
        let body = [9, 9, 13];
        let rim = [26, 26, 36];
        // Each seed gets a slightly differently built figure: shoulders and
        // brim shift, nothing else. Reused silhouette, no two the same width.
        let mut rng = Rng::new(seed ^ 0x4a7);
        let shoulder = 0.30 + (rng.f32() - 0.5) * 0.06;
        let brim = 0.31 + (rng.f32() - 0.5) * 0.08;

        let mut band = |y0: f32, y1: f32, half0: f32, half1: f32, colour: [u8; 3]| {
            let (y0, y1) = ((y0 * h as f32) as i32, (y1 * h as f32) as i32);
            for y in y0..=y1 {
                let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
                let half = (half0 + (half1 - half0) * t) * w as f32;
                let x0 = (cx - half) as i32;
                let x1 = (cx + half) as i32;
                for x in x0..=x1 {
                    img.set_rgba(x, y, [colour[0], colour[1], colour[2], 255]);
                }
                img.set_rgba(x0, y, [rim[0], rim[1], rim[2], 255]);
            }
        };

        band(0.40, 0.98, 0.14, 0.34, body); // coat
        band(0.34, 0.42, shoulder, 0.16, body); // shoulders
        band(0.26, 0.36, 0.07, 0.07, body); // neck and head
        band(0.19, 0.26, 0.09, 0.09, body); // crown
        band(0.155, 0.19, brim, brim, body); // brim

        // Arms hanging inside the coat line.
        for side in [-1.0f32, 1.0] {
            let x = (cx + side * 0.20 * w as f32) as i32;
            for y in (0.42 * h as f32) as i32..(0.80 * h as f32) as i32 {
                img.set_rgba(x, y, [body[0], body[1], body[2], 255]);
            }
        }

        corrupt(&mut img, ctx.corruption * 0.6, seed);
        img
    }
}

/// Aged photo paper: shadow, mid, highlight.
const PHOTO_PAPER: Palette = Palette(&[
    [96, 80, 60],
    [156, 136, 106],
    [198, 180, 146],
    [228, 214, 182],
]);

/// The family photograph: paper, dark frame, three standing figures. Unlike the
/// other tiles it is never "undamaged" — what erodes is the people in it.
pub struct PhotoGenerator;

impl AssetGenerator for PhotoGenerator {
    type Output = PixelImage;

    fn generate(&self, seed: u64, ctx: &GenerationContext) -> PixelImage {
        let size = ctx.resolution.max(8) as i32;
        let mut img = PixelImage::square(size as u32);
        let mut rng = Rng::new(seed ^ 0x0f07_0a11);

        // One number drives the whole erosion: corruption sets the level, age
        // nudges it, so the four looks are thresholds of a single ramp.
        let rot = (ctx.corruption + ctx.memory_age * 0.15).clamp(0.0, 1.0);

        // Paper first: uneven sepia, stains older than the photo itself.
        for y in 0..size {
            for x in 0..size {
                let (u, v) = (x as f32 / size as f32, y as f32 / size as f32);
                let grain = fbm(u * 9.0, v * 9.0, seed ^ 0x9a1e, 3, 9, 9);
                let stain = fbm(u * 2.0 + 5.0, v * 2.0, seed ^ 0x5c1, 2, 2, 2);
                img.set(x, y, PHOTO_PAPER.ramp(0.62 + grain * 0.28 - stain * 0.18));
            }
        }

        let ink = [40, 30, 22];
        let skin = [198, 160, 118];
        let paper = PHOTO_PAPER.ramp(0.7);

        // The frame outlives the faces; at full collapse it is only a suggestion
        // of a rectangle, pale enough to read as paper.
        let frame = (size as f32 * 0.05).max(1.0) as i32;
        let frame_colour = mix(ink, paper, rot * 0.8);
        for i in 0..size {
            for d in 0..frame {
                img.set(i, d, frame_colour);
                img.set(i, size - 1 - d, frame_colour);
                img.set(d, i, frame_colour);
                img.set(size - 1 - d, i, frame_colour);
            }
        }

        // Father, mother, child: (centre x, feet y, body height, head radius),
        // all fractions of the frame. The smallest figure is the first to go.
        let figures = [
            (0.37, 0.83, 0.48, 0.055),
            (0.53, 0.83, 0.42, 0.048),
            (0.67, 0.83, 0.25, 0.036),
        ];

        // Before the bodies vanish their edges soften into the paper.
        let soft = ((rot - 0.6) / 0.25).clamp(0.0, 1.0);

        if rot <= 0.85 {
            for (fx, feet_f, height_f, head_f) in figures {
                // Per-seed pose jitter: every print is a slightly different
                // afternoon, without moving the composition.
                let cx = (fx + (rng.f32() - 0.5) * 0.05) * size as f32;
                let feet = ((feet_f + (rng.f32() - 0.5) * 0.02) * size as f32) as i32;
                let top = feet - (height_f * size as f32) as i32;
                let hr = (head_f * size as f32).max(1.5);
                let body = mix(ink, paper, soft * 0.45);

                // Coat or dress: narrow shoulders, wider hem, so it reads as a
                // person rather than a bar even at 32px.
                for y in top..=feet {
                    let t = (y - top) as f32 / (feet - top).max(1) as f32;
                    let half = hr * (0.9 + 1.1 * t);
                    let (x0, x1) = ((cx - half) as i32, (cx + half) as i32);
                    for x in x0..=x1 {
                        img.set(x, y, body);
                    }
                    img.set(x0, y, mix(body, paper, 0.5));
                    img.set(x1, y, mix(body, paper, 0.5));
                }

                if rot >= 0.6 {
                    continue; // heads gone; the bodies are all that is left
                }

                // Skin while the memory holds, a featureless dark blob once it
                // does not: the face is what recall drops first.
                let (hx, hy) = (cx, top as f32 - hr * 0.8);
                let head = if rot < 0.35 {
                    skin
                } else {
                    mix(ink, paper, 0.15)
                };
                for y in (hy - hr) as i32..=(hy + hr) as i32 {
                    for x in (hx - hr) as i32..=(hx + hr) as i32 {
                        if (x as f32 - hx).hypot(y as f32 - hy) <= hr {
                            img.set(x, y, head);
                        }
                    }
                }

                if rot < 0.35 && hr >= 2.0 {
                    let ex = (hr * 0.4) as i32;
                    let ey = (hy - hr * 0.3) as i32;
                    img.set(hx as i32 - ex, ey, ink);
                    img.set(hx as i32 + ex, ey, ink);
                }
            }
        } else {
            // Collapse: a pale rectangle and a few smudges where the figures
            // stood. No shape survives, only the count of them.
            let smudge = mix(paper, [150, 128, 98], 0.45);
            for _ in 0..4 {
                let cx = rng.f32() * size as f32;
                let top = size as f32 * (0.3 + rng.f32() * 0.2);
                let len = size as f32 * (0.2 + rng.f32() * 0.25);
                for y in top as i32..(top + len) as i32 {
                    let half = size as f32 * 0.02;
                    for x in (cx - half) as i32..=(cx + half) as i32 {
                        img.set(x, y, smudge);
                    }
                }
            }
        }

        corrupt(&mut img, ctx.corruption * 0.7, seed);
        img
    }
}

/// Blend two colours; the photo's erosion mixes every colour it fades.
fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spread(img: &PixelImage) -> u8 {
        let min = img.pixels.iter().map(|p| p[0]).min().unwrap();
        let max = img.pixels.iter().map(|p| p[0]).max().unwrap();
        max - min
    }

    #[test]
    fn every_kind_produces_variation_and_is_deterministic() {
        let ctx = GenerationContext {
            resolution: 64,
            ..Default::default()
        };
        for kind in TextureKind::ALL {
            let a = kind.generate(7, &ctx);
            let b = kind.generate(7, &ctx);
            assert_eq!(a, b, "{} is not deterministic", kind.name());
            assert!(spread(&a) > 20, "{} is nearly flat", kind.name());
            assert_ne!(
                a,
                kind.generate(8, &ctx),
                "{} ignores the seed",
                kind.name()
            );
        }
    }

    #[test]
    fn sprites_have_a_silhouette() {
        let ctx = GenerationContext {
            resolution: 32,
            ..Default::default()
        };
        for kind in [TextureKind::Corn, TextureKind::Harvester] {
            let img = kind.generate(11, &ctx);
            assert_eq!((img.width, img.height), (32, 64), "{} size", kind.name());
            let solid = img.pixels.iter().filter(|p| p[3] == 255).count();
            let clear = img.pixels.iter().filter(|p| p[3] == 0).count();
            assert!(solid > 100, "{} is empty", kind.name());
            assert!(clear > 500, "{} has no transparent area", kind.name());
            assert_eq!(
                img,
                kind.generate(11, &ctx),
                "{} not deterministic",
                kind.name()
            );
        }
    }

    #[test]
    fn resolution_and_corruption_change_the_result() {
        let small = GenerationContext {
            resolution: 16,
            ..Default::default()
        };
        let img = TextureKind::Wood.generate(3, &small);
        assert_eq!((img.width, img.height), (16, 16));

        let broken = static_ctx(0.9);
        assert_ne!(
            TextureKind::Wood.generate(3, &small),
            TextureKind::Wood.generate(3, &broken)
        );
    }

    fn static_ctx(corruption: f32) -> GenerationContext {
        GenerationContext {
            corruption,
            ..Default::default()
        }
    }

    #[test]
    fn photo_erodes_with_corruption() {
        let dark = |img: &PixelImage| img.pixels.iter().filter(|p| p[0] < 90).count();
        let intact = PhotoGenerator.generate(42, &static_ctx(0.0));
        let gone = PhotoGenerator.generate(42, &static_ctx(0.95));
        assert!(
            dark(&gone) * 4 < dark(&intact),
            "photo keeps {} dark pixels at 0.95 vs {} intact",
            dark(&gone),
            dark(&intact)
        );
    }
}
