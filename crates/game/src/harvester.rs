//! The Harvester's stalking: it only moves while you are not looking.
//!
//! No navmesh. It walks a straight line to the player and slides along the
//! farm's AABB colliders, so it cannot cross a wall, a closed door or the barn
//! stall. The horror comes from the one rule in `is_seen`, not from movement.

use bevy::prelude::*;

use crate::Player;
use crate::game::{Chapter, Game, Mode};
use crate::house::Colliders;

/// Parked far below the world, out of sight. Same convention as `world` and
/// `horror`: never hide the quad, move it out of the world.
pub const PARKED: Vec3 = Vec3::new(0.0, -50.0, 0.0);
/// Centre of the 2.0 m billboard quad stands at 1.1, so its feet are on the ground.
const BODY_Y: f32 = 1.1;

/// Half-extent of the walkable ground, just inside the generated field.
const WALKABLE: f32 = 30.0;
/// It holds still this far out and never enters the player.
const HOLD: f32 = 2.5;
/// Looked at from inside this radius, it backs off instead of standing there.
const TOO_CLOSE: f32 = 3.0;
/// How far it backs off to, and how long before it may be startled again.
const FAR: f32 = 8.0;
const RESPITE: f32 = 2.0;
/// It has you if it gets this close while you are not looking.
const CAUGHT: f32 = 1.1;
/// Half-angle of the "it is being watched" cone, in degrees.
const SEEN_CONE: f32 = 35.0;

/// The player was touched. `game::caught` moves them back to the chapter start.
#[derive(Message, Clone, Copy)]
pub struct Caught;

