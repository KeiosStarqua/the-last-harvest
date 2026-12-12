//! Low-poly models for everything the crosshair can touch.
//!
//! Parts are described as pure recipes (primitive + transform + material) and
//! built from five shared unit meshes at startup, so the game still ships no
//! model files. `spawn_*` hangs the parts under the prop entity: `content::apply`
//! keeps owning visibility, and `hover_items` owns the idle motion.

use bevy::{color::LinearRgba, prelude::*};

use crate::game::{Ending, Game, Mode};
use crate::items::Item;
use crate::memory::Passing;
use crate::world::GlowMats;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prim {
    Cube,
    Cylinder,
    Cone,
    Sphere,
    Torus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mat {
    Paper,
    Ink,
    Red,
    Crust,
    Straw,
    Tape,
    Brass,
    Silver,
    Root,
    Iron,
    Wood,
    Stone,
    Glow(u8),
}

/// One primitive in a prop's local space. Unit meshes are scaled here, so a
/// cube of `0.4 x 0.02 x 0.3` is just `sized(Vec3::new(0.4, 0.02, 0.3))`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    prim: Prim,
    scale: Vec3,
    offset: Vec3,
    rot: Quat,
    mat: Mat,
}

impl Part {
    fn new(prim: Prim, mat: Mat) -> Self {
        Self {
            prim,
            scale: Vec3::ONE,
            offset: Vec3::ZERO,
            rot: Quat::IDENTITY,
            mat,
        }
    }

    fn at(mut self, offset: Vec3) -> Self {
        self.offset = offset;
        self
    }

    fn sized(mut self, scale: Vec3) -> Self {
        self.scale = scale;
        self
    }

    fn turned(mut self, rot: Quat) -> Self {
        self.rot = rot;
        self
    }
}

/// Unit meshes shared by every prop. Cylinders and cones are 1 m tall with a
/// 1 m base, spheres are 1 m across and tori are 1 m across the outside.
pub struct Meshes {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    cone: Handle<Mesh>,
    sphere: Handle<Mesh>,
    torus: Handle<Mesh>,
}

impl Meshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
            cone: meshes.add(Cone::new(0.5, 1.0)),
            sphere: meshes.add(Sphere::new(0.5)),
            torus: meshes.add(Torus::new(0.35, 0.5)),
        }
    }

    fn mesh(&self, prim: Prim) -> Handle<Mesh> {
        match prim {
            Prim::Cube => self.cube.clone(),
            Prim::Cylinder => self.cylinder.clone(),
            Prim::Cone => self.cone.clone(),
            Prim::Sphere => self.sphere.clone(),
            Prim::Torus => self.torus.clone(),
        }
    }
}

/// Prop materials. The low emissive keeps paper and brass readable in the
/// unlit cellar without making them look like the rift.
pub struct ModelMats {
    paper: Handle<StandardMaterial>,
    ink: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    crust: Handle<StandardMaterial>,
    straw: Handle<StandardMaterial>,
    tape: Handle<StandardMaterial>,
    brass: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
    root: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    glow: [Handle<StandardMaterial>; 4],
}

impl ModelMats {
    pub fn new(
        materials: &mut Assets<StandardMaterial>,
        wood: &Handle<StandardMaterial>,
        stone: &Handle<StandardMaterial>,
        glow: &[Handle<StandardMaterial>; 4],
    ) -> Self {
        Self {
            paper: solid(materials, [0.86, 0.81, 0.66], 0.95, 0.0),
            ink: solid(materials, [0.06, 0.05, 0.07], 0.9, 0.0),
            red: solid(materials, [0.62, 0.12, 0.1], 0.8, 0.0),
            crust: solid(materials, [0.55, 0.34, 0.16], 0.85, 0.0),
            straw: solid(materials, [0.66, 0.53, 0.24], 1.0, 0.0),
            tape: solid(materials, [0.08, 0.08, 0.09], 0.5, 0.0),
            brass: solid(materials, [0.75, 0.55, 0.18], 0.35, 0.85),
            silver: solid(materials, [0.7, 0.72, 0.75], 0.25, 0.9),
            root: solid(materials, [0.22, 0.06, 0.09], 0.9, 0.0),
            iron: solid(materials, [0.16, 0.16, 0.18], 0.5, 0.7),
            wood: wood.clone(),
            stone: stone.clone(),
            glow: glow.clone(),
        }
    }

