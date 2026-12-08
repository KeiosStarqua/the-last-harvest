//! Touch controls: the left half of the canvas is a virtual stick, the right
//! half turns the head. Classifying by `start_position` means a finger keeps its
//! job for its whole life, so a thumb can slide across the split without the
//! control flipping.

use bevy::{
    asset::RenderAssetUsages,
    input::touch::Touches,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Travel in screen pixels that means full speed. A thumb barely leaves the
/// corner, so this stays under a comfortable drag.
const STICK_RADIUS: f32 = 64.0;

/// One of the faint rings drawn on a touchscreen.
#[derive(Component)]
pub enum TouchHud {
    /// Left pad: where the walk thumb lives.
    Stick,
    /// Right pad: look, and tap to cross.
    Pad,
    /// Follows `TouchAxes::walk` inside the left pad.
    Knob,
}

/// Ring placement in screen pixels from the nearest bottom corner, and size.
const PAD_X: f32 = 88.0;
const PAD_Y: f32 = 96.0;
const STICK_DIAMETER: f32 = 124.0;
const PAD_DIAMETER: f32 = 96.0;
const KNOB_DIAMETER: f32 = 44.0;
/// How far the knob can slide off centre, in screen pixels, at full speed.
const KNOB_TRAVEL: f32 = 26.0;

/// Edge length of the generated ring texture.
const RING: u32 = 32;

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
    /// A touch ever landed: this device has a touchscreen, so show the pads.
    pub seen: bool,
}

pub fn read_touches(touches: Res<Touches>, window: Query<&Window>, mut axes: ResMut<TouchAxes>) {
    axes.walk = Vec2::ZERO;
    axes.look = Vec2::ZERO;
    axes.active = touches.iter().next().is_some();
    axes.seen |= axes.active;
    axes.tap = false;
    let Ok(window) = window.single() else {
        return;
    };
    // bevy_winit converts touch positions to logical pixels, the same unit as
    // `window.width()`; comparing against physical_width doubled the split on a
    // phone, so a right-half thumb classified as walking.
    let split = window.width() * 0.5;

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

/// Spawn the pads on the 2D layer, transparent until the first touch.
pub fn setup_controls(commands: &mut Commands, images: &mut Assets<Image>) {
    let ring = images.add(Image::new(
        Extent3d {
            width: RING,
            height: RING,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        ring_rgba(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let faint = Color::WHITE.with_alpha(0.0);
    // Above the crosshair, below the fade sheet.
    for (hud, z) in [
        (TouchHud::Stick, 7.0),
        (TouchHud::Pad, 7.0),
        (TouchHud::Knob, 7.1),
    ] {
        commands.spawn((
            Sprite {
                image: ring.clone(),
                color: faint,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, z),
            hud,
        ));
    }
}

/// Keep the pads in the bottom corners and the knob under the thumb.
pub fn draw_controls(
    window: Query<&Window>,
    axes: Res<TouchAxes>,
    mut hud: Query<(&mut Sprite, &mut Transform, &TouchHud)>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    // The 2D camera stretches 1280x720 across the window, so a world unit is
    // not a square pixel: size and place everything in screen pixels.
    let (ux, uy) = (crate::WINDOW.0 / w, crate::WINDOW.1 / h);
    let left = -crate::WINDOW.0 * 0.5;
    let bottom = -crate::WINDOW.1 * 0.5;
    let stick = Vec2::new(left + PAD_X * ux, bottom + PAD_Y * uy);
    let pad = Vec2::new(-left - PAD_X * ux, stick.y);
    for (mut sprite, mut transform, hud) in &mut hud {
        let (centre, diameter, alpha) = match hud {
            TouchHud::Stick => (stick, STICK_DIAMETER, 0.22),
            TouchHud::Pad => (pad, PAD_DIAMETER, 0.14),
            TouchHud::Knob => (
                stick
                    + Vec2::new(
                        axes.walk.x * KNOB_TRAVEL * ux,
                        axes.walk.y * KNOB_TRAVEL * uy,
                    ),
                KNOB_DIAMETER,
                0.28,
            ),
        };
        sprite.color = Color::WHITE.with_alpha(if axes.seen { alpha } else { 0.0 });
        sprite.custom_size = Some(Vec2::new(diameter * ux, diameter * uy));
        transform.translation.x = centre.x;
        transform.translation.y = centre.y;
    }
}

/// A soft ring drawn in code, so there is no asset file to ship.
fn ring_rgba() -> Vec<u8> {
    let mut data = vec![0u8; (RING * RING * 4) as usize];
    for y in 0..RING {
        for x in 0..RING {
            let dx = x as f32 + 0.5 - RING as f32 * 0.5;
            let dy = y as f32 + 0.5 - RING as f32 * 0.5;
            let d = (dx * dx + dy * dy).sqrt() / (RING as f32 * 0.5);
            // Band from 0.78 to 1.0 of the radius, one texel of softening.
            let a = ((d - 0.78) * 16.0).clamp(0.0, 1.0) * ((1.0 - d) * 16.0).clamp(0.0, 1.0);
            let i = ((y * RING + x) * 4) as usize;
            data[i..i + 3].fill(255);
            data[i + 3] = (a * 255.0) as u8;
        }
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_is_hollow() {
        let px = ring_rgba();
        let alpha = |x: u32, y: u32| px[((y * RING + x) * 4 + 3) as usize];
        assert_eq!(alpha(0, 0), 0, "corner stays clear");
        assert!(alpha(RING / 2, RING / 2) < 40, "centre stays hollow");
        assert!(alpha(RING / 2, 1) > 200, "the band itself is solid");
    }
}
