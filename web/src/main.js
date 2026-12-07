import init from "../pkg/the_last_harvest.js";

// The control hint only matters until the first touch or click.
addEventListener(
  "pointerdown",
  () => document.getElementById("hint")?.remove(),
  {
    once: true,
  },
);

// Bevy appends its own canvas; drop the title card once it exists.
init().then(() => document.getElementById("boot")?.remove());
