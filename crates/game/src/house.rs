//! The farmhouse: two rooms, a door that answers, and a photograph that
//! forgets faces one at a time.
//!
//! Everything here is built from the same seed as the barn and reshaped by
//! [`MemoryKind`] the same way the barn is: the house does not change, the
//! memory of it does.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::MemoryState;
use crate::game::{Game, Mode};
use crate::interact::{Act, Interactable};
use crate::memory::MemoryKind;
use crate::world::Bulb;

/// Axis-aligned footprint on the ground plane. Used for walking into walls.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    fn overlaps(&self, p: Vec2, radius: f32) -> bool {
        p.x > self.min.x - radius
            && p.x < self.max.x + radius
            && p.y > self.min.y - radius
            && p.y < self.max.y + radius
    }
}

#[derive(Resource, Default)]
pub struct Colliders {
    walls: Vec<Aabb>,
    /// A closed door blocks its doorway; an open one does not. Rebuilt every
    /// frame from the swinging pivots so the mesh and the collider never drift.
    doors: Vec<Aabb>,
}

impl Colliders {
    /// Only walls that stand up block the player; floors and roofs do not.
    pub fn push(&mut self, pos: Vec3, size: Vec3) {
        if size.y < 1.0 {
            return;
        }
        let half = Vec2::new(size.x, size.z) * 0.5;
        let at = Vec2::new(pos.x, pos.z);
        self.walls.push(Aabb {
            min: at - half,
            max: at + half,
        });
    }

    /// True when a body of `radius` centred on `p` overlaps any wall or door.
    pub fn blocked(&self, p: Vec2, radius: f32) -> bool {
        self.walls
            .iter()
            .chain(&self.doors)
            .any(|wall| wall.overlaps(p, radius))
    }

    /// Rebuild the door list from the pivots. Called after doors swing.
    pub fn set_doors(&mut self, doors: Vec<Aabb>) {
        self.doors = doors;
    }
}

/// The photograph on the partition wall.
#[derive(Component)]
pub struct Photo;

