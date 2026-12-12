//! The Last Harvest — a first-person pixel horror game grown from one seed.
//!
//! `main.rs` only calls [`run`]. Gameplay lives in small modules: `game` owns
//! the flow, `objectives`/`items` the progress, `content` the per-chapter
//! objects, `hud` the bitmap font, `audio` the browser synthesis, and
//! `harvester`/`horror` the two scare systems.

pub mod audio;
pub mod content;
pub mod game;
pub mod harvester;
pub mod horror;
pub mod house;
pub mod hud;
pub mod interact;
pub mod items;
pub mod memory;
pub mod models;
pub mod objectives;
pub mod rift;
pub mod save;
pub mod touch;
pub mod world;

use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::{
    input::mouse::MouseMotion,
    pbr::MaterialPlugin,
    window::{CursorGrabMode, CursorOptions},
};
// Only the native screenshot path reads the camera's target handle.
#[cfg(not(target_arch = "wasm32"))]
use bevy::camera::RenderTarget;
use harvest_engine::GenerationContext;

use game::{Chapter, Game, Mode};
use horror::Horror;
use house::Colliders;
use items::Inventory;
use memory::MemoryKind;
use objectives::Progress;
use rift::RiftMaterial;
use touch::TouchAxes;
use world::Bulb;

/// Internal render size. This is the whole look: everything is 320x180.
pub const RENDER: (u32, u32) = (320, 180);
pub const WINDOW: (f32, f32) = (1280.0, 720.0);
pub const EYE_HEIGHT: f32 = 1.6;

/// One remembered world. The seed never changes; only which chapter is being
/// played decides how much of it survives.
#[derive(Resource)]
pub struct MemoryState {
    pub seed: u64,
    pub kind: MemoryKind,
    pub resolution: u32,
}

impl MemoryState {
    pub fn corruption(&self) -> f32 {
        self.kind.corruption()
    }

    pub fn context(&self) -> GenerationContext {
        GenerationContext {
            corruption: self.kind.corruption(),
            memory_age: self.kind.age(),
            time_of_day: self.kind.daylight(),
            resolution: self.resolution,
        }
    }
}

#[derive(Component)]
pub struct Player;

/// Art review without a window: `HARVEST_SHOT=out.png` renders a few frames then
/// writes the 320x180 target to disk and quits. CI and headless checks use this.
/// Native only: the browser has no filesystem to write to.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource)]
pub struct Shot {
    frame: u32,
    path: String,
    taken: bool,
    /// `HARVEST_SHOT_PHASE=apparition` waits for the scare instead of a frame count.
    wait_for_scare: bool,
}

/// `HARVEST_WINDOW=1280x720` pins the window, which headless review shots need:
/// the compositor may hand back a portrait window and the review images come
/// out stretched.
fn window_size() -> (u32, u32) {
    std::env::var("HARVEST_WINDOW")
        .ok()
        .and_then(|spec| {
            let (w, h) = spec.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((WINDOW.0 as u32, WINDOW.1 as u32))
}

fn start_chapter() -> Chapter {
    std::env::var("HARVEST_CHAPTER")
        .ok()
        .and_then(|v| v.parse().ok())
        .map(Chapter::from_index)
        .unwrap_or(Chapter::One)
}

pub fn run() {
    let seed: u64 = std::env::var("HARVEST_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(42);
    let existing = save::load();
    let mut game = Game::new(seed, existing.as_ref());
    if std::env::var_os("HARVEST_PLAY").is_some() {
        game.mode = Mode::Playing;
        game.chapter = start_chapter();
        // The normal path runs `apply_enter`; review jumps must too, so the
        // stall opens, the HUD gets its chapter card and the save is written.
        game.pending = Some(game.chapter);
    }

    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "The Last Harvest".into(),
                    resolution: window_size().into(),
                    ..default()
                }),
                ..default()
            }),
            MaterialPlugin::<RiftMaterial>::default(),
        ))
        .insert_resource(ClearColor(Color::srgb(0.01, 0.01, 0.015)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.35, 0.4, 0.5),
            brightness: 300.0,
            ..default()
        })
        .insert_resource(MemoryState {
            seed,
            kind: game.chapter.memory(),
            resolution: 32,
        })
        .insert_resource(Progress::default())
        .insert_resource(Inventory::default())
        .insert_resource(memory::Passing {
            fade: if game.mode == Mode::Playing { 0.0 } else { 1.0 },
            walking: false,
        })
        .insert_resource(memory::FarmMemory {
            dips: game.chapter.index().saturating_sub(1) as u32,
        })
        .insert_resource(interact::Reach::default())
        .insert_resource(hud::Message::default())
        .insert_resource(house::Story::default())
        .insert_resource(game)
        .init_resource::<horror::Horror>()
        .insert_resource(TouchAxes {
            // Review switch: show the touch pads on a desktop to check how faint they read.
            seen: std::env::var_os("HARVEST_TOUCH").is_some(),
            ..default()
        })
        .add_message::<game::Enter>()
        .add_message::<interact::Use>()
        .add_message::<harvester::Caught>()
        .add_message::<audio::Sfx>()
        .add_message::<audio::SetBed>()
        .add_systems(Startup, (setup_scene, grab_cursor).chain())
        // Last, so the swap lands before the first frame is extracted.
        .add_systems(Last, uncompress_sprite_quad)
        .add_systems(
            Update,
            (
                (touch::read_touches, touch::draw_controls).chain(),
                look,
                lock_on_click,
                walk,
            ),
        )
        .add_systems(
            Update,
            (
                game::menu,
                interact::sense,
                interact::input,
                game::use_act,
                game::travel,
                game::apply_enter,
                content::apply,
                game::sync_story,
                game::caught,
                house::swing,
                house::sync_doors,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                memory::fade,
                house::knocks,
                house::apply_house,
                world::apply_memory,
                world::rebuild,
                world::fit_render_target,
                world::follow_lantern,
                interact::crosshair,
                models::hover_items,
                models::pulse_glow,
                world::sway_corn,
                flicker,
                harvester::stalk,
                horror::tick,
                horror::billboard,
            ),
        )
        .add_systems(
            Update,
            (
                hud::tick,
                hud::draw,
                audio::footsteps,
                audio::publish,
                maybe_screenshot,
                release_cursor,
            ),
        )
        .run();
}

