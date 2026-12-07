//! The Harvester's stalking: it only moves while you are not looking.
//!
//! No navmesh, no collision, no pathfinding. The yard is a 30x30 rectangle, so
//! it walks a straight line to the player and gets clamped inside the walls.
//! The horror comes from the one rule in `is_seen`, not from clever movement.

use bevy::prelude::*;

use crate::Player;
use crate::memory::FarmMemory;

/// Parked far below the world, out of sight. Same convention as `world` and
/// `horror`: never hide the quad, move it out of the world.
pub const PARKED: Vec3 = Vec3::new(0.0, -50.0, 0.0);
/// Centre of the 2.0 m billboard quad stands at 1.1, so its feet are on the ground.
const BODY_Y: f32 = 1.1;

/// Half-extent of the walkable yard, just inside the fence.
const WALKABLE: f32 = 14.0;
/// It holds still this far out and never enters the player.
const HOLD: f32 = 2.5;
/// Looked at from inside this radius, it backs off instead of standing there.
const TOO_CLOSE: f32 = 3.0;
/// How far it backs off to, and how long before it may be startled again.
const FAR: f32 = 8.0;
const RESPITE: f32 = 2.0;
/// Half-angle of the "it is being watched" cone, in degrees.
const SEEN_CONE: f32 = 35.0;

