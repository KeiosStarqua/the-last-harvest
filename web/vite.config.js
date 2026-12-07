import { defineConfig } from "vite";

export default defineConfig({
  // Relative urls so dist/ works on a Cloudflare Worker, Pages, or a file share.
  base: "./",
  build: {
    target: "esnext",
    // The wasm is ~20 MB; inlining it as base64 would only make it bigger.
    assetsInlineLimit: 0,
  },
});
