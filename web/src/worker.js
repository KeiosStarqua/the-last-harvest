// Release gateway. Every request is answered from one immutable GitHub Release,
// so index.html, the JS glue and the wasm always come from the same build. A
// session is pinned with a cookie set by the entrypoint; reloading "/" moves it
// to the newest published release. `?v=v1.2.3` pins any request by hand
// (rollback, debugging).
const REPO = "KeiosStarqua/the-last-harvest";
const DOWNLOAD = `https://github.com/${REPO}/releases/download`;
const LATEST = `https://github.com/${REPO}/releases/latest/download/manifest.json`;

// Cache keys live in their own namespace; the tag inside the key is what makes
// an entry immutable.
const ORIGIN = "https://release-gateway.invalid";

const TAG = /^v\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?$/;
const SHA = /^[0-9a-f]{40}$/;
// Release assets are flat, so a manifest path maps to a name without slashes.
const ASSET = /^[A-Za-z0-9._~-]+$/;
const COOKIE = "harvest_release";
// How long a new release may take to reach a player who reloads.
const LATEST_TTL = 60_000;
const IMMUTABLE = 0;

const cache = caches.default;

export default {
  async fetch(req, env, ctx) {
    const url = new URL(req.url);
    // The workers.dev address is legacy; keep bookmarks and links on the canonical host.
    if (url.hostname === "the-last-harvest.khoi0941.workers.dev") {
      url.hostname = "the-last-harvest.taquangkhoi.com";
      url.protocol = "https:";
      return Response.redirect(url.toString(), 301);
    }
    // A HEAD from a monitor must not fetch (and cache) the 20 MB body.
    if (req.method !== "GET")
      return text("method not allowed\n", 405, { allow: "GET" });

    if (url.pathname === "/game.wasm") return wasm(url, ctx);

    const entrypoint = url.pathname === "/" || url.pathname === "/index.html";
    const asked = url.searchParams.get("v");
    if (asked !== null && !TAG.test(asked)) return text("expected ?v=v1.2.3\n", 400);

    // Only the entrypoint follows the newest release; everything else stays on
    // the version this session started with.
    let tag = asked;
    if (!tag) tag = entrypoint ? "latest" : (cookieTag(req) ?? "latest");

    const m = await manifest(tag, ctx);
    if (!m || !m.assets["/index.html"] || !m.assets["/game.wasm"])
      return text("release unavailable\n", 502);

    const entry = entrypoint ? m.assets["/index.html"] : m.assets[url.pathname];
    if (!entry) return text("not found\n", 404);

    const res = await asset(ctx, m.version, entry);
    if (!res) return text("release unavailable\n", 502);

    if (entrypoint) {
      res.headers.set("cache-control", "no-store");
      res.headers.append("set-cookie", `${COOKIE}=${m.version}; Path=/; SameSite=Lax`);
      return versioned(res, m.version);
    }
    return res;
  },
};

// A release tag in the corner, so a player can see which build they got. It is
// injected here, not baked into the page, so every published release shows it.
// The tag is already checked by TAG, so it is safe in the markup.
async function versioned(res, version) {
  const html = (await res.text()).replace(
    "</body>",
    `<div style="position:fixed;right:.7rem;bottom:.5rem;z-index:2;font:10px/1 ui-monospace,monospace;letter-spacing:.12em;color:#5d5649;pointer-events:none">${version}</div></body>`,
  );
  const headers = new Headers(res.headers);
  headers.delete("content-length");
  return new Response(html, { status: res.status, headers });
}

async function wasm(url, ctx) {
  const tag = url.searchParams.get("tag") ?? "";
  const sha = url.searchParams.get("sha") ?? "";
  if (!TAG.test(tag) || !SHA.test(sha))
    return text("expected ?tag=v1.2.3&sha=<40 hex>\n", 400);

  const m = await manifest(tag, ctx);
  // build.json and the release must agree, so a glue/wasm mix cannot happen.
  if (!m || m.sha !== sha || !m.assets["/game.wasm"])
    return text("not found\n", 404);

  const res = await asset(ctx, tag, m.assets["/game.wasm"], `?sha=${sha}`);
  return res ?? text("release unavailable\n", 502);
}

// fetch is streamed straight through, never buffered, so the 20 MB wasm never
// sits in Worker memory.
async function asset(ctx, tag, entry, variant = "") {
  const key = new Request(`${ORIGIN}/asset/${tag}/${entry.asset}${variant}`);
  const hit = await cache.match(key);
  if (hit) return new Response(hit.body, hit);

  let up;
  try {
    up = await fetch(`${DOWNLOAD}/${tag}/${entry.asset}`);
  } catch {
    return null;
  }
  if (!up.ok) return null;

  const res = new Response(up.body, up);
  // The upstream serves octet-stream with an attachment disposition; browsers
  // need the manifest's type, and wasm-bindgen refuses anything but
  // application/wasm for instantiateStreaming.
  res.headers.set("content-type", entry.type);
  res.headers.delete("content-disposition");
  res.headers.set("cache-control", "public, max-age=31536000, immutable");
  // A failed lookup is never cached; a successful one is keyed by tag and sha.
  ctx.waitUntil(cache.put(key, res.clone()).catch(() => {}));
  return new Response(res.body, res);
}

function manifest(tag, ctx) {
  const key = `/manifest/${tag}`;
  const url = tag === "latest" ? LATEST : `${DOWNLOAD}/${tag}/manifest.json`;
  return cachedJSON(ctx, key, tag === "latest" ? LATEST_TTL : IMMUTABLE, async () => {
    let m;
    try {
      const res = await fetch(url);
      if (!res.ok) return null;
      m = await res.json();
    } catch {
      return null;
    }
    return valid(m) ? m : null;
  });
}

async function cachedJSON(ctx, key, ttl, load) {
  const req = new Request(ORIGIN + key);
  const hit = await cache.match(req);
  const stored = hit ? await hit.json().catch(() => null) : null;
  if (stored && (ttl === IMMUTABLE || Date.now() - stored.at < ttl))
    return stored.value;

  const value = await load();
  // An outage must not blank the game: the last manifest still works.
  if (!value) return stored?.value ?? null;

  ctx.waitUntil(
    cache
      .put(
        req,
        new Response(JSON.stringify({ at: Date.now(), value }), {
          headers: { "content-type": "application/json" },
        }),
      )
      .catch(() => {}),
  );
  return value;
}

function valid(m) {
  return (
    m !== null &&
    typeof m === "object" &&
    typeof m.version === "string" &&
    TAG.test(m.version) &&
    typeof m.sha === "string" &&
    SHA.test(m.sha) &&
    m.assets !== null &&
    typeof m.assets === "object" &&
    Object.entries(m.assets).every(
      ([path, a]) =>
        path.startsWith("/") &&
        !path.includes("..") &&
        a !== null &&
        typeof a === "object" &&
        typeof a.asset === "string" &&
        ASSET.test(a.asset) &&
        typeof a.type === "string" &&
        a.type.length < 100,
    )
  );
}

function cookieTag(req) {
  const cookie = req.headers.get("cookie") ?? "";
  const found = cookie
    .split(/;\s*/)
    .find((part) => part.startsWith(`${COOKIE}=`));
  const tag = found?.slice(COOKIE.length + 1);
  return tag && TAG.test(tag) ? tag : null;
}

function text(body, status, headers = {}) {
  return new Response(body, {
    status,
    headers: { "cache-control": "no-store", ...headers },
  });
}
