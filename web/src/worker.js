// The game wasm is streamed from the GitHub release instead of being deployed as
// a static asset, because Cloudflare caps an asset file at 25 MiB.
const UPSTREAM =
  "https://github.com/KeiosStarqua/the-last-harvest/releases/download";
const ASSET = "the_last_harvest_bg.wasm";

// CI clobbers the same SemVer tag on every push, so the tag names the place and
// the commit sha names the build: the sha is what the cache is keyed on.
const TAG = /^v\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/;
const SHA = /^[0-9a-f]{40}$/;

export default {
  async fetch(req, env, ctx) {
    const url = new URL(req.url);
    // Everything else is a static asset and never reaches this script.
    if (url.pathname !== "/game.wasm")
      return new Response("not found\n", { status: 404 });
    // A HEAD from a monitor or a probe must not fetch (and cache) the 20 MB
    // body with an empty response, which would break the next real player.
    if (req.method !== "GET")
      return new Response("method not allowed\n", {
        status: 405,
        headers: { allow: "GET" },
      });

    const tag = url.searchParams.get("tag") ?? "";
    const sha = url.searchParams.get("sha") ?? "";
    if (!TAG.test(tag) || !SHA.test(sha))
      return new Response("expected ?tag=v1.2.3&sha=<40 hex>\n", {
        status: 400,
      });

    const cache = caches.default;
    const key = new Request(url.toString(), { method: "GET" });
    const hit = await cache.match(key);
    if (hit) return hit;

    let res;
    try {
      // GitHub answers with a redirect to its blob host; fetch follows it and the
      // body is streamed straight through, never buffered.
      const up = await fetch(`${UPSTREAM}/${tag}/${ASSET}`);
      if (!up.ok) return fail(`upstream ${up.status}`);
      res = new Response(up.body, up);
    } catch {
      return fail("upstream unreachable");
    }

    // wasm-bindgen's instantiateStreaming refuses any other type, and the release
    // asset is served as octet-stream with an attachment disposition.
    res.headers.set("content-type", "application/wasm");
    res.headers.delete("content-disposition");
    // The key holds the sha, so this body can never go stale.
    res.headers.set("cache-control", "public, max-age=31536000, immutable");

    ctx.waitUntil(cache.put(key, res.clone()).catch(() => {}));
    return res;
  },
};

// A failed fetch is never cached, in the edge or in the browser.
function fail(message) {
  return new Response(message + "\n", {
    status: 502,
    headers: { "cache-control": "no-store" },
  });
}
