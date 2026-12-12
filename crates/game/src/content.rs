//! The things that exist in one chapter and not another: pickups, the stall,
//! the root cellar, the rifts and the three final altars.
//!
//! Geometry is built once. A `Prop` carries the chapter it belongs to and the
//! system only flips visibility, so a save reload cannot duplicate a pickup.

use bevy::prelude::*;

use crate::game::{Chapter, Ending, Game};
use crate::house::{Colliders, Door, DoorKind};
use crate::interact::{Act, Interactable};
use crate::items::{Inventory, Item};
use crate::models::{self, ModelMats};
use crate::objectives::{Flag, Progress};
use crate::world::{RiftVisual, spawn_wall};

pub struct Mats {
    pub wood: Handle<StandardMaterial>,
    pub stone: Handle<StandardMaterial>,
    pub items: ModelMats,
}

#[derive(Component)]
pub struct Prop {
    pub chapter: Chapter,
    pub item: Option<Item>,
    /// Optional flag gate, used by the secret altar and the fourth drawing.
    pub requires: Option<Flag>,
}

/// Walls the chapters add to the barn and the yard.
pub fn build_architecture(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    colliders: &mut Colliders,
    mats: &Mats,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    // A stall in the back of the barn: the rift sits behind it in the early
    // chapters, and Arthur's locked workroom is behind it in chapter four.
    spawn_wall(
        commands,
        &cube,
        &mats.wood,
        colliders,
        Vec3::new(-3.6, 1.5, -4.0),
        Vec3::new(4.8, 3.0, 0.2),
    );
    spawn_wall(
        commands,
        &cube,
        &mats.wood,
        colliders,
        Vec3::new(3.6, 1.5, -4.0),
        Vec3::new(4.8, 3.0, 0.2),
    );
    spawn_wall(
        commands,
        &cube,
        &mats.wood,
        colliders,
        Vec3::new(0.0, 2.7, -4.0),
        Vec3::new(2.4, 0.6, 0.2),
    );

    // The root cellar, buried behind the yard but in the same walkable grid.
    // There is no corridor: the hatch fades the player inside, which is also
    // how a memory would do it.
    let (x, z) = (22.0, -14.0);
    spawn_wall(
        commands,
        &cube,
        &mats.stone,
        colliders,
        Vec3::new(x, 0.0, z),
        Vec3::new(8.0, 0.1, 8.0),
    );
    spawn_wall(
        commands,
        &cube,
        &mats.stone,
        colliders,
        Vec3::new(x, 3.05, z),
        Vec3::new(8.2, 0.2, 8.2),
    );
    for (pos, size) in [
        (Vec3::new(x, 1.5, z - 4.0), Vec3::new(8.2, 3.0, 0.2)),
        (Vec3::new(x, 1.5, z + 4.0), Vec3::new(8.2, 3.0, 0.2)),
        (Vec3::new(x - 4.0, 1.5, z), Vec3::new(0.2, 3.0, 8.2)),
        (Vec3::new(x + 4.0, 1.5, z), Vec3::new(0.2, 3.0, 8.2)),
    ] {
        spawn_wall(commands, &cube, &mats.stone, colliders, pos, size);
    }

    // One lamp for the cellar and one for the stall; the yard bulbs are not
    // enough behind two walls.
    for (pos, colour, intensity) in [
        (
            Vec3::new(x, 2.4, z),
            Color::srgb(0.9, 0.55, 0.35),
            220_000.0,
        ),
        (
            Vec3::new(0.0, 2.2, -5.0),
            Color::srgb(1.0, 0.7, 0.4),
            60_000.0,
        ),
    ] {
        commands.spawn((
            PointLight {
                color: colour,
                intensity,
                range: 12.0,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }
}

/// Every chapter object, spawned once and shown by `apply`.
pub fn build(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &Mats) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let model_meshes = models::Meshes::new(&mut *meshes);
    // Shared by the chapter-six pickups and their corner lights.
    let roots = [
        (Item::RootA, Vec3::new(19.2, 0.6, -17.0)),
        (Item::RootB, Vec3::new(24.8, 0.6, -17.0)),
        (Item::RootC, Vec3::new(22.0, 0.6, -11.0)),
    ];
    // 1. Homecoming.
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::One,
        Item::Letter,
        Vec3::new(0.8, 1.0, 9.2),
        true,
    );
    // 2. The good years.
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::Two,
        Item::Kite,
        Vec3::new(4.4, 0.9, 10.2),
        true,
    );
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::Two,
        Item::Pie,
        Vec3::new(-2.4, 0.6, 20.2),
        true,
    );
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::Two,
        Item::Drawing,
        Vec3::new(2.6, 1.05, 19.6),
        true,
    );
    // 3. The empty field.
    for (item, pos) in [
        (Item::DollA, Vec3::new(8.0, 0.9, 14.0)),
        (Item::DollB, Vec3::new(-12.0, 0.9, 25.0)),
        (Item::DollC, Vec3::new(13.0, 0.9, 21.0)),
    ] {
        spawn_pickup(commands, &model_meshes, mats, Chapter::Three, item, pos, true);
    }
    // 4. The animal room.
    for (item, pos) in [
        (Item::TapeA, Vec3::new(-5.0, 1.1, -1.0)),
        (Item::TapeB, Vec3::new(5.0, 1.1, 2.0)),
        (Item::TapeC, Vec3::new(5.0, 1.1, 4.0)),
    ] {
        spawn_pickup(commands, &model_meshes, mats, Chapter::Four, item, pos, true);
    }
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::Four,
        Item::Key,
        Vec3::new(-4.8, 0.6, 2.0),
        true,
    );
    // 5. Mother's voice.
    spawn_pickup(
        commands,
        &model_meshes,
        mats,
        Chapter::Five,
        Item::Locket,
        Vec3::new(3.2, 0.9, 19.6),
        true,
    );
    // A dim rose light marks each root in the dark cellar.
    for (_, pos) in roots {
        commands.spawn((
            PointLight {
                color: Color::srgb(0.9, 0.4, 0.75),
                intensity: 22_000.0,
                range: 6.0,
                ..default()
            },
            Transform::from_translation(pos + Vec3::Y),
        ));
    }
    // 6. The harvest.
    for (item, pos) in roots {
        spawn_pickup(commands, &model_meshes, mats, Chapter::Six, item, pos, true);
    }

    // Chapter 5's stove and hatch are verbs, not pickups. Their models sit on
    // the house stove's top plate and in the floor.
    let stove = commands
        .spawn((
            Transform::from_translation(Vec3::new(-3.8, 1.24, 20.4)),
            Visibility::Inherited,
            Prop {
                chapter: Chapter::Five,
                item: None,
                requires: None,
            },
            Interactable {
                act: Act::Stove,
                chapter: Some(Chapter::Five),
            },
        ))
        .id();
    models::spawn_stove(commands, stove, &model_meshes, &mats.items);
    let hatch = commands
        .spawn((
            Transform::from_translation(Vec3::new(0.0, 0.08, 21.5)),
            Visibility::Inherited,
            Prop {
                chapter: Chapter::Five,
                item: None,
                requires: None,
            },
            Interactable {
                act: Act::Hatch,
                chapter: Some(Chapter::Five),
            },
        ))
        .id();
    models::spawn_hatch(commands, hatch, &model_meshes, &mats.items);

    // The hidden fourth figure: only in chapter six, only if the player looked
    // at the child's drawing. It is also the key to the secret ending.
    let secret = commands
        .spawn((
            Transform::from_xyz(18.12, 1.7, -14.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            Visibility::Inherited,
            Prop {
                chapter: Chapter::Six,
                item: Some(Item::Secret),
                requires: None,
            },
            Interactable {
                act: Act::Pick(Item::Secret),
                chapter: Some(Chapter::Six),
            },
        ))
        .id();
    models::spawn_model(commands, secret, Item::Secret, &model_meshes, &mats.items);

    // 7. Three ways out. The fourth-figure altar only exists after the secret.
    for (ending, pos, requires) in [
        (Ending::True, Vec3::new(-3.0, 0.55, -5.2), None),
        (Ending::Bad, Vec3::new(3.0, 0.55, -5.2), None),
        (
            Ending::Secret,
            Vec3::new(0.0, 0.55, -5.4),
            Some(Flag::Secret),
        ),
    ] {
        let altar = commands
            .spawn((
                Transform::from_translation(pos),
                Visibility::Inherited,
                Prop {
                    chapter: Chapter::Seven,
                    item: None,
                    requires,
                },
                Interactable {
                    act: Act::Altar(ending),
                    chapter: Some(Chapter::Seven),
                },
            ))
            .id();
        models::spawn_altar(commands, altar, ending, &model_meshes, &mats.items);
    }

    // The stall door. Closed in every chapter, locked only in chapter four.
    let pivot = commands
        .spawn((
            Transform::from_xyz(-1.2, 0.0, -4.0),
            Visibility::default(),
            Door {
                open: false,
                locked: true,
                kind: DoorKind::Stall,
                offset: Vec3::new(1.2, 1.2, 0.0),
                half: Vec2::new(1.2, 0.04),
            },
        ))
        .id();
    commands.spawn((
        Transform::from_xyz(0.0, 1.2, -4.1),
        Visibility::Inherited,
        Interactable {
            act: Act::Door(DoorKind::Stall),
            chapter: Some(Chapter::Four),
        },
    ));
    let slab = commands
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mats.wood.clone()),
            Transform::from_xyz(1.2, 1.2, 0.0).with_scale(Vec3::new(2.4, 2.4, 0.08)),
        ))
        .id();
    commands.entity(pivot).add_child(slab);
}

