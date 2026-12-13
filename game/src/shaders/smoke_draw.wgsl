// The smoke module's drawing (game/src/smoke/): the world's blocks at the
// screen's grain, read from the step's fields (shaders/smoke.wgsl's slots).
// Opacity from thickness in quarter steps; colour from heat, sky light and
// the carried grain, one palette a block; every dither keyed to the grain
// the smoke carries, so it rides with the smoke.

struct ViewHead {
    clip_from_world: mat4x4<f32>,
};

struct D {
    // x, y: the grid's corner less the view's middle (m); z: pixels a
    // metre; w: depth drawn at.
    a: vec4<f32>,
    // x: cell (m); y: cells across; z: block (m); w: the depth of smoke a
    // block looks through (m).
    b: vec4<f32>,
    // x, y: the grid's corner (m, from the body's middle), for the blocks'
    // world grid; z: the share of phase B shown (0..1); w: the grain's
    // scale (m).
    c: vec4<f32>,
    // Palettes in the palette buffer: x FIRE's first entry, y its count;
    // z DUST's, w its count.
    pa: vec4<u32>,
    // x SOOT's, y its count; z STEAM's, w its count.
    pb: vec4<u32>,
    // x: smoke's life (s); y: its fade, the last seconds of it (s); z: the
    // grid's first cloud's radius (m); w: the ground's radius (m).
    e: vec4<f32>,
    // x: the depth looked through, times a cloud's width; y: at most (m);
    // z: dust's light stopped a kilogram where its ground gave none (m²/kg);
    // w: 0 the half drawn behind the ground's tiles, 1 the half in front.
    f: vec4<f32>,
    // x: the DUST palette's mean brightness; y: the concentration (kg/m³)
    // under which a cloud's edge is looked through less than its width (its
    // rim); z: how many ground colours `t` holds.
    g: vec4<f32>,
    // The body's ground colours dust has come off (as drawn, 0..1), at most 8.
    t: array<vec4<f32>, 8>,
};

@group(0) @binding(0) var<uniform> view: ViewHead;
@group(2) @binding(0) var<uniform> d: D;
@group(2) @binding(1) var<storage, read> f: array<f32>;
@group(2) @binding(2) var<storage, read> pal: array<vec4<f32>>;

const DUST: u32 = 6u;
const GA: u32 = 14u;
const LIGHT: u32 = 25u;
const SOLID: u32 = 22u;
const AGE: u32 = 26u;
const TINT: u32 = 28u;
const NEAR: u32 = 36u;
const FINE: u32 = 39u;
const COARSE: u32 = 37u;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec2<f32>,
};

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn at(slot: u32, x: i32, y: i32) -> f32 {
    let n = i32(d.b.y);
    let cx = clamp(x, 0, n - 1);
    let cy = clamp(y, 0, n - 1);
    let nn = u32(n);
    return f[slot * nn * nn + u32(cy * n + cx)];
}

fn sample(slot: u32, fx: f32, fy: f32) -> f32 {
    let gx = fx - 0.5;
    let gy = fy - 0.5;
    let x0 = i32(floor(gx));
    let y0 = i32(floor(gy));
    let tx = gx - f32(x0);
    let ty = gy - f32(y0);
    // (Over the air cells only: the ground's cells hold no smoke, and
    // blended in as nothing they faded the smoke out over the open top of a
    // cell counted as ground, a notch of bare haze a cell wide along the
    // ground: 12 Dec.)
    let w00 = (1.0 - tx) * (1.0 - ty) * (1.0 - at(SOLID, x0, y0));
    let w10 = tx * (1.0 - ty) * (1.0 - at(SOLID, x0 + 1, y0));
    let w01 = (1.0 - tx) * ty * (1.0 - at(SOLID, x0, y0 + 1));
    let w11 = tx * ty * (1.0 - at(SOLID, x0 + 1, y0 + 1));
    let sum = w00 + w10 + w01 + w11;
    if sum < 1e-6 {
        return 0.0;
    }
    return (w00 * at(slot, x0, y0) + w10 * at(slot, x0 + 1, y0) + w01 * at(slot, x0, y0 + 1) + w11 * at(slot, x0 + 1, y0 + 1)) / sum;
}

