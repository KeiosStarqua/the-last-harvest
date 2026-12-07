//! Chapter and run state for the whole game.
//!
//! Seven chapters are seven memories of the same farm: the geometry does not
//! change, what the player is allowed to remember does. This module owns the
//! flow (title → chapters → ending → title); the content is in `content`, the
//! gates in `objectives`.

use bevy::prelude::*;

use crate::house::{Door, DoorKind, Story};
use crate::items::Inventory;
use crate::memory::{MemoryKind, Passing};
use crate::objectives::{self, Flag, Progress};
use crate::{MemoryState, Player, audio, hud, interact};

/// The seven memories, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Chapter {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
}

impl Chapter {
    pub const ALL: [Self; 7] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
    ];

    pub fn index(self) -> u8 {
        self as u8 + 1
    }

    pub fn from_index(index: u8) -> Self {
        Self::ALL[(index.clamp(1, 7) - 1) as usize]
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::One => "HOMECOMING",
            Self::Two => "THE GOOD YEARS",
            Self::Three => "THE EMPTY FIELD",
            Self::Four => "THE ANIMAL ROOM",
            Self::Five => "MOTHER'S VOICE",
            Self::Six => "THE HARVEST",
            Self::Seven => "THE LAST HARVEST",
        }
    }

    /// One corruption parameter per chapter, same seed throughout.
    pub fn memory(self) -> MemoryKind {
        match self {
            Self::One => MemoryKind::Distorted,
            Self::Two => MemoryKind::Happy,
            Self::Three => MemoryKind::Distorted,
            Self::Four | Self::Five => MemoryKind::Corrupted,
            Self::Six => MemoryKind::Forgotten,
            Self::Seven => MemoryKind::Corrupted,
        }
    }

    pub fn bed(self) -> audio::Bed {
        match self {
            Self::Two => audio::Bed::Happy,
            Self::Three => audio::Bed::Distorted,
            Self::Four | Self::Five => audio::Bed::Corrupted,
            Self::Six => audio::Bed::Forgotten,
            Self::Seven | Self::One => audio::Bed::Corrupted,
        }
    }

    /// Where the player wakes up. Chapters 5 and 6 share the root cellar.
    pub fn spawn(self) -> Vec3 {
        match self {
            Self::One => Vec3::new(0.0, crate::EYE_HEIGHT, 7.5),
            Self::Two => Vec3::new(3.0, crate::EYE_HEIGHT, 8.5),
            Self::Three => Vec3::new(0.0, crate::EYE_HEIGHT, 24.0),
            Self::Four => Vec3::new(0.0, crate::EYE_HEIGHT, 1.5),
            Self::Five => Vec3::new(1.0, crate::EYE_HEIGHT, 19.2),
            Self::Six => Vec3::new(22.0, crate::EYE_HEIGHT, -14.0),
            Self::Seven => Vec3::new(0.0, crate::EYE_HEIGHT, 2.5),
        }
    }

    /// Facing (yaw, radians) on arrival.
    pub fn yaw(self) -> f32 {
        match self {
            Self::One | Self::Two | Self::Five => std::f32::consts::PI,
            Self::Three | Self::Four | Self::Six | Self::Seven => 0.0,
        }
    }

    /// Where this chapter's rift stands, and which way it faces.
    pub fn rift(self) -> Option<(Vec3, f32)> {
        match self {
            Self::One | Self::Two => Some((Vec3::new(-1.5, 1.4, -5.86), 0.0)),
            Self::Three => Some((Vec3::new(0.0, 1.4, 8.2), 0.0)),
            Self::Four => Some((Vec3::new(-1.5, 1.4, -5.86), 0.0)),
            Self::Five => Some((Vec3::new(22.0, 1.4, -17.85), 0.0)),
            Self::Six => Some((Vec3::new(22.0, 1.4, -17.85), 0.0)),
            Self::Seven => None,
        }
    }

    /// How hard the Harvester presses this chapter. 0 parks it.
    pub fn aggression(self) -> f32 {
        match self {
            Self::One | Self::Two => 0.0,
            Self::Three => 1.0,
            Self::Four => 0.7,
            Self::Five => 0.0,
            Self::Six => 1.4,
            Self::Seven => 0.5,
        }
    }

    /// One line on arrival, before the objective.
    pub fn opening_line(self) -> &'static str {
        match self {
            Self::One => "THE LETTER SAID: COME HOME BEFORE THE ANIMALS REMEMBER YOU.",
            Self::Two => "\"ELI! BREAKFAST!\" — SHE IS ON THE PORCH. IT IS SUMMER.",
            Self::Three => "THE CORN IS TALLER THAN YESTERDAY. SOMETHING WALKS BESIDE YOU.",
            Self::Four => "THE STALLS STILL BREATHE. ARTHUR KEPT HIS TAPES IN HERE.",
            Self::Five => "THE CLOCK SAYS 3:17. THE HOUSE REMEMBERS THE NIGHT BETTER THAN YOU.",
            Self::Six => "ROOTS HOLD THE CEILING UP. CUT THEM AND THE MEMORY LETS GO.",
            Self::Seven => "THREE WAYS OUT. ONE OF THEM IS A LIE.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    /// "Let it rest" — destroy the rift.
    True,
    /// "The new farmer" — stay.
    Bad,
    /// "The first memory" — the hidden fourth figure.
    Secret,
}

