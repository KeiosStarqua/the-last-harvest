import "./audio.js";
import init from "../pkg/the_last_harvest.js";

// The control hint only matters until the first touch or click.
addEventListener(
  "pointerdown",
  () => document.getElementById("hint")?.remove(),
  {
    once: true,
  },
);

// The wasm is not in this bundle: build.json names the Worker route that streams
// it from the release. Without build.json (vite dev) init falls back to the wasm
// vite emitted next to this module.
const build = await fetch("./build.json")
  .then((r) => (r.ok ? r.json() : null))
  .catch(() => null);

// Bevy appends its own canvas; drop the title card once it exists. A failed
// stream (the Worker returns 502) leaves a message instead of a blank page.
init(build?.wasm).then(
  () => document.getElementById("boot")?.remove(),
  (e) => {
    const boot = document.getElementById("boot");
    if (boot) boot.textContent = "could not load the game";
    console.error(e);
  },
);