pub fn park(transform: &mut Transform) {
    transform.translation = PARKED;
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Stalk {
    /// The farm does not remember him yet, or has not placed him.
    #[default]
    Dormant,
    /// Held in view: frozen, waiting for the player to look away.
    Watching,
    /// Unobserved: creeping in.
    Approaching,
    /// Looked at up close: backing away.
    Retreating,
}

#[derive(Component, Default)]
pub struct Stalker {
    pub phase: Stalk,
    /// Seconds the player has held it in view this encounter.
    pub watched: f32,
    /// Metres walked since it first appeared, for art review and logging.
    pub travelled: f32,
    /// Seconds before a finished retreat may start another one.
    respite: f32,
}

/// Slow on purpose, and barely faster each crossing, capped so it never runs.
pub fn speed(dips: u32) -> f32 {
    (0.35 + 0.15 * dips as f32).min(1.2)
}

/// In the player's forward cone, on the same floor. Ignores pitch, so looking
/// up at the sky does not count as looking at him.
pub fn is_seen(player_pos: Vec3, forward: Vec3, harvester_pos: Vec3) -> bool {
    let look = flat(forward).normalize_or_zero();
    let to = flat(harvester_pos - player_pos).normalize_or_zero();
    look != Vec3::ZERO && to != Vec3::ZERO && look.dot(to) > SEEN_CONE.to_radians().cos()
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn ground_distance(a: Vec3, b: Vec3) -> f32 {
    flat(b - a).length()
}

fn clamp_xz(mut p: Vec3) -> Vec3 {
    p.x = p.x.clamp(-WALKABLE, WALKABLE);
    p.z = p.z.clamp(-WALKABLE, WALKABLE);
    p.y = BODY_Y;
    p
}

// shortcut: only the yard fence is a wall. The barn and farmhouse are crossed
// through; give it a per-building x/z check when the interiors matter.
fn step_toward(at: Vec3, target: Vec3, rate: f32, dt: f32) -> Vec3 {
    let to = flat(target - at);
    let len = to.length();
    if len < 1e-4 {
        return at;
    }
    clamp_xz(at + to / len * (rate * dt).min(len))
}

/// Behind the player's back, ten metres out: the first sighting is quiet.
fn spawn_point(player_pos: Vec3, forward: Vec3) -> Vec3 {
    clamp_xz(player_pos - flat(forward).normalize_or_zero() * 10.0)
}

pub fn stalk(
    time: Res<Time>,
    farm: Res<FarmMemory>,
    player: Query<&Transform, With<Player>>,
    mut q: Query<(&mut Transform, &mut Stalker), Without<Player>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    // One long frame must not teleport him: the stalk is slow on purpose.
    let dt = time.delta_secs().min(0.1);
    let here = player.translation;
    let forward = player.rotation * Vec3::NEG_Z;

    for (mut transform, mut stalker) in &mut q {
        // The farm has not remembered him yet, so he does not exist.
        if farm.dips == 0 {
            stalker.phase = Stalk::Dormant;
            park(&mut transform);
            continue;
        }
        if stalker.phase == Stalk::Dormant {
            transform.translation = spawn_point(here, forward);
            stalker.phase = Stalk::Watching;
        }

        stalker.respite = (stalker.respite - dt).max(0.0);
        let at = transform.translation;
        let seen = is_seen(here, forward, at);
        let dist = ground_distance(here, at);

        // Looked at from arm's length: back away instead of standing in the player.
        if dist <= TOO_CLOSE && seen && stalker.respite <= 0.0 && stalker.phase != Stalk::Retreating
        {
            stalker.phase = Stalk::Retreating;
        }

        let next = match stalker.phase {
            // Placed above; only here to keep the match exhaustive.
            Stalk::Dormant => at,
            Stalk::Watching if seen => {
                stalker.watched += dt;
                at
            }
            Stalk::Watching => {
                stalker.phase = Stalk::Approaching;
                stalker.watched = 0.0;
                at
            }
            Stalk::Approaching if seen => {
                stalker.phase = Stalk::Watching;
                at
            }
            Stalk::Approaching => {
                // A straight line to the stopping distance; walls clamp it.
                let towards = flat(at - here).normalize_or_zero();
                step_toward(at, clamp_xz(here + towards * HOLD), speed(farm.dips), dt)
            }
            Stalk::Retreating => {
                // Away from the player, straight back. Walls clamp it.
                let away = flat(at - here).normalize_or_zero();
                let away = if away == Vec3::ZERO {
                    -flat(forward).normalize_or_zero()
                } else {
                    away
                };
                let target = clamp_xz(here + away * FAR);
                let next = step_toward(at, target, speed(farm.dips), dt);
                if ground_distance(here, next) >= FAR || ground_distance(next, at) < 1e-4 {
                    // Far enough, or the fence stopped it. Either way: hold.
                    stalker.phase = if seen {
                        Stalk::Watching
                    } else {
                        Stalk::Approaching
                    };
                    stalker.respite = RESPITE;
                }
                next
            }
        };

        stalker.travelled += ground_distance(at, next);
        transform.translation = next;
        // Always facing the player: seen from behind the quad is a sliver.
        let to = here - next;
        transform.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_straight_at_it_is_seen() {
        let player = Vec3::new(0.0, 1.6, 0.0);
        assert!(is_seen(player, Vec3::NEG_Z, Vec3::new(0.0, 1.1, -5.0)));
        // 27 degrees off centre is still inside the cone.
        assert!(is_seen(player, Vec3::NEG_Z, Vec3::new(-2.0, 1.1, -4.0)));
    }

    #[test]
    fn looking_away_is_not_seen() {
        let player = Vec3::new(0.0, 1.6, 0.0);
        assert!(!is_seen(player, Vec3::NEG_Z, Vec3::new(5.0, 1.1, 0.0)));
        assert!(!is_seen(player, Vec3::NEG_Z, Vec3::new(0.0, 1.1, 5.0)));
        // Looking up does not count as looking at him.
        assert!(!is_seen(player, Vec3::Y, Vec3::new(0.0, 1.1, -5.0)));
    }

    #[test]
    fn speed_grows_with_dips_and_is_capped() {
        assert!((speed(1) - 0.5).abs() < 1e-6);
        assert!(speed(4) > speed(1));
        assert!((speed(100) - 1.2).abs() < 1e-6);
    }

    #[test]
    fn the_yard_has_walls() {
        let p = clamp_xz(Vec3::new(40.0, 0.0, -40.0));
        assert_eq!(p, Vec3::new(WALKABLE, BODY_Y, -WALKABLE));
    }
}