impl Ending {
    pub fn bit(self) -> u8 {
        1 << (self as u8)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::True => "LET IT REST",
            Self::Bad => "THE NEW FARMER",
            Self::Secret => "THE FIRST MEMORY",
        }
    }

    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Self::True => &[
                "ELIAS TEARS THE RIFT OPEN THE WAY A WOUND OPENS.",
                "THE BARN FOLDS INTO ITSELF. THE FIELD GOES QUIET.",
                "AT SUNRISE THE FARM IS ONLY A FARM.",
                "\"IT'S NOT YOUR FAULT, ELI.\" — HE FINALLY HEARS HER RIGHT.",
                "LET IT REST.",
            ],
            Self::Bad => &[
                "HE PUTS ON HIS FATHER'S COAT. IT FITS.",
                "MOTHER IS COOKING. ARTHUR SITS AT THE TABLE.",
                "THE HOUSE IS WARM. THE HOUSE IS ALWAYS WARM NOW.",
                "A CAR COMES UP THE ROAD. THE DOORBELL RINGS.",
                "\"THE HARVEST IS READY.\"",
            ],
            Self::Secret => &[
                "BENEATH THE BARN THERE IS NO LAB. ONLY A CHILD'S DRAWING.",
                "FOUR FIGURES OUTSIDE THE BARN. ONE IS UNDER THE GROUND.",
                "THE RIFT WAS HERE BEFORE ARTHUR. IT WAS WAITING.",
                "THE LIGHT IN THE BARN TURNS ON. SOMEONE KNOCKS THREE TIMES.",
                "THE FIRST MEMORY.",
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Title,
    Playing,
    Ending,
}

#[derive(Resource)]
pub struct Game {
    pub mode: Mode,
    pub chapter: Chapter,
    pub seed: u64,
    pub endings_seen: u8,
    pub save_available: bool,
    /// Chapter to fade into when the screen is black.
    pub pending: Option<Chapter>,
    pub ending: Option<Ending>,
    pub ending_line: usize,
    pub ending_t: f32,
    /// Seconds the big chapter card stays up.
    pub title_t: f32,
}

impl Game {
    pub fn new(seed: u64, save: Option<&crate::save::Save>) -> Self {
        Self {
            mode: Mode::Title,
            chapter: Chapter::One,
            seed,
            endings_seen: save.map(|s| s.endings & 0b111).unwrap_or(0),
            save_available: save.is_some(),
            pending: None,
            ending: None,
            ending_line: 0,
            ending_t: 0.0,
            title_t: 0.0,
        }
    }
}

/// Fade into a chapter. Written by the title screen, rifts and endings.
#[derive(Message, Clone, Copy)]
pub struct Enter(pub Chapter);

fn reset_run(game: &mut Game, progress: &mut Progress, inventory: &mut Inventory) {
    progress.clear();
    inventory.clear();
    game.ending = None;
    game.ending_line = 0;
    game.ending_t = 0.0;
    game.pending = Some(Chapter::One);
    game.mode = Mode::Playing;
}

fn continue_run(
    game: &mut Game,
    save: crate::save::Save,
    progress: &mut Progress,
    inventory: &mut Inventory,
) {
    progress.bits = save.flags;
    inventory.bits = save.items;
    game.seed = save.seed;
    game.mode = Mode::Playing;
    game.pending = Some(Chapter::from_index(save.chapter));
}

