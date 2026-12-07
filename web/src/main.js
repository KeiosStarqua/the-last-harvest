import init from "../pkg/the_last_harvest.js";

// Bevy appends its own canvas; drop the title card once it exists.
init().then(() => document.getElementById("boot")?.remove());
