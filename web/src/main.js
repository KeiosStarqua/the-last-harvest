import "./audio.js";
import init from "../pkg/the_last_harvest.js";

// The loading screen is in index.html. It stays up until Rust calls
// `window.harvestBoot.done()` at the end of startup, so the wasm download, the
// compile and the farm generation all happen behind the same screen.
const overlay = document.getElementById("boot");
const bar = document.getElementById("boot-bar");
const status = document.getElementById("boot-status");
let closed = false;
let shown = -1;

const boot = {
  status(text) {
    if (status) status.textContent = text;
  },
  progress(fraction) {
    const percent = Math.round(Math.min(1, Math.max(0, fraction)) * 100);
    if (percent === shown) return;
    shown = percent;
    overlay?.classList.remove("waiting");
    if (bar) bar.style.transform = `scaleX(${percent / 100})`;
    this.status(`REMEMBERING THE FARM ${percent}%`);
  },
  waiting(text) {
    overlay?.classList.add("waiting");
    this.status(text);
  },
  done() {
    if (closed) return;
    closed = true;
    if (bar) bar.style.transform = "scaleX(1)";
    overlay?.classList.add("gone");
    setTimeout(() => overlay?.remove(), 1000);
  },
  fail(text) {
    if (closed) return;
    closed = true;
    overlay?.classList.add("failed");
    this.status(text);
  },
};
window.harvestBoot = boot;

document
  .getElementById("boot-retry")
  ?.addEventListener("click", () => location.reload());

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

// Count the bytes of the ~25 MB wasm as they arrive, while still handing
// wasm-bindgen a stream so instantiateStreaming keeps working. A body with no
// length becomes the indeterminate bar instead of a lying percentage.
async function streamed(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`wasm ${response.status}`);
  const total = Number(response.headers.get("content-length")) || 0;
  if (!response.body || total === 0) {
    boot.waiting("GROWING THE FIELD");
    return response;
  }
  const reader = response.body.getReader();
  let got = 0;
  const body = new ReadableStream({
    async pull(controller) {
      const { done, value } = await reader.read();
      if (done) {
        controller.close();
        return;
      }
      got += value.byteLength;
      boot.progress(got / total);
      controller.enqueue(value);
    },
    cancel: (reason) => reader.cancel(reason),
  });
  return new Response(body, {
    status: response.status,
    headers: { "content-type": "application/wasm" },
  });
}

try {
  await init(build?.wasm ? await streamed(build.wasm) : undefined);
  boot.waiting("GROWING THE FIELD");
  // Only a build that predates harvestBoot.done() would ever need this.
  setTimeout(() => boot.done(), 15000);
} catch (error) {
  boot.fail("THE FIELD WOULD NOT REMEMBER");
  console.error(error);
}