/// Startup wrapper: the world builder and the HUD font both need the asset
/// stores, and the audio bridge needs the seed.
fn setup_scene(
    mut commands: Commands,
    game: Res<Game>,
    state: Res<MemoryState>,
    images: ResMut<Assets<Image>>,
    materials: ResMut<Assets<StandardMaterial>>,
    rift_materials: ResMut<Assets<RiftMaterial>>,
    meshes: ResMut<Assets<Mesh>>,
) {
    let mut images = images;
    let seed = state.seed;
    hud::setup(&mut commands, &mut images);
    world::setup_scene(
        commands,
        game,
        state,
        images,
        materials,
        rift_materials,
        meshes,
    );
    audio::start(seed);
    // The page keeps its loading screen up until the world actually exists.
    boot_ready();
}

/// Close the page's loading screen. The web bundle defines `window.harvestBoot`;
/// native has no overlay to close.
#[cfg(target_arch = "wasm32")]
fn boot_ready() {
    use wasm_bindgen::{JsCast, JsValue};

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(boot) =
        js_sys::Reflect::get(&JsValue::from(window), &JsValue::from_str("harvestBoot"))
            .ok()
            .filter(|value| value.is_object())
    else {
        return;
    };
    let Some(done) = js_sys::Reflect::get(&boot, &JsValue::from_str("done"))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
    else {
        return;
    };
    let _ = done.call0(&boot);
}

#[cfg(not(target_arch = "wasm32"))]
fn boot_ready() {}

// ------------------------------------------------------------------- systems

/// Bevy 0.20 draws every sprite through one shared `compressed_mesh` quad. On
/// Adreno/ANGLE WebGL2 that quad renders each sprite as a single flat colour:
/// font glyphs become solid boxes and the upscaled world goes black. Put the
/// uncompressed rectangle sprites used before 0.20 back in its place.
/// https://github.com/bevyengine/bevy/issues/26244
fn uncompress_sprite_quad(
    mut done: Local<bool>,
    sprites: Query<&Mesh2d, With<Sprite>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if *done {
        return;
    }
    // The sprite plugin builds its quad in PostUpdate of the first frame.
    let Some(quad) = sprites.iter().next() else {
        return;
    };
    let Some(mut mesh) = meshes.get_mut(&quad.0) else {
        return;
    };
    *mesh = Rectangle::from_size(Vec2::ONE)
        .mesh()
        .build()
        .with_removed_attribute(Mesh::ATTRIBUTE_NORMAL);
    *done = true;
}

