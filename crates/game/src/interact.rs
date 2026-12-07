//! One interaction verb for every object in the game.
//!
//! `sense` picks the nearest thing in the player's forward cone; `use_act`
//! in `game` decides what it means. Nothing here mutates the run.

use bevy::prelude::*;

use crate::Player;
use crate::game::{Chapter, Ending, Game, Mode};
use crate::house::DoorKind;
use crate::items::Item;
use crate::memory::Passing;
use crate::touch::TouchAxes;
use crate::world::Crosshair;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Photo,
    Stove,
    Hatch,
    Rift,
    Door(DoorKind),
    Pick(Item),
    Altar(Ending),
}

impl Act {
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Photo => "READ THE PHOTOGRAPH",
            Self::Stove => "TOUCH THE STOVE",
            Self::Hatch => "OPEN THE HATCH",
            Self::Rift => "TOUCH THE RIFT",
            Self::Door(_) => "OPEN THE DOOR",
            Self::Pick(item) => item.prompt(),
            Self::Altar(Ending::True) => "DESTROY THE RIFT",
            Self::Altar(Ending::Bad) => "STAY FOR DINNER",
            Self::Altar(Ending::Secret) => "READ THE FOURTH FIGURE",
        }
    }
}

/// Written by `input`, applied by `game::use_act`.
#[derive(Message, Clone, Copy, Debug)]
pub struct Use(pub Act);

/// Anything the crosshair can warm up for.
#[derive(Component, Clone, Copy)]
pub struct Interactable {
    pub act: Act,
    /// `None` means it exists in every chapter.
    pub chapter: Option<Chapter>,
}

#[derive(Resource, Default)]
pub struct Reach {
    pub act: Option<Act>,
}

const REACH: f32 = 2.8;
const AIM: f32 = 0.75;

/// Nearest visible, in-chapter interactable inside the forward cone.
pub fn sense(
    game: Res<Game>,
    player: Query<&Transform, With<Player>>,
    targets: Query<(&Transform, &Interactable, &Visibility)>,
    mut reach: ResMut<Reach>,
) {
    reach.act = None;
    if game.mode != Mode::Playing {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    let forward = player.rotation * Vec3::NEG_Z;
    let mut best: Option<(f32, Act)> = None;
    for (transform, target, visibility) in &targets {
        if *visibility == Visibility::Hidden || target.chapter.is_some_and(|c| c != game.chapter) {
            continue;
        }
        let to = transform.translation - player.translation;
        let distance = to.length();
        if distance >= REACH || forward.dot(to.normalize_or_zero()) <= AIM {
            continue;
        }
        if best.is_none_or(|(near, _)| distance < near) {
            best = Some((distance, target.act));
        }
    }
    reach.act = best.map(|(_, act)| act);
}

/// E on a keyboard, a tap on the look half of a phone.
pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<TouchAxes>,
    game: Res<Game>,
    reach: Res<Reach>,
    passing: Res<Passing>,
    mut used: MessageWriter<Use>,
) {
    if game.mode != Mode::Playing || passing.busy() {
        return;
    }
    if !(keys.just_pressed(KeyCode::KeyE) || touch.tap) {
        return;
    }
    if let Some(act) = reach.act {
        used.write(Use(act));
    }
}

/// The centre dot warms up for anything in reach, not just rifts.
pub fn crosshair(
    game: Res<Game>,
    reach: Res<Reach>,
    mut dots: Query<(&mut Sprite, &mut Transform), With<Crosshair>>,
) {
    for (mut sprite, mut transform) in &mut dots {
        let (colour, size) = if reach.act.is_some() {
            (Color::srgb(0.95, 0.75, 1.0), 7.0)
        } else {
            (Color::srgba(0.55, 0.52, 0.46, 0.55), 4.0)
        };
        sprite.color = if game.mode == Mode::Playing {
            colour
        } else {
            Color::srgba(0.0, 0.0, 0.0, 0.0)
        };
        sprite.custom_size = Some(Vec2::splat(size));
        // The dot belongs to the 2D layer; keep it pinned at the screen centre.
        transform.translation = Vec3::new(0.0, 0.0, 6.0);
    }
}
