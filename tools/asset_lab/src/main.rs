//! Asset lab: renders every texture kind at every corruption level into PNGs.
//!
//! `cargo run -p asset_lab -- [seed] [size] [out_dir]`

use harvest_engine::{GenerationContext, PixelImage, TextureKind};
use image::{ImageBuffer, Rgba, RgbaImage};

const CORRUPTION: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const SCALE: u32 = 2;
const GAP: u32 = 4;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|v| v.parse().ok()).unwrap_or(42);
    let size: u32 = args.next().and_then(|v| v.parse().ok()).unwrap_or(32);
    let out = args.next().unwrap_or_else(|| "target/asset_lab".into());
    std::fs::create_dir_all(&out).expect("create output dir");

    let cell = size * SCALE;
    let (rows, cols) = (TextureKind::SQUARE.len() as u32, CORRUPTION.len() as u32);
    let mut sheet = RgbaImage::from_pixel(
        cols * (cell + GAP) + GAP,
        rows * (cell + GAP) + GAP,
        Rgba([18, 18, 20, 255]),
    );

    for (row, kind) in TextureKind::SQUARE.iter().enumerate() {
        for (col, &corruption) in CORRUPTION.iter().enumerate() {
            let ctx = GenerationContext {
                resolution: size,
                corruption,
                ..Default::default()
            };
            let img = kind.generate(seed, &ctx);
            let x0 = GAP + col as u32 * (cell + GAP);
            let y0 = GAP + row as u32 * (cell + GAP);
            blit(&mut sheet, &img, x0, y0);
            if col == 0 {
                write_pixels(&img, &format!("{out}/{}-{seed}.png", kind.name()));
            }
        }
    }

    // Sprites are 1:2 and transparent; saved at native size.
    for kind in [TextureKind::Corn, TextureKind::Harvester] {
        let ctx = GenerationContext {
            resolution: size,
            ..Default::default()
        };
        write_pixels(
            &kind.generate(seed, &ctx),
            &format!("{out}/{}-{seed}.png", kind.name()),
        );
    }
    sheet
        .save(format!("{out}/sheet-{seed}.png"))
        .expect("write sheet");

    // The one thing that most often looks wrong: tiling seams.
    let mut seams = RgbaImage::from_pixel(cell * 2, cell * 2, Rgba([0, 0, 0, 255]));
    for (i, kind) in [TextureKind::Wood, TextureKind::Grass]
        .into_iter()
        .enumerate()
    {
        let ctx = GenerationContext {
            resolution: size,
            ..Default::default()
        };
        let img = kind.generate(seed, &ctx);
        blit(&mut seams, &img, i as u32 * cell, 0);
        blit(&mut seams, &img, i as u32 * cell, cell);
    }
    seams
        .save(format!("{out}/seams-{seed}.png"))
        .expect("write seams");

    println!("seed {seed}, {size}px -> {out}/sheet-{seed}.png");
}

/// Nearest-neighbour upscale into `dest`, keeping pixels square.
fn blit(dest: &mut RgbaImage, src: &PixelImage, x0: u32, y0: u32) {
    for y in 0..src.height {
        for x in 0..src.width {
            let p = src.pixels[(y * src.width + x) as usize];
            let rgba = Rgba(p);
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    dest.put_pixel(x0 + x * SCALE + dx, y0 + y * SCALE + dy, rgba);
                }
            }
        }
    }
}

fn write_pixels(img: &PixelImage, path: &str) {
    ImageBuffer::<Rgba<u8>, _>::from_raw(img.width, img.height, img.to_rgba_bytes())
        .expect("buffer size matches")
        .save(path)
        .expect("write png");
}
