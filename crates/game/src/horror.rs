//! The horror director: the one scripted scare in the prototype.
//!
//! Timing beats are hand-authored on purpose. Procedure generates the barn;
//! it does not decide when the lights go out.

use bevy::prelude::*;

use crate::Player;
use crate::game::{Game, Mode};
use crate::world::Harvester;

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Phase {
    #[default]
    Waiting,
    Darkness,
    Apparition,
    Settled,
}

#[derive(Resource)]
pub struct Horror {
    pub phase: Phase,
    pub elapsed: f32,
    trigger_at: f32,
    /// Multiplier the flicker system applies to the bulb.
    pub light_scale: f32,
    /// Multiplier for the rim light behind the apparition.
    pub rim: f32,
}

impl Default for Horror {
    fn default() -> Self {
        Self {
            phase: Phase::Waiting,
            elapsed: 0.0,
            trigger_at: std::env::var("HARVEST_HORROR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(25.0),
            light_scale: 1.0,
            rim: 0.0,
        }
    }
}

pub fn tick(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    mut horror: ResMut<Horror>,
    player: Query<&Transform, With<Player>>,
    mut harvester: Query<&mut Transform, (With<Harvester>, Without<Player>)>,
) {
    // The scripted apparition belongs to the open-air chapters. Deeper in,
    // the stalking Harvester is the scare.
    if game.mode != Mode::Playing || game.chapter.index() > 3 {
        horror.light_scale = 1.0;
        horror.rim = 0.0;
        for mut transform in &mut harvester {
            transform.translation = Vec3::new(0.0, -50.0, 0.0);
        }
        return;
    }
    let dt = time.delta_secs();
    horror.elapsed += dt;
    if keys.just_pressed(KeyCode::KeyH) && horror.phase == Phase::Waiting {
        horror.elapsed = horror.trigger_at;
    }
    if horror.elapsed < horror.trigger_at && horror.phase == Phase::Waiting {
        return;
    }

    match horror.phase {
        Phase::Waiting => {
            horror.phase = Phase::Darkness;
            horror.elapsed = 0.0;
            horror.light_scale = 0.0;
        }
        Phase::Darkness if horror.elapsed > 2.5 => {
            horror.phase = Phase::Apparition;
            horror.elapsed = 0.0;
            horror.light_scale = 0.3;
            horror.rim = 1.0;
            // Stand where they are looking, four metres out, inside the walls.
            if let Ok(player) = player.single() {
                let forward = player.rotation * Vec3::NEG_Z;
                let spot = player.translation + forward * 4.0;
                for mut transform in &mut harvester {
                    transform.translation =
                        Vec3::new(spot.x.clamp(-5.2, 5.2), 1.1, spot.z.clamp(-5.2, 5.2));
                }
            }
        }
        Phase::Apparition => {
            if horror.elapsed > 4.0 {
                horror.phase = Phase::Settled;
                horror.elapsed = 0.0;
                horror.light_scale = 0.0;
                horror.rim = 0.0;
                for mut transform in &mut harvester {
                    transform.translation = Vec3::new(0.0, -50.0, 0.0);
                }
            }
        }
        Phase::Settled if horror.elapsed > 0.8 => {
            horror.elapsed = f32::NEG_INFINITY;
            horror.light_scale = 1.0;
        }
        _ => {}
    }
}

/// Keep the apparition facing the player: it should never be seen from behind.
pub fn billboard(
    camera: Query<&Transform, (With<Camera3d>, Without<Harvester>)>,
    mut harvester: Query<&mut Transform, With<Harvester>>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    for mut transform in &mut harvester {
        let to_camera = cam.translation - transform.translation;
        transform.rotation = Quat::from_rotation_y(to_camera.x.atan2(to_camera.z));
    }
}