fn hash(q: vec2<i32>) -> f32 {
    var h = u32(q.x) * 73856093u ^ u32(q.y) * 19349663u;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffu) / 65536.0;
}

// Value noise over the carried coordinates, two octaves: -0.5..0.5.
fn vnoise(q: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(q));
    let t = q - floor(q);
    let s = t * t * (3.0 - 2.0 * t);
    let a = mix(hash(i), hash(i + vec2<i32>(1, 0)), s.x);
    let b = mix(hash(i + vec2<i32>(0, 1)), hash(i + vec2<i32>(1, 1)), s.x);
    return mix(a, b, s.y);
}

fn grain_at(q: vec2<f32>) -> f32 {
    return 0.65 * vnoise(q) + 0.35 * vnoise(q * 2.7 + vec2<f32>(3.1, 0.0)) - 0.5;
}

// (Between its steps, not stepped: six steps of shade over a cloud made
// contour bands across it, "striation ... very artificial": Benjamin,
// 12 Dec.)
fn palette(first: u32, count: u32, t: f32) -> vec3<f32> {
    let x = clamp(t, 0.0, 0.9999) * f32(count - 1u);
    let i = min(u32(floor(x)), count - 1u);
    let j = min(i + 1u, count - 1u);
    return mix(pal[first + i].rgb, pal[first + j].rgb, x - floor(x));
}

