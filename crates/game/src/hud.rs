//! HUD and menus, drawn with a 3x5 bitmap font generated in code.
//!
//! No font asset and no `bevy_text`: the whole alphabet is one tiny texture and
//! a pool of sprites, which keeps the wasm small and the look consistent with
//! the 320x180 world.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::game::{Ending, Game, Mode};
use crate::interact::Reach;
use crate::items::Inventory;
use crate::objectives::{self, Progress};

/// A story line or a hint that fades after a while.
#[derive(Resource, Default)]
pub struct Message {
    pub text: String,
    pub t: f32,
}

pub fn say(message: &mut Message, text: impl Into<String>) {
    message.text = text.into();
    message.t = 7.0;
}

#[derive(Component)]
pub struct Glyph;

/// Dark bands behind the top and bottom text; they keep the HUD readable on
/// the bright memories without a font shadow.
#[derive(Component)]
pub struct HudBar;

#[derive(Resource)]
pub struct Atlas {
    index: std::collections::HashMap<char, u32>,
}

/// Enough for the longest line plus a title card.
const POOL: usize = 640;
const Z: f32 = 20.0;
/// 3x5 glyphs in a 4x5 cell; scale is screen pixels per font pixel.
const ADVANCE: f32 = 4.0;

/// (character, five rows of three pixels).
const FONT: &[(char, [&str; 5])] = &[
    ('A', ["010", "101", "111", "101", "101"]),
    ('B', ["110", "101", "110", "101", "110"]),
    ('C', ["011", "100", "100", "100", "011"]),
    ('D', ["110", "101", "101", "101", "110"]),
    ('E', ["111", "100", "110", "100", "111"]),
    ('F', ["111", "100", "110", "100", "100"]),
    ('G', ["011", "100", "101", "101", "011"]),
    ('H', ["101", "101", "111", "101", "101"]),
    ('I', ["111", "010", "010", "010", "111"]),
    ('J', ["001", "001", "001", "101", "010"]),
    ('K', ["101", "101", "110", "101", "101"]),
    ('L', ["100", "100", "100", "100", "111"]),
    ('M', ["101", "111", "101", "101", "101"]),
    ('N', ["101", "111", "111", "111", "101"]),
    ('O', ["010", "101", "101", "101", "010"]),
    ('P', ["110", "101", "110", "100", "100"]),
    ('Q', ["010", "101", "101", "111", "011"]),
    ('R', ["110", "101", "110", "101", "101"]),
    ('S', ["011", "100", "010", "001", "110"]),
    ('T', ["111", "010", "010", "010", "010"]),
    ('U', ["101", "101", "101", "101", "111"]),
    ('V', ["101", "101", "101", "101", "010"]),
    ('W', ["101", "101", "111", "111", "101"]),
    ('X', ["101", "101", "010", "101", "101"]),
    ('Y', ["101", "101", "010", "010", "010"]),
    ('Z', ["111", "001", "010", "100", "111"]),
    ('0', ["111", "101", "101", "101", "111"]),
    ('1', ["010", "110", "010", "010", "111"]),
    ('2', ["110", "001", "010", "100", "111"]),
    ('3', ["110", "001", "010", "001", "110"]),
    ('4', ["101", "101", "111", "001", "001"]),
    ('5', ["111", "100", "110", "001", "110"]),
    ('6', ["011", "100", "111", "101", "111"]),
    ('7', ["111", "001", "010", "010", "010"]),
    ('8', ["111", "101", "111", "101", "111"]),
    ('9', ["111", "101", "111", "001", "110"]),
    ('.', ["000", "000", "000", "000", "010"]),
    (',', ["000", "000", "000", "010", "100"]),
    ('!', ["010", "010", "010", "000", "010"]),
    ('?', ["110", "001", "010", "000", "010"]),
    ('\'', ["010", "010", "000", "000", "000"]),
    ('"', ["101", "101", "000", "000", "000"]),
    ('-', ["000", "000", "111", "000", "000"]),
    (':', ["000", "010", "000", "010", "000"]),
    ('+', ["000", "010", "111", "010", "000"]),
    ('/', ["001", "001", "010", "100", "100"]),
    ('(', ["001", "010", "010", "010", "001"]),
    (')', ["100", "010", "010", "010", "100"]),
];

