// The rift: a tear in the wall that is not lit, it emits. Everything is
// computed per fragment from the wall's UV and the global clock, so the tear
// never repeats and never needs a texture.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

struct RiftParams {
    // x: seed, y: corruption, z: intensity, w: unused
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> rift: RiftParams;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < 5; i = i + 1) {
        sum += amp * vnoise(q);
        q *= 2.0;
        amp *= 0.5;
    }
    return sum;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let uv = mesh.uv;
    let seed = rift.params.x;
    let corruption = rift.params.y;
    let intensity = rift.params.z;

    // The tear wanders as it rises: a noisy centre line with a noisy width.
    let centre = 0.5 + (fbm(vec2<f32>(uv.y * 3.0 + seed, t * 0.11)) - 0.5) * 0.18;
    let dx = abs(uv.x - centre);
    let half_width = 0.15 + 0.09 * fbm(vec2<f32>(uv.y * 7.0 + seed, t * 0.35));

    // Taper both ends so it reads as a tear, not a door.
    let taper = smoothstep(0.0, 0.16, uv.y) * (1.0 - smoothstep(0.84, 1.0, uv.y));
    let body = smoothstep(0.0, 0.03, (half_width - dx) * taper);

    // Veins crawl upward through the void, faster as the memory rots.
    let veins = fbm(vec2<f32>(uv.x * 15.0 + seed, uv.y * 7.0 - t * (0.5 + corruption)));
    let crack = smoothstep(0.44, 0.70, veins);
    let flicker = 0.72 + 0.28 * sin(t * 23.0) * sin(t * 7.3 + seed);

    let void_colour = vec3<f32>(0.015, 0.0, 0.03);
    let hot = vec3<f32>(0.86, 0.56, 1.0);
    var colour = void_colour + hot * crack * flicker * intensity * (0.7 + corruption);

    // Horizontal slice displacement at high corruption.
    if (corruption > 0.5) {
        let band = floor(uv.y * 24.0 + seed);
        let glitch = hash21(vec2<f32>(band, floor(t * 9.0)));
        if (glitch > 1.0 - corruption * 0.25) {
            colour = mix(colour, vec3<f32>(0.9, 0.8, 1.0), 0.55);
        }
    }

    // Fade at the very edge of the quad so there is no visible seam.
    let edge_fade = smoothstep(0.0, 0.04, uv.x) * (1.0 - smoothstep(0.96, 1.0, uv.x));
    return vec4<f32>(colour, body * edge_fade);
}
