//! Sound, synthesized in the browser.
//!
//! `bevy_audio` is deliberately not compiled: it needs libasound natively and
//! costs megabytes in a wasm already near Cloudflare's 25 MiB asset limit.
//! `web/src/audio.js` builds every cue and ambience from oscillators and noise
//! at runtime instead. Native builds keep the same systems and stay silent, so
//! there is one gameplay code path.

use bevy::prelude::*;

use crate::game::{Game, Mode};
use crate::touch::TouchAxes;

#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Step,
    Knock,
    Whisper,
    Pickup,
    Rift,
    Stinger,
    Door,
    Heart,
    Earth,
    Bell,
}

impl Sfx {
    fn name(self) -> &'static str {
        match self {
            Self::Step => "step",
            Self::Knock => "knock",
            Self::Whisper => "whisper",
            Self::Pickup => "pickup",
            Self::Rift => "rift",
            Self::Stinger => "stinger",
            Self::Door => "door",
            Self::Heart => "heart",
            Self::Earth => "earth",
            Self::Bell => "bell",
        }
    }
}

#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bed {
    Title,
    Happy,
    Distorted,
    Corrupted,
    Forgotten,
    Ending,
}

impl Bed {
    fn name(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Happy => "happy",
            Self::Distorted => "distorted",
            Self::Corrupted => "corrupted",
            Self::Forgotten => "forgotten",
            Self::Ending => "ending",
        }
    }
}

#[derive(Message, Clone, Copy)]
pub struct SetBed(pub Bed);

#[cfg(target_arch = "wasm32")]
mod bridge {
    use wasm_bindgen::{JsCast, JsValue};

    /// `window.harvestAudio` is an object; each call fetches its method.
    fn audio() -> Option<JsValue> {
        let window = JsValue::from(web_sys::window()?);
        let value = js_sys::Reflect::get(&window, &JsValue::from_str("harvestAudio")).ok()?;
        value.is_object().then_some(value)
    }

    fn call(name: &str, arg: Option<&JsValue>) {
        let Some(audio) = audio() else { return };
        let Some(method) = js_sys::Reflect::get(&audio, &JsValue::from_str(name))
            .ok()
            .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
        else {
            return;
        };
        // Failures are a browser without Web Audio, not a gameplay problem.
        let _ = match arg {
            Some(arg) => method.call1(&audio, arg),
            None => method.call0(&audio),
        };
    }

    pub fn start(seed: u64) {
        call("start", Some(&JsValue::from_f64(seed as f64)));
    }

    pub fn cue(name: &str) {
        call("cue", Some(&JsValue::from_str(name)));
    }

    pub fn bed(name: &str) {
        call("ambience", Some(&JsValue::from_str(name)));
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod bridge {
    pub fn start(_seed: u64) {}
    pub fn cue(_name: &str) {}
    pub fn bed(_name: &str) {}
}

/// Raises the context as soon as the app starts. The JS side registers the
/// gesture listeners that actually unlock it on mobile.
pub fn start(seed: u64) {
    bridge::start(seed);
}

pub fn publish(mut cues: MessageReader<Sfx>, mut beds: MessageReader<SetBed>) {
    for sfx in cues.read() {
        bridge::cue(sfx.name());
    }
    for SetBed(bed) in beds.read() {
        bridge::bed(bed.name());
    }
}

/// Footsteps follow the same walk the controller uses, on every platform.
pub fn footsteps(
    time: Res<Time>,
    game: Res<Game>,
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<TouchAxes>,
    mut timer: Local<f32>,
) {
    if game.mode != Mode::Playing {
        *timer = 0.0;
        return;
    }
    let moving = keys.any_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD])
        || keys.pressed(KeyCode::ShiftLeft)
        || touch.walk != Vec2::ZERO;
    if !moving {
        *timer = 0.0;
        return;
    }
    *timer -= time.delta_secs();
    if *timer <= 0.0 {
        // No per-sound message plumbing for the most frequent cue.
        bridge::cue("step");
        *timer = if keys.pressed(KeyCode::ShiftLeft) {
            0.31
        } else {
            0.47
        };
    }
}