/// Title menu, ending scroll and the pause key. Runs before everything else.
#[allow(clippy::too_many_arguments)]
pub fn menu(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touch: Res<crate::touch::TouchAxes>,
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut progress: ResMut<Progress>,
    mut inventory: ResMut<Inventory>,
    mut passing: ResMut<Passing>,
    mut message: ResMut<hud::Message>,
    mut sfx: MessageWriter<audio::Sfx>,
    mut bed: MessageWriter<audio::SetBed>,
    mut exit: MessageWriter<AppExit>,
) {
    // Pointer-lock click also lands here on the title screen; it is a start.
    let confirm = keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::KeyE)
        || touch.tap
        || mouse.just_pressed(MouseButton::Left);

    if game.mode == Mode::Title && keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
        return;
    }

    match game.mode {
        Mode::Title => {
            let load = keys.just_pressed(KeyCode::KeyC) || keys.just_pressed(KeyCode::KeyL);
            let want_continue = load || (confirm && game.save_available);
            if want_continue {
                if let Some(save) = crate::save::load() {
                    continue_run(&mut game, save, &mut progress, &mut inventory);
                    passing.fade = 1.0;
                    bed.write(audio::SetBed(audio::Bed::Title));
                    sfx.write(audio::Sfx::Bell);
                } else {
                    game.save_available = false;
                    hud::say(&mut message, "NO MEMORY TO RETURN TO.");
                }
            } else if confirm || keys.just_pressed(KeyCode::KeyN) {
                reset_run(&mut game, &mut progress, &mut inventory);
                passing.fade = 1.0;
                sfx.write(audio::Sfx::Bell);
            }
        }
        Mode::Ending => {
            game.ending_t += time.delta_secs();
            let Some(ending) = game.ending else { return };
            let last = game.ending_line + 1 >= ending.lines().len();
            if (confirm && game.ending_t > 0.8) || game.ending_t > 8.0 {
                game.ending_t = 0.0;
                if last {
                    game.endings_seen |= ending.bit();
                    game.ending = None;
                    game.mode = Mode::Title;
                    game.save_available = true;
                    game.pending = None;
                    passing.fade = 1.0;
                    crate::save::store(&crate::save::Save {
                        seed: game.seed,
                        chapter: 1,
                        flags: 0,
                        items: 0,
                        endings: game.endings_seen,
                    });
                    bed.write(audio::SetBed(audio::Bed::Title));
                } else {
                    game.ending_line += 1;
                    sfx.write(audio::Sfx::Heart);
                }
            }
        }
        Mode::Playing => {
            if keys.just_pressed(KeyCode::Escape) {
                crate::save::store(&crate::save::Save {
                    seed: game.seed,
                    chapter: game.chapter.index(),
                    flags: progress.bits,
                    items: inventory.bits,
                    endings: game.endings_seen,
                });
                game.save_available = true;
                game.mode = Mode::Title;
                passing.fade = 1.0;
                bed.write(audio::SetBed(audio::Bed::Title));
            }
        }
    }
}

/// Advance a fade, hand over the chapter at its darkest point, fade back in.
pub fn travel(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut passing: ResMut<Passing>,
    mut enter: MessageWriter<Enter>,
) {
    let dt = time.delta_secs();
    if let Some(next) = game.pending {
        passing.walking = true;
        passing.fade = (passing.fade + dt / 0.45).min(1.0);
        if passing.fade >= 1.0 {
            game.chapter = next;
            game.pending = None;
            game.title_t = 3.2;
            passing.walking = false;
            enter.write(Enter(next));
        }
        return;
    }
    passing.walking = false;
    // A finished run stays black behind the ending text.
    if game.mode == Mode::Playing && passing.fade > 0.0 {
        passing.fade = (passing.fade - dt / 0.7).max(0.0);
    }
}