/// A hinged door. The pivot sits on the hinge, the slab hangs off it.
#[derive(Component)]
pub struct Door {
    pub open: bool,
    pub locked: bool,
    pub kind: DoorKind,
    /// Slab centre in the pivot's local space.
    pub offset: Vec3,
    /// Half width (across the door) and half thickness.
    pub half: Vec2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorKind {
    House,
    Stall,
}

/// Furniture that sits in a different place in a different memory.
#[derive(Component)]
pub struct Furniture {
    pub home: Vec3,
}

/// The lamp over the barn door. The knocking is its only light.
#[derive(Component)]
pub struct KnockLight;

/// What the player has worked out so far.
#[derive(Resource, Default)]
pub struct Story {
    pub photo_read: bool,
    /// Knocks delivered so far, 0..=6. Three, a pause, three more.
    pub knocks: u8,
    pub knock_t: f32,
}

const KNOCK_GAP: f32 = 0.42;
const KNOCK_PAUSE: f32 = 1.1;

pub struct HouseMaterials {
    pub wood: Handle<StandardMaterial>,
    pub stone: Handle<StandardMaterial>,
    pub dirt: Handle<StandardMaterial>,
    pub cloth: Handle<StandardMaterial>,
    pub photo: Handle<StandardMaterial>,
}

/// Interior is 9.6 x 9.6 m, split in two by a partition at z = 17.
pub fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    colliders: &mut Colliders,
    mats: &HouseMaterials,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mut wall =
        |commands: &mut Commands, pos: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(pos).with_scale(size),
            ));
            colliders.push(pos, size);
        };

    // Floor and roof.
    wall(
        commands,
        Vec3::new(0.0, -0.05, 17.0),
        Vec3::new(10.4, 0.1, 10.4),
        &mats.dirt,
    );
    wall(
        commands,
        Vec3::new(0.0, 3.1, 17.0),
        Vec3::new(10.6, 0.2, 10.6),
        &mats.stone,
    );

    // North wall: door gap in the middle, windows either side of it.
    for (x, z, sx, sz) in [
        (-3.2, 12.0, 3.8, 0.2), // west of the door
        (3.2, 12.0, 3.8, 0.2),  // east of the door
    ] {
        wall(
            commands,
            Vec3::new(x, 1.5, z),
            Vec3::new(sx, 3.0, sz),
            &mats.wood,
        );
    }
    // Lintel over the door.
    wall(
        commands,
        Vec3::new(0.0, 2.7, 12.0),
        Vec3::new(2.6, 0.6, 0.2),
        &mats.wood,
    );

    // Side walls, each with one window: two segments plus a sill and a lintel.
    for side in [-5.2f32, 5.2] {
        wall(
            commands,
            Vec3::new(side, 1.5, 13.4),
            Vec3::new(0.2, 3.0, 2.8),
            &mats.wood,
        );
        wall(
            commands,
            Vec3::new(side, 1.5, 19.4),
            Vec3::new(0.2, 3.0, 5.2),
            &mats.wood,
        );
        wall(
            commands,
            Vec3::new(side, 0.5, 16.0),
            Vec3::new(0.2, 1.0, 1.2),
            &mats.wood,
        );
        wall(
            commands,
            Vec3::new(side, 2.6, 16.0),
            Vec3::new(0.2, 0.8, 1.2),
            &mats.wood,
        );
    }
    // South wall.
    wall(
        commands,
        Vec3::new(0.0, 1.5, 22.0),
        Vec3::new(10.6, 3.0, 0.2),
        &mats.wood,
    );

    // Partition with a doorway on the west side.
    wall(
        commands,
        Vec3::new(-1.8, 1.5, 17.0),
        Vec3::new(6.8, 3.0, 0.2),
        &mats.wood,
    );
    wall(
        commands,
        Vec3::new(4.2, 1.5, 17.0),
        Vec3::new(2.0, 3.0, 0.2),
        &mats.wood,
    );

    // The door, hinged at x = -1.3 so it swings out into the yard.
    let pivot = commands
        .spawn((
            Transform::from_xyz(-1.3, 0.0, 12.0),
            Visibility::default(),
            Door {
                open: false,
                locked: false,
                kind: DoorKind::House,
                offset: Vec3::new(1.3, 1.2, 0.0),
                half: Vec2::new(1.3, 0.04),
            },
        ))
        .id();
    // The hinge is at the edge and below eye level; this invisible handle is
    // what the crosshair actually reaches for.
    commands.spawn((
        Transform::from_xyz(0.0, 1.2, 12.1),
        Visibility::Inherited,
        Interactable {
            act: Act::Door(DoorKind::House),
            chapter: None,
        },
    ));
    let slab = commands
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mats.wood.clone()),
            Transform::from_xyz(1.3, 1.2, 0.0).with_scale(Vec3::new(2.6, 2.4, 0.08)),
        ))
        .id();
    commands.entity(pivot).add_child(slab);

    // Furniture. `home` is where it belongs; `apply_house` moves it when the
    // memory is wrong about the room.
    for (pos, size, mat) in [
        (
            Vec3::new(2.6, 0.4, 19.6),
            Vec3::new(1.6, 0.8, 0.9),
            &mats.wood,
        ), // table
        (
            Vec3::new(2.0, 0.25, 18.7),
            Vec3::new(0.4, 0.5, 0.4),
            &mats.wood,
        ), // chair
        (
            Vec3::new(3.2, 0.25, 18.7),
            Vec3::new(0.4, 0.5, 0.4),
            &mats.wood,
        ), // chair
        (
            Vec3::new(-3.8, 0.6, 20.4),
            Vec3::new(1.2, 1.2, 1.0),
            &mats.stone,
        ), // stove
        (
            Vec3::new(-3.4, 0.35, 20.2),
            Vec3::new(1.1, 0.7, 2.0),
            &mats.cloth,
        ), // bed
    ] {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos).with_scale(size),
            Furniture { home: pos },
        ));
        colliders.push(pos, size);
    }

    // The photograph, on the partition, facing the front room.
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(0.62, 0.46))),
        MeshMaterial3d(mats.photo.clone()),
        Transform::from_xyz(-3.2, 1.65, 12.15),
        NotShadowCaster,
        Photo,
        Interactable {
            act: Act::Photo,
            chapter: None,
        },
    ));

    // One warm lamp for the whole house.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.78, 0.5),
            intensity: 320_000.0,
            range: 14.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.0, 2.7, 16.0),
        Bulb {
            base: 320_000.0,
            rim: false,
        },
    ));

    // The knocking light hangs over the barn door, dead until something answers.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.85, 0.6),
            intensity: 0.0,
            range: 18.0,
            ..default()
        },
        Transform::from_xyz(0.0, 2.4, 6.4),
        KnockLight,
    ));
}

