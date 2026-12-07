# THE LAST HARVEST — Game Design Document

**Psychological horror · First-person · Story-driven**

> "Some memories should stay buried."

Psychological horror · Survival mystery · Single player

## Contents

1. [The story — What happened?](01-story.md)
2. [The real lore — The truth behind the farm](02-lore.md)
3. [Main characters](03-characters.md)
4. [Game world and chapters](04-chapters.md)
5. [Gameplay mechanics](05-mechanics.md)
6. [The opening sequence](06-opening.md)
7. [The endings](07-endings.md)
8. [Systems to build into the game](08-systems.md)
9. [Open design decisions](09-open-decisions.md)

## Repository notes

- `crates/procedural` (`harvest-engine`) — deterministic, dependency-free procedural
  generation: tiling value noise/fbm/ridge (`noise.rs`), colour ramps for wood, grass,
  dirt, stone and the rift plus memory-age/night grading (`palette.rs`), texture
  generators (`texture.rs`) and the single memory-corruption pass (`image.rs`).
- `crates/game` — Bevy 0.20 prototype: barn built from code meshes, 320x180 render target
  upscaled with nearest sampling, fog, flickering bulb, `R` switches the memory state.
- `tools/asset_lab` — renders every texture at every corruption level to `target/asset_lab/`.
- `cargo build`, `cargo test --workspace` and `cargo run -p the_last_harvest` all work.
  Story canon lives in this folder; engineering docs live in `docs/`.