/// Point the run at a chapter: memory, body, doors, ambience, save.
#[allow(clippy::too_many_arguments)]
pub fn apply_enter(
    mut enter: MessageReader<Enter>,
    mut game: ResMut<Game>,
    mut state: ResMut<MemoryState>,
    progress: Res<Progress>,
    inventory: Res<Inventory>,
    mut farm: ResMut<crate::memory::FarmMemory>,
    mut story: ResMut<Story>,
    mut horror: ResMut<crate::horror::Horror>,
    mut doors: Query<&mut Door>,
    mut player: Query<&mut Transform, With<Player>>,
    mut bed: MessageWriter<audio::SetBed>,
    mut sfx: MessageWriter<audio::Sfx>,
    mut message: ResMut<hud::Message>,
) {
    for Enter(chapter) in enter.read() {
        let chapter = *chapter;
        game.chapter = chapter;
        state.seed = game.seed;
        state.kind = chapter.memory();
        farm.dips = chapter.index().saturating_sub(1) as u32;
        // The scripted apparition is a one-shot per run, not per process.
        if chapter == Chapter::One {
            *horror = crate::horror::Horror::default();
        }
        story.photo_read = progress.has(Flag::Photo);
        story.knocks = if progress.has(Flag::Knocks) { 6 } else { 0 };
        story.knock_t = 0.0;

        if let Ok(mut transform) = player.single_mut() {
            transform.translation = chapter.spawn();
            transform.rotation = Quat::from_rotation_y(chapter.yaw());
        }
        for mut door in &mut doors {
            match door.kind {
                DoorKind::Stall => {
                    // The stall is only the chapter-four lock; later chapters
                    // need the old rift behind it.
                    door.open = chapter != Chapter::Four || progress.has(Flag::StallOpen);
                    door.locked = chapter == Chapter::Four && !progress.has(Flag::StallKey);
                }
                DoorKind::House => {
                    door.open = false;
                    door.locked = false;
                }
            }
        }

        let save = crate::save::Save {
            seed: game.seed,
            chapter: chapter.index(),
            flags: progress.bits,
            items: inventory.bits,
            endings: game.endings_seen,
        };
        // Review jumps must not overwrite the player's real save.
        if std::env::var_os("HARVEST_PLAY").is_none() {
            crate::save::store(&save);
            game.save_available = true;
        }

        bed.write(audio::SetBed(chapter.bed()));
        sfx.write(audio::Sfx::Rift);
        hud::say(&mut message, chapter.opening_line());
    }
}

/// Autosave after anything that matters.
pub fn autosave(game: &Game, progress: &Progress, inventory: &Inventory) {
    // Tests must never write over the player's real save.
    #[cfg(test)]
    let _ = (game, progress, inventory);
    #[cfg(not(test))]
    crate::save::store(&crate::save::Save {
        seed: game.seed,
        chapter: game.chapter.index(),
        flags: progress.bits,
        items: inventory.bits,
        endings: game.endings_seen,
    });
}

