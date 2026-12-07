//! Colour ramps. Every generator samples one of these, so changing a ramp
//! restyles the whole world without touching generation code.

pub struct Palette(pub &'static [[u8; 3]]);

impl Palette {
    /// Linear sample across the ramp, `t` clamped to `[0, 1]`.
    pub fn ramp(&self, t: f32) -> [u8; 3] {
        let n = self.0.len();
        if n == 0 {
            return [255, 0, 255];
        }
        let t = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let i = t as usize;
        if i + 1 >= n {
            return self.0[n - 1];
        }
        let f = t - i as f32;
        let (a, b) = (self.0[i], self.0[i + 1]);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * f) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * f) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * f) as u8,
        ]
    }
}

/// Weathered barn wood: rot, tar, pale grain.
pub const WOOD: Palette = Palette(&[
    [10, 8, 6],
    [44, 30, 20],
    [78, 55, 36],
    [112, 84, 55],
    [150, 120, 84],
]);

/// Dead late-summer pasture.
pub const GRASS: Palette = Palette(&[
    [9, 13, 8],
    [30, 46, 22],
    [58, 78, 32],
    [98, 116, 46],
    [146, 150, 72],
]);

pub const DIRT: Palette = Palette(&[
    [16, 12, 9],
    [46, 34, 23],
    [82, 63, 44],
    [118, 95, 68],
    [156, 134, 102],
]);

pub const STONE: Palette = Palette(&[
    [10, 11, 13],
    [36, 40, 46],
    [66, 72, 80],
    [102, 108, 118],
    [148, 154, 164],
]);

/// The rift: nothing at the edges, cold light at the core.
pub const RIFT: Palette = Palette(&[
    [4, 2, 8],
    [26, 8, 40],
    [72, 20, 96],
    [140, 70, 190],
    [220, 200, 255],
]);

/// Corn: dark stalks, dry leaf tips.
pub const CORN: Palette = Palette(&[
    [12, 18, 8],
    [36, 56, 24],
    [68, 90, 32],
    [116, 126, 52],
    [170, 154, 80],
]);

/// Age fades a memory toward sepia and drains it; night darkens and cools it.
pub fn grade(rgb: [u8; 3], memory_age: f32, time_of_day: f32) -> [u8; 3] {
    let age = memory_age.clamp(0.0, 1.0);
    let night = 1.0 - time_of_day.clamp(0.0, 1.0);

    let luma = 0.299 * rgb[0] as f32 + 0.587 * rgb[1] as f32 + 0.114 * rgb[2] as f32;
    let sepia = [luma * 1.07, luma * 0.94, luma * 0.72];
    let mut c = [
        rgb[0] as f32 * (1.0 - age) + sepia[0] * age,
        rgb[1] as f32 * (1.0 - age) + sepia[1] * age,
        rgb[2] as f32 * (1.0 - age) + sepia[2] * age,
    ];

    let light = 1.0 - 0.55 * night;
    c[0] *= light * (1.0 - 0.12 * night);
    c[1] *= light * (1.0 - 0.06 * night);
    c[2] *= light;

    [
        c[0].clamp(0.0, 255.0) as u8,
        c[1].clamp(0.0, 255.0) as u8,
        c[2].clamp(0.0, 255.0) as u8,
    ]
}