fn grab_cursor(mut cursors: Query<&mut CursorOptions>) {
    // Browsers refuse pointer lock before a user gesture, so on web the grab
    // waits for the first click (`lock_on_click`).
    if cfg!(target_arch = "wasm32") {
        return;
    }
    for mut cursor in &mut cursors {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

fn lock_on_click(mouse: Res<ButtonInput<MouseButton>>, mut cursors: Query<&mut CursorOptions>) {
    if cfg!(not(target_arch = "wasm32")) || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for mut cursor in &mut cursors {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

fn look(
    mut motion: MessageReader<MouseMotion>,
    cursors: Query<&CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    touch: Res<TouchAxes>,
    game: Res<Game>,
    passing: Res<memory::Passing>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    if game.mode != Mode::Playing || passing.busy() {
        motion.clear();
        return;
    }
    // Without a granted pointer lock the browser only reports motion while a
    // button is held, so dragging is the fallback.
    let locked = cursors.iter().any(|c| c.grab_mode != CursorGrabMode::None);
    let mut delta = touch.look;
    // A touch also produces emulated mouse motion; counting both doubles the turn.
    for ev in motion.read() {
        if !touch.active && (locked || mouse.pressed(MouseButton::Left)) {
            delta += ev.delta;
        }
    }
    if delta == Vec2::ZERO {
        return;
    }
    let Ok(mut transform) = player.single_mut() else {
        return;
    };
    let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
    let yaw = yaw - delta.x * 0.0022;
    let pitch = (pitch - delta.y * 0.0022).clamp(-1.3, 1.3);
    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
}

fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    touch: Res<TouchAxes>,
    game: Res<Game>,
    passing: Res<memory::Passing>,
    colliders: Res<Colliders>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    if game.mode != Mode::Playing || passing.busy() {
        return;
    }
    let Ok(mut transform) = player.single_mut() else {
        return;
    };
    let mut input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        input.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        input.x += 1.0;
    }
    input += touch.walk;
    if input == Vec2::ZERO {
        return;
    }

    let speed = if keys.pressed(KeyCode::ShiftLeft) {
        5.0
    } else {
        2.4
    };
    let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let step = (forward * input.y + right * input.x).normalize()
        * input.length().min(1.0)
        * speed
        * time.delta_secs();

    house::move_with_collision(&mut transform, step, &colliders);
}

fn flicker(time: Res<Time>, horror: Res<Horror>, mut bulbs: Query<(&mut PointLight, &Bulb)>) {
    let t = time.elapsed_secs();
    for (mut light, bulb) in &mut bulbs {
        // Two out-of-phase waves so it never looks periodic.
        let wave = (t * 11.0).sin() * 0.5 + (t * 3.7).sin() * 0.5;
        let scale = if bulb.rim {
            horror.rim
        } else {
            horror.light_scale
        };
        light.intensity = bulb.base * scale * (1.0 + 0.12 * wave);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn maybe_screenshot(
    mut commands: Commands,
    shot: Option<ResMut<Shot>>,
    horror: Res<Horror>,
    cameras: Query<&RenderTarget, With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut shot) = shot else {
        return;
    };
    shot.frame += 1;

    let ready = if shot.wait_for_scare {
        horror.phase == horror::Phase::Apparition && horror.elapsed > 1.0
    } else {
        shot.frame == 180
    };
    if ready && !shot.taken {
        shot.taken = true;
        if let Ok(path) = std::env::var("HARVEST_SHOT_WINDOW") {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path))
                .observe(quit);
        } else {
            // The target is recreated whenever the window aspect changes, so
            // the handle has to be read at capture time, not stored.
            let target = cameras.iter().find_map(|target| match target {
                RenderTarget::Image(image) => Some(image.handle.clone()),
                _ => None,
            });
            if let Some(target) = target {
                commands
                    .spawn(Screenshot::image(target))
                    .observe(save_to_disk(shot.path.clone()))
                    .observe(quit);
            }
        }
    }
    if shot.frame > 2000 {
        error!("screenshot never arrived");
        exit.write(AppExit::Success);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn quit(_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

#[cfg(not(target_arch = "wasm32"))]
fn release_cursor(
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursors: Query<&mut CursorOptions>,
    mut exit: MessageWriter<AppExit>,
) {
    if mouse.just_pressed(MouseButton::Right) {
        for mut cursor in &mut cursors {
            cursor.grab_mode = CursorGrabMode::Confined;
            cursor.visible = true;
        }
        exit.write(AppExit::Success);
    }
}

// No filesystem and no quit-on-right-click in the browser; the systems stay in
// the schedule as no-ops so both builds order identically.
#[cfg(target_arch = "wasm32")]
fn maybe_screenshot() {}

#[cfg(target_arch = "wasm32")]
fn release_cursor() {}
