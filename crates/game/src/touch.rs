//! Touch controls: the left half of the canvas is a virtual stick, the right
//! half turns the head. Classifying by `start_position` means a finger keeps its
//! job for its whole life, so a thumb can slide across the split without the
//! control flipping.

use bevy::{input::touch::Touches, prelude::*};

/// Travel in canvas pixels that means full speed.
const STICK_RADIUS: f32 = 110.0;

/// What the touchscreen is asking for this frame.
#[derive(Resource, Default)]
pub struct TouchAxes {
    /// x strafe, y forward, each in `[-1, 1]`.
    pub walk: Vec2,
    /// Look delta in canvas pixels.
    pub look: Vec2,
}

pub fn read_touches(touches: Res<Touches>, window: Query<&Window>, mut axes: ResMut<TouchAxes>) {
    axes.walk = Vec2::ZERO;
    axes.look = Vec2::ZERO;
    let Ok(window) = window.single() else {
        return;
    };
    let split = window.width() * 0.5;

    for touch in touches.iter() {
        if touch.start_position().x < split {
            // Up on the screen is forward in the world.
            let drag = touch.distance() / STICK_RADIUS;
            axes.walk += Vec2::new(drag.x, -drag.y);
        } else {
            axes.look += touch.delta();
        }
    }
    // Two thumbs on the same half must not stack into double speed.
    axes.walk = axes.walk.clamp_length_max(1.0);
}