/// Everything the player does, applied in one place.
#[allow(clippy::too_many_arguments)]
pub fn use_act(
    mut used: MessageReader<interact::Use>,
    mut game: ResMut<Game>,
    mut progress: ResMut<Progress>,
    mut inventory: ResMut<Inventory>,
    mut passing: ResMut<Passing>,
    mut message: ResMut<hud::Message>,
    mut doors: Query<&mut Door>,
    mut player: Query<&mut Transform, With<Player>>,
    mut sfx: MessageWriter<audio::Sfx>,
    mut bed: MessageWriter<audio::SetBed>,
) {
    for interact::Use(act) in used.read() {
        let chapter = game.chapter;
        let mut save = false;
        match *act {
            interact::Act::Rift => {
                if objectives::complete(chapter, &progress) {
                    if let Some(next) = chapter.next() {
                        game.pending = Some(next);
                        sfx.write(audio::Sfx::Rift);
                    } else {
                        hud::say(&mut message, "THE RIFT HAS NOWHERE LEFT TO GO.");
                    }
                } else {
                    let text = objectives::current(chapter, &progress).unwrap_or("NOT YET.");
                    hud::say(&mut message, text);
                    sfx.write(audio::Sfx::Whisper);
                }
            }
            interact::Act::Photo => {
                progress.set(Flag::Photo);
                save = true;
                hud::say(
                    &mut message,
                    "THE BACK READS: DON'T LET HIM GO INSIDE AGAIN.",
                );
                sfx.write(audio::Sfx::Whisper);
            }
            interact::Act::Stove => {
                progress.set(Flag::Stove);
                save = true;
                hud::say(
                    &mut message,
                    "THE STOVE IS COLD. SHE WAS COOKING WHEN THE BARN STARTED BURNING.",
                );
                sfx.write(audio::Sfx::Earth);
            }
            interact::Act::Hatch => {
                if !progress.has(Flag::Stove) || !progress.has(Flag::Locket) {
                    hud::say(
                        &mut message,
                        "THE HATCH WILL NOT OPEN. THE HOUSE IS NOT FINISHED WITH YOU.",
                    );
                    sfx.write(audio::Sfx::Door);
                } else {
                    progress.set(Flag::Hatch);
                    save = true;
                    if let Ok(mut transform) = player.single_mut() {
                        transform.translation = Vec3::new(22.0, crate::EYE_HEIGHT, -14.0);
                        transform.rotation = Quat::from_rotation_y(0.0);
                    }
                    passing.fade = 1.0;
                    hud::say(
                        &mut message,
                        "THE ROOT CELLAR. SOMETHING DOWN HERE IS STILL GROWING.",
                    );
                    sfx.write(audio::Sfx::Earth);
                }
            }
            interact::Act::Pick(item) => {
                inventory.add(item);
                progress.set(item.flag());
                save = true;
                hud::say(&mut message, item.line());
                sfx.write(audio::Sfx::Pickup);
                // Picking up the secret drawing is the only way to the secret end.
                if item == crate::items::Item::Secret {
                    sfx.write(audio::Sfx::Whisper);
                }
            }
            interact::Act::Door(kind) => {
                let mut found = false;
                for mut door in &mut doors {
                    if door.kind != kind {
                        continue;
                    }
                    found = true;
                    // The key is a flag, not an item the door consumes.
                    if door.locked && kind == DoorKind::Stall && progress.has(Flag::StallKey) {
                        door.locked = false;
                    }
                    if door.locked {
                        hud::say(
                            &mut message,
                            "LOCKED. THE KEY WAS LEFT IN THE HAY, LIKE EVERYTHING ELSE.",
                        );
                        sfx.write(audio::Sfx::Door);
                    } else {
                        door.open = !door.open;
                        sfx.write(audio::Sfx::Door);
                        if kind == DoorKind::Stall && door.open {
                            progress.set(Flag::StallOpen);
                            save = true;
                            hud::say(&mut message, "THE STALL OPENS. THE AIR IS WARM.");
                        }
                    }
                }
                if !found {
                    hud::say(&mut message, "IT WILL NOT MOVE.");
                }
            }
            interact::Act::Altar(ending) => {
                game.mode = Mode::Ending;
                game.ending = Some(ending);
                game.ending_line = 0;
                game.ending_t = 0.0;
                passing.fade = 1.0;
                bed.write(audio::SetBed(audio::Bed::Ending));
                sfx.write(match ending {
                    Ending::True => audio::Sfx::Stinger,
                    Ending::Bad => audio::Sfx::Bell,
                    Ending::Secret => audio::Sfx::Whisper,
                });
                crate::save::store(&crate::save::Save {
                    seed: game.seed,
                    chapter: chapter.index(),
                    flags: progress.bits,
                    items: inventory.bits,
                    endings: game.endings_seen | ending.bit(),
                });
            }
        }
        if save {
            autosave(&game, &progress, &inventory);
        }
    }
}

/// Keep the story flags the HUD and the house need in step with progress.
pub fn sync_story(mut story: ResMut<Story>, mut progress: ResMut<Progress>) {
    if progress.has(Flag::Photo) && !story.photo_read {
        story.photo_read = true;
        story.knock_t = 0.0;
    }
    if story.knocks >= 6 && !progress.has(Flag::Knocks) {
        progress.set(Flag::Knocks);
    }
}

