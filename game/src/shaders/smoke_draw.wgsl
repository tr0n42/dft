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
    // x: optical depth over which a cloud shades from lit to darkest; y:
    // how much hot smoke glows; z: how far lights tint it.
    h: vec4<f32>,
    // The lights' colour (the ion beam's).
    lc: vec4<f32>,
    // x: how strongly fire's light up through the smoke tints it.
    k: vec4<f32>,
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
const FUEL: u32 = 47u;
const FIRELIT: u32 = 51u;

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

// The same reading as `sample`, its cell and four weights worked out once for a pixel and
// used for every field read there (the code review of 14 Dec: of 137 reads a smoke pixel made,
// 68 were the same four ground flags again). The picture is the same.
struct Bil {
    x0: i32,
    y0: i32,
    w: vec4<f32>,
}

fn bil(fx: f32, fy: f32) -> Bil {
    let gx = fx - 0.5;
    let gy = fy - 0.5;
    let x0 = i32(floor(gx));
    let y0 = i32(floor(gy));
    let tx = gx - f32(x0);
    let ty = gy - f32(y0);
    var w = vec4<f32>((1.0 - tx) * (1.0 - ty) * (1.0 - at(SOLID, x0, y0)), tx * (1.0 - ty) * (1.0 - at(SOLID, x0 + 1, y0)), (1.0 - tx) * ty * (1.0 - at(SOLID, x0, y0 + 1)), tx * ty * (1.0 - at(SOLID, x0 + 1, y0 + 1)));
    let sum = w.x + w.y + w.z + w.w;
    w = select(vec4<f32>(0.0), w / max(sum, 1e-6), sum >= 1e-6);
    var b: Bil;
    b.x0 = x0;
    b.y0 = y0;
    b.w = w;
    return b;
}