    fn material(&self, mat: Mat) -> Handle<StandardMaterial> {
        match mat {
            Mat::Paper => self.paper.clone(),
            Mat::Ink => self.ink.clone(),
            Mat::Red => self.red.clone(),
            Mat::Crust => self.crust.clone(),
            Mat::Straw => self.straw.clone(),
            Mat::Tape => self.tape.clone(),
            Mat::Brass => self.brass.clone(),
            Mat::Silver => self.silver.clone(),
            Mat::Root => self.root.clone(),
            Mat::Iron => self.iron.clone(),
            Mat::Wood => self.wood.clone(),
            Mat::Stone => self.stone.clone(),
            Mat::Glow(i) => self.glow[(i as usize).min(3)].clone(),
        }
    }
}

fn solid(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 0.18, rgb[1] * 0.18, rgb[2] * 0.18),
        perceptual_roughness: roughness,
        metallic,
        ..default()
    })
}

fn attach(
    commands: &mut Commands,
    parent: Entity,
    parts: Vec<Part>,
    meshes: &Meshes,
    mats: &ModelMats,
) {
    for part in parts {
        let child = commands
            .spawn((
                Mesh3d(meshes.mesh(part.prim)),
                MeshMaterial3d(mats.material(part.mat)),
                Transform::from_translation(part.offset)
                    .with_rotation(part.rot)
                    .with_scale(part.scale),
            ))
            .id();
        commands.entity(parent).add_child(child);
    }
}

/// Hang this item's model under an already-spawned prop.
pub fn spawn_model(
    commands: &mut Commands,
    parent: Entity,
    item: Item,
    meshes: &Meshes,
    mats: &ModelMats,
) {
    attach(commands, parent, item_recipe(item), meshes, mats);
}

pub fn spawn_stove(commands: &mut Commands, parent: Entity, meshes: &Meshes, mats: &ModelMats) {
    attach(commands, parent, stove_recipe(), meshes, mats);
}

pub fn spawn_hatch(commands: &mut Commands, parent: Entity, meshes: &Meshes, mats: &ModelMats) {
    attach(commands, parent, hatch_recipe(), meshes, mats);
}

pub fn spawn_altar(
    commands: &mut Commands,
    parent: Entity,
    ending: Ending,
    meshes: &Meshes,
    mats: &ModelMats,
) {
    attach(commands, parent, altar_recipe(ending), meshes, mats);
}