pub fn setup(commands: &mut Commands, images: &mut Assets<Image>) {
    let cell = 4u32;
    let (width, height) = (FONT.len() as u32 * cell, 5u32);
    let mut data = vec![0u8; (width * height * 4) as usize];
    let mut index = std::collections::HashMap::new();
    for (i, (ch, rows)) in FONT.iter().enumerate() {
        index.insert(*ch, i as u32);
        for (y, row) in rows.iter().enumerate() {
            for (x, bit) in row.chars().enumerate() {
                if bit != '1' {
                    continue;
                }
                let px = i as u32 * cell + x as u32;
                let py = y as u32;
                let at = ((py * width + px) * 4) as usize;
                data[at..at + 3].fill(235);
                data[at + 3] = 255;
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    let image = images.add(image);
    commands.insert_resource(Atlas { index });

    for _ in 0..POOL {
        commands.spawn((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::ZERO),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, Z),
            Visibility::Hidden,
            Glyph,
        ));
    }
    for (y, height) in [(325.0, 70.0), (-298.0, 124.0)] {
        commands.spawn((
            Sprite::from_color(
                Color::srgba(0.02, 0.02, 0.03, 0.55),
                Vec2::new(1280.0, height),
            ),
            Transform::from_xyz(0.0, y, Z - 1.0),
            HudBar,
        ));
    }
}

struct Line {
    text: String,
    x: f32,
    y: f32,
    scale: f32,
    colour: Color,
}

impl Line {
    fn left(text: impl Into<String>, x: f32, y: f32, scale: f32, colour: Color) -> Self {
        Self {
            text: text.into(),
            x,
            y,
            scale,
            colour,
        }
    }

    fn centre(text: impl Into<String>, y: f32, scale: f32, colour: Color) -> Self {
        let text = text.into();
        let width = text.chars().count() as f32 * ADVANCE * scale;
        Self {
            text,
            x: -width * 0.5,
            y,
            scale,
            colour,
        }
    }
}

const AMBER: Color = Color::srgb(0.82, 0.77, 0.63);
const PALE: Color = Color::srgb(0.94, 0.92, 0.86);
const DIM: Color = Color::srgb(0.48, 0.45, 0.38);
const VIOLET: Color = Color::srgb(0.8, 0.66, 0.92);

pub fn tick(time: Res<Time>, mut message: ResMut<Message>, mut game: ResMut<Game>) {
    message.t = (message.t - time.delta_secs()).max(0.0);
    game.title_t = (game.title_t - time.delta_secs()).max(0.0);
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    game: Res<Game>,
    progress: Res<Progress>,
    inventory: Res<Inventory>,
    reach: Res<Reach>,
    message: Res<Message>,
    atlas: Res<Atlas>,
    mut glyphs: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Glyph>>,
    mut bars: Query<&mut Visibility, (With<HudBar>, Without<Glyph>)>,
) {
    for mut visibility in &mut bars {
        *visibility = if game.mode == Mode::Playing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let mut lines: Vec<Line> = Vec::new();
    match game.mode {
        Mode::Title => {
            title_screen(&game, &mut lines);
        }
        Mode::Ending => {
            ending_screen(&game, &mut lines);
        }
        Mode::Playing => {
            let heading = format!("CH.{}  {}", game.chapter.index(), game.chapter.title());
            lines.push(Line::left(heading, -630.0, 338.0, 2.0, AMBER));
            lines.push(Line::left(
                objectives::objective_line(game.chapter, &progress),
                -630.0,
                310.0,
                2.0,
                PALE,
            ));
            if let Some(prompt) = reach.act.map(|act| act.prompt()) {
                lines.push(Line::centre(format!("E - {prompt}"), -296.0, 2.0, VIOLET));
            }
            if message.t > 0.0 {
                lines.push(Line::centre(message.text.clone(), -262.0, 1.8, PALE));
            }
            lines.push(Line::left(inventory.summary(), -630.0, -340.0, 1.5, DIM));
            if game.title_t > 0.0 {
                let card = match game.chapter {
                    crate::game::Chapter::Two | crate::game::Chapter::Three => {
                        Color::srgb(0.16, 0.1, 0.06)
                    }
                    _ => PALE,
                };
                lines.push(Line::centre(
                    game.chapter.title(),
                    40.0,
                    4.0,
                    card.with_alpha((game.title_t / 2.0).min(1.0)),
                ));
            }
        }
    }

    let mut slot = 0;
    let mut glyphs: Vec<_> = glyphs.iter_mut().collect();
    for line in &lines {
        let mut x = line.x;
        for ch in line.text.chars() {
            let ch = ch.to_ascii_uppercase();
            if ch == ' ' || !atlas.index.contains_key(&ch) {
                x += ADVANCE * line.scale;
                continue;
            }
            let glyph = atlas.index[&ch];
            let Some((sprite, transform, visibility)) = glyphs.get_mut(slot) else {
                return;
            };
            slot += 1;
            sprite.rect = Some(Rect::new(
                glyph as f32 * 4.0,
                0.0,
                glyph as f32 * 4.0 + 3.0,
                5.0,
            ));
            sprite.custom_size = Some(Vec2::new(3.0 * line.scale, 5.0 * line.scale));
            sprite.color = line.colour;
            transform.translation = Vec3::new(x + 1.5 * line.scale, line.y - 2.5 * line.scale, Z);
            **visibility = Visibility::Inherited;
            x += ADVANCE * line.scale;
        }
    }
    // Everything past the last glyph waits for the next frame.
    for (_, _, visibility) in glyphs.iter_mut().skip(slot) {
        **visibility = Visibility::Hidden;
    }
}

fn title_screen(game: &Game, lines: &mut Vec<Line>) {
    lines.push(Line::centre("THE LAST HARVEST", 96.0, 5.0, PALE));
    lines.push(Line::centre(
        "A MEMORY THAT WANTS TO BE KEPT",
        34.0,
        1.6,
        DIM,
    ));
    lines.push(Line::centre(
        if game.save_available {
            "ENTER OR TAP - CONTINUE"
        } else {
            "ENTER OR TAP - BEGIN"
        },
        -40.0,
        2.0,
        AMBER,
    ));
    if game.save_available {
        lines.push(Line::centre("N - BEGIN AGAIN", -80.0, 1.6, DIM));
    }
    let found = game.endings_seen.count_ones();
    lines.push(Line::centre(
        format!("ENDINGS FOUND {found} / 3"),
        -140.0,
        1.6,
        DIM,
    ));
}

fn ending_screen(game: &Game, lines: &mut Vec<Line>) {
    let Some(ending) = game.ending else { return };
    let total = ending.lines().len();
    lines.push(Line::centre(
        ending.title(),
        150.0,
        3.5,
        match ending {
            Ending::True => PALE,
            Ending::Bad => Color::srgb(0.9, 0.65, 0.45),
            Ending::Secret => VIOLET,
        },
    ));
    if let Some(text) = ending.lines().get(game.ending_line) {
        lines.push(Line::centre(*text, 20.0, 2.0, AMBER));
    }
    lines.push(Line::centre(
        format!("{}/{}   E - CONTINUE", game.ending_line + 1, total),
        -300.0,
        1.5,
        DIM,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_font_covers_the_text_it_has_to_draw() {
        let index: std::collections::HashSet<char> = FONT.iter().map(|(c, _)| *c).collect();
        for ch in "THELASTHARVEST0123456789.,!?'\"-:+/()".chars() {
            assert!(index.contains(&ch), "missing glyph {ch:?}");
        }
    }

    #[test]
    fn every_glyph_is_three_by_five() {
        for (ch, rows) in FONT {
            assert_eq!(rows.len(), 5, "{ch:?}");
            for row in rows {
                assert_eq!(row.len(), 3, "{ch:?}");
                assert!(row.chars().all(|c| c == '0' || c == '1'), "{ch:?}");
            }
        }
    }
}
