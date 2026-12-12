//! The barn, the cornfield and everything that holds a generated surface.

use bevy::{
    asset::RenderAssetUsages,
    camera::{RenderTarget, ScalingMode},
    color::LinearRgba,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use harvest_engine::{PixelImage, TextureKind};

use bevy::light::NotShadowCaster;

use crate::content;
use crate::game::Game;
use crate::house::{Colliders, HouseMaterials};
use crate::interact::{Act, Interactable};
use crate::memory::{FarmMemory, MemoryKind};
use crate::models;
use crate::rift::RiftMaterial;
use crate::{MemoryState, Player, RENDER, WINDOW};

/// Marks the apparition so the horror director can move it.
#[derive(Component)]
pub struct Harvester;

/// One stalk of corn: `rank` decides which memories still hold it, `yaw` is the
/// facing it keeps while the wind leans it.
#[derive(Component)]
pub struct CornStalk {
    pub rank: f32,
    pub yaw: f32,
}

/// The Harvester as the farm remembers him: stands closer every crossing.
#[derive(Component)]
pub struct Watcher;

/// The low-res frame, blown up to the window.
#[derive(Component)]
pub struct Upscale;

/// The one rift mesh; `content::apply` moves it to the current chapter.
#[derive(Component)]
pub struct RiftVisual;

/// A small light that follows the player once the chapters go dark.
#[derive(Component)]
pub struct Lantern;

/// The black sheet used while crossing between memories.
#[derive(Component)]
pub struct Fade;

/// The centre dot that warms up when a rift is in reach.
#[derive(Component)]
pub struct Crosshair;

/// The one directional light; every memory gives it a different colour.
#[derive(Component)]
pub struct Sun;

/// Marks the bulb the horror director kills.
#[derive(Component)]
pub struct Bulb {
    pub base: f32,
    /// Rim lights only burn during the apparition, to backlight the figure.
    pub rim: bool,
}

#[derive(Resource)]
pub struct WorldMaterials {
    standard: Vec<(TextureKind, Handle<StandardMaterial>)>,
    rift: Handle<RiftMaterial>,
}

/// The four emissive prop materials. `models::pulse_glow` breathes them so the
/// stove and the altars stay alive without each prop owning a material copy.
#[derive(Resource)]
pub struct GlowMats {
    pub handles: [Handle<StandardMaterial>; 4],
    pub base: [LinearRgba; 4],
}

/// The low-resolution frame. Its height follows the window's aspect, so a phone
/// in portrait renders a tall 320-px-wide image instead of a stretched 16:9 one.
#[derive(Resource)]
pub struct LowRes {
    pub target: Handle<Image>,
    pub size: UVec2,
}

/// Keep the render target's aspect equal to the window's.
pub fn fit_render_target(
    window: Query<&Window>,
    mut low: ResMut<LowRes>,
    mut images: ResMut<Assets<Image>>,
    mut cameras: Query<&mut RenderTarget, With<Camera3d>>,
    mut sprites: Query<&mut Sprite, With<Upscale>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    // Quantise to 8 px so dragging a window edge does not rebuild the texture
    // on every frame, and keep absurd aspects bounded.
    let height = (RENDER.0 as f32 * h / w / 8.0).round().clamp(1.0, 120.0) * 8.0;
    let want = UVec2::new(RENDER.0, height as u32);
    if want == low.size {
        return;
    }

    let old = std::mem::replace(
        &mut low.target,
        images.add({
            let mut image =
                Image::new_target_texture(want.x, want.y, TextureFormat::Bgra8UnormSrgb, None);
            image.sampler = ImageSampler::nearest();
            image
        }),
    );
    low.size = want;
    images.remove(&old);
    for mut target in &mut cameras {
        *target = RenderTarget::Image(low.target.clone().into());
    }
    for mut sprite in &mut sprites {
        sprite.image = low.target.clone();
    }
}

pub fn pixels(kind: TextureKind, state: &MemoryState) -> PixelImage {
    kind.generate(state.seed, &state.context())
}

/// CPU pixels -> GPU image. Nearest + repeat so 32px tiles cover whole walls.
fn image_of(pixels: &PixelImage, images: &mut Assets<Image>) -> Handle<Image> {
    let mut image = Image::new(
        Extent3d {
            width: pixels.width,
            height: pixels.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.to_rgba_bytes(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut sampler = ImageSamplerDescriptor::nearest();
    sampler.address_mode_u = ImageAddressMode::Repeat;
    sampler.address_mode_v = ImageAddressMode::Repeat;
    image.sampler = ImageSampler::Descriptor(sampler);
    images.add(image)
}

/// One upright box and the wall the player cannot walk through. Floors and
/// lintels (under 1 m tall) get a mesh but no collider.
pub fn spawn_wall(
    commands: &mut Commands,
    cube: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    colliders: &mut Colliders,
    pos: Vec3,
    size: Vec3,
) {
    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(pos).with_scale(size),
    ));
    colliders.push(pos, size);
}

fn glow_material(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 1.6, rgb[1] * 1.6, rgb[2] * 1.6),
        perceptual_roughness: 0.6,
        ..default()
    })
}