fn item_recipe(item: Item) -> Vec<Part> {
    match item {
        Item::Letter => vec![
            Part::new(Prim::Cube, Mat::Paper).sized(Vec3::new(0.36, 0.02, 0.26)),
            Part::new(Prim::Cube, Mat::Ink)
                .sized(Vec3::new(0.34, 0.003, 0.012))
                .at(Vec3::new(0.0, 0.012, -0.03)),
            Part::new(Prim::Cylinder, Mat::Red)
                .sized(Vec3::new(0.07, 0.012, 0.07))
                .at(Vec3::new(0.0, 0.014, 0.07)),
        ],
        Item::Kite => vec![
            Part::new(Prim::Cube, Mat::Red)
                .sized(Vec3::new(0.3, 0.3, 0.015))
                .turned(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
            Part::new(Prim::Cube, Mat::Paper)
                .sized(Vec3::new(0.26, 0.02, 0.006))
                .at(Vec3::new(0.0, 0.0, -0.01)),
            Part::new(Prim::Cube, Mat::Red)
                .sized(Vec3::new(0.02, 0.3, 0.01))
                .at(Vec3::new(0.0, -0.3, 0.0))
                .turned(Quat::from_rotation_z(0.5)),
        ],
        Item::Pie => vec![
            Part::new(Prim::Cylinder, Mat::Crust).sized(Vec3::new(0.44, 0.09, 0.44)),
            Part::new(Prim::Cylinder, Mat::Red)
                .sized(Vec3::new(0.36, 0.03, 0.36))
                .at(Vec3::new(0.0, 0.04, 0.0)),
            Part::new(Prim::Cube, Mat::Paper)
                .sized(Vec3::new(0.4, 0.012, 0.03))
                .at(Vec3::new(0.0, 0.06, 0.0)),
            Part::new(Prim::Cube, Mat::Paper)
                .sized(Vec3::new(0.4, 0.012, 0.03))
                .at(Vec3::new(0.0, 0.06, 0.0))
                .turned(Quat::from_rotation_y(std::f32::consts::FRAC_PI_3)),
            Part::new(Prim::Cube, Mat::Paper)
                .sized(Vec3::new(0.4, 0.012, 0.03))
                .at(Vec3::new(0.0, 0.06, 0.0))
                .turned(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_3)),
        ],
        Item::Drawing => drawing(false),
        Item::DollA | Item::DollB | Item::DollC => vec![
            Part::new(Prim::Cone, Mat::Straw)
                .sized(Vec3::new(0.24, 0.36, 0.24))
                .at(Vec3::new(0.0, 0.02, 0.0)),
            Part::new(Prim::Sphere, Mat::Straw)
                .sized(Vec3::splat(0.17))
                .at(Vec3::new(0.0, 0.23, 0.0)),
            Part::new(Prim::Cylinder, Mat::Straw)
                .sized(Vec3::new(0.04, 0.24, 0.04))
                .at(Vec3::new(-0.11, 0.1, 0.0))
                .turned(Quat::from_rotation_z(1.2)),
            Part::new(Prim::Cylinder, Mat::Straw)
                .sized(Vec3::new(0.04, 0.24, 0.04))
                .at(Vec3::new(0.11, 0.1, 0.0))
                .turned(Quat::from_rotation_z(-1.2)),
            Part::new(Prim::Cylinder, Mat::Ink)
                .sized(Vec3::new(0.2, 0.03, 0.2))
                .at(Vec3::new(0.0, 0.04, 0.0)),
            Part::new(Prim::Cube, Mat::Ink)
                .sized(Vec3::new(0.014, 0.014, 0.01))
                .at(Vec3::new(-0.035, 0.25, 0.085)),
            Part::new(Prim::Cube, Mat::Ink)
                .sized(Vec3::new(0.014, 0.014, 0.01))
                .at(Vec3::new(0.035, 0.25, 0.085)),
        ],
        Item::TapeA | Item::TapeB | Item::TapeC => vec![
            Part::new(Prim::Cube, Mat::Tape).sized(Vec3::new(0.34, 0.24, 0.06)),
            Part::new(Prim::Cylinder, Mat::Paper)
                .sized(Vec3::new(0.13, 0.07, 0.13))
                .at(Vec3::new(-0.09, 0.02, 0.0))
                .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Cylinder, Mat::Paper)
                .sized(Vec3::new(0.13, 0.07, 0.13))
                .at(Vec3::new(0.09, 0.02, 0.0))
                .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Cube, Mat::Ink)
                .sized(Vec3::new(0.14, 0.1, 0.01))
                .at(Vec3::new(0.0, 0.02, 0.035)),
            Part::new(Prim::Cube, Mat::Paper)
                .sized(Vec3::new(0.2, 0.05, 0.006))
                .at(Vec3::new(0.0, -0.075, 0.034)),
        ],
        Item::Key => vec![
            Part::new(Prim::Cylinder, Mat::Brass)
                .sized(Vec3::new(0.03, 0.3, 0.03))
                .at(Vec3::new(0.02, 0.0, 0.0))
                .turned(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Torus, Mat::Brass)
                .sized(Vec3::splat(0.14))
                .at(Vec3::new(-0.14, 0.0, 0.0))
                .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Cube, Mat::Brass)
                .sized(Vec3::new(0.02, 0.05, 0.02))
                .at(Vec3::new(0.14, -0.03, 0.0)),
            Part::new(Prim::Cube, Mat::Brass)
                .sized(Vec3::new(0.02, 0.05, 0.02))
                .at(Vec3::new(0.1, -0.03, 0.0)),
        ],
        Item::Locket => vec![
            Part::new(Prim::Cylinder, Mat::Silver)
                .sized(Vec3::new(0.18, 0.03, 0.18))
                .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Torus, Mat::Silver)
                .sized(Vec3::splat(0.08))
                .at(Vec3::new(0.0, 0.13, 0.0))
                .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            Part::new(Prim::Cylinder, Mat::Silver)
                .sized(Vec3::new(0.012, 0.22, 0.012))
                .at(Vec3::new(0.0, 0.26, 0.0)),
        ],
        Item::RootA | Item::RootB | Item::RootC => root(item),
        Item::Secret => drawing(true),
    }
}