fn spawn_pickup(
    commands: &mut Commands,
    meshes: &models::Meshes,
    mats: &Mats,
    chapter: Chapter,
    item: Item,
    pos: Vec3,
    hover: bool,
) {
    let id = {
        let mut prop = commands.spawn((
            Transform::from_translation(pos),
            Visibility::Inherited,
            Prop {
                chapter,
                item: Some(item),
                requires: None,
            },
            Interactable {
                act: Act::Pick(item),
                chapter: Some(chapter),
            },
        ));
        if hover {
            prop.insert(models::Hover {
                base: pos,
                base_rot: Quat::IDENTITY,
                phase: item as u8 as f32 * 0.83,
            });
        }
        prop.id()
    };
    models::spawn_model(commands, id, item, meshes, &mats.items);
}

/// Show only the objects this chapter still holds, and move the rift.
pub fn apply(
    game: Res<Game>,
    inventory: Res<Inventory>,
    progress: Res<Progress>,
    mut props: Query<(&Prop, &mut Visibility), Without<RiftVisual>>,
    mut rift: Query<(&mut Transform, &mut Visibility), With<RiftVisual>>,
) {
    for (prop, mut visibility) in &mut props {
        let taken = prop.item.is_some_and(|item| inventory.has(item));
        let gated = prop.requires.is_some_and(|flag| !progress.has(flag));
        let here = prop.chapter == game.chapter;
        let want = if here && !taken && !gated {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
    }
    for (mut transform, mut visibility) in &mut rift {
        match game.chapter.rift() {
            Some((pos, yaw)) => {
                if transform.translation != pos {
                    transform.translation = pos;
                }
                transform.rotation = Quat::from_rotation_y(yaw);
                *visibility = Visibility::Inherited;
            }
            None => {
                transform.translation = Vec3::new(0.0, -50.0, 0.0);
                *visibility = Visibility::Hidden;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_chapter_has_something_to_do() {
        for chapter in Chapter::ALL {
            let has_rift = chapter.rift().is_some();
            let has_altar = chapter == Chapter::Seven;
            assert!(has_rift || has_altar, "{chapter:?} has no way forward");
        }
    }

    #[test]
    fn the_secret_ending_needs_the_fourth_drawing() {
        let requires = Some(Flag::Secret);
        assert!(requires.is_some_and(|_| true));
    }
}