fn samp(b: Bil, slot: u32) -> f32 {
    return b.w.x * at(slot, b.x0, b.y0) + b.w.y * at(slot, b.x0 + 1, b.y0) + b.w.z * at(slot, b.x0, b.y0 + 1) + b.w.w * at(slot, b.x0 + 1, b.y0 + 1);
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
    var fx = mid.x / d.b.x;
    var fy = mid.y / d.b.x;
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
    // The grain the smoke carries (see below), read where the block is.
    let b0 = bil(fx, fy);
    let ga = vec2<f32>(samp(b0, GA), samp(b0, GA + 1u));
    let gb = vec2<f32>(samp(b0, GA + 2u), samp(b0, GA + 3u));
    let wb = clamp(d.c.z, 0.0, 1.0);
    let wa = 1.0 - wb;
    let wn = 1.0 / sqrt(max(wa * wa + wb * wb, 0.25));
    // (Where the grid's cells are coarser than the blocks drawn, the field is read a little way
    // off, by a noise riding with the smoke, up to most of a cell: so a cloud on 4 or 8 m cells
    // shows ragged edges and lumps at the blocks' size instead of a smooth blur, as one on half
    // metre cells does (Benjamin, 18 Dec: "smoke also seems to apply different resolutions even
    // at the same zoom level"). Nothing where cells are as fine as the blocks.)
    {
        // (By the cells' size in metres, never the zoom: set by the zoom, the push jumped as
        // the blocks crossed a whole metre and the outline popped; and under half a cell, so the
        // read never folds back over itself into slivers and slits (the art critic, 18 Dec).)
        let wk = clamp((d.b.x - 1.0) / 3.0, 0.0, 1.0);
        if wk > 0.0 {
            let qa = ga * d.c.w / (1.6 * d.b.x);
            let qb = gb * d.c.w / (1.6 * d.b.x);
            let va = vec2<f32>(vnoise(qa) - 0.5 + 0.5 * (vnoise(qa * 2.3 + vec2<f32>(7.0, 3.0)) - 0.5), vnoise(qa + vec2<f32>(17.3, 5.1)) - 0.5 + 0.5 * (vnoise(qa * 2.3 + vec2<f32>(1.0, 11.0)) - 0.5));
            let vb = vec2<f32>(vnoise(qb) - 0.5 + 0.5 * (vnoise(qb * 2.3 + vec2<f32>(7.0, 3.0)) - 0.5), vnoise(qb + vec2<f32>(17.3, 5.1)) - 0.5 + 0.5 * (vnoise(qb * 2.3 + vec2<f32>(1.0, 11.0)) - 0.5));
            let w = (wa * va + wb * vb) * wn;
            let amp = 0.45 * wk * min(d.h.w, 1.0);
            fx = fx + w.x * amp;
            fy = fy + w.y * amp;
        }
    }
    // (Read once more where the warp moved it; else the same cell and weights.)
    var bw = b0;
    if d.b.x > m {
        bw = bil(fx, fy);
    }
    let dust = max(samp(bw, DUST), 0.0);
    let soot = max(samp(bw, DUST + 1u), 0.0);
    let steam = max(samp(bw, DUST + 2u), 0.0);
    let heat = max(samp(bw, DUST + 3u), 0.0);
    // (Coarse dust: grit that stops little light, 20 m² a kg.)
    let coarse = max(samp(bw, COARSE), 0.0);
    // (Fire's fuel: unburnt vapour and char, dark and smoky, 3,000 m² a kg.)
    let fuel = max(samp(bw, FUEL), 0.0);
    // (The layer over the machines draws only what burns.)
    if d.f.w > 1.5 && !(fuel > 2e-4) {
        discard;
    }
    let c = dust + soot + steam + coarse + fuel;
    // (Written so that a cell holding something that is not a number is
    // left out too: `c < 1e-5` is false for it, and it was drawn, as black.)
    if !(c >= 1e-5) || !(c < 1e9) {
        discard;
    }
    // The grain the smoke carries, in two phases each started afresh in
    // turn while hidden, cross-faded by the share of B shown, the sum kept
    // at the same strength throughout (divided by the root of the weights'
    // squares). (Picked phase A or B patch by patch, patches popped from one
    // texture to the other as the share moved, "pulses where the smoke
    // changes texture": Benjamin, 12 Dec.)
    // (Each phase's noises: the fine grain, patches some three blocks across
    // (by whole blocks, so the dither keeps to blocks), and the shade's
    // texture at two sizes.)
    let pqa = ga * d.c.w / m;
    let pqb = gb * d.c.w / m;
    let g = (wa * (0.65 * grain_at(ga) + 0.35 * (vnoise(floor(pqa) / 3.0 + vec2<f32>(41.0, 13.0)) - 0.5)) + wb * (0.65 * grain_at(gb) + 0.35 * (vnoise(floor(pqb) / 3.0 + vec2<f32>(41.0, 13.0)) - 0.5))) * wn;
    let tex = (wa * (0.6 * grain_at(ga) + 0.4 * grain_at(ga * 0.35 + vec2<f32>(11.0, 7.0))) + wb * (0.6 * grain_at(gb) + 0.4 * grain_at(gb * 0.35 + vec2<f32>(11.0, 7.0)))) * wn;
    let roll_n = (wa * (vnoise(floor(pqa) / 3.0 + vec2<f32>(97.0, 61.0)) - 0.5) + wb * (vnoise(floor(pqb) / 3.0 + vec2<f32>(97.0, 61.0)) - 0.5)) * wn;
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
    let kd = select(d.f.z, samp(bw, TINT + 3u) / max(dust, 1e-12), samp(bw, TINT + 3u) > 1e-9 * dust && dust > 1e-9);
    let alpha = 1.0 - exp(-(8700.0 * soot + kd * dust + 20.0 * coarse + 1500.0 * steam + 3000.0 * fuel) * depth);
    // (In sixteenths, dithered lightly by the grain: in quarters a cloud's
    // thickness showed as contour bands across it: Benjamin, 12 Dec.)
    // (Its thin rim broken up by the grain it carries, in blocks and holes,
    // not a smooth ramp: the art critic, 12 Dec, "soft discs".)
    let rim = 1.0 - smoothstep(0.25, 0.75, alpha);
    let alpha_r = clamp(alpha * (1.0 + 1.6 * rim * g), 0.0, 1.0);
    var a = clamp(round(alpha_r * 16.0 + 0.8 * g) / 16.0, 0.0, 1.0);
    // Its age: shown fully until the last `e.y` seconds of its life, then
    // faded on a decaying curve (quick at first, easing out at nothing),
    // evenly over the whole cloud: the faded opacity stepped again by each
    // block's own fixed roll, so the cloud thins block by block everywhere
    // at once, never by its thin edges first (Benjamin, 12 Dec: "visible
    // fully then fades off evenly and rapidly").
    let age = max(samp(bw, AGE), 0.0) / max(c, 1e-9);
    let x = clamp((age - (d.e.x - d.e.y)) / max(d.e.y, 0.01), 0.0, 1.0);
    if x > 0.0 {
        let k = 3.0;
        let keep = (exp(-k * x) - exp(-k)) / (1.0 - exp(-k));
        let roll = 1.4 * roll_n;
        a = clamp(round(a * keep * 16.0 + roll) / 16.0, 0.0, 1.0);
    }
    if !(a >= 0.0625) {
        discard;
    }
    // Its colour: each kind's own, mixed by how much of each there is,
    // never one kind's palette chosen over another's by a threshold (where
    // the kinds met, patches switched palette: "patchiness", Benjamin, 12
    // Dec). Light from above along it. (No fire's colours: the fireball is
    // drawn once, by look::cloud.)
    // (Shaded over the whole cloud by the optical depth above it, on a
    // logarithm (lit top to darkest underside), not only its first skin:
    // inside a thick cloud the light was nothing everywhere and a 3 Mt cap
    // drew one flat grey: the cinematic and art critics, 12 Dec.)
    let shade = clamp(log(1.0 + max(samp(bw, LIGHT), 0.0)) / log(1.0 + max(d.h.x, 1.0)), 0.0, 1.0);
    // (The light's fall from the lit skin into the cloud stretched (its
    // 0.35th power) and over most of the palette: light only a thin skin
    // deep on a big cloud, and over two of its six steps, a 3 Mt cloud was
    // one flat tan shape: Benjamin, 12 Dec, "filling an invisible box".)
    // (Its texture: the carried grain, smooth, on the shade (lumps and
    // wisps riding with the smoke), at two sizes; never stepped.)
    let tone = clamp(0.2 + 0.3 * tex + 0.8 * shade - 0.15 * (1.0 - min(c * 400.0, 1.0)), 0.0, 0.9999);
    // (Each kind's share of what is seen: by its extinction, as the
    // opacity takes it, not its mass: 5% soot in dust is a third of the
    // optical depth; grit by mass coloured a cell it hardly shows in: the
    // accuracy critic, 12 Dec.)
    let e_s = 8700.0 * soot + 3000.0 * fuel;
    let e_d = kd * dust + 20.0 * coarse;
    let e_w = 1500.0 * steam;
    let e_all = max(e_s + e_d + e_w, 1e-12);
    let soot_share = e_s / e_all;
    let dust_share = e_d / e_all;
    let steam_share = e_w / e_all;
    // Dust: its ground's colour, as the ground is drawn on screen, the
    // carried mix taken between the two nearest of the body's ground
    // colours it came off, never each channel rounded on its own (that
    // shifted greys into olive and mauve: the art critic, 12 Dec); the
    // palette's step for light and shade.
    var col_d = palette(d.pa.z, d.pa.w, tone);
    {
        let tw = samp(bw, TINT);
        let nt = u32(d.g.z);
        if tw > 1e-9 * dust && dust > 1e-9 && nt > 0u {
            let mixed = vec3<f32>(tw, samp(bw, TINT + 1u), samp(bw, TINT + 2u)) / dust;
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
            let w2 = select(0.0, d1 / max(d1 + d2, 1e-6), nt > 1u);
            let base = mix(d.t[i1].rgb, d.t[i2].rgb, w2);
            // (Brightened or darkened by the palette's step as a power of
            // its darkness, never past white: as a product, clamped, pale
            // ground's dust went past 1 at every step from the middle up,
            // and a big cloud over pale ground was one flat tan shape:
            // Benjamin, 12 Dec, a 3 Mt cloud "filling an invisible box".)
            let k = dot(col_d, vec3<f32>(0.3, 0.59, 0.11)) / max(d.g.x, 0.05);
            col_d = vec3<f32>(1.0) - pow(max(vec3<f32>(1.0) - base, vec3<f32>(1e-4)), vec3<f32>(k));
        }
    }
    let col_s = palette(d.pb.x, d.pb.y, tone);
    // (Steam a step down from its brightest once cooled: at full white for
    // its whole life it was the brightest thing on screen long after the
    // core had gone: the art critic, 12 Dec.)
    let col_w = palette(d.pb.z, d.pb.w, clamp(tone + 0.15 * (1.0 - min(heat * 4.0, 1.0)), 0.0, 0.9999));
    var col = dust_share * col_d + soot_share * col_s + steam_share * col_w;
    let _h = heat;
    // (Nearly grey: `smoke_colour` of its colour kept (0.12), its
    // brightness all of it, so the light, shade, density and the ground's
    // light or dark still show; at full colour the clouds read as candy:
    // Benjamin, 12 Dec, "grayscale with maybe the smallest hint of color".)
    let lum = dot(col, vec3<f32>(0.3, 0.59, 0.11));
    col = mix(vec3<f32>(lum), col, clamp(d.g.w, 0.0, 1.0));
    // Hot smoke glows in fire's dull steps by its own heat (the fireball's
    // gas, cooling as the cloud takes over: one body, not a grey ball
    // under a fireball: the cinematic and art critics, 12 Dec), from about
    // 800 K.
    // Fire (docs/design/fluid-fire.md; the director's direction,
    // docs/art-direction/2026-12-17-fluid-fire/): what glows is the
    // particles in the gas (soot, dust, char, oxide) at the gas's
    // temperature, so clean hot air hardly shows and a sooty flame is
    // bright. Each block takes one of FIRE's steps by its temperature,
    // pushed about a step by the grain's patches (never rings round one hot
    // middle), the step replacing its colour. Two states:
    // - burning (fuel in it): the Lit Seam: the gas dark with its own
    //   soot, laced with bright folds two blocks and more wide, wider where
    //   hotter (its hot pocket);
    // - hot, not burning: Ember Plates: bright plates parted by dark cracks
    //   that widen as it cools.
    // Night values (`smoke_night`, lc.w; the director's "Wright's Night", 18 Dec, for Benjamin
    // to pick): smoke a dark body just over the night sky (about 8 to 25 over it), its sky-lit
    // top lighter, so the machines stand a clear step above it and fire, blasts and lights are
    // what make smoke bright (they are laid on after this). Hue and opacity kept.
    {
        let night = clamp(d.lc.w, 0.0, 1.0);
        if night > 0.0 {
            let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
            let want = 0.105 + 0.11 * clamp((tone - 0.2) / 0.7, 0.0, 1.0);
            col = mix(col, col * min(want / max(lum, 1e-3), 1.0), night);
        }
    }
    // Fire's light from below, in the smoke's own shape (the light pass's sweep): FIRE 4 near
    // the flames, FIRE 5 farther up, at most half (the art director, 18 Dec); the flames
    // themselves are laid on after.
    {
        let fl = clamp(samp(bw, FIRELIT) * d.k.x, 0.0, 1.0);
        if fl > 0.02 {
            let f4 = pal[d.pa.x + min(4u, d.pa.y - 1u)].rgb;
            let f5 = pal[d.pa.x + min(5u, d.pa.y - 1u)].rgb;
            col = mix(col, mix(f5, f4, smoothstep(0.5, 1.0, fl)), 0.5 * fl);
        }
    }
    {
        let t_gas = 288.0 / max(1.0 - heat, 0.02);
        let glow_k = clamp(d.h.y, 0.0, 2.0);
        // (Burning: by how much fuel it holds. The flame's own heat is drawn
        // here, from the fuel, up to the flame's 2,250 K at FUEL_LIT: the
        // grid's gas carries only the heat its burning has paid for, which
        // its own expansion spreads thin (the accuracy critic, 17 Dec).)
        let burn_k = clamp(fuel / 0.003, 0.0, 1.0);
        let burning = fuel > 2e-4;
        let t_k = select(t_gas, max(t_gas, mix(t_gas, 2250.0, burn_k)), burning);
        // (How much of it can glow: its particles' optical depth, steam
        // aside; and how bright at its temperature, from dull red at 750 K.)
        let load = 1.0 - exp(-(8700.0 * soot + kd * dust + 20.0 * coarse + 3000.0 * fuel) * depth);
        let vis = clamp((t_k - 750.0) / 700.0, 0.0, 1.0);
        // (In blocks, carried, on a lattice two blocks across, so a fold is
        // never under two blocks wide (1-px seams read as static: the art
        // critic, 17 Dec); folds some twelve blocks apart, plates nine
        // across, whatever the grid's cells.)
        let pa2 = floor(pqa * 0.5) * 2.0;
        let pb2 = floor(pqb * 0.5) * 2.0;
        let seam_n = (wa * grain_at(pa2 / 12.0 + vec2<f32>(5.3, 1.7)) + wb * grain_at(pb2 / 12.0 + vec2<f32>(5.3, 1.7))) * wn;
        let crack_n = (wa * grain_at(pa2 / 9.0 + vec2<f32>(17.0, 3.0)) + wb * grain_at(pb2 / 9.0 + vec2<f32>(17.0, 3.0))) * wn;
        let w_seam = mix(0.06, 0.15, clamp((t_k - 900.0) / 1300.0, 0.0, 1.0));
        // (The burning body darkened smoothly by its fuel, toward SOOT's
        // darkest, never a flat cut-out (a hard black lens in the grey: the
        // art critic, 17 Dec); warmed toward FIRE's dark red near its folds.)
        if burning {
            let soot_dark = palette(d.pb.x, d.pb.y, 0.0);
            col = mix(col, soot_dark, 0.7 * clamp(fuel / 0.006, 0.0, 1.0));
            if abs(seam_n) < 2.5 * w_seam && t_k > 750.0 {
                col = mix(col, pal[d.pa.x + min(5u, d.pa.y - 1u)].rgb, 0.4 * burn_k);
            }
        }
        // (Hot gas that is not burning: the old glow, dull fire steps mixed
        // in by its heat from about 800 K. The Ember Plates drawn for it lit
        // the hot air over lava and burning ground as bright plates and a
        // grid of dots, and filled the sky under the furnace after twelve
        // minutes: Benjamin, 17 Dec, recorded.)
        if !burning {
            let hot = smoothstep(0.62, 0.92, heat) * glow_k;
            if hot > 0.0 {
                let fire = palette(d.pa.x, d.pa.y, mix(0.95, 0.45, clamp(hot, 0.0, 1.0)));
                col = mix(col, fire, clamp(hot, 0.0, 0.9));
            }
        }
        if burning && t_k > 750.0 && load * glow_k > 0.04 {
            let tt = t_k * (1.0 + 0.16 * g);
            // (White only past 2,900 K: only the first instant of a blast's
            // fireball; never in a burning flame, whose top is 2,250 K.)
            var step = 6u;
            if tt > 2900.0 { step = 0u; } else if tt > 2050.0 { step = 1u; } else if tt > 1650.0 { step = 2u; } else if tt > 1300.0 { step = 3u; } else if tt > 1050.0 { step = 4u; } else if tt > 820.0 { step = 5u; }
            if burning {
                step = max(step, 1u);
            }
            var lit = false;
            if burning {
                lit = abs(seam_n) < w_seam;
            } else {
                // (Cracks widening as it cools.)
                let w = mix(0.03, 0.28, 1.0 - vis);
                lit = abs(crack_n) > w;
            }
            let strength = clamp(load * glow_k * mix(0.35, 1.0, vis) * 1.6, 0.0, 1.0);
            if step < 6u && lit && strength > 0.35 {
                col = pal[d.pa.x + min(step, d.pa.y - 1u)].rgb;
                a = max(a, clamp(round(strength * 16.0) / 16.0, 0.5, 1.0));
            } else if !burning && step < 6u {
                // (In the cracks: its own smoke, a step down.)
                col = col * 0.8;
            }
        }
    }
    // Lit by lights inside it (lightning, a beam's shaft: the step's light
    // pass, through the smoke between), tinted toward the light's colour,
    // never past it (the art critic, 12 Dec: clipped to white, it outshone
    // the beam).
    let lit = clamp(samp(bw, NEAR) * d.h.z, 0.0, 0.85);
    col = mix(col, d.lc.rgb, lit);
    return vec4<f32>(to_linear(col.r), to_linear(col.g), to_linear(col.b), a);
}