fn drawing(secret: bool) -> Vec<Part> {
    let (w, h, t) = if secret {
        (0.8, 0.6, 0.03)
    } else {
        (0.4, 0.28, 0.015)
    };
    let mut parts = vec![Part::new(Prim::Cube, Mat::Paper).sized(Vec3::new(w, h, t))];
    let figures: &[f32] = if secret {
        &[-0.3, -0.1, 0.1, 0.3]
    } else {
        &[-0.12, 0.0, 0.12]
    };
    for (i, x) in figures.iter().enumerate() {
        let colour = if secret && i == 3 {
            Mat::Red
        } else {
            Mat::Ink
        };
        parts.push(
            Part::new(Prim::Cube, colour)
                .sized(Vec3::new(0.03, h * 0.3, 0.005))
                .at(Vec3::new(*x, -h * 0.08, t * 0.5)),
        );
    }
    parts
}

fn root(item: Item) -> Vec<Part> {
    let k = match item {
        Item::RootB => 1.0,
        Item::RootC => 2.0,
        _ => 0.0,
    };
    vec![
        Part::new(Prim::Cylinder, Mat::Root)
            .sized(Vec3::new(0.14, 0.62, 0.14))
            .turned(Quat::from_rotation_z(0.35 + k * 0.4)),
        Part::new(Prim::Cylinder, Mat::Root)
            .sized(Vec3::new(0.09, 0.5, 0.09))
            .at(Vec3::new(0.12 - k * 0.1, 0.12, 0.04))
            .turned(Quat::from_rotation_z(-0.8 - k * 0.3)),
        Part::new(Prim::Cone, Mat::Root)
            .sized(Vec3::new(0.12, 0.3, 0.12))
            .at(Vec3::new(-0.1, 0.2, -0.05 + k * 0.08))
            .turned(Quat::from_rotation_x(2.4)),
    ]
}

fn stove_recipe() -> Vec<Part> {
    vec![
        Part::new(Prim::Cylinder, Mat::Iron).sized(Vec3::new(0.5, 0.03, 0.5)),
        Part::new(Prim::Cylinder, Mat::Iron)
            .sized(Vec3::new(0.34, 0.2, 0.34))
            .at(Vec3::new(0.0, 0.12, 0.0)),
        Part::new(Prim::Torus, Mat::Iron)
            .sized(Vec3::splat(0.22))
            .at(Vec3::new(0.0, 0.24, 0.0))
            .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        Part::new(Prim::Cylinder, Mat::Glow(1))
            .sized(Vec3::new(0.28, 0.01, 0.28))
            .at(Vec3::new(0.0, -0.02, 0.0)),
    ]
}