@vertex
fn vertex(@location(0) pos: vec3<f32>) -> Out {
    var out: Out;
    let size = d.b.x * d.b.y;
    let local = pos.xy * size;
    let screen = (d.a.xy + local) * d.a.z;
    out.clip = view.clip_from_world * vec4<f32>(screen, d.a.w, 1.0);
    out.local = local;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    // The world block this pixel is in, and its middle in the grid's cells.
    let m = d.b.z;
    let world = d.c.xy + in.local;
    let blk = floor(world / m);
    let mid = (blk + 0.5) * m - d.c.xy;
    let fx = mid.x / d.b.x;
    let fy = mid.y / d.b.x;
    let n = d.b.y;
    if fx < 0.0 || fy < 0.0 || fx >= n || fy >= n {
        discard;
    }
    // Drawn in front of the ground's tiles (and their atmosphere's haze)
    // wherever the ground isn't, by the cell's 16 x 16 sub-blocks of ground
    // (SLOT_FINE); behind them, so the ground hides it at its own blocks,
    // only in a sub-block that is partly ground. (By distance to a ground
    // cell, a cell or two along the ground was behind and hazed: a lavender
    // band 100 m deep under a 3 Mt cloud, speckled where it changed over:
    // Benjamin, 12 Dec.)
    {
        let cell = in.local / d.b.x;
        let ci = vec2<i32>(floor(cell));
        let sub = vec2<i32>(clamp(floor((cell - floor(cell)) * 16.0), vec2<f32>(0.0), vec2<f32>(15.0)));
        let b = u32(sub.y * 16 + sub.x);
        let word = bitcast<u32>(at(FINE + b / 32u, ci.x, ci.y));
        let ground = ((word >> (b & 31u)) & 1u) == 1u;
        if ground != (d.f.w < 0.5) {
            discard;
        }
    }
    let dust = max(sample(DUST, fx, fy), 0.0);
    let soot = max(sample(DUST + 1u, fx, fy), 0.0);
    let steam = max(sample(DUST + 2u, fx, fy), 0.0);
    let heat = max(sample(DUST + 3u, fx, fy), 0.0);
    // (Coarse dust: grit that stops little light, 20 m² a kg.)
    let coarse = max(sample(COARSE, fx, fy), 0.0);
    let c = dust + soot + steam + coarse;
    if c < 1e-5 {
        discard;
    }
    // The grain the smoke carries: phase A or B by a fixed pattern of
    // blocks in the share of B shown, never blended.
    let ga = vec2<f32>(sample(GA, fx, fy), sample(GA + 1u, fx, fy));
    let gb = vec2<f32>(sample(GA + 2u, fx, fy), sample(GA + 3u, fx, fy));
    // (In patches of blocks, not block by block: chosen per block, the two
    // phases' grains side by side read as static: Benjamin, 12 Dec.)
    let use_b = vnoise(blk / 4.0 + vec2<f32>(17.0, 5.0)) < d.c.z;
    // (The carried grain for the shapes, and a roll per block of the carried
    // grain for the dither: smooth noise alone stepped the colours in marbled
    // contour lines; a roll per world block stood still while the smoke slid
    // through it, speckle shimmering in place (the art critic, 12 Dec).)
    let carried = select(ga, gb, use_b);
    let pq = carried * d.c.w / m;
    let cblk = vec2<i32>(floor(pq));
    // (The dither's roll mostly smooth over patches some three blocks
    // across, carried with the smoke, and only a little of each block's own:
    // a full roll per block made the smoke a mottle of single blocks, "like
    // static": Benjamin, 12 Dec. All smooth stepped it in marbled contours:
    // the art critic, 12 Dec.)
    let patchy = vnoise(floor(pq) / 3.0 + vec2<f32>(41.0, 13.0)) - 0.5;
    let fine = hash(cblk + vec2<i32>(7919, 104729)) - 0.5;
    let g = 0.55 * grain_at(carried) + 0.3 * patchy + 0.15 * fine;
    // How opaque: thickness only, by each kind's own mass extinction (soot
    // some 8,700 m² a kg, coarse rock dust 300, cloud droplets 1,500) over
    // the depth looked through; in quarter steps, dithered by the grain.
    // (Looked through a cloud's own width, not a fixed 30 m: the slice is a
    // cut through a round cloud, and its half-width grows as it rises (a
    // quarter of its height, from its first radius; the step's entrainment
    // takes the same). Through 30 m every cloud looked thin: Benjamin, 12
    // Dec, "a bit too transparent in all cases".)
    let z = max(length(world) - d.e.w, 0.0);
    // (Its rim, where the smoke thins, looked through less than its width,
    // so a cloud's edge steps down through the quarter opacities instead of
    // going from solid to sky in one block: the art critic, 12 Dec.)
    let depth = clamp(2.0 * (d.e.z + 0.25 * z) * d.f.x, d.b.w, d.f.y) * clamp(c / max(d.g.y, 1e-9), 0.05, 1.0);
    // Dust's light stopped a kilogram from the ground it came off.
    let kd = select(d.f.z, sample(TINT + 3u, fx, fy) / max(dust, 1e-12), sample(TINT + 3u, fx, fy) > 1e-9 * dust && dust > 1e-9);
    let alpha = 1.0 - exp(-(8700.0 * soot + kd * dust + 20.0 * coarse + 1500.0 * steam) * depth);
    // (In sixteenths, dithered lightly by the grain: in quarters a cloud's
    // thickness showed as contour bands across it: Benjamin, 12 Dec.)
    var a = clamp(round(alpha * 16.0 + 0.8 * g) / 16.0, 0.0, 1.0);
    // Its age: shown fully until the last `e.y` seconds of its life, then
    // faded on a decaying curve (quick at first, easing out at nothing),
    // evenly over the whole cloud: the faded opacity stepped again by each
    // block's own fixed roll, so the cloud thins block by block everywhere
    // at once, never by its thin edges first (Benjamin, 12 Dec: "visible
    // fully then fades off evenly and rapidly").
    let age = max(sample(AGE, fx, fy), 0.0) / max(c, 1e-9);
    let x = clamp((age - (d.e.x - d.e.y)) / max(d.e.y, 0.01), 0.0, 1.0);
    if x > 0.0 {
        let k = 3.0;
        let keep = (exp(-k * x) - exp(-k)) / (1.0 - exp(-k));
        let roll = 0.85 * (vnoise(floor(pq) / 3.0 + vec2<f32>(97.0, 61.0)) - 0.5) * 1.6 + 0.15 * (hash(cblk + vec2<i32>(4099, 6151)) - 0.5);
        a = clamp(round(a * keep * 16.0 + roll) / 16.0, 0.0, 1.0);
    }
    if a < 0.0625 {
        discard;
    }
    // One palette for a patch of blocks: the kind most of it is, chosen in
    // patches several blocks across by the carried grain, never block by
    // block (a lottery between SOOT and DUST read as speckle four steps
    // apart: the art critic, 11 Dec). Light from above a step or two along
    // it. (No fire's colours: the fireball is drawn once, by look::cloud.)
    let blot = vnoise(select(ga, gb, use_b) * 0.5) - 0.5;
    var col: vec3<f32>;
    let light = sample(LIGHT, fx, fy);
    // (The light's fall from the lit skin into the cloud stretched (its
    // 0.35th power) and over most of the palette: light only a thin skin
    // deep on a big cloud, and over two of its six steps, a 3 Mt cloud was
    // one flat tan shape: Benjamin, 12 Dec, "filling an invisible box".)
    // (Its texture: the carried grain, smooth, on the shade (lumps and
    // wisps riding with the smoke), at two sizes; never stepped.)
    let tex = 0.6 * grain_at(carried) + 0.4 * grain_at(carried * 0.35 + vec2<f32>(11.0, 7.0));
    let tone = clamp(0.2 + 0.3 * tex + 0.04 * fine + 0.8 * (1.0 - pow(light, 0.35)) - 0.15 * (1.0 - min(c * 400.0, 1.0)), 0.0, 0.9999);
    let soot_share = soot / max(c, 1e-9);
    let dust_share = (dust + coarse) / max(c, 1e-9);
    if dust_share > 0.5 + 0.3 * blot {
        col = palette(d.pa.z, d.pa.w, tone);
        // Its ground's colour, as the ground is drawn on screen: the carried
        // mix snapped to the nearest of the body's ground colours it came
        // off (the second nearest in ragged patches where it is a mix), never
        // each channel rounded on its own (that shifted greys into olive and
        // mauve steps: the art critic, 12 Dec); the palette's step for light
        // and shade.
        let tw = sample(TINT, fx, fy);
        let nt = u32(d.g.z);
        if tw > 1e-9 * dust && dust > 1e-9 && nt > 0u {
            let mixed = vec3<f32>(tw, sample(TINT + 1u, fx, fy), sample(TINT + 2u, fx, fy)) / dust;
            var i1 = 0u;
            var i2 = 0u;
            var d1 = 1e9;
            var d2 = 1e9;
            for (var i = 0u; i < min(nt, 8u); i++) {
                let dd = distance(mixed, d.t[i].rgb);
                if dd < d1 {
                    d2 = d1;
                    i2 = i1;
                    d1 = dd;
                    i1 = i;
                } else if dd < d2 {
                    d2 = dd;
                    i2 = i;
                }
            }
            let pick = select(i1, i2, nt > 1u && d1 / max(d1 + d2, 1e-6) > 0.3 + 0.25 * blot);
            // (Brightened or darkened by the palette's step as a power of
            // its darkness, never past white: as a product, clamped, pale
            // ground's dust went past 1 at every step from the middle up,
            // and a big cloud over pale ground was one flat tan shape, its
            // light and shade gone: Benjamin, 12 Dec, a 3 Mt cloud "filling
            // an invisible box".)
            let k = dot(col, vec3<f32>(0.3, 0.59, 0.11)) / max(d.g.x, 0.05);
            col = vec3<f32>(1.0) - pow(max(vec3<f32>(1.0) - d.t[pick].rgb, vec3<f32>(1e-4)), vec3<f32>(k));
        }
    } else if soot_share + dust_share > 0.5 + 0.3 * blot {
        col = palette(d.pb.x, d.pb.y, tone);
    } else {
        // (Steam a step down from its brightest once cooled: at full white
        // for its whole life it was the brightest thing on screen long after
        // the core had gone: the art critic, 12 Dec.)
        col = palette(d.pb.z, d.pb.w, clamp(tone + 0.15 * (1.0 - min(heat * 4.0, 1.0)), 0.0, 0.9999));
    }
    let _h = heat;
    // (Nearly grey: `smoke_colour` of its colour kept (0.12), its
    // brightness all of it, so the light, shade, density and the ground's
    // light or dark still show; at full colour the clouds read as candy:
    // Benjamin, 12 Dec, "grayscale with maybe the smallest hint of color".)
    let lum = dot(col, vec3<f32>(0.3, 0.59, 0.11));
    col = mix(vec3<f32>(lum), col, clamp(d.g.w, 0.0, 1.0));
    return vec4<f32>(to_linear(col.r), to_linear(col.g), to_linear(col.b), a);
}