/// Houses the player inside the front room, facing the door.
pub fn spawn_point() -> Vec3 {
    Vec3::new(0.0, crate::EYE_HEIGHT, 16.3)
}

/// Three knocks, a pause, three more. The sound is in `audio`; this is the
/// lamp over the barn door that answers, and it only answers in chapter one.
pub fn knocks(
    time: Res<Time>,
    game: Res<Game>,
    mut story: ResMut<Story>,
    mut lights: Query<&mut PointLight, With<KnockLight>>,
    mut sfx: MessageWriter<crate::audio::Sfx>,
) {
    if game.mode != Mode::Playing
        || game.chapter != crate::game::Chapter::One
        || !story.photo_read
        || story.knocks >= 6
    {
        for mut light in &mut lights {
            light.intensity = 0.0;
        }
        return;
    }
    story.knock_t += time.delta_secs();
    let gap = if story.knocks == 3 {
        KNOCK_PAUSE
    } else {
        KNOCK_GAP
    };
    if story.knock_t >= gap {
        story.knock_t = 0.0;
        story.knocks += 1;
        // Three knocks, a pause, three more: one cue at each group.
        if story.knocks == 1 || story.knocks == 4 {
            sfx.write(crate::audio::Sfx::Knock);
        }
    }
    // Each knock is a short flash, not a held light.
    let flash = (story.knock_t / gap).clamp(0.0, 1.0);
    let level = if flash < 0.25 { 1.0 - flash * 4.0 } else { 0.0 };
    for mut light in &mut lights {
        light.intensity = 260_000.0 * level;
    }
}

/// Doors swing instead of snapping.
pub fn swing(time: Res<Time>, mut doors: Query<(&mut Transform, &Door)>) {
    let target_speed = 2.4;
    for (mut transform, door) in &mut doors {
        let goal = if door.open { -1.45 } else { 0.0 };
        let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
        let step = (goal - yaw).clamp(
            -target_speed * time.delta_secs(),
            target_speed * time.delta_secs(),
        );
        transform.rotation = Quat::from_rotation_y(yaw + step);
    }
}

/// A closed door's footprint in world space. Only the y rotation matters.
pub fn door_aabb(pivot: &Transform, door: &Door) -> Aabb {
    let (yaw, _, _) = pivot.rotation.to_euler(EulerRot::YXZ);
    let (sin, cos) = yaw.sin_cos();
    let offset = Vec2::new(
        door.offset.x * cos + door.offset.z * sin,
        -door.offset.x * sin + door.offset.z * cos,
    );
    let centre = Vec2::new(pivot.translation.x, pivot.translation.z) + offset;
    let half = Vec2::new(
        door.half.x * cos.abs() + door.half.y * sin.abs(),
        door.half.x * sin.abs() + door.half.y * cos.abs(),
    );
    Aabb {
        min: centre - half,
        max: centre + half,
    }
}

/// Keep the door colliders equal to the slabs the player can see.
pub fn sync_doors(mut colliders: ResMut<Colliders>, doors: Query<(&Transform, &Door)>) {
    let closed = doors
        .iter()
        .filter(|(_, door)| !door.open)
        .map(|(transform, door)| door_aabb(transform, door))
        .collect();
    colliders.set_doors(closed);
}

/// The photograph is the only thing that both moves and hides.
type Photos<'w, 's> = Query<
    'w,
    's,
    (&'static mut Visibility, &'static mut Transform),
    (With<Photo>, Without<Furniture>),
>;