fn hatch_recipe() -> Vec<Part> {
    vec![
        Part::new(Prim::Cube, Mat::Wood).sized(Vec3::new(0.95, 0.07, 0.95)),
        Part::new(Prim::Cube, Mat::Ink)
            .sized(Vec3::new(0.9, 0.006, 0.02))
            .at(Vec3::new(0.0, 0.04, -0.22)),
        Part::new(Prim::Cube, Mat::Ink)
            .sized(Vec3::new(0.9, 0.006, 0.02))
            .at(Vec3::new(0.0, 0.04, 0.22)),
        Part::new(Prim::Torus, Mat::Iron)
            .sized(Vec3::splat(0.12))
            .at(Vec3::new(0.28, 0.06, 0.0))
            .turned(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    ]
}

fn altar_recipe(ending: Ending) -> Vec<Part> {
    let mut parts = vec![
        Part::new(Prim::Cube, Mat::Stone)
            .sized(Vec3::new(0.7, 0.7, 0.7))
            .at(Vec3::new(0.0, -0.2, 0.0)),
        Part::new(Prim::Cube, Mat::Ink)
            .sized(Vec3::new(0.82, 0.08, 0.82))
            .at(Vec3::new(0.0, 0.16, 0.0)),
    ];
    parts.push(match ending {
        Ending::True => Part::new(Prim::Cone, Mat::Glow(3))
            .sized(Vec3::new(0.3, 0.5, 0.3))
            .at(Vec3::new(0.0, 0.45, 0.0)),
        Ending::Bad => Part::new(Prim::Cylinder, Mat::Glow(1))
            .sized(Vec3::new(0.42, 0.05, 0.42))
            .at(Vec3::new(0.0, 0.22, 0.0)),
        Ending::Secret => Part::new(Prim::Cube, Mat::Paper)
            .sized(Vec3::new(0.3, 0.42, 0.02))
            .at(Vec3::new(0.0, 0.42, 0.0)),
    });
    parts
}

/// A loose pickup: bobs on the spot and turns slowly so it reads as an object
/// rather than scenery. `base_rot` keeps the model's authored facing.
#[derive(Component)]
pub struct Hover {
    pub base: Vec3,
    pub base_rot: Quat,
    pub phase: f32,
}

fn bob(t: f32, phase: f32) -> f32 {
    (t * 1.5 + phase).sin() * 0.03
}

fn spin(t: f32, phase: f32) -> f32 {
    t * 0.4 + phase
}

pub fn hover_items(
    time: Res<Time>,
    game: Res<Game>,
    passing: Res<Passing>,
    mut items: Query<(&mut Transform, &Hover)>,
) {
    if game.mode != Mode::Playing || passing.busy() {
        return;
    }
    let t = time.elapsed_secs();
    for (mut transform, hover) in &mut items {
        transform.translation = hover.base + Vec3::Y * bob(t, hover.phase);
        transform.rotation = Quat::from_rotation_y(spin(t, hover.phase)) * hover.base_rot;
    }
}

/// One breath for every emissive prop material. Altars and the stove share the
/// four glow handles with nothing else, so one system keeps them in step.
pub fn pulse_glow(
    time: Res<Time>,
    glow: Res<GlowMats>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let t = time.elapsed_secs();
    for (i, handle) in glow.handles.iter().enumerate() {
        let Some(mut material) = materials.get_mut(handle) else {
            continue;
        };
        let base = glow.base[i];
        let breath = 0.82 + 0.18 * (t * 1.7 + i as f32 * 0.9).sin();
        material.emissive = LinearRgba::rgb(
            base.red * breath,
            base.green * breath,
            base.blue * breath,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_a_multi_part_model() {
        for item in Item::ALL {
            let parts = item_recipe(item);
            assert!(parts.len() >= 3, "{item:?} only has {} parts", parts.len());
            for part in &parts {
                assert!(part.scale.is_finite() && part.scale.length() > 0.0);
                assert!(part.offset.is_finite());
            }
        }
    }

    #[test]
    fn every_glow_index_has_a_slot() {
        let mut recipes = vec![stove_recipe(), hatch_recipe()];
        for ending in [Ending::True, Ending::Bad, Ending::Secret] {
            recipes.push(altar_recipe(ending));
        }
        for item in Item::ALL {
            recipes.push(item_recipe(item));
        }
        for parts in recipes {
            for part in parts {
                if let Mat::Glow(i) = part.mat {
                    assert!(i < 4, "glow slot {i} is out of range");
                }
            }
        }
    }

    #[test]
    fn idle_motion_stays_subtle() {
        for i in 0..2000 {
            let t = i as f32 * 0.05;
            assert!(bob(t, 1.7).abs() <= 0.031);
            assert!(spin(t, 1.7).is_finite());
        }
    }
}