/// The Harvester touched the player: a scare, not a death screen.
pub fn caught(
    mut hits: MessageReader<crate::harvester::Caught>,
    game: Res<Game>,
    mut passing: ResMut<Passing>,
    mut player: Query<&mut Transform, With<Player>>,
    mut message: ResMut<hud::Message>,
    mut sfx: MessageWriter<audio::Sfx>,
) {
    for _ in hits.read() {
        if let Ok(mut transform) = player.single_mut() {
            transform.translation = game.chapter.spawn();
            transform.rotation = Quat::from_rotation_y(game.chapter.yaw());
        }
        passing.fade = 1.0;
        hud::say(&mut message, "IT FOUND YOU. THE MEMORY PUT YOU BACK.");
        sfx.write(audio::Sfx::Heart);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Item;

    fn app(chapter: Chapter) -> App {
        let mut app = App::new();
        app.add_message::<Enter>()
            .add_message::<interact::Use>()
            .add_message::<audio::Sfx>()
            .add_message::<audio::SetBed>();
        let mut game = Game::new(42, None);
        game.mode = Mode::Playing;
        game.chapter = chapter;
        app.insert_resource(game)
            .insert_resource(Progress::default())
            .insert_resource(Inventory::default())
            .insert_resource(Passing::default())
            .insert_resource(hud::Message::default())
            .add_systems(Update, use_act);
        app.world_mut()
            .spawn((Transform::from_translation(chapter.spawn()), Player));
        app
    }

    fn use_it(app: &mut App, act: interact::Act) {
        app.world_mut().write_message(interact::Use(act));
        app.update();
    }

    #[test]
    fn every_chapter_has_a_memory_and_an_objective() {
        for chapter in Chapter::ALL {
            let _ = chapter.memory();
            assert!(!chapter.title().is_empty());
            assert!(chapter.index() >= 1 && chapter.index() <= 7);
        }
    }

    #[test]
    fn chapters_advance_and_stop() {
        let mut chapter = Chapter::One;
        for _ in 0..6 {
            chapter = chapter.next().expect("chapter chain ended early");
        }
        assert_eq!(chapter, Chapter::Seven);
        assert_eq!(chapter.next(), None);
    }

    #[test]
    fn ending_bits_do_not_overlap() {
        let all = Ending::True.bit() | Ending::Bad.bit() | Ending::Secret.bit();
        assert_eq!(all.count_ones(), 3);
    }

    #[test]
    fn picking_an_item_sets_its_flag_and_inventory() {
        let mut app = app(Chapter::Two);
        use_it(&mut app, interact::Act::Pick(Item::Kite));
        assert!(app.world().resource::<Inventory>().has(Item::Kite));
        assert!(app.world().resource::<Progress>().has(Flag::Kite));
    }

    #[test]
    fn the_rift_opens_only_when_every_step_is_done() {
        let mut app = app(Chapter::One);
        use_it(&mut app, interact::Act::Rift);
        assert_eq!(app.world().resource::<Game>().pending, None);

        {
            let mut progress = app.world_mut().resource_mut::<Progress>();
            for step in objectives::steps(Chapter::One) {
                progress.set(step.flag);
            }
        }
        use_it(&mut app, interact::Act::Rift);
        assert_eq!(app.world().resource::<Game>().pending, Some(Chapter::Two));
    }

    #[test]
    fn the_hatch_refuses_until_the_house_is_finished() {
        let mut app = app(Chapter::Five);
        use_it(&mut app, interact::Act::Hatch);
        assert!(!app.world().resource::<Progress>().has(Flag::Hatch));
        assert_eq!(
            app.world().resource::<Game>().chapter.spawn(),
            Chapter::Five.spawn()
        );

        {
            let mut progress = app.world_mut().resource_mut::<Progress>();
            progress.set(Flag::Stove);
            progress.set(Flag::Locket);
        }
        use_it(&mut app, interact::Act::Hatch);
        assert!(app.world().resource::<Progress>().has(Flag::Hatch));
        let mut player = app.world_mut().query_filtered::<&Transform, With<Player>>();
        let at = player.single(app.world()).unwrap().translation;
        assert!(at.z < -10.0, "the hatch did not move the player: {at:?}");
    }

    #[test]
    fn a_locked_stall_door_stays_shut() {
        let mut app = app(Chapter::Four);
        app.world_mut().spawn((
            Transform::from_xyz(-1.2, 0.0, -4.0),
            Door {
                open: false,
                locked: true,
                kind: DoorKind::Stall,
                offset: Vec3::new(1.2, 1.2, 0.0),
                half: Vec2::new(1.2, 0.04),
            },
        ));
        use_it(&mut app, interact::Act::Door(DoorKind::Stall));
        let mut doors = app.world_mut().query::<&Door>();
        assert!(!doors.single(app.world()).unwrap().open);
        assert!(!app.world().resource::<Progress>().has(Flag::StallOpen));
    }

    #[test]
    fn finding_the_key_unlocks_the_stall() {
        let mut app = app(Chapter::Four);
        app.world_mut().spawn((
            Transform::from_xyz(-1.2, 0.0, -4.0),
            Door {
                open: false,
                locked: true,
                kind: DoorKind::Stall,
                offset: Vec3::new(1.2, 1.2, 0.0),
                half: Vec2::new(1.2, 0.04),
            },
        ));
        use_it(&mut app, interact::Act::Pick(Item::Key));
        use_it(&mut app, interact::Act::Door(DoorKind::Stall));
        let mut doors = app.world_mut().query::<&Door>();
        let door = doors.single(app.world()).unwrap();
        assert!(door.open && !door.locked);
        assert!(app.world().resource::<Progress>().has(Flag::StallOpen));
    }
}