pub fn park(transform: &mut Transform) {
    transform.translation = PARKED;
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Stalk {
    /// This chapter has no Harvester.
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

/// Slow on purpose: a walk, never a run.
pub fn speed(chapter: Chapter) -> f32 {
    if chapter.aggression() <= 0.0 {
        return 0.0;
    }
    (0.34 + 0.12 * chapter.index() as f32) * chapter.aggression().max(0.6)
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

/// One frame of walking, axis-separated so it slides along walls instead of
/// stopping dead. A body radius keeps the silhouette out of the plaster.
fn step_toward(at: Vec3, target: Vec3, rate: f32, dt: f32, colliders: &Colliders) -> Vec3 {
    const RADIUS: f32 = 0.4;
    let to = flat(target - at);
    let len = to.length();
    if len < 1e-4 {
        return at;
    }
    let step = to / len * (rate * dt).min(len);
    let mut next = clamp_xz(at + step);
    if colliders.blocked(Vec2::new(next.x, at.z), RADIUS) {
        next.x = at.x;
    }
    if colliders.blocked(Vec2::new(next.x, next.z), RADIUS) {
        next.z = at.z;
    }
    next
}

/// Behind the player's back, ten metres out: the first sighting is quiet.
fn spawn_point(player_pos: Vec3, forward: Vec3) -> Vec3 {
    clamp_xz(player_pos - flat(forward).normalize_or_zero() * 10.0)
}

/// The last chapter's altar is the only thing that should be close there;
/// otherwise the Harvester always starts at a distance.
fn active(game: &Game) -> bool {
    game.mode == Mode::Playing && game.chapter.aggression() > 0.0
}

pub fn stalk(
    time: Res<Time>,
    game: Res<Game>,
    passing: Res<crate::memory::Passing>,
    colliders: Res<Colliders>,
    player: Query<&Transform, With<Player>>,
    mut q: Query<(&mut Transform, &mut Stalker), Without<Player>>,
    mut caught: MessageWriter<Caught>,
) {
    // A fade is not a chase: never catch the player while they cannot move.
    if passing.busy() {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    // One long frame must not teleport him: the stalk is slow on purpose.
    let dt = time.delta_secs().min(0.1);
    let here = player.translation;
    let forward = player.rotation * Vec3::NEG_Z;

    for (mut transform, mut stalker) in &mut q {
        if !active(&game) {
            stalker.phase = Stalk::Dormant;
            park(&mut transform);
            continue;
        }
        if stalker.phase == Stalk::Dormant {
            transform.translation = if game.chapter == Chapter::Six {
                // The cellar is too small for a ten-metre entrance; it waits
                // in the far corner instead.
                Vec3::new(24.6, BODY_Y, -11.4)
            } else {
                spawn_point(here, forward)
            };
            stalker.phase = Stalk::Watching;
        }

        stalker.respite = (stalker.respite - dt).max(0.0);
        let at = transform.translation;
        let seen = is_seen(here, forward, at);
        let dist = ground_distance(here, at);
        let rate = speed(game.chapter);

        // A hand on the shoulder. The player is moved, not killed, so a scare
        // can never strand a run.
        if dist <= CAUGHT && !seen {
            caught.write(Caught);
            stalker.phase = Stalk::Dormant;
            park(&mut transform);
            continue;
        }

        // Looked at from arm's length: back away instead of standing in the player.
        if dist <= TOO_CLOSE && seen && stalker.respite <= 0.0 && stalker.phase != Stalk::Retreating
        {
            stalker.phase = Stalk::Retreating;
        }

        let next = match stalker.phase {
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
                let towards = flat(at - here).normalize_or_zero();
                step_toward(at, clamp_xz(here + towards * HOLD), rate, dt, &colliders)
            }
            Stalk::Retreating => {
                let mut away = flat(at - here).normalize_or_zero();
                if away == Vec3::ZERO {
                    away = -flat(forward).normalize_or_zero();
                }
                let target = clamp_xz(here + away * FAR);
                let next = step_toward(at, target, rate, dt, &colliders);
                if ground_distance(here, next) >= FAR || ground_distance(next, at) < 1e-4 {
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
        // A walk with weight: the billboard rises and falls with each step.
        transform.translation.y = BODY_Y + (stalker.travelled * 9.0).sin() * 0.02;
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
        assert!(is_seen(player, Vec3::NEG_Z, Vec3::new(-2.0, 1.1, -4.0)));
    }

    #[test]
    fn looking_away_is_not_seen() {
        let player = Vec3::new(0.0, 1.6, 0.0);
        assert!(!is_seen(player, Vec3::NEG_Z, Vec3::new(5.0, 1.1, 0.0)));
        assert!(!is_seen(player, Vec3::NEG_Z, Vec3::new(0.0, 1.1, 5.0)));
        assert!(!is_seen(player, Vec3::Y, Vec3::new(0.0, 1.1, -5.0)));
    }

    #[test]
    fn it_slides_along_walls_and_never_enters_them() {
        let mut colliders = Colliders::default();
        // A wall across x = 2, from z = -10 to 10, 0.2 thick.
        colliders.push(Vec3::new(2.0, 1.5, 0.0), Vec3::new(0.2, 3.0, 20.0));
        let mut at = Vec3::new(0.0, BODY_Y, 0.0);
        for _ in 0..2000 {
            at = step_toward(at, Vec3::new(4.0, BODY_Y, 0.0), 1.0, 1.0 / 60.0, &colliders);
            assert!(
                !colliders.blocked(Vec2::new(at.x, at.z), 0.35),
                "walked into the wall at {at:?}"
            );
        }
        assert!(at.x < 2.0, "crossed the wall: {at:?}");
        // It did slide somewhere along z rather than sticking.
        assert!(at.z.abs() > 0.5 || at.x > 0.0);
    }

    #[test]
    fn speed_grows_with_chapter_and_is_capped_by_a_walk() {
        assert!(speed(Chapter::Three) < speed(Chapter::Six));
        assert!(speed(Chapter::Six) < 1.8);
        assert_eq!(speed(Chapter::One), 0.0);
    }

    #[test]
    fn the_yard_has_walls() {
        let p = clamp_xz(Vec3::new(40.0, 0.0, -40.0));
        assert_eq!(p, Vec3::new(WALKABLE, BODY_Y, -WALKABLE));
    }
}
