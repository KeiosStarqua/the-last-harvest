//! The memory rift: four versions of one farm, and the walk between them.
//!
//! Everything here is per-state *interpretation* of the same seed. The world is
//! generated once; what changes between memories is how much of it survives.

use bevy::prelude::*;

use crate::world::Fade;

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
            Self::Forgotten => 0.28,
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
            Self::Forgotten => (Color::srgb(0.2, 0.2, 0.3), 500.0),
        }
    }

    pub fn sun(self) -> (Color, f32) {
        match self {
            Self::Happy => (Color::srgb(1.0, 0.9, 0.7), 14000.0),
            Self::Distorted => (Color::srgb(1.0, 1.0, 1.0), 26000.0),
            Self::Corrupted => (Color::srgb(0.4, 0.45, 0.7), 1400.0),
            Self::Forgotten => (Color::srgb(0.3, 0.3, 0.4), 900.0),
        }
    }
}

/// What the farm remembers about the player. Survives every transition.
#[derive(Resource, Default, Debug)]
pub struct FarmMemory {
    /// How far into the run the farm has been walked. Drives the cleared ring
    /// around the barn door.
    pub dips: u32,
}

impl FarmMemory {
    /// Radius around the barn door the field has been trampled flat.
    pub fn clearing(&self) -> f32 {
        2.0 + 1.3 * self.dips.min(5) as f32
    }
}

/// The walk through: black out, change chapter, fade back in.
#[derive(Resource)]
pub struct Passing {
    /// 0 = clear, 1 = fully black.
    pub fade: f32,
    /// A crossing is in progress.
    pub walking: bool,
}

impl Default for Passing {
    fn default() -> Self {
        Self {
            fade: 0.0,
            walking: false,
        }
    }
}

impl Passing {
    pub fn busy(&self) -> bool {
        self.walking || self.fade > 0.0
    }
}

/// The fade sheet follows `Passing`, whoever changed it.
pub fn fade(passing: Res<Passing>, mut sheet: Query<&mut Sprite, With<Fade>>) {
    let alpha = passing.fade.clamp(0.0, 1.0);
    for mut sprite in &mut sheet {
        sprite.color = Color::BLACK.with_alpha(alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_fade_in_progress_blocks_interaction() {
        let mut passing = Passing::default();
        assert!(!passing.busy());
        passing.fade = 0.2;
        assert!(passing.busy());
        passing.fade = 0.0;
        passing.walking = true;
        assert!(passing.busy());
    }
}