fn standard_material(
    kind: TextureKind,
    state: &MemoryState,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    tile: f32,
) -> Handle<StandardMaterial> {
    let handle = image_of(&pixels(kind, state), images);
    let mut material = StandardMaterial {
        base_color_texture: Some(handle),
        perceptual_roughness: 0.9,
        ..default()
    };
    material.uv_transform = Affine2::from_scale(Vec2::splat(tile));
    materials.add(material)
}

/// Sprites: alpha cut-out, unlit, visible from both sides.
fn sprite_material(
    kind: TextureKind,
    state: &MemoryState,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let handle = image_of(&pixels(kind, state), images);
    materials.add(StandardMaterial {
        base_color_texture: Some(handle),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: None,
        unlit: true,
        ..default()
    })
}

pub fn setup_scene(
    mut commands: Commands,
    game: Res<Game>,
    state: Res<MemoryState>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rift_materials: ResMut<Assets<RiftMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let wood = standard_material(TextureKind::Wood, &state, &mut images, &mut materials, 4.0);
    let grass = standard_material(TextureKind::Grass, &state, &mut images, &mut materials, 3.0);
    let dirt = standard_material(TextureKind::Dirt, &state, &mut images, &mut materials, 4.0);
    let stone = standard_material(TextureKind::Stone, &state, &mut images, &mut materials, 3.0);
    let corn = sprite_material(TextureKind::Corn, &state, &mut images, &mut materials);
    let harvester = sprite_material(TextureKind::Harvester, &state, &mut images, &mut materials);
    let photo = sprite_material(TextureKind::Photo, &state, &mut images, &mut materials);

    let rift = rift_materials.add(RiftMaterial {
        params: Vec4::new(state.seed as f32, state.corruption(), 1.0, 0.0),
    });

    commands.insert_resource(WorldMaterials {
        standard: vec![
            (TextureKind::Wood, wood.clone()),
            (TextureKind::Grass, grass.clone()),
            (TextureKind::Dirt, dirt.clone()),
            (TextureKind::Stone, stone.clone()),
            (TextureKind::Photo, photo.clone()),
        ],
        rift: rift.clone(),
    });

    // Low-resolution render target, blown up by the 2D camera.
    let mut target =
        Image::new_target_texture(RENDER.0, RENDER.1, TextureFormat::Bgra8UnormSrgb, None);
    target.sampler = ImageSampler::nearest();
    let target = images.add(target);
    commands.insert_resource(LowRes {
        target: target.clone(),
        size: UVec2::new(RENDER.0, RENDER.1),
    });
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(path) = std::env::var("HARVEST_SHOT") {
        commands.insert_resource(crate::Shot {
            frame: 0,
            path,
            taken: false,
            wait_for_scare: std::env::var("HARVEST_SHOT_PHASE").is_ok(),
        });
    }

    let yaw: f32 = std::env::var("HARVEST_YAW")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(game.chapter.yaw());

    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 0,
            ..default()
        },
        RenderTarget::Image(target.clone().into()),
        Msaa::Off,
        DistanceFog {
            color: Color::srgb(0.035, 0.035, 0.05),
            falloff: FogFalloff::Linear {
                start: 8.0,
                end: 42.0,
            },
            ..default()
        },
        Transform::from_translation(game.chapter.spawn()).with_rotation(Quat::from_rotation_y(yaw)),
        Player,
    ));

    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
        // Pin the 2D view to the window so the 320x180 frame fills it exactly.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: WINDOW.0,
                height: WINDOW.1,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.spawn((
        Sprite {
            image: target,
            custom_size: Some(Vec2::new(WINDOW.0, WINDOW.1)),
            ..default()
        },
        Upscale,
    ));

    // Black sheet for the crossing, drawn over the upscaled frame.
    commands.spawn((
        Sprite::from_color(Color::BLACK.with_alpha(0.0), Vec2::new(WINDOW.0, WINDOW.1)),
        Transform::from_xyz(0.0, 0.0, 10.0),
        Fade,
    ));
    // Centre dot: the only thing telling the player a rift can be touched.
    commands.spawn((
        Sprite::from_color(Color::srgba(0.55, 0.52, 0.46, 0.55), Vec2::splat(4.0)),
        Transform::from_xyz(0.0, 0.0, 6.0),
        Crosshair,
    ));
    // Faint rings for a touchscreen; invisible on a mouse until a finger lands.
    crate::touch::setup_controls(&mut commands, &mut images);

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.6, 0.7, 1.0),
            illuminance: 3500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.6, 0.0)),
        Sun,
    ));

    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.4),
            intensity: 900_000.0,
            range: 20.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.5, 2.6, -1.0),
        Bulb {
            base: 900_000.0,
            rim: false,
        },
    ));

    // Cold rim light, dead until the apparition stands in front of it.
    commands.spawn((
        PointLight {
            color: Color::srgb(0.72, 0.78, 1.0),
            intensity: 0.0,
            range: 9.0,
            ..default()
        },
        Transform::from_xyz(0.0, 2.3, -3.8),
        Bulb {
            base: 500_000.0,
            rim: true,
        },
    ));

    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    // Every upright box is also a wall the player can walk into.
    let mut colliders = Colliders::default();
    let mut wall =
        |commands: &mut Commands, pos: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| {
            spawn_wall(commands, &cube, mat, &mut colliders, pos, size);
        };

    wall(
        &mut commands,
        Vec3::new(0.0, -0.1, 0.0),
        Vec3::new(70.0, 0.2, 70.0),
        &dirt,
    );
    wall(
        &mut commands,
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(12.4, 0.3, 12.4),
        &stone,
    );

    // North wall solid; south wall has the doorway.
    wall(
        &mut commands,
        Vec3::new(0.0, 1.5, -6.0),
        Vec3::new(12.2, 3.0, 0.2),
        &wood,
    );
    for x in [-4.0, 4.0] {
        wall(
            &mut commands,
            Vec3::new(x, 1.5, 6.0),
            Vec3::new(4.4, 3.0, 0.2),
            &wood,
        );
    }
    // The door, hanging open into the dark.
    wall(
        &mut commands,
        Vec3::new(-2.3, 1.2, 6.9),
        Vec3::new(3.0, 2.4, 0.15),
        &wood,
    );
    for x in [-6.0, 6.0] {
        wall(
            &mut commands,
            Vec3::new(x, 1.5, 0.0),
            Vec3::new(0.2, 3.0, 12.2),
            &wood,
        );
    }
    for z in [-3.0, 1.0, 4.5] {
        wall(
            &mut commands,
            Vec3::new(0.0, 2.85, z),
            Vec3::new(12.0, 0.25, 0.25),
            &wood,
        );
    }
    for (pos, size) in [
        (Vec3::new(-4.6, 0.45, -4.2), Vec3::new(1.6, 0.9, 1.1)),
        (Vec3::new(-4.6, 1.3, -4.2), Vec3::new(1.5, 0.8, 1.0)),
        (Vec3::new(-3.0, 0.45, -4.9), Vec3::new(1.4, 0.9, 1.1)),
    ] {
        wall(&mut commands, pos, size, &grass);
    }

    // The rift: a tear in a wall, not lit, it emits. `content::apply` moves it
    // to the current chapter's wall.
    let (rift_pos, rift_yaw) = game
        .chapter
        .rift()
        .unwrap_or((Vec3::new(0.0, -50.0, 0.0), 0.0));
    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(rift),
        Transform::from_translation(rift_pos)
            .with_rotation(Quat::from_rotation_y(rift_yaw))
            .with_scale(Vec3::new(1.0, 2.2, 0.05)),
        Interactable {
            act: Act::Rift,
            chapter: None,
        },
        RiftVisual,
    ));

    crate::house::build(
        &mut commands,
        &mut meshes,
        &mut colliders,
        &HouseMaterials {
            wood: wood.clone(),
            stone: stone.clone(),
            dirt: dirt.clone(),
            cloth: grass.clone(),
            photo: photo.clone(),
        },
    );

    // Chapter-only architecture, pickups and altars. Built once; `content`
    // flips visibility and moves the rift.
    let glow_rgb = [
        [0.9, 0.45, 0.2],
        [0.95, 0.8, 0.4],
        [0.65, 0.45, 0.9],
        [0.95, 0.25, 0.25],
    ];
    let glow: [Handle<StandardMaterial>; 4] = [
        glow_material(&mut materials, glow_rgb[0]),
        glow_material(&mut materials, glow_rgb[1]),
        glow_material(&mut materials, glow_rgb[2]),
        glow_material(&mut materials, glow_rgb[3]),
    ];
    let glow_base = glow_rgb.map(|rgb| LinearRgba::rgb(rgb[0] * 1.6, rgb[1] * 1.6, rgb[2] * 1.6));
    commands.insert_resource(GlowMats {
        handles: glow.clone(),
        base: glow_base,
    });
    let content_mats = content::Mats {
        wood: wood.clone(),
        stone: stone.clone(),
        items: models::ModelMats::new(&mut materials, &wood, &stone, glow.clone()),
    };
    content::build_architecture(&mut commands, &mut meshes, &mut colliders, &content_mats);
    content::build(&mut commands, &mut meshes, &content_mats);
    commands.insert_resource(colliders);

    // Once the chapters go dark the player needs their own light.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.82, 0.55),
            intensity: 0.0,
            range: 11.0,
            ..default()
        },
        Transform::default(),
        Lantern,
    ));

    // Cornfield outside, in rows, skipping the barn and its clearing.
    let quad = meshes.add(Rectangle::new(1.1, 2.4));
    let mut rng = harvest_engine::Rng::new(state.seed ^ 0x4711);
    for gx in -18..18 {
        for gz in 5..28 {
            let x = gx as f32 * 1.2 + (rng.f32() - 0.5) * 0.7;
            let z = gz as f32 * 1.2 + (rng.f32() - 0.5) * 0.7;
            if x.abs() < 6.5 && z.abs() < 6.5 {
                continue;
            }
            // The house stands in the yard; nothing grows through it.
            if x.abs() < 6.2 && (11.0..23.0).contains(&z) {
                continue;
            }
            // A path from the door out into the field.
            if x.abs() < 1.8 && z > 0.0 {
                continue;
            }
            let yaw = rng.f32() * std::f32::consts::TAU;
            commands.spawn((
                Mesh3d(quad.clone()),
                MeshMaterial3d(corn.clone()),
                Transform::from_xyz(x, 1.2, z)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                NotShadowCaster,
                CornStalk {
                    rank: rng.f32(),
                    yaw,
                },
            ));
        }
    }

    // The apparition is parked far below the world and lifted into view on cue.
    let shown = std::env::var("HARVEST_SHOW_HARVESTER").is_ok();
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.0, 2.0))),
        MeshMaterial3d(harvester),
        if shown {
            Transform::from_xyz(0.0, 1.1, -2.0)
        } else {
            Transform::from_xyz(0.0, -50.0, 0.0)
        },
        NotShadowCaster,
        Harvester,
    ));

    // The farm's memory of him. Also parked under the world, lifted by
    // `apply_memory` once the player has crossed the rift twice.
    let watcher = sprite_material(TextureKind::Harvester, &state, &mut images, &mut materials);
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.0, 2.0))),
        MeshMaterial3d(watcher),
        Transform::from_xyz(0.0, -50.0, 0.0),
        NotShadowCaster,
        Watcher,
        crate::harvester::Stalker::default(),
    ));
}