/// What the memory does to the house: the photo and the furniture. Doors are
/// the player's business now, so the chapter change leaves them alone.
pub fn apply_house(
    state: Res<MemoryState>,
    farm: Res<crate::memory::FarmMemory>,
    story: Res<Story>,
    mut photos: Photos,
    mut furniture: Query<(&mut Transform, &Furniture), Without<Photo>>,
) {
    if !state.is_changed() && !farm.is_changed() && !story.is_changed() {
        return;
    }
    let kind = state.kind;

    // The photograph survives as long as someone still remembers the faces.
    let (visible, mut tilt) = match kind {
        MemoryKind::Happy => (true, 0.0),
        MemoryKind::Distorted => (true, -0.14),
        MemoryKind::Corrupted => (farm.dips < 4, 0.22),
        MemoryKind::Forgotten => (false, 0.0),
    };
    // Once he has read the back of it, the photograph never hangs straight again.
    if story.photo_read {
        tilt += 0.17;
    }
    for (mut visibility, mut transform) in &mut photos {
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
        transform.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(tilt);
    }

    // In a wrong memory the furniture is not where he left it.
    let shift = match kind {
        MemoryKind::Happy => Vec3::ZERO,
        MemoryKind::Distorted => Vec3::new(0.35, 0.0, -0.5),
        MemoryKind::Corrupted => Vec3::new(-0.8, 0.0, 0.9),
        MemoryKind::Forgotten => Vec3::new(1.6, 0.0, 1.2),
    };
    for (mut transform, item) in &mut furniture {
        transform.translation = item.home + shift;
    }
}

/// Keep the player out of walls. Axis-separated so sliding along a wall works.
pub fn move_with_collision(transform: &mut Transform, step: Vec3, colliders: &Colliders) {
    const RADIUS: f32 = 0.28;
    const YARD: f32 = 30.0;
    let next = Vec2::new(
        (transform.translation.x + step.x).clamp(-YARD, YARD),
        (transform.translation.z + step.z).clamp(-YARD, YARD),
    );
    if !colliders.blocked(Vec2::new(next.x, transform.translation.z), RADIUS) {
        transform.translation.x = next.x;
    }
    if !colliders.blocked(Vec2::new(transform.translation.x, next.y), RADIUS) {
        transform.translation.z = next.y;
    }
    transform.translation.y = crate::EYE_HEIGHT;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door(open: bool) -> Door {
        Door {
            open,
            locked: false,
            kind: DoorKind::House,
            offset: Vec3::new(1.3, 1.2, 0.0),
            half: Vec2::new(1.3, 0.04),
        }
    }

    #[test]
    fn a_closed_door_blocks_its_doorway() {
        let mut colliders = Colliders::default();
        let pivot = Transform::from_xyz(-1.3, 0.0, 12.0);
        colliders.set_doors(vec![door_aabb(&pivot, &door(false))]);
        // The gap in the farmhouse wall is x -1.3..1.3; the closed slab fills it.
        assert!(colliders.blocked(Vec2::new(0.0, 12.0), 0.28));
        assert!(colliders.blocked(Vec2::new(1.0, 12.0), 0.28));
    }

    #[test]
    fn an_open_door_leaves_the_doorway_walkable() {
        let mut colliders = Colliders::default();
        // `swing` rotates the pivot to -1.45 rad; the slab then hangs inside.
        let pivot =
            Transform::from_xyz(-1.3, 0.0, 12.0).with_rotation(Quat::from_rotation_y(-1.45));
        colliders.set_doors(vec![door_aabb(&pivot, &door(true))]);
        assert!(!colliders.blocked(Vec2::new(0.5, 12.0), 0.28));
    }

    #[test]
    fn walls_block_but_floors_do_not() {
        let mut colliders = Colliders::default();
        colliders.push(Vec3::new(0.0, 1.5, 3.0), Vec3::new(2.0, 3.0, 0.2));
        colliders.push(Vec3::new(0.0, -0.05, 0.0), Vec3::new(20.0, 0.1, 20.0));
        assert!(colliders.blocked(Vec2::new(0.0, 3.0), 0.2));
        assert!(!colliders.blocked(Vec2::new(0.0, 8.0), 0.2));
    }
}
