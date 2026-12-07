//! The memory rift: four versions of one farm, and the walk between them.
//!
//! Everything here is per-state *interpretation* of the same seed. The world is
//! generated once; what changes between memories is how much of it survives.

use bevy::prelude::*;

use crate::touch::TouchAxes;
use crate::world::{Crosshair, Fade};
use crate::{MemoryState, Player};

/// Anything the player can act on. One list keeps the crosshair honest: it
/// warms up for whatever is in reach, not just for rifts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Component)]
pub enum Focus {
    Rift,
    Photo,
    Door,
}

/// One remembered version of the farm, ordered from intact to almost gone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MemoryKind {
    /// Warm summer, the family still whole.
    #[default]
    Happy,
    /// The same afternoon, overexposed and repeating.
    Distorted,
    /// Black water, faces missing.
    Corrupted,
    /// Almost nothing left but what he cannot forget.
    Forgotten,
}

impl MemoryKind {
    pub const ALL: [Self; 4] = [
        Self::Happy,
        Self::Distorted,
        Self::Corrupted,
        Self::Forgotten,
    ];

    /// The rift goes one layer deeper every time, and back to the surface.
    pub fn next(self) -> Self {
        match self {
            Self::Happy => Self::Distorted,
            Self::Distorted => Self::Corrupted,
            Self::Corrupted => Self::Forgotten,
            Self::Forgotten => Self::Happy,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Happy => "happy",
            Self::Distorted => "distorted",
            Self::Corrupted => "corrupted",
            Self::Forgotten => "forgotten",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn corruption(self) -> f32 {
        match self {
            Self::Happy => 0.05,
            Self::Distorted => 0.35,
            Self::Corrupted => 0.72,
            Self::Forgotten => 0.95,
        }
    }

    /// Older memories go sepia.
    pub fn age(self) -> f32 {
        match self {
            Self::Happy => 0.0,
            Self::Distorted => 0.25,
            Self::Corrupted => 0.6,
            Self::Forgotten => 0.95,
        }
    }

    pub fn daylight(self) -> f32 {
        match self {
            Self::Happy => 0.95,
            Self::Distorted => 0.85,
            Self::Corrupted => 0.3,
            Self::Forgotten => 0.08,
        }
    }

    /// Fraction of the cornfield this memory still holds.
    pub fn corn(self) -> f32 {
        match self {
            Self::Happy => 1.0,
            Self::Distorted => 0.75,
            Self::Corrupted => 0.4,
            Self::Forgotten => 0.12,
        }
    }

    /// Air colour and the distance over which it swallows the world.
    pub fn fog(self) -> (Color, f32, f32) {
        match self {
            Self::Happy => (Color::srgb(0.72, 0.72, 0.6), 30.0, 130.0),
            Self::Distorted => (Color::srgb(0.95, 0.95, 0.9), 90.0, 400.0),
            Self::Corrupted => (Color::srgb(0.03, 0.03, 0.045), 5.0, 26.0),
            Self::Forgotten => (Color::srgb(0.0, 0.0, 0.0), 1.0, 12.0),
        }
    }

    pub fn ambient(self) -> (Color, f32) {
        match self {
            Self::Happy => (Color::srgb(1.0, 0.94, 0.8), 2200.0),
            Self::Distorted => (Color::srgb(1.0, 1.0, 0.98), 6000.0),
            Self::Corrupted => (Color::srgb(0.35, 0.42, 0.62), 220.0),
            Self::Forgotten => (Color::srgb(0.2, 0.2, 0.3), 110.0),
        }
    }

    pub fn sun(self) -> (Color, f32) {
        match self {
            Self::Happy => (Color::srgb(1.0, 0.9, 0.7), 14000.0),
            Self::Distorted => (Color::srgb(1.0, 1.0, 1.0), 26000.0),
            Self::Corrupted => (Color::srgb(0.4, 0.45, 0.7), 1400.0),
            Self::Forgotten => (Color::srgb(0.3, 0.3, 0.4), 260.0),
        }
    }
}

/// What the farm remembers about the player. Survives every transition.
#[derive(Resource, Default, Debug)]
pub struct FarmMemory {
    /// How many times he has stepped through the rift.
    pub dips: u32,
}

impl FarmMemory {
    /// Radius around the barn door the field has been trampled flat.
    pub fn clearing(&self) -> f32 {
        2.0 + 1.3 * self.dips.min(5) as f32
    }
}

/// What the player is close enough to, and looking at.
#[derive(Resource, Default)]
pub struct Reach {
    pub focus: Option<Focus>,
}

/// The walk through: black out, change memory, fade back in.
#[derive(Resource, Default)]
pub struct Passing {
    /// 0 = clear, 1 = fully black.
    pub fade: f32,
    /// A crossing is in progress.
    pub walking: bool,
}

impl Passing {
    pub fn busy(&self) -> bool {
        self.walking || self.fade > 0.0
    }
}

const FADE_OUT: f32 = 0.45;
const FADE_IN: f32 = 0.7;
/// Reach for a rift, in metres, and how squarely it has to be looked at.
const REACH: f32 = 2.8;
const AIM: f32 = 0.75;

pub fn sense(
    player: Query<&Transform, With<Player>>,
    targets: Query<(&Transform, &Focus)>,
    mut reach: ResMut<Reach>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let forward = player.rotation * Vec3::NEG_Z;
    let mut best: Option<(f32, Focus)> = None;
    for (transform, focus) in &targets {
        let to = transform.translation - player.translation;
        let distance = to.length();
        if distance >= REACH || forward.dot(to.normalize_or_zero()) <= AIM {
            continue;
        }
        if best.is_none_or(|(near, _)| distance < near) {
            best = Some((distance, *focus));
        }
    }
    reach.focus = best.map(|(_, focus)| focus);
}

pub fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<TouchAxes>,
    reach: Res<Reach>,
    mut passing: ResMut<Passing>,
) {
    if reach.focus != Some(Focus::Rift) || passing.busy() {
        return;
    }
    // E on a keyboard, a tap without dragging on a phone.
    if keys.just_pressed(KeyCode::KeyE) || touch.tap {
        passing.walking = true;
        passing.fade = 0.001;
    }
}

/// Advance the crossing, swap the memory at the darkest point, fade back.
pub fn tick(
    time: Res<Time>,
    mut passing: ResMut<Passing>,
    mut state: ResMut<MemoryState>,
    mut farm: ResMut<FarmMemory>,
    mut fade: Query<&mut Sprite, With<Fade>>,
) {
    if passing.walking {
        passing.fade += time.delta_secs() / FADE_OUT;
        if passing.fade >= 1.0 {
            passing.fade = 1.0;
            // Same seed, same farm, remembered differently.
            state.kind = state.kind.next();
            farm.dips += 1;
            passing.walking = false;
        }
    } else if passing.fade > 0.0 {
        passing.fade = (passing.fade - time.delta_secs() / FADE_IN).max(0.0);
    }

    let alpha = passing.fade.clamp(0.0, 1.0);
    for mut sprite in &mut fade {
        sprite.color = Color::BLACK.with_alpha(alpha);
    }
}

/// The centre dot: dim when there is nothing to touch, warm when a rift is.
pub fn crosshair(
    reach: Res<Reach>,
    mut dots: Query<(&mut Sprite, &mut Transform), With<Crosshair>>,
) {
    for (mut sprite, mut transform) in &mut dots {
        let (colour, size) = if reach.focus.is_some() {
            (Color::srgb(0.95, 0.75, 1.0), 7.0)
        } else {
            (Color::srgba(0.55, 0.52, 0.46, 0.55), 4.0)
        };
        sprite.color = colour;
        sprite.custom_size = Some(Vec2::splat(size));
        // The dot belongs to the 2D layer; keep it pinned at the screen centre.
        transform.translation = Vec3::new(0.0, 0.0, 6.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rift_comes_back_around() {
        let mut kind = MemoryKind::Happy;
        for _ in 0..MemoryKind::ALL.len() {
            kind = kind.next();
        }
        assert_eq!(kind, MemoryKind::Happy);
    }

    #[test]
    fn every_layer_is_darker_and_holds_less() {
        for pair in MemoryKind::ALL.windows(2) {
            assert!(pair[1].corruption() > pair[0].corruption());
            assert!(pair[1].daylight() < pair[0].daylight());
            assert!(pair[1].corn() < pair[0].corn());
        }
    }

    #[test]
    fn the_field_remembers_every_crossing() {
        let mut farm = FarmMemory::default();
        let first = farm.clearing();
        farm.dips += 3;
        assert!(farm.clearing() > first, "the field never widens");
        farm.dips = 99;
        assert_eq!(farm.clearing(), 2.0 + 1.3 * 5.0);
    }

    #[test]
    fn states_round_trip_through_their_names() {
        for kind in MemoryKind::ALL {
            assert_eq!(MemoryKind::from_name(kind.name()), Some(kind));
        }
    }
}