/// The lantern is carried, not placed: it follows the eye once chapter four
/// takes the light away.
pub fn follow_lantern(
    game: Res<Game>,
    player: Query<&Transform, (With<Player>, Without<Lantern>)>,
    mut lanterns: Query<(&mut Transform, &mut PointLight), With<Lantern>>,
) {
    let on = game.mode == crate::game::Mode::Playing && game.chapter.index() >= 4;
    let eye = player.single().map(|t| t.translation).unwrap_or_default();
    for (mut transform, mut light) in &mut lanterns {
        transform.translation = eye;
        light.intensity = if on { 120_000.0 } else { 0.0 };
    }
}

/// Everything that changes when the memory does: air, sun, what the field still
/// holds, and how close he is allowed to stand.
#[allow(clippy::too_many_arguments)]
pub fn apply_memory(
    state: Res<MemoryState>,
    farm: Res<FarmMemory>,
    mut fog: Query<&mut DistanceFog, With<Camera3d>>,
    mut sun: Query<&mut DirectionalLight, With<Sun>>,
    mut corn: Query<(&mut Visibility, &CornStalk, &GlobalTransform), Without<Watcher>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    if !state.is_changed() && !farm.is_changed() {
        return;
    }
    let kind = state.kind;

    let (fog_colour, mut start, mut end) = kind.fog();
    // The root cellar is the one forgotten room the player has to navigate;
    // without a little more reach the walls swallow the roots completely.
    if kind == MemoryKind::Forgotten {
        start = 3.0;
        end = 45.0;
    }
    for mut fog in &mut fog {
        fog.color = fog_colour;
        fog.falloff = FogFalloff::Linear { start, end };
    }

    let (colour, brightness) = kind.ambient();
    ambient.color = colour;
    ambient.brightness = brightness;

    let (colour, strength) = kind.sun();
    for mut light in &mut sun {
        light.color = colour;
        light.illuminance = strength;
    }

    clear.0 = match kind {
        MemoryKind::Happy => Color::srgb(0.62, 0.66, 0.58),
        MemoryKind::Distorted => Color::srgb(0.95, 0.95, 0.92),
        MemoryKind::Corrupted => Color::srgb(0.02, 0.02, 0.03),
        MemoryKind::Forgotten => Color::BLACK,
    };

    // Corn the memory does not hold any more, plus the ground he keeps walking.
    let keep = kind.corn();
    let clearing = farm.clearing();
    for (mut visibility, stalk, transform) in &mut corn {
        let at = transform.translation();
        let door = Vec2::new(at.x, at.z - 6.0);
        let trampled = door.length() < clearing;
        *visibility = if stalk.rank <= keep && !trampled {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// Same seed, same barn, remembered wrong: only the surfaces change.
pub fn rebuild(
    state: Res<MemoryState>,
    world: Res<WorldMaterials>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rift_materials: ResMut<Assets<RiftMaterial>>,
) {
    if !state.is_changed() {
        return;
    }
    for (kind, handle) in &world.standard {
        let image = image_of(&pixels(*kind, &state), &mut images);
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color_texture = Some(image);
        }
    }
    if let Some(mut rift) = rift_materials.get_mut(&world.rift) {
        rift.params = Vec4::new(state.seed as f32, state.corruption(), 1.0, 0.0);
    }
}

/// Wind through the field: a slow wave that travels diagonally, plus a faster
/// ripple so the stalks never move in lockstep.
pub fn wind(t: f32, at: Vec3) -> f32 {
    (t * 0.9 + at.x * 0.19 + at.z * 0.13).sin() * 0.05
        + (t * 2.2 + at.x * 0.5 - at.z * 0.31).sin() * 0.015
}

/// Lean every stalk around its stored facing. The quads are two metres tall,
/// so a few degrees reads as movement without pulling their roots out of the
/// ground.
pub fn sway_corn(time: Res<Time>, mut corn: Query<(&mut Transform, &CornStalk)>) {
    let t = time.elapsed_secs();
    for (mut transform, stalk) in &mut corn {
        let lean = wind(t, transform.translation);
        transform.rotation = Quat::from_rotation_y(stalk.yaw)
            * Quat::from_rotation_z(lean)
            * Quat::from_rotation_x(lean * 0.35);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corn_sway_stays_subtle() {
        for i in 0..2000 {
            let t = i as f32 * 0.05;
            let at = Vec3::new((i % 37) as f32 * 1.2, 1.2, (i % 53) as f32 * 1.2);
            assert!(wind(t, at).abs() <= 0.07);
        }
    }
}
