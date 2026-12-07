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
    /// A finger is down, so emulated mouse motion must be ignored.
    pub active: bool,
    /// A touch on the look half that ended without dragging: interact.
    pub tap: bool,
}

pub fn read_touches(touches: Res<Touches>, window: Query<&Window>, mut axes: ResMut<TouchAxes>) {
    axes.walk = Vec2::ZERO;
    axes.look = Vec2::ZERO;
    axes.active = touches.iter().next().is_some();
    axes.tap = false;
    let Ok(window) = window.single() else {
        return;
    };
    // Touch positions arrive in CSS pixels, not in the window's logical units
    // (winit divides the canvas size by the device pixel ratio but not touches),
    // so the split has to be measured in physical pixels.
    let split = window.physical_width() as f32 * 0.5;

    for touch in touches.iter_just_released() {
        if touch.start_position().x >= split && touch.distance().length() < 16.0 {
            axes.tap = true;
        }
    }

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
