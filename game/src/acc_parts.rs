//! The Accumulator's parts engine (docs/art-direction/2026-12-17-acc-variety/direction.md,
//! Benjamin's pick in choice.md: "Circuit + token"). Benjamin, 17 Dec: "I want different
//! technology coursing through each of them ... the external parts need to have both a shared
//! library and pieces that are unique to each reactor type ... a good procedural generation engine
//! that we can then take to other units"; "make connected systems that may look more like a rube
//! Goldberg machine, but are visually compelling and seem at least somewhat plausible".
//!
//! Five pieces, as the director set them (choice 1):
//! - the **anatomy**: the chassis's named mounts (A the cell window, B the rear outer flank, D the
//!   crown, E the V of sky between the lobes, F the front outer flank, G face panels on the plate
//!   bands, H the header over the cell, I the pod column);
//! - the **library**: parts, each `shared` or one device's own, with a size range and ports;
//! - the **recipe**: per device, which part goes on which mount and which medium runs where;
//! - the **router**: conduits sunk into the plates between the parts' ports (Murray's widths 7, 5,
//!   3; a bone clamp at most every 12 m, a knuckle at each turn, sight glass every 10-16 m);
//! - the **media**: per device, what flows through the glass, its colour and its motion.
//!
//! A design is made from a **build sheet** (seed, device, part levels: the game-flow critic's
//! hook, open for upgrades) once, its still blocks baked in linear colour (the performance critic:
//! only the moving cells are coloured each frame).

use crate::acc_devices::{CRIT, HALO, SOOT, STEAM};
use crate::energy_art::{AccGeo, FIRE, ION, PLASMA};
use crate::machines::{lin, Metal, Raster};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// Fission's second hue (the director, 17 Dec): yellowcake, the fuel itself, about 48 degrees,
/// between FIRE 3 and CRIT 1.
pub const YELLOWCAKE: [[f32; 3]; 5] = [[1.0, 0.95, 0.6], [0.95, 0.82, 0.3], [0.75, 0.62, 0.18], [0.5, 0.4, 0.14], [0.3, 0.25, 0.12]];

fn h(a: u64, b: u64, s: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(a, b as i64, 0, s))
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The build sheet: what a design is made from (the game-flow critic, 17 Dec: levels, unlocked
/// parts and the planet go in here as the trees arrive; the cache is keyed on all of it).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sheet {
    pub seed: u64,
    pub tier: u8,
    /// Levels per part family (unused yet: all 0).
    pub levels: [u8; 4],
}

/// What flows (choice 7: colour only where a medium shows through glass).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Med {
    /// Furnace: hot-blast slugs surging on the cough, creeping between.
    HotBlast,
    /// Furnace: soot with embers.
    TopGas,
    /// Fission: the hot leg's beads, spaced at random like a counter's clicks.
    Hot,
    /// Fission: the cold leg, two steps dimmer.
    Cold,
    /// Steam flecks rising.
    Steam,
    /// Fusion: a pink stream with a bright bead every 16 m.
    Halo,
    /// Fusion: frost.
    Frost,
    /// Antimatter: violet bottles indexing along.
    Bottles,
    /// Antimatter: heat out of the converter, fading.
    Heat,
    /// Black hole: matter falling inward, faster and darker toward the hole.
    Infall,
    /// Black hole: bright slugs flying out.
    OutSlug,
    /// The swarm's lamp colour: charge on its way to the pods.
    Lamp,
    /// Fission's fuel line: yellowcake.
    Fuel,
}

/// One frame's state for drawing.
#[derive(Clone)]
pub struct Ctx {
    /// Real seconds (motion) and game seconds (events).
    pub t: f64,
    pub beat: f64,
    pub fill: f32,
    pub running: bool,
    pub lc: [f32; 3],
    pub lamp: f32,
    /// Seconds since a foot last landed (the stamp).
    pub since_stamp: f64,
    /// The colour of what it eats (its hold's fuel).
    pub fuel_c: [f32; 3],
    /// How many feet have landed (the conductor: the cinematic critic, 17 Dec, "make the
    /// footfall the conductor").
    pub stamp_k: u64,
    /// Seconds its media have been flowing since it woke (they fill its conduits from the
    /// heart outward).
    pub prime: f64,
    /// Set by `draw`: the token's stage (0 to `chain`), the chain's length, and seconds since
    /// the payoff (the last stage), or a large number.
    pub stage: i32,
    pub chain: i32,
    pub since_payoff: f64,
    /// Set by `draw`: whether the lamp's hue is within 40 degrees of the device's.
    pub lamp_clash: bool,
    /// Metres a pixel (the far view folds the sight glass, from 3).
    pub mpp: f64,
    /// The hull's finish (multiplied into the parts' still blocks, as into the hull's).
    pub finish: [f32; 3],
    /// The spectacle lever's parts: `acc_flow` (the media's speed), `acc_cascade` (how long the
    /// payoff flares), `acc_token` (the token's size).
    pub flow_k: f64,
    pub cascade_k: f64,
    pub token_k: f64,
    /// The black hole's jets' strength (0-1): its rotor's speed.
    pub jet: f64,
    /// The rotor's angle (radians), turned on by the caller at the jets' pace.
    pub spin: f64,
    /// Set by `draw`: the token's stops, and the part it is reaching this stage (its salt, 0 none).
    pub stops: Vec<f64>,
    pub relay_at: u64,
    /// `acc_wave`: how much of the glass the payoff's wave lights (0 none, 1 every pane).
    pub wave_k: f64,
    /// Its fire's level (0 to 1): banking down, the media drain from their far ends back to the
    /// heart and the windows sink.
    pub heat: f64,
}

/// The parts (the shared library first, then each device's own).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K {
    // Shared.
    PumpBulb,
    Vat,
    Globe,
    Valve,
    Gauges,
    Fins,
    Hatch,
    Ladder,
    /// The receiver at the maw (the director's R3): where each device's token is used up.
    Receiver,
    // Furnace.
    Firebox,
    Bellows,
    Bin,
    Stoves,
    Skip,
    // Fission.
    Grate,
    Capsules,
    Pressurizer,
    Carousel,
    Turbine,
    // Fusion.
    Iris,
    Injector,
    Coldbox,
    Beamline,
    Gyrotron,
    // Antimatter.
    Bubble,
    TrapTrain,
    Calorimeter,
    Horseshoe,
    Penning,
    // Black hole.
    DarkGlass,
    Sling,
    Catcher,
    Pylons,
}

/// A part placed on a mount: its box (x0, y0, w, h, in the chassis's blocks: x along its front,
/// y up from the collar's underside), its own salt, a count (stoves, rings, rungs), and a path for
/// parts that follow a curve (the skip's rail).
#[derive(Clone, Debug)]
pub struct Placed {
    pub k: K,
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    pub salt: u64,
    pub n: i32,
    pub path: Vec<(i32, i32)>,
    pub med: Med,
}

/// A conduit: its way (turns at right angles), its width, its medium, and where its glass is
/// (each glass block with its distance along the way, for the motion).
pub struct Route {
    pub med: Med,
    pub glass: Vec<(i32, i32, f64)>,
    /// Every inner block (glass or body), for the far view: there the conduit is drawn as one
    /// lit trunk (the art critic: sight glass read as specks at 4 m a pixel).
    pub body: Vec<(i32, i32, f64)>,
    /// Its middle line and its width (the far view lights the trunks' middles only).
    pub spine: Vec<(i32, i32, f64)>,
    pub w: i32,
    /// How far its start is from the cell window (m): the payoff's wave reaches its glass at
    /// this plus the glass's own distance along it.
    pub base: f64,
    /// Flowing the other way (toward its start).
    pub back: bool,
}

/// A design, made once: the parts, the conduits, and every still block baked.
pub struct Layout {
    pub parts: Vec<Placed>,
    pub routes: Vec<Route>,
    pub still: Vec<(i32, i32, [f32; 4])>,
    /// The chain's length in stamps (4-6 by the seed), and the device.
    pub chain: i32,
    pub tier: u8,
    /// The core between the cell window's top and the maw (y from, y to): far off, a lit spine
    /// of the medium up it (the director's R3: a lantern with a wick).
    pub spine: (i32, i32),
    /// The token's stops along its rail (a share of the way, 0 to 1, one a stage), and the part
    /// it reaches at each stop between (by its salt): the relay (the cinematic critic's
    /// challenge, adopted by the director, 18 Dec): each footfall a visible cause and effect.
    pub stops: Vec<f64>,
    pub relay: Vec<u64>,
}

struct Bake {
    cells: Vec<(i32, i32, [f32; 4])>,
    /// The same blocks in their own colours, unlinearised (for `still_blocks`).
    raw: Vec<(i32, i32, [f32; 3])>,
}

impl Bake {
    fn put(&mut self, x: i32, y: i32, c: [f32; 3]) {
        self.cells.push((x, y, lin(c)));
        self.raw.push((x, y, c));
    }
}

/// One shared part's still blocks, `w` by `h` from (0, 0), for other machines (parts.rs: the
/// shared library's door; the energy storage ships, 20 Dec). Colours as the Accumulator draws
/// them: the caller repaints them in its own materials.
pub(crate) fn still_blocks(k: K, w: i32, h: i32, salt: u64, n: i32) -> Vec<(i32, i32, [f32; 3])> {
    let p = Placed { k, x0: 0, y0: 0, w, h, salt, n, path: Vec::new(), med: Med::Lamp };
    let mut b = Bake { cells: Vec::new(), raw: Vec::new() };
    part_still(&mut b, &p);
    b.raw
}

/// A lobe's row at height y: (inner, outer) x (as positive), front or rear.
fn row(rows: &[(i32, i32, i32)], y: i32) -> Option<(i32, i32)> {
    let first = rows.first()?.0;
    let i = y - first;
    if i < 0 {
        return None;
    }
    rows.get(i as usize).filter(|r| r.0 == y).map(|r| (r.1, r.2))
}

fn lobe_span(rows: &[(i32, i32, i32)]) -> (i32, i32) {
    (rows.first().map_or(0, |r| r.0), rows.last().map_or(0, |r| r.0))
}

/// Make the design for a sheet on this chassis (`bay`: the holding cell's half-width and height).
pub fn layout(geo: &AccGeo, sheet: Sheet, bay: (i32, i32)) -> Layout {
    let seed = sheet.seed;
    let r = |s: u64| h(seed, s, 0xA9C7);
    let ri = |s: u64, lo: i32, hi: i32| lo + ((r(s) * (hi - lo + 1) as f64) as i32).min(hi - lo);
    let tier = sheet.tier;
    let (bw, bh) = bay;
    let mut parts: Vec<Placed> = Vec::new();
    let (f_lo, f_hi) = lobe_span(&geo.front);
    let (r_lo, r_hi) = lobe_span(&geo.rear);
    let outer_at = |rows: &[(i32, i32, i32)], y: i32| row(rows, y).map_or(0, |r| r.1);
    let inner_at = |rows: &[(i32, i32, i32)], y: i32| row(rows, y).map_or(geo.core_half, |r| r.0);
    let place = |k: K, x0: i32, y0: i32, w: i32, h: i32, salt: u64, n: i32, med: Med| Placed { k, x0, y0, w, h, salt, n, path: Vec::new(), med };
    // The media for this device: (trunk front, trunk rear, panels, bridge).
    let (m_front, m_rear, m_panel, _m_bridge) = match tier {
        0 => (Med::HotBlast, Med::TopGas, Med::HotBlast, Med::TopGas),
        1 => (Med::Hot, Med::Cold, Med::Fuel, Med::Steam),
        2 => (Med::Halo, Med::Frost, Med::Frost, Med::Halo),
        3 => (Med::Bottles, Med::Heat, Med::Bottles, Med::Heat),
        _ => (Med::Infall, Med::OutSlug, Med::Infall, Med::OutSlug),
    };
    // ---- A: the cell window (its face is the holding cell's).
    let a_k = match tier {
        0 => K::Firebox,
        1 => K::Grate,
        2 => K::Iris,
        3 => K::Bubble,
        _ => K::DarkGlass,
    };
    parts.push(place(a_k, -bw, 0, 2 * bw + 1, bh, seed ^ 0xA, ri(1, 5, 7), m_front));
    // ---- B: the rear outer flank; F: the front outer flank (outline parts, masses). Each
    // device has two or three options for each, picked by the seed (the director's choice 3: six
    // seeds of one device must differ in at least three of these), and which flank takes which.
    let b_y = r_lo + 6;
    let b_x = -outer_at(&geo.rear, b_y + 20);
    let f_y = f_lo + 6;
    let f_x = outer_at(&geo.front, f_y + 15);
    let flank = |k: K, rear: bool, w: i32, hh: i32, dy: i32, n: i32, med: Med, salt: u64| -> Placed {
        // (The rear part is the one outline part; the front one hugs the lobe, at most 6 m
        // outside it (the director's R2), clear of the token's rail.)
        let (x0, y0) = if rear { (b_x - w + 2, (b_y + dy).min(r_hi - hh - 4)) } else { (f_x + 6 - w, f_y + dy + 4) };
        place(k, x0, y0, w, hh, seed ^ salt, n, med)
    };
    let opts: Vec<(K, i32, i32, i32, i32, Med)> = match tier {
        // (kind, w, h, dy, n, medium)
        0 => {
            let n = ri(2, 2, 3);
            vec![(K::Stoves, n * 12 + (n - 1), ri(3, 38, 50), 0, n, Med::TopGas), (K::Bellows, 14, ri(19, 18, 26), 4, ri(20, 2, 3), Med::HotBlast), (K::Bin, 14, ri(21, 16, 22), 10, 0, Med::HotBlast)]
        }
        1 => vec![(K::Capsules, 22, ri(4, 36, 44), 0, 2, Med::Steam), (K::Turbine, 16, ri(22, 26, 34), 8, ri(23, 4, 6), Med::Steam), (K::Pressurizer, 7, ri(6, 22, 28), ri(5, 4, 12), 0, Med::Hot)],
        2 => vec![(K::Injector, 18, 28, 20, 3, Med::Halo), (K::Coldbox, 12, 20, 6, 0, Med::Frost), (K::Gyrotron, 10, ri(24, 24, 32), 6, ri(25, 3, 4), Med::Halo)],
        3 => vec![(K::TrapTrain, 10, ri(8, 40, 50), 0, 0, Med::Bottles), (K::Calorimeter, 14, ri(9, 26, 32), 4, ri(10, 3, 4), Med::Heat), (K::Penning, 10, ri(26, 26, 34), 6, ri(27, 3, 4), Med::Bottles)],
        _ => vec![(K::Catcher, 16, 30, 10, 0, Med::OutSlug), (K::Sling, 12, ri(11, 30, 40), 8, ri(12, 6, 8), Med::OutSlug), (K::Pylons, 12, ri(28, 26, 36), 6, ri(29, 2, 3), Med::Infall)],
    };
    let mut pick_b = (r(30) * opts.len() as f64) as usize % opts.len();
    let mut pick_f = (r(31) * opts.len() as f64) as usize % opts.len();
    if pick_f == pick_b && opts.len() > 1 && r(32) < 0.7 {
        pick_f = (pick_f + 1) % opts.len();
    }
    if tier == 4 {
        // (Every black hole has its sling and its catcher: the money shot on every seed (the
        // cinematic critic, round 2); which side each is on by the seed.)
        pick_b = if r(30) < 0.5 { 0 } else { 1 };
        pick_f = 1 - pick_b;
    }
    for (rear, pk, salt) in [(true, pick_b, 0xBu64), (false, pick_f, 0xFu64)] {
        let (k, w, hh, dy, n, med) = opts[pk];
        // (An injector on the front points the other way.)
        let n = if k == K::Injector && !rear { -n } else { n };
        parts.push(flank(k, rear, w, hh, dy, n, med, salt));
    }
    // The token (Direction 3: each device's one big, readable token, at least 10 x 8 m, on every
    // seed): it rides an exposed rail up the front lobe's outer edge and in over its shoulder
    // toward the cleft, one stage a stamp; at the last stage it delivers (the payoff).
    let chain = ri(40, 4, 6);
    {
        // (The director's R3: up the front lobe's outer flank (at most 2 blocks proud: R2),
        // over its shoulder below the crown, down its cleft-side edge to the receiver at the maw,
        // where the token is used up.)
        let mut p = place(K::Skip, f_x, f_y, 12, f_hi - f_y, seed ^ 0xF5, chain, m_front);
        let top = f_hi - 14 - ri(43, 0, 8);
        for y in f_lo + 4..top {
            p.path.push((outer_at(&geo.front, y) - 1, y));
        }
        let (x_top, x_in) = (outer_at(&geo.front, top) - 1, inner_at(&geo.front, top) + 1);
        for x in (x_in..x_top).rev() {
            p.path.push((x, top));
        }
        let rec_top = geo.maw_y + geo.maw_h + 8;
        for y in (rec_top + 1..top).rev() {
            p.path.push((inner_at(&geo.front, y) + 1, y));
        }
        let x_end = inner_at(&geo.front, rec_top + 1) + 1;
        for x in (1..x_end).rev() {
            p.path.push((x, rec_top + 1));
        }
        if p.path.len() > 8 {
            parts.push(p);
        }
        // The receiver over the maw, at most 12 x 8 (fission's a carousel taking the cask).
        let k = if tier == 1 { K::Carousel } else { K::Receiver };
        parts.push(place(k, -6, geo.maw_y + geo.maw_h, 12, 8, seed ^ 0x3EC, 6, m_front));
    }
    // Budding (Direction 2, on the flanks only): a cluster of 1-3 shared modules low on one
    // flank, beside its part, on about half the seeds.
    let mut buds: Vec<usize> = Vec::new();
    if r(34) < 0.55 {
        let rear = r(35) < 0.5;
        let n = ri(36, 1, 3);
        let kinds = [K::Vat, K::Globe, K::PumpBulb];
        for i in 0..n {
            let k = kinds[(r(37 + i as u64) * 3.0) as usize % 3];
            let (w, hh) = match k { K::Vat => (8, ri(38 + i as u64, 10, 14)), K::Globe => (10, 10), _ => (8, 8) };
            let x0 = if rear { b_x + 4 - w } else { f_x - 4 };
            buds.push(parts.len());
            parts.push(place(k, x0, (if rear { b_y } else { f_y }) - 6 + i * 13, w, hh, seed ^ (0xB0D + i as u64), 0, m_panel));
        }
    }
    // ---- D: the crown (a device part, or a shared globe, on most seeds).
    match tier {
        // (Antimatter's crown on every seed, standing on the cap, its mouth toward the V.)
        3 => parts.push(place(K::Horseshoe, geo.crown.0 - 9, geo.crown.1, 19, 17, seed ^ 0xD, ri(14, 8, 10), Med::Bottles)),
        // (On a bracket beside the mast, never threaded on it: the director, round 2.)
        _ if r(13) < 0.5 => parts.push(place(K::Globe, geo.crown.0 + 3, geo.crown.1 - 14, 10, 10, seed ^ 0xD1, 0, m_front)),
        _ => {}
    }
    // ---- I: the capacitor ladder beside the pods (every device ends in it: one species).
    if let (Some(lo), Some(hi)) = (geo.pods.iter().map(|p| p.1).min(), geo.pods.iter().map(|p| p.1).max()) {
        let px = geo.pods.iter().map(|p| p.0).min().unwrap_or(0);
        let rungs = ri(15, 5, 8);
        parts.push(place(K::Ladder, px - 8, lo, 6, (hi - lo).max(20), seed ^ 0x1, rungs, Med::Lamp));
    }
    // ---- G: face panels, shared parts on some plate bands (at least 40% of the bands bare).
    let shared = [K::PumpBulb, K::Vat, K::Globe, K::Valve, K::Gauges, K::Fins, K::Hatch];
    let mut g_ports: Vec<(i32, i32, bool)> = Vec::new();
    let n_g = ri(16, 3, 5);
    let mut used = 0;
    for (i, &b) in geo.bands.iter().enumerate() {
        if used >= n_g {
            break;
        }
        if r(100 + i as u64) < 0.45 {
            continue;
        }
        let front = i % 2 == 0;
        let rows = if front { &geo.front } else { &geo.rear };
        let y = b + 3;
        let Some((inn, out)) = row(rows, y) else { continue };
        let k = shared[(r(200 + i as u64) * shared.len() as f64) as usize % shared.len()];
        let (w, hh) = match k {
            K::PumpBulb => (ri(300 + i as u64, 7, 9), ri(300 + i as u64, 7, 9)),
            K::Vat => (ri(301 + i as u64, 6, 10), ri(302 + i as u64, 10, 16)),
            K::Globe => (ri(303 + i as u64, 8, 12), ri(303 + i as u64, 8, 12)),
            K::Valve => (5, 5),
            K::Gauges => (11, 4),
            K::Fins => (6, 8),
            _ => (4, 4),
        };
        // (Toward the lobe's outer side, clear of the cleft's trunk.)
        let cx = (inn + (out - inn) * 3 / 5).max(inn + w / 2 + 6);
        if cx + w / 2 >= out - 1 {
            continue;
        }
        let x0 = if front { cx - w / 2 } else { -cx - w / 2 };
        parts.push(place(k, x0, y, w, hh, seed ^ (0x6000 + i as u64), 0, m_panel));
        g_ports.push((if front { x0 } else { x0 + w }, y + hh / 2, front));
        used += 1;
    }
    // ---- The router.
    // (The trunks climb the lobes' faces, clear of the cleft, in jogs: a turn and a knuckle at
    // most every 24 m (the art critic: no 70 m rigid runs; choice 4); the header over the cell
    // joins them; nothing frames the V of sky between the lobes' tops but, on some seeds, a
    // sagging cable (Benjamin, 17 Dec: "the bass shape and hole of the unit needs to remain more
    // or less identifiable").)
    let core = geo.core_half;
    let top_f = f_hi - 20 - ri(46, 0, 10);
    let top_r = r_hi - 20 - ri(47, 0, 10);
    let tf = core + 8 + ri(41, 0, 6);
    let tr = -(core + 8 + ri(42, 0, 6));
    let jog = |x: i32, y0: i32, y1: i32, salt: u64| -> Vec<(i32, i32)> {
        let mut pts = vec![(x, y0)];
        let (mut cx, mut cy) = (x, y0);
        let mut k = 0u64;
        while y1 - cy > 26 {
            cy += 16 + (h(seed ^ salt, k, 0x3A) * 8.0) as i32;
            pts.push((cx, cy));
            cx += if h(seed ^ salt, k, 0x3B) < 0.5 { -3 } else { 3 };
            pts.push((cx, cy));
            k += 1;
        }
        pts.push((cx, y1));
        pts
    };
    let mut bake = Bake { cells: Vec::new(), raw: Vec::new() };
    let mut routes: Vec<Route> = Vec::new();
    // H: the header over the cell, joining both trunks (Murray: the trunks and header 7, the
    // branches 5, the capillaries 3).
    routes.push(conduit(&mut bake, &[(tr, bh + 3), (tf, bh + 3)], 7, m_front, false, seed ^ 0x48, false));
    let fpath = jog(tf, bh + 3, top_f, 0x70);
    let rpath = jog(tr, bh + 3, top_r, 0x71);
    let x_at = |path: &[(i32, i32)], y: i32| -> i32 { path.windows(2).find(|w| w[0].1 <= y && y <= w[1].1).map_or(path[0].0, |w| w[0].0) };
    routes.push(conduit(&mut bake, &fpath, 7, m_front, false, seed ^ 0x70, false));
    routes.push(conduit(&mut bake, &rpath, 7, m_rear, false, seed ^ 0x71, false));
    let (ftop_x, rtop_x) = (fpath.last().unwrap().0, rpath.last().unwrap().0);
    // Branches to the flank parts (5 wide).
    for (pi, p) in parts.iter().enumerate().filter(|(pi, p)| buds.contains(pi) || matches!(p.k, K::Stoves | K::Capsules | K::Injector | K::TrapTrain | K::Catcher | K::Coldbox | K::Pressurizer | K::Calorimeter | K::Sling | K::Bellows | K::Bin | K::Turbine | K::Gyrotron | K::Penning | K::Pylons)) {
        let _ = pi;
        let port_y = (p.y0 + p.h / 2).clamp(bh + 6, if p.x0 < 0 { top_r - 4 } else { top_f - 4 });
        if p.x0 < 0 {
            let x = x_at(&rpath, port_y);
            routes.push(conduit(&mut bake, &[(x, port_y), (p.x0 + p.w - 1, port_y)], 5, p.med, false, p.salt, false));
        } else {
            let x = x_at(&fpath, port_y);
            routes.push(conduit(&mut bake, &[(x, port_y), (p.x0, port_y)], 5, p.med, false, p.salt, false));
        }
    }
    // Capillaries to the panels (3 wide).
    for &(px, py, front) in &g_ports {
        let tx = if front { x_at(&fpath, py) } else { x_at(&rpath, py) };
        if (px - tx).abs() > 3 {
            routes.push(conduit(&mut bake, &[(tx, py), (px, py)], 3, m_panel, false, px as u64 ^ 0x9A, false));
        }
    }
    // To the stacks along the shoulder deck (from the rear trunk's top).
    let deck = geo.shoulder.1;
    if !geo.stacks.is_empty() {
        let x_end = geo.stacks.iter().map(|s| s.0).min().unwrap_or(tr) - 2;
        let y = deck - 3;
        if y > top_r {
            routes.push(conduit(&mut bake, &[(rtop_x, top_r), (rtop_x, y), (x_end, y)], 5, m_rear, false, seed ^ 0x5C, false));
        } else {
            routes.push(conduit(&mut bake, &[(x_at(&rpath, y), y), (x_end, y)], 5, m_rear, false, seed ^ 0x5C, false));
        }
    }
    // Lamp-coloured looms (choice 6: sinew with the swarm's lamp sparks) sagging from the header
    // to the ladder, and to the crown part.
    if let Some(l) = parts.iter().find(|p| p.k == K::Ladder) {
        routes.push(sag(&mut bake, if l.x0 < 0 { (tr - 4, bh + 5) } else { (tf + 4, bh + 5) }, (if l.x0 < 0 { l.x0 + l.w } else { l.x0 - 1 }, l.y0 + 2), 4.0 + h(seed, 48, 0x5A) * 6.0, Med::Lamp, seed ^ 0x1A));
        // (From the trunk on the ladder's own side: a loom never crosses the V of sky.)
        let (lx, ly) = if l.x0 < 0 { (rtop_x, top_r.min(geo.maw_y)) } else { (ftop_x, top_f.min(geo.maw_y)) };
        let lend = if l.x0 < 0 { l.x0 + l.w } else { l.x0 - 1 };
        routes.push(sag(&mut bake, (lx, ly), (lend, l.y0 + l.h - 3), 3.0 + h(seed, 49, 0x5A) * 5.0, Med::Lamp, seed ^ 0x1B));
    }
    if let Some(cp) = parts.iter().find(|p| matches!(p.k, K::Carousel | K::Horseshoe) || (p.k == K::Globe && p.salt == seed ^ 0xD1)) {
        routes.push(sag(&mut bake, (ftop_x, top_f), (cp.x0 + cp.w / 2, cp.y0), 3.0, m_front, seed ^ 0xD2));
    }
    // E: the V of sky stays open (the director's R1): only fusion's beamline crosses it, a
    // rising arch in its lower half, shoulder to shoulder; and on half the black hole's seeds two
    // sinew tethers sag low across it toward the hole.
    // (A third of the way up the V from the maw: its lower half.)
    let y_v = geo.maw_y + geo.maw_h + (f_hi.min(r_hi) - geo.maw_y - geo.maw_h) / 3;
    if tier == 2 {
        // (From lobe to lobe, its feet a block into each.)
        let (xa, xb) = (inner_at(&geo.front, y_v) + 1, -(inner_at(&geo.rear, y_v) + 1));
        let rise = 6.0 + h(seed, 51, 0x5C) * 4.0;
        let mut bl = Placed { k: K::Beamline, x0: xb, y0: y_v, w: xa - xb, h: rise as i32, salt: seed ^ 0xE1, n: ri(18, 5, 7), path: Vec::new(), med: Med::Halo };
        let nq = (xa - xb).max(8) * 2;
        for i in 0..=nq {
            let q = i as f64 / nq as f64;
            let x = xa as f64 + (xb - xa) as f64 * q;
            let y = y_v as f64 + rise * 4.0 * q * (1.0 - q);
            bl.path.push((x.round() as i32, y.round() as i32));
        }
        parts.push(bl);
    } else if tier >= 4 && r(17) < 0.5 {
        for (k, dy) in [(0u64, 0), (1, -5)] {
            let y = y_v + dy;
            routes.push(sag(&mut bake, (inner_at(&geo.front, y) + 1, y), (-(inner_at(&geo.rear, y - 3) + 1), y - 3), 4.0 + h(seed, 52 + k, 0x5D) * 2.0, Med::Infall, seed ^ (0xE5 + k)));
        }
    }
    // The still blocks of every part.
    for p in &parts {
        part_still(&mut bake, p);
    }
    // (Each route's distance from the cell window, for the payoff's wave.)
    let hub = (0.0f64, bh as f64 / 2.0);
    for r in routes.iter_mut() {
        if let Some(&(x, y, _)) = r.body.first() {
            r.base = ((x as f64 - hub.0).powi(2) + (y as f64 - hub.1).powi(2)).sqrt();
        }
    }
    // The relay: the parts nearest the token's rail (within 25 m of it), in order along it and
    // spread out, become its stops between its foot and the receiver; any stops left over are
    // spaced evenly between.
    let (stops, relay) = {
        let mut stops = vec![0.0f64];
        let mut relay = Vec::new();
        if let Some(rail) = parts.iter().find(|p| p.k == K::Skip).map(|p| p.path.clone()) {
            let nl = rail.len().max(2) as f64 - 1.0;
            let mut near: Vec<(f64, u64)> = parts
                .iter()
                .filter(|p| !matches!(p.k, K::Skip | K::Receiver | K::Ladder | K::Beamline | K::Firebox | K::Grate | K::Iris | K::Bubble | K::DarkGlass))
                .filter_map(|p| {
                    let (cx, cy) = (p.x0 + p.w / 2, p.y0 + p.h / 2);
                    let (bi, bd) = rail.iter().enumerate().map(|(i, &(x, y))| (i, (((x - cx).pow(2) + (y - cy).pow(2)) as f64).sqrt())).fold((0, f64::MAX), |a, b| if b.1 < a.1 { b } else { a });
                    (bd < 25.0).then_some((bi as f64 / nl, p.salt))
                })
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let want = (chain - 1).max(0) as usize;
            for (f, salt) in near {
                if relay.len() >= want {
                    break;
                }
                if f > 0.06 && f < 0.94 && f - stops.last().copied().unwrap_or(0.0) > 0.08 {
                    stops.push(f);
                    relay.push(salt);
                }
            }
            while relay.len() < want {
                // (Even stops in the widest gap left.)
                let mut gaps: Vec<(f64, usize)> = stops.windows(2).enumerate().map(|(i, w)| (w[1] - w[0], i)).collect();
                gaps.push((1.0 - stops.last().copied().unwrap_or(0.0), stops.len() - 1));
                let (_, gi) = gaps.iter().copied().fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
                let (a, b) = (stops[gi], if gi + 1 < stops.len() { stops[gi + 1] } else { 1.0 });
                stops.insert(gi + 1, (a + b) / 2.0);
                relay.insert(gi, 0);
            }
        }
        stops.push(1.0);
        (stops, relay)
    };
    Layout { parts, routes, still: bake.cells, chain, tier, spine: (bh, geo.maw_y), stops, relay }
}

/// Lay a conduit: a Dark border, a Sinew body, bone clamps (swelling a block) at most every 12 m,
/// a bone knuckle at each turn, and sight glass 3 blocks long every 10-16 m (kept for the motion).
fn conduit(b: &mut Bake, pts: &[(i32, i32)], w: i32, med: Med, back: bool, salt: u64, proud: bool) -> Route {
    let half = w / 2;
    let mut glass = Vec::new();
    let mut body = Vec::new();
    let mut spine = Vec::new();
    let mut s = 0.0f64;
    let every = 10 + (h(salt, 1, 0xC0) * 6.0) as i32;
    let clamp = 9 + (h(salt, 2, 0xC1) * 3.0) as i32;
    for (si, seg) in pts.windows(2).enumerate() {
        let (a, z) = (seg[0], seg[1]);
        let n = (z.0 - a.0).abs().max((z.1 - a.1).abs());
        let (dx, dy) = ((z.0 - a.0).signum(), (z.1 - a.1).signum());
        let (nx, ny) = (-dy, dx);
        for i in 0..=n {
            if i == n && si + 2 < pts.len() {
                continue;
            }
            let (x, y) = (a.0 + dx * i, a.1 + dy * i);
            let si_i = s as i32;
            let at_clamp = si_i % clamp == 0 && si_i > 0;
            let glen = if w >= 5 { 6 } else { 3 };
            let in_glass = (si_i % every) < glen && si_i > 2;
            for o in -(half + 1)..=(half + 1) {
                let (cx, cy) = (x + nx * o, y + ny * o);
                let edge = o.abs() == half;
                let outside = o.abs() > half;
                if outside {
                    if at_clamp {
                        b.put(cx, cy, Metal::Bone.lit(0.45, 0));
                    } else if proud {
                        b.put(cx, cy, Metal::Dark.rgb(0.1));
                    }
                    continue;
                }
                if at_clamp {
                    b.put(cx, cy, Metal::Bone.lit(0.5, if edge { 0 } else { 1 }));
                } else if edge {
                    b.put(cx, cy, Metal::Dark.rgb(0.22));
                } else if in_glass && o.abs() < half {
                    glass.push((cx, cy, s));
                    body.push((cx, cy, s));
                    if o == 0 {
                        spine.push((cx, cy, s));
                    }
                } else {
                    b.put(cx, cy, Metal::Sinew.lit(0.55, if proud { 1 } else { 0 }));
                    if o.abs() < half {
                        body.push((cx, cy, s));
                    }
                    if o == 0 {
                        spine.push((cx, cy, s));
                    }
                }
            }
            s += 1.0;
        }
        // (A knuckle at each turn: bone, a block wider than the conduit.)
        if si + 2 < pts.len() || si == 0 {
            let k = if si == 0 { a } else { z };
            if si + 2 < pts.len() {
                for oy in -(half + 1)..=(half + 1) {
                    for ox in -(half + 1)..=(half + 1) {
                        let c = if ox.abs() == half + 1 || oy.abs() == half + 1 { Metal::Dark.rgb(0.15) } else { Metal::Bone.lit(0.5, 0) };
                        b.put(z.0 + ox, z.1 + oy, c);
                    }
                }
            }
            let _ = k;
        }
    }
    Route { med, glass, body, spine, w, back, base: 0.0 }
}

/// A sagging sinew cable (3 wide) from `a` to `b`, `drop` m at its middle: a Dark edge, a Sinew
/// body, its medium seen in glass every 6 m.
fn sag(b: &mut Bake, a: (i32, i32), z: (i32, i32), drop: f64, med: Med, salt: u64) -> Route {
    let (ax, ay, zx, zy) = (a.0 as f64, a.1 as f64, z.0 as f64, z.1 as f64);
    let len = ((zx - ax).powi(2) + (zy - ay).powi(2)).sqrt().max(1.0);
    let n = (len * 2.0) as i32;
    let mut glass = Vec::new();
    let mut body = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let every = 6.0 + h(salt, 3, 0xC2) * 3.0;
    for i in 0..=n {
        let q = i as f64 / n as f64;
        let x = ax + (zx - ax) * q;
        let y = ay + (zy - ay) * q - drop * 4.0 * q * (1.0 - q);
        let s = q * len;
        let (dx, dy) = ((zx - ax) / len, (zy - ay) / len + drop * 4.0 * (2.0 * q - 1.0) / len);
        let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (nx, ny) = (-dy / dl, dx / dl);
        for o in -1i32..=1 {
            let (cx, cy) = ((x + nx * o as f64).round() as i32, (y + ny * o as f64).round() as i32);
            if !seen.insert((cx, cy, o == 0)) {
                continue;
            }
            if o == 0 {
                body.push((cx, cy, s));
                if (s % every) < 2.0 {
                    glass.push((cx, cy, s));
                } else {
                    b.put(cx, cy, Metal::Sinew.lit(0.55, 0));
                }
            } else {
                b.put(cx, cy, Metal::Dark.rgb(0.2));
            }
        }
    }
    Route { med, glass, spine: Vec::new(), body, w: 3, back: false, base: 0.0 }
}

/// A medium's colour at distance `s` along its conduit (choices 9-13).
/// The payoff's envelope (0 to 1): in over 0.15 s, out over 2 s (fast in, slow out: the art
/// critic, round 2: the flares were steps).
fn pay_env(c: &Ctx) -> f64 {
    let k = c.since_payoff;
    if k < 0.0 || k > 2.15 {
        0.0
    } else if k < 0.15 {
        k / 0.15
    } else {
        1.0 - smooth((k - 0.15) / 2.0)
    }
}

pub fn med_at(m: Med, s: f64, c: &Ctx, salt: u64) -> [f32; 3] {
    if !c.running {
        return Metal::Dark.rgb(0.1);
    }
    let t = c.t;
    match m {
        Med::HotBlast => {
            // Surging at 6 m/s for 1.5 s after each stamp, creeping at 1 m/s between.
            let d = c.stamp_k as f64 * 7.5 + t + c.since_stamp.min(1.5) * 5.0;
            let q = (s - d).rem_euclid(13.0);
            if q < 7.0 {
                FIRE.0[if q < 2.0 { 2 } else if q < 5.0 { 3 } else { 4 }]
            } else {
                SOOT.0[3]
            }
        }
        Med::TopGas => {
            let q = (s - 3.0 * t).rem_euclid(9.0);
            if q < 2.0 { FIRE.0[3] } else if q < 4.0 { FIRE.0[5] } else { SOOT.0[2] }
        }
        Med::Hot | Med::Cold => {
            // Beads at random spacing (a counter's clicks), 2 blocks long at 12 m/s.
            let u = s - 12.0 * t;
            let k = (u / 5.0).floor();
            let on = h(k as u64 ^ salt, 3, 0xF15) < 0.45 && u.rem_euclid(5.0) < 2.0;
            let base = if m == Med::Hot { 1 } else { 3 };
            if on { CRIT.0[base] } else { CRIT.0[base + 2] }
        }
        Med::Steam => {
            let q = (s - 4.0 * t).rem_euclid(7.0);
            if q < 1.5 { STEAM.0[1] } else { SOOT.0[0] }
        }
        Med::Halo => {
            let q = (s - 30.0 * t).rem_euclid(16.0);
            if q < 1.5 { HALO.0[1] } else { HALO.0[2] }
        }
        Med::Frost => {
            // (Each block re-rolled every 3 s, at its own offset: never static.)
            let g = h((s as i64) as u64 ^ salt, ((t + s * 0.37) / 3.0) as u64, 0xF20);
            if g < 0.2 { STEAM.0[0] } else if g < 0.6 { STEAM.0[2] } else { SOOT.0[0] }
        }
        Med::Bottles => {
            // Index 6 m in 0.2 s, hold 1 s.
            let cyc = (t / 1.2).floor();
            let d = cyc * 6.0 + 6.0 * smooth(((t - cyc * 1.2) / 0.2).min(1.0));
            let q = (s - d).rem_euclid(10.0);
            // (Each bottle 3 long, its wake a step down: coverage, the art critic.)
            if q < 3.0 { PLASMA.0[1] } else if q < 5.0 { PLASMA.0[3] } else { PLASMA.0[4] }
        }
        Med::Heat => {
            let k = (s / 8.0).floor();
            let since = (t + h(k as u64 ^ salt, 1, 0xF22) * 3.0).rem_euclid(3.0);
            FIRE.0[((2.0 + since) as usize).min(5)]
        }
        Med::Infall => {
            // Toward the hole (s falls), faster nearer it, the glass darker.
            // (In a coordinate where moving evenly means faster nearer the hole: s^2.)
            let z = s.max(0.0).powi(2) / 30.0;
            let q = (z + 10.0 * t).rem_euclid(9.0);
            let lump = c.fuel_c;
            if q < 2.0 { lump } else { ION.0[4] }
        }
        Med::OutSlug => {
            let q = (s - 40.0 * t).rem_euclid(30.0);
            // (Field is ION, energy is FIRE: FIRE 3 glass carrying FIRE 1 streaks.)
            if q < 2.0 { FIRE.0[1] } else { FIRE.0[3] }
        }
        Med::Fuel => {
            let q = (s - 5.0 * t).rem_euclid(8.0);
            YELLOWCAKE[if q < 2.0 { 1 } else { 3 }]
        }
        Med::Lamp => {
            // (In STEAM where the lamp's hue is within 40 degrees of the device's own (the
            // director's rule: the lamp is the player's colour).)
            if c.lamp_clash {
                return if (s - 10.0 * t).rem_euclid(8.0) < 1.0 { STEAM.0[0] } else { STEAM.0[2] };
            }
            let q = (s - 10.0 * t).rem_euclid(8.0);
            let k = if q < 1.0 { c.lamp } else { c.lamp * 0.35 };
            [c.lc[0] * k, c.lc[1] * k, c.lc[2] * k]
        }
    }
}

/// A part's still blocks (its body, frames, rivets; the glass and moving bits are drawn live).
fn part_still(b: &mut Bake, p: &Placed) {
    let (x0, y0, w, hh) = (p.x0, p.y0, p.w, p.h);
    let shell = |b: &mut Bake, x: i32, y: i32, edge: bool, band: bool| {
        b.put(x, y, if edge { Metal::Dark.lit(0.4, 0) } else if band { Metal::Bone.lit(0.45, 0) } else { Metal::Armour.lit(0.45, -1) });
    };
    match p.k {
        K::PumpBulb | K::Globe => {
            let (cx, cy, r) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0, w as f64 / 2.0);
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
                    if d <= r && d > r - 1.2 {
                        b.put(x, y, if p.k == K::Globe { Metal::Light.lit(0.5, 0) } else { Metal::Bone.lit(0.45, 0) });
                    }
                }
            }
        }
        K::Vat => {
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let edge = x == x0 || x == x0 + w - 1 || y == y0 || y == y0 + hh - 1;
                    if edge {
                        shell(b, x, y, true, (y - y0) % 4 == 0);
                    }
                }
            }
        }
        K::Valve => {
            for y in y0..y0 + 5 {
                for x in x0..x0 + 5 {
                    let (dx, dy) = (x - x0 - 2, y - y0 - 2);
                    if dx.abs() == 2 || dy.abs() == 2 {
                        b.put(x, y, Metal::Bone.lit(0.55, 0));
                    }
                }
            }
        }
        K::Gauges => {
            for i in 0..3 {
                for y in y0..y0 + 3 {
                    for x in x0 + i * 4..x0 + i * 4 + 3 {
                        b.put(x, y, if x == x0 + i * 4 + 1 && y == y0 + 1 { Metal::Dark.rgb(0.05) } else { Metal::Light.lit(0.55, 1) });
                    }
                }
            }
        }
        K::Fins => {
            for y in (y0..y0 + hh).step_by(2) {
                for x in x0 + 1..x0 + w {
                    b.put(x, y, Metal::Light.lit(0.45, 0));
                }
            }
        }
        K::Hatch => {
            for y in y0..y0 + 4 {
                for x in x0..x0 + 4 {
                    if x == x0 || x == x0 + 3 || y == y0 || y == y0 + 3 {
                        b.put(x, y, Metal::Bone.lit(0.45, 0));
                    }
                }
            }
        }
        K::Ladder => {
            for y in y0..y0 + hh {
                b.put(x0, y, Metal::Bone.lit(0.5, 0));
                b.put(x0 + w - 1, y, Metal::Bone.lit(0.5, 0));
            }
        }
        K::Firebox | K::Grate | K::Iris | K::Bubble | K::DarkGlass => {
            // The window's frame round the cell (its face drawn live).
            for y in y0..y0 + hh {
                for x in [x0, x0 + 1, x0 + w - 2, x0 + w - 1] {
                    b.put(x, y, if (y - y0) % 6 == 0 { Metal::Bone.lit(0.5, 1) } else { Metal::Dark.lit(0.35, 0) });
                }
            }
            for x in x0..x0 + w {
                for y in [y0 + hh - 2, y0 + hh - 1] {
                    b.put(x, y, Metal::Dark.lit(0.35, 0));
                }
            }
        }
        K::Stoves => {
            // Unequal, with stepped domes.
            for i in 0..p.n {
                let sx = x0 + i * 13;
                let sh = hh - (h(p.salt, i as u64, 0x570) * 10.0) as i32;
                for y in y0..y0 + sh {
                    let top = y0 + sh;
                    let inset = if y > top - 3 { 3 } else if y > top - 6 { 1 } else { 0 };
                    for x in sx + inset..sx + 12 - inset {
                        let edge = x == sx + inset || x == sx + 11 - inset || y == top - 1;
                        shell(b, x, y, edge, (y - y0) % 7 == 0);
                    }
                }
            }
        }
        K::Skip => {
            // The rail: 3 blocks, sleepers every 4.
            for (i, &(x, y)) in p.path.iter().enumerate() {
                for o in 0..3 {
                    b.put(x + o, y, if o == 1 { Metal::Dark.rgb(0.15) } else if i % 4 == 0 { Metal::Bone.lit(0.5, 0) } else { Metal::Strut.lit(0.45, 0) });
                }
            }
        }
        K::Capsules => {
            for i in 0..p.n {
                let sx = x0 + i * 12;
                for y in y0..y0 + hh {
                    let cap = (y - y0).min(y0 + hh - 1 - y);
                    let inset = if cap < 2 { 2 - cap } else { 0 };
                    for x in sx + inset..sx + 10 - inset {
                        let edge = x == sx + inset || x == sx + 9 - inset;
                        let glass = !edge && (x - sx) >= 3 && (x - sx) <= 6 && ((y - y0) > 4 && (y - y0) < 14 || (y - y0) > hh - 14 && (y - y0) < hh - 4);
                        if !glass {
                            shell(b, x, y, edge, (y - y0) % 8 == 0);
                        }
                    }
                }
            }
        }
        K::Pressurizer | K::Coldbox | K::Calorimeter | K::TrapTrain => {
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let edge = x == x0 || x == x0 + w - 1 || y == y0 || y == y0 + hh - 1;
                    let window = match p.k {
                        K::Pressurizer => x > x0 + 1 && x < x0 + w - 2 && y > y0 + 2 && y < y0 + hh - 3,
                        K::Coldbox => (y - y0) % 4 != 0 && x > x0 + 1 && x < x0 + w - 2 && y > y0 + 1 && y < y0 + hh - 2,
                        K::Calorimeter => !edge && (x - x0) % ((w / p.n.max(1)).max(2)) != 0,
                        _ => x > x0 + 2 && x < x0 + w - 3,
                    };
                    if !window || edge {
                        shell(b, x, y, edge, (y - y0) % 6 == 0);
                    }
                }
            }
        }
        K::Carousel | K::Horseshoe => {}
        K::Receiver => {
            // A hopper: bone rim, dark throat narrowing to the maw.
            for y in y0..y0 + hh {
                let half = 2 + (y - y0) * (w / 2 - 2) / (hh - 1).max(1);
                for x in -half..half {
                    let edge = x == -half || x == half - 1 || y == y0 + hh - 1;
                    b.put(x0 + w / 2 + x, y, if edge { Metal::Bone.lit(0.55, if y == y0 + hh - 1 { 1 } else { 0 }) } else { Metal::Dark.rgb(0.08) });
                }
            }
        }
        K::Bellows | K::Gyrotron | K::Penning => {
            // Top and bottom plates, and a spine up the back (their moving bodies drawn live).
            for x in x0..x0 + w {
                for y in [y0, y0 + 1, y0 + hh - 2, y0 + hh - 1] {
                    shell(b, x, y, y == y0 || y == y0 + hh - 1, false);
                }
            }
            for y in y0..y0 + hh {
                b.put(x0, y, Metal::Bone.lit(0.45, 0));
            }
        }
        K::Bin => {
            // A hopper, wide at its top, a grate at its foot.
            for y in y0..y0 + hh {
                let q = (y - y0) as f64 / hh as f64;
                let half = (3.0 + (w as f64 / 2.0 - 3.0) * q) as i32;
                let cx = x0 + w / 2;
                for x in cx - half..=cx + half {
                    let edge = (x - cx).abs() == half || y == y0;
                    if edge || (y - y0) % 5 == 0 {
                        shell(b, x, y, edge, !edge);
                    }
                }
            }
        }
        K::Turbine => {
            // Stepped discs widening upward on a shaft.
            let n = p.n.max(3);
            for k in 0..n {
                let dy = k * hh / n;
                let half = 3 + k * (w / 2 - 3) / (n - 1).max(1);
                let cx = x0 + w / 2;
                for y in y0 + dy..y0 + dy + 3 {
                    for x in cx - half..=cx + half {
                        shell(b, x, y, (x - cx).abs() == half || y == y0 + dy, false);
                    }
                }
            }
            for y in y0..y0 + hh {
                b.put(x0 + w / 2, y, Metal::Dark.lit(0.4, 0));
            }
        }
        K::Pylons => {
            let n = p.n.max(2);
            for k in 0..n {
                let px = x0 + 1 + k * (w - 3) / (n - 1).max(1);
                let ph = hh - (h(p.salt, k as u64, 0x9F1) * 8.0) as i32;
                for y in y0..y0 + ph {
                    for o in 0..3 {
                        b.put(px + o, y, if o == 1 { Metal::Dark.lit(0.35, 0) } else if (y - y0) % 6 == 0 { Metal::Bone.lit(0.5, 0) } else { Metal::Strut.lit(0.45, 0) });
                    }
                }
            }
        }
        K::Injector => {
            // Three knuckled sections, angled down toward the heart.
            let dir = if p.n < 0 { -1 } else { 1 };
            for sec in 0..3 {
                let (sx, sy) = (x0 + if dir > 0 { sec * 6 } else { w - 6 - sec * 6 }, y0 + hh - 8 - sec * 9);
                for y in sy..sy + 8 {
                    for x in sx..sx + 6 {
                        let edge = x == sx || x == sx + 5 || y == sy || y == sy + 7;
                        shell(b, x, y, edge, false);
                    }
                }
                for k in -1..=1 {
                    b.put(sx + 2 + k, sy - 1, Metal::Bone.lit(0.5, 0));
                }
            }
        }
        K::Beamline => {
            // Bone saddle clamps over the beam (never round it), 3 or 4 long and 2 high, every
            // 8-10 m (the director's answers, round 2).
            let mut last_x = i32::MIN;
            let mut k = 0;
            let gap = 8 + (h(p.salt, 1, 0xBE1) * 3.0) as i32;
            for &(x, y) in &p.path {
                if last_x != i32::MIN && (x - last_x).abs() < gap {
                    continue;
                }
                last_x = x;
                let len = if k % 2 == 0 { 3 } else { 4 };
                for dx in 0..len {
                    for dy in 2..4 {
                        b.put(x - len / 2 + dx, y + dy, Metal::Bone.lit(0.55, if dy == 3 { 1 } else { 0 }));
                    }
                }
                k += 1;
            }
        }
        K::Sling => {
            // Ring coils along a tube.
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let tube = (x - x0 - w / 2).abs() <= 1;
                    let ring = (y - y0) % (hh / p.n.max(1)).max(3) == 0 && (x - x0 - w / 2).abs() <= w / 2 - 1;
                    if ring {
                        b.put(x, y, Metal::Bone.lit(0.55, 0));
                    } else if tube {
                        b.put(x, y, Metal::Dark.lit(0.3, 0));
                    }
                }
            }
        }
        K::Catcher => {
            // A horn: wide at its mouth (top), narrowing down.
            for y in y0..y0 + hh {
                let q = (y - y0) as f64 / hh as f64;
                let half = (2.0 + 6.0 * q) as i32;
                let cx = x0 + w / 2;
                for x in cx - half..=cx + half {
                    let edge = (x - cx).abs() == half;
                    if edge || y == y0 {
                        shell(b, x, y, true, false);
                    }
                }
            }
        }
    }
}

/// A part's moving and lit blocks, each frame.
fn part_live(ras: &mut Raster, p: &Placed, c: &Ctx) {
    let (x0, y0, w, hh) = (p.x0, p.y0, p.w, p.h);
    let t = c.t;
    let put = |ras: &mut Raster, x: i32, y: i32, col: [f32; 3]| ras.put(x as f32, y as f32, lin(col));
    let med = |s: f64| med_at(p.med, s, c, p.salt);
    match p.k {
        K::PumpBulb => {
            // Squeezing on the beat; its middle lit by what it pumps.
            let r = (w as f64 / 2.0 - 1.5) * (1.0 - 0.25 * c.beat);
            let (cx, cy) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0);
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
                    if d < r {
                        put(ras, x, y, med(d * 3.0));
                    }
                }
            }
        }
        K::Globe => {
            let (cx, cy, r) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0, w as f64 / 2.0 - 1.2);
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
                    if d < r {
                        // (Half its blocks lit, by a fixed checker: on its palette, never scaled.)
                        // (Lit in patches a few blocks across, never a 1-block checker: the art
                        // critic, round 2.)
                        if h(((x - x0) / 3) as u64 ^ p.salt, ((y - y0) / 3) as u64, 0x6B1) < 0.6 {
                            put(ras, x, y, med((y - y0) as f64 * 2.0 + x as f64));
                        } else {
                            put(ras, x, y, Metal::Dark.rgb(0.12));
                        }
                    }
                }
            }
        }
        K::Vat => {
            // Filled to the charge.
            let level = y0 + 1 + ((hh - 2) as f32 * c.fill) as i32;
            for y in y0 + 1..y0 + hh - 1 {
                for x in x0 + 1..x0 + w - 1 {
                    put(ras, x, y, if y < level { med((y - y0) as f64 + x as f64 * 0.3) } else { Metal::Dark.rgb(0.08) });
                }
            }
        }
        K::Valve => {
            // A quarter turn at each stamp.
            let turns = c.stamp_k as i32;
            let (cx, cy) = (x0 + 2, y0 + 2);
            put(ras, cx, cy, Metal::Bone.lit(0.6, 1));
            let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][(turns.rem_euclid(4)) as usize];
            put(ras, cx + dx, cy + dy, Metal::Bone.lit(0.6, 1));
            put(ras, cx - dx, cy - dy, Metal::Bone.lit(0.6, 1));
        }
        K::Gauges => {
            for i in 0..3 {
                let up = c.beat > 0.5 || (i == 1 && c.fill > 0.5);
                let l = c.lamp;
                put(ras, x0 + i * 4 + if up { 2 } else { 0 }, y0 + 2, [c.lc[0] * l, c.lc[1] * l, c.lc[2] * l]);
            }
        }
        K::Fins => {
            // Their roots glowing a step under load.
            for y in (y0..y0 + hh).step_by(2) {
                put(ras, x0, y, med(y as f64));
            }
        }
        K::Hatch => {
            put(ras, x0 + 1, y0 + 1, med(0.0));
            put(ras, x0 + 2, y0 + 1, med(1.0));
        }
        K::Ladder => {
            // Rungs charge from the bottom up with the charge; on each stamp a spark climbs it
            // in 0.3 s into the pods (a Marx generator erecting).
            let n = p.n.max(2);
            let lit = (c.fill * n as f32).round() as i32;
            // (It erects at the payoff, the chain's last stage, a beat after the window flares.)
            let k_s = c.since_payoff - 0.4;
            let climb = if (0.0..0.3).contains(&k_s) { Some((k_s / 0.3 * hh as f64) as i32) } else { None };
            for k in 0..n {
                let y = y0 + 2 + k * (hh - 4) / (n - 1);
                // (Stepped, not scaled: a charged rung in the lamp's colour (STEAM where the lamp
                // clashes with the device's hue: the director's rule), an empty one dark metal.)
                let on = k < lit && c.lamp > 0.3;
                let col = if !on { Metal::Dark.lit(0.35, 0) } else if c.lamp_clash { STEAM.0[1] } else { c.lc };
                for x in x0 + 1..x0 + w - 1 {
                    put(ras, x, y, col);
                }
            }
            if let Some(cy) = climb {
                let spark = if c.lamp_clash { STEAM.0[0] } else { c.lc };
                for k in 0..3 {
                    put(ras, x0 + 1 + (k + cy) % (w - 2), y0 + cy - k, spark);
                }
            }
        }
        K::Firebox => {
            // Behind the tuyere stocks the firebox glows over its lower 40%, darkest at the
            // top; the stocks unequal, copper, each with a peep.
            let glow_top = y0 + (hh as f64 * (0.4 + 0.35 * pay_env(c)) * c.heat.sqrt()) as i32;
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    let col = if y < glow_top && c.running {
                        // (Each block's own flicker, in slots of irregular length: never a
                        // travelling wave.)
                        let slot = ((t + h(x as u64, 7, 0xF1D) * 3.0) / (0.5 + 0.7 * h(x as u64, y as u64, 0xF1E))) as u64;
                        let f = 1.6 + 1.8 * ((y - y0) as f64 / (glow_top - y0).max(1) as f64) - 0.5 * c.beat + 0.7 * (h(x as u64 ^ slot, y as u64, 0xF1F) - 0.5) + 2.0 * (1.0 - c.heat);
                        FIRE.0[(f.round() as usize).clamp(1, 5)]
                    } else {
                        Metal::Dark.rgb(0.06)
                    };
                    put(ras, x, y, col);
                }
            }
            // (Tuyeres coming in from the window's sides at uneven heights, each slanting down
            // toward the fire, a peep at its tip: never a row of upright elbows, which stood
            // like teeth in a grin (Benjamin, 18 Dec: "it looks like a face").)
            let n = p.n.max(3);
            for i in 0..n {
                let left = (h(p.salt, i as u64, 0xF1D) < 0.5) ^ (i % 2 == 0);
                let y = y0 + hh / 2 + (h(p.salt, i as u64, 0xF1B) * (hh as f64 * 0.4)) as i32;
                let len = 4 + (h(p.salt, i as u64 + 50, 0xF1C) * 5.0) as i32;
                let (sx, dx) = if left { (x0 + 2, 1) } else { (x0 + w - 3, -1) };
                for k in 0..len {
                    for o in 0..2 {
                        put(ras, sx + dx * k, y - k / 2 - o, FIRE.0[5]);
                    }
                }
                let tip = (sx + dx * len, y - len / 2);
                put(ras, tip.0, tip.1, if c.running { FIRE.0[if c.beat > 0.6 { 1 } else { 2 }] } else { Metal::Dark.rgb(0.1) });
            }
        }
        K::Grate => {
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    let hole = (x - x0) % 4 != 0 && (y - y0) % 4 != 0;
                    let pump = [(x0 + w / 3, y0 + hh / 3), (x0 + 2 * w / 3, y0 + hh / 3)].iter().any(|&(px, py)| ((x - px).pow(2) + (y - py).pow(2)) < 25);
                    let base = if pay_env(c) > 0.5 { 1 } else { 2 };
                    let col = if !hole { Metal::Dark.lit(0.3, 0) } else if pump { med((x + y) as f64) } else if c.running { CRIT.0[base + ((y - y0) * 3 / hh.max(1)) as usize % 3] } else { Metal::Dark.rgb(0.08) };
                    put(ras, x, y, col);
                }
            }
        }
        K::Iris => {
            // Bone blades round a porthole onto the torus's pink.
            let (cx, cy, r) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0, (w.min(hh) as f64 / 2.0) - 3.0);
            let open = (0.6 + 0.25 * c.beat) + (0.95 - 0.6 - 0.25 * c.beat) * pay_env(c);
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = dy.atan2(dx);
                    let col = if d < r * open {
                        if c.running { HALO.0[3 + ((d / r * 2.0) as usize).min(1)] } else { Metal::Dark.rgb(0.08) }
                    } else if d < r {
                        if ((a * 4.0 / std::f64::consts::PI + d * 0.15).rem_euclid(1.0)) < 0.2 { Metal::Dark.rgb(0.1) } else { Metal::Bone.lit(0.45, 0) }
                    } else {
                        Metal::Dark.rgb(0.07)
                    };
                    put(ras, x, y, col);
                }
            }
        }
        K::Bubble => {
            // Faintly violet chamber glass (never a black square: the director's habit 24),
            // a lit bone grid of its cameras' frame, single violet spiral tracks curling and
            // fading over 0.5 s.
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    // (The cameras' frame at uneven spacing by the design, the glass in patches
                    // a few blocks across: no formula, no static (the critics, round 2).)
                    let gx = (x - x0) as f64 / 10.0;
                    let gy = (y - y0) as f64 / 9.0;
                    let grid = ((x - x0) as f64 - (gx.floor() * 10.0 + (h(p.salt, gx as u64, 0xBB8) * 4.0).floor())).abs() < 0.5 || ((y - y0) as f64 - (gy.floor() * 9.0 + (h(p.salt, gy as u64 + 50, 0xBB8) * 4.0).floor())).abs() < 0.5;
                    let g = h(((x - x0) / 4) as u64 ^ p.salt, ((y - y0) / 3) as u64, 0xBB0);
                    let col = if grid { Metal::Bone.lit(0.4, 0) } else if c.running && g < 0.55 { PLASMA.0[5] } else { Metal::Dark.rgb(0.05) };
                    put(ras, x, y, col);
                }
            }
            if c.running {
                // (Open hooks, never rings: straight in for 4-8 blocks, then curling
                // through at most 270 degrees as they tighten (radius 4 to 1), half of them
                // pairs from one point curling opposite ways; each grows over 0.3 s and steps
                // down its palette from its oldest end over 0.6 s (the director, 17 Dec).
                // Salted by the design.)
                for k in 0..(4 + (6.0 * pay_env(c)) as u64) {
                    let period = 1.1;
                    let slot = ((t + k as f64 * 0.27) / period).floor();
                    let age = t + k as f64 * 0.27 - slot * period;
                    if age > 0.9 {
                        continue;
                    }
                    let hs = slot as u64 ^ p.salt;
                    let (sx, sy) = (x0 as f64 + 8.0 + h(hs, k, 0xBB1) * (w - 16) as f64, y0 as f64 + 8.0 + h(hs, k + 9, 0xBB2) * (hh - 16) as f64);
                    let pair = h(hs, k, 0xBB4) < 0.5;
                    let a0 = h(hs, k, 0xBB5) * std::f64::consts::TAU;
                    for (side, a_off) in if pair { vec![(1.0, 0.35), (-1.0, -0.35)] } else { vec![(if h(hs, k, 0xBB3) < 0.5 { -1.0 } else { 1.0 }, 0.0)] } {
                        let (mut x, mut y, mut a) = (sx, sy, a0 + a_off);
                        let straight = 4.0 + h(hs, k + 3, 0xBB6) * 4.0;
                        let n = 40usize;
                        let grown = ((age / 0.3).min(1.0) * n as f64) as usize;
                        for i in 0..grown {
                            let len = i as f64 * 0.5;
                            if len > straight {
                                let turned = (len - straight) / 10.0;
                                if turned > 1.5 * std::f64::consts::PI {
                                    break;
                                }
                                let r = (4.0 - 3.0 * (turned / (1.5 * std::f64::consts::PI))).max(1.0);
                                a += side * 0.5 / r;
                            }
                            x += a.cos() * 0.5;
                            y += a.sin() * 0.5;
                            // (Older ends dimmer.)
                            let old = (age - 0.3).max(0.0) / 0.6 - (1.0 - i as f64 / n as f64) * 0.5;
                            let step = if old < 0.2 { 1 } else if old < 0.5 { 2 } else { 3 };
                            put(ras, x as i32, y as i32, PLASMA.0[step]);
                        }
                    }
                }
            }
        }
        K::DarkGlass => {
            // The hole's spin harvested (Benjamin, 18 Dec: "the blue art inside needs to map to us
            // harvesting the angular momentum of the spinning black hole"): behind the dark glass
            // a rotor, its hub fed by the particle stream the bay catches from the upper jet,
            // turning at the jets' pace; curved blades swept back like a spiral galaxy's arms,
            // their tips trailing frame-dragged streaks; round it a broken stator of coils, each
            // flashing ION as a blade tip passes (the energy taken off).
            let (cx, cy) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0);
            let rr = (w.min(hh) as f64 / 2.0) - 3.0;
            let blades = 5.0;
            let ang = c.spin;
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                    let d = dx.hypot(dy);
                    let a = dy.atan2(dx);
                    let col = if !c.running {
                        Metal::Dark.rgb(0.04)
                    } else if d < 2.5 {
                        // (The hub: the caught stream arriving, FIRE.)
                        FIRE.0[if c.jet > 0.5 { 1 } else { 2 }]
                    } else if d < rr {
                        // (A blade where the swept angle comes round: a log spiral.)
                        let sweep = a - ang + (d / rr) * 1.6;
                        let ph = (sweep * blades / std::f64::consts::TAU).rem_euclid(1.0);
                        if ph < 0.13 {
                            ION.0[if d > rr * 0.7 { 1 } else { 2 }]
                        } else if ph < 0.3 && d > rr * 0.55 {
                            // (Frame-dragged streaks behind the tips, fading.)
                            if ((ph - 0.13) * 30.0 + d) as i64 % 3 == 0 { ION.0[4] } else { Metal::Dark.rgb(0.04) }
                        } else {
                            Metal::Dark.rgb(0.04)
                        }
                    } else if d < rr + 2.0 {
                        // (The stator: 12 coils, a gap between each; a coil flashes as a blade
                        // tip passes it.)
                        let seg = (a / std::f64::consts::TAU * 12.0).rem_euclid(12.0);
                        if seg.fract() > 0.75 {
                            Metal::Dark.rgb(0.04)
                        } else {
                            let ca = (seg.floor() + 0.375) / 12.0 * std::f64::consts::TAU;
                            let tip = ((ca - ang + 1.6) * blades / std::f64::consts::TAU).rem_euclid(1.0);
                            if tip < 0.12 { ION.0[1] } else { ION.0[4] }
                        }
                    } else {
                        Metal::Dark.rgb(0.04)
                    };
                    put(ras, x, y, col);
                }
            }
        }
        K::Stoves => {
            // One on blast at a time: a checker window lit; they swap every 40-60 s.
            // (They swap at each payoff, a valve's clank.)
            let on = ((c.stamp_k as i32) / (c.chain + 1).max(1)).rem_euclid(p.n.max(1));
            for i in 0..p.n {
                let sx = x0 + i * 13;
                for y in y0 + 6..y0 + 16 {
                    for x in sx + 3..sx + 9 {
                        let chk = h(((x - sx) / 3) as u64 ^ i as u64, ((y - y0) / 2) as u64, 0x5F0) < 0.55;
                        let col = if i == on && c.running { if chk { FIRE.0[2] } else { FIRE.0[3] } } else if chk { SOOT.0[4] } else { Metal::Dark.rgb(0.1) };
                        put(ras, x, y, col);
                    }
                }
            }
        }
        K::Skip => {
            // The token: one stage up its rail a stamp (eased over 1.5 s), delivering at the
            // last; back down to its start at the next stamp. Each device's own: furnace a skip
            // of lumps, fission a fuel canister, fusion a bead in a cage, antimatter a trap
            // bottle, black hole a slug.
            if p.path.len() > 4 && c.chain > 0 {
                let n = c.chain as f64;
                // (Each device's own rhythm as it steps (the cinematic critic, round 2): the
                // furnace's skip a jolt, fission's cask a hoist's pause then a lowering, fusion's
                // canister a zip, antimatter's bottle a 0.2 s index then a hold, the black hole's
                // slug a creep that speeds up.)
                let q = (c.since_stamp / 1.5).min(1.0);
                let e = match p.med {
                    Med::HotBlast => (smooth(q) + 0.06 * (q * std::f64::consts::PI * 4.0).sin() * (1.0 - q)).min(1.0),
                    Med::Hot => smooth(((q - 0.4) / 0.6).clamp(0.0, 1.0)),
                    Med::Halo => smooth((q / 0.3).min(1.0)),
                    Med::Bottles => (c.since_stamp / 0.2).min(1.0),
                    _ => q * q * q,
                };
                // (Never a rewind: after the payoff the token is used up at its rail's end, and a
                // fresh one starts from the rail's foot at the next stamp.)
                if c.stage == c.chain && c.since_stamp > 1.6 {
                    return;
                }
                let (from, to) = if c.stage == 0 { (0usize, 0usize) } else { (c.stage as usize - 1, c.stage as usize) };
                let stop = |k: usize| c.stops.get(k).copied().unwrap_or(k as f64 / n);
                let f = stop(from) + (stop(to) - stop(from)) * e;
                let i = ((f * (p.path.len() - 1) as f64) as usize).min(p.path.len() - 1);
                // (Its body over the lobe, the rail at its outer edge: never more than a few
                // blocks proud (R2).)
                // (Up the outer flank its body leans in over the lobe; across the shoulder and
                // over the receiver it sits centred on the rail; down the cleft-side edge its body
                // is inside the lobe's edge.)
                let nx = p.path[(i + 1).min(p.path.len() - 1)];
                let (px, py) = p.path[i];
                let (x, y) = if nx.1 > py { (px - 7, py) } else if nx.1 < py { (px + 1, py) } else { (px - 5, py + 1) };
                let at_top = c.stage == c.chain && c.since_stamp > 1.2;
                let glow = if at_top { 1 } else { 2 };
                // (Its size on the spectacle lever, `acc_token`: each of its blocks drawn k by k,
                // grown from its foot.)
                let k = c.token_k.clamp(0.5, 3.0);
                let tput = |ras: &mut Raster, x: i32, y: i32, dx: i32, dy: i32, col: [f32; 3]| {
                    let (a0, a1) = ((dx as f64 * k).floor() as i32, ((dx + 1) as f64 * k).floor() as i32);
                    let (b0, b1) = ((dy as f64 * k).floor() as i32, ((dy + 1) as f64 * k).floor() as i32);
                    for yy in b0..b1.max(b0 + 1) {
                        for xx in a0..a1.max(a0 + 1) {
                            put(ras, x + xx, y + yy, col);
                        }
                    }
                };
                match p.med {
                    Med::HotBlast => {
                        for dy in 0..8 {
                            for dx in 0..10 {
                                let edge = dx == 0 || dx == 9 || dy == 0;
                                let lump = dy >= 6 && !at_top && h(dx as u64, dy as u64, 0x5C1) < 0.8;
                                // (Its heap's middle smouldering: a lit patch of its medium, 4 x 2,
                                // the brightest thing on the rail: the director.)
                                let coal = dy >= 6 && (3..7).contains(&dx) && !at_top;
                                tput(ras, x, y, dx - 1, dy, if coal { FIRE.0[2 + (h(dx as u64, ((t + dx as f64 * 0.37) / 1.2) as u64, 0xC0A) < 0.5) as usize] } else if lump { c.fuel_c } else if edge { Metal::Bone.lit(0.55, 0) } else { Metal::Strut.lit(0.5, 1) });
                            }
                        }
                    }
                    Med::Hot => {
                        for dy in 0..11 {
                            for dx in 0..8 {
                                let cap = dy == 0 || dy == 10;
                                let band = (4..7).contains(&dy) && dx > 0 && dx < 7;
                                // (A fuel cask: bone, its yellowcake band the brightest thing on the rail.)
                                tput(ras, x, y, dx, dy, if band { YELLOWCAKE[glow - 1] } else if cap { Metal::Bone.lit(0.55, 0) } else { Metal::Light.lit(0.45, 0) });
                            }
                        }
                    }
                    Med::Halo => {
                        // (A frost-white fuel canister, its HALO band lit: the director.)
                        for dy in 0..8i32 {
                            for dx in 0..10i32 {
                                let cap = (dx == 0 || dx == 9) && (dy == 0 || dy == 7);
                                if cap {
                                    continue;
                                }
                                let band = (3..5).contains(&dy) && (2..8).contains(&dx);
                                let col = if band { HALO.0[glow] } else if dx == 0 || dx == 9 || dy == 0 || dy == 7 { Metal::Bone.lit(0.55, 0) } else { STEAM.0[1] };
                                tput(ras, x, y, dx, dy, col);
                            }
                        }
                    }
                    Med::Bottles => {
                        for dy in 0..10 {
                            for dx in 0..8 {
                                let cap = dy < 2 || dy > 7;
                                let mote = (4..6).contains(&dy) && (2..6).contains(&dx);
                                tput(ras, x, y, dx, dy, if mote { PLASMA.0[glow] } else if cap { Metal::Bone.lit(0.55, 0) } else { [0.18, 0.14, 0.26] });
                            }
                        }
                    }
                    _ => {
                        for dy in 0..8 {
                            for dx in 0..10 {
                                let rim = dx == 0 || dx == 9 || dy == 0 || dy == 7;
                                let lit = (3..7).contains(&dx) && (3..5).contains(&dy);
                                tput(ras, x, y, dx, dy, if lit { ION.0[if at_top { 0 } else { 1 }] } else if rim { Metal::Bone.lit(0.55, 0) } else { c.fuel_c });
                            }
                        }
                    }
                }
            }
        }
        K::Capsules => {
            for i in 0..p.n {
                let sx = x0 + i * 12;
                for y in y0..y0 + hh {
                    for x in sx + 3..sx + 7 {
                        let low = (y - y0) > 4 && (y - y0) < 14;
                        let high = (y - y0) > hh - 14 && (y - y0) < hh - 4;
                        if low {
                            put(ras, x, y, med_at(Med::Hot, (y - y0) as f64, c, p.salt));
                        } else if high {
                            put(ras, x, y, med_at(Med::Steam, (y - y0) as f64, c, p.salt));
                        }
                    }
                }
            }
        }
        K::Pressurizer => {
            let level = y0 + 3 + ((hh - 6) as f64 * (0.4 + 0.2 * c.beat)) as i32;
            for y in y0 + 3..y0 + hh - 3 {
                for x in x0 + 2..x0 + w - 2 {
                    // (A yellowcake heater band at its foot: fission's second hue.)
                    let col = if y < y0 + 6 { YELLOWCAKE[1 + (h(x as u64, ((t + x as f64 * 0.29) / 1.5) as u64, 0xC0B) < 0.4) as usize] } else if y < level { med_at(Med::Hot, y as f64, c, p.salt) } else { SOOT.0[0] };
                    put(ras, x, y, col);
                }
            }
        }
        K::Carousel => {
            // A fuel carousel: one bone wheel (rim, spokes, hub: one piece), its chambers of
            // yellowcake turning one a stamp, the loaded one lit.
            let (cx, cy) = (x0 + w / 2, y0 + hh / 2);
            let r = (w.min(hh) / 2 - 1) as f64;
            let turn = c.stamp_k as f64;
            let nch = p.n.max(4) as f64;
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let (dx, dy) = ((x - cx) as f64, (y - cy) as f64);
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = dy.atan2(dx) / std::f64::consts::TAU * nch - turn;
                    let spoke = (a.rem_euclid(1.0) - 0.5).abs() < 0.12;
                    if (d - r).abs() < 0.8 || d < 1.5 || (d < r && spoke) {
                        put(ras, x, y, Metal::Bone.lit(0.55, 0));
                    } else if d < r - 1.0 && d > 2.0 {
                        let ch = a.floor().rem_euclid(nch) as i32;
                        put(ras, x, y, if ch == 0 && c.running { YELLOWCAKE[1] } else { YELLOWCAKE[3] });
                    }
                }
            }
        }
        K::Coldbox => {
            for y in y0 + 2..y0 + hh - 2 {
                for x in x0 + 2..x0 + w - 2 {
                    if (y - y0) % 4 != 0 {
                        put(ras, x, y, med(x as f64 + y as f64 * 3.0));
                    }
                }
            }
            // (Its vapour sinks: a fleck falling off its foot.)
            let f = ((t * 2.0).rem_euclid(6.0)) as i32;
            put(ras, x0 + w / 2, y0 - f, STEAM.0[1]);
        }
        K::Injector => {
            // A 0.5 s pulse down its sections every few seconds.
            let ph = (t / 4.0 + h(p.salt, 1, 0x1E) ).fract();
            if ph < 0.125 && c.running {
                let dir = if p.n < 0 { -1 } else { 1 };
                for sec in 0..3 {
                    let (sx, sy) = (x0 + if dir > 0 { sec * 6 } else { w - 6 - sec * 6 }, y0 + hh - 8 - sec * 9);
                    for y in sy + 2..sy + 6 {
                        put(ras, sx + 2, y, HALO.0[1]);
                        put(ras, sx + 3, y, HALO.0[1]);
                    }
                }
            }
        }
        K::Beamline => {
            // One continuous HALO 2 beam, 2 blocks thick, HALO 1 beads running along it (the 9
            // Dec beam ruling); the drones grip two clamps near its apex.
            let n = p.path.len();
            for (i, &(x, y)) in p.path.iter().enumerate() {
                let bead = c.running && ((i as f64 - t * 40.0).rem_euclid(14.0) < 2.0);
                let col = if !c.running { Metal::Dark.rgb(0.12) } else if bead { HALO.0[1] } else { HALO.0[2] };
                put(ras, x, y, col);
                put(ras, x, y + 1, col);
            }
            if n > 8 && c.running {
                for &f in &[0.42, 0.58] {
                    let (x, y) = p.path[(f * n as f64) as usize];
                    let hover = ((t * 3.0 + f * 9.0).sin() * 0.6).round() as i32;
                    for dx in 0..2 {
                        for dy in 4..6 {
                            put(ras, x + dx, y + dy + hover, c.lc);
                        }
                    }
                }
            }
        }
        K::TrapTrain => {
            // A bottle conveyor down the flank: bottles index down 6 m every 1.2 s.
            let cyc = (t / 1.2).floor();
            let d = (cyc * 6.0 + 6.0 * smooth(((t - cyc * 1.2) / 0.2).min(1.0))) as i32;
            for y in y0 + 1..y0 + hh - 1 {
                let q = (y0 + hh - y + d).rem_euclid(10);
                if q < 3 {
                    for x in x0 + 3..x0 + w - 3 {
                        put(ras, x, y, if q == 1 && c.running { PLASMA.0[1] } else { Metal::Light.lit(0.5, 0) });
                    }
                }
            }
        }
        K::Calorimeter => {
            // Slabs glowing FIRE 3 after each flash, fading over 3 s.
            let since = (t + h(p.salt, 1, 0xCA1) * 3.0).rem_euclid(3.0);
            let k = (3.0 + since * 0.9) as usize;
            for y in y0 + 1..y0 + hh - 1 {
                for x in x0 + 1..x0 + w - 1 {
                    if (x - x0) % ((w / p.n.max(1)).max(2)) != 0 {
                        put(ras, x, y, if c.running && y < y0 + hh / 2 { FIRE.0[k.min(5)] } else { FIRE.0[5] });
                    }
                }
            }
        }
        K::Horseshoe => {
            // A 240-degree bone yoke, open at its foot, its magnets on it lit in sequence with
            // the stamps: one piece (the art critic: no floating bits).
            let (cx, cy, r) = (x0 as f64 + w as f64 / 2.0, y0 as f64 + hh as f64 / 2.0, w.min(hh) as f64 / 2.0 - 2.0);
            let n = p.n.max(6);
            let lit = (c.stamp_k as i32).rem_euclid(n);
            for y in y0..y0 + hh {
                for x in x0..x0 + w {
                    let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = dy.atan2(dx).to_degrees();
                    // (On its side, its mouth toward the V (the -x side): open from 150 to 210
                    // degrees.)
                    let open = a.abs() > 150.0;
                    if open || (d - r).abs() > 2.0 {
                        continue;
                    }
                    let k = (((a + 150.0).rem_euclid(360.0)) / 300.0 * n as f64) as i32;
                    let magnet = (d - r).abs() <= 2.0 && ((a + 150.0).rem_euclid(360.0) / 300.0 * n as f64).fract() < 0.55;
                    let col = if magnet { if k == lit && c.running { PLASMA.0[2] } else { Metal::Light.lit(0.5, 0) } } else { Metal::Bone.lit(0.5, 0) };
                    put(ras, x, y, col);
                }
            }
        }
        K::Sling => {
            // A slug fired every 3-6 s up the tube.
            // (It fires at the payoff: up its tube, then (drawn in `draw`) split at the hole.)
            let ph = c.since_payoff / 0.6 * 0.15;
            if (0.0..0.15).contains(&ph) && c.running {
                // (A 4 x 4 slug of ground matter, lit: the cinematic critic, round 2.)
                let y = y0 + (ph / 0.15 * hh as f64) as i32;
                for dy in 0..4 {
                    for dx in -2..2 {
                        put(ras, x0 + w / 2 + dx, y + dy, if dx.abs() < 2 && (1..3).contains(&dy) { FIRE.0[1] } else { c.fuel_c });
                    }
                }
            }
        }
        K::Receiver => {
            // Its mouth lit as the token arrives and tips (in over 0.15 s, out over 2 s), in the
            // device's own colour; the furnace's bell drops 2 blocks.
            let arrive = if c.stage == c.chain { c.since_stamp - 1.3 } else { -1.0 };
            let env = if (0.0..0.15).contains(&arrive) { arrive / 0.15 } else if (0.15..2.15).contains(&arrive) { 1.0 - smooth((arrive - 0.15) / 2.0) } else { 0.0 };
            let lit = match p.med { Med::HotBlast => FIRE.0[if env > 0.5 { 1 } else { 4 }], Med::Halo => HALO.0[if env > 0.5 { 1 } else { 3 }], Med::Bottles => PLASMA.0[if env > 0.5 { 1 } else { 3 }], _ => FIRE.0[if env > 0.5 { 1 } else { 3 }] };
            if c.running && env > 0.05 {
                for x in x0 + 3..x0 + w - 3 {
                    for y in y0 + hh - 3..y0 + hh - 1 {
                        put(ras, x, y, lit);
                    }
                }
            }
            if p.med == Med::HotBlast {
                let drop = if env > 0.3 { 2 } else { 0 };
                for x in x0 + 4..x0 + w - 4 {
                    put(ras, x, y0 + hh - 2 - drop, Metal::Dark.lit(0.4, 0));
                    put(ras, x, y0 + hh - 1 - drop, Metal::Light.lit(0.45, 0));
                }
            }
        }
        K::Bellows => {
            // Accordion pleats breathing on the beat, a hot peep in each.
            let n = p.n.max(2);
            let seg = (hh - 4) / n;
            for k in 0..n {
                let sy = y0 + 2 + k * seg;
                let squeeze = (c.beat * 2.0) as i32;
                for y in sy..sy + seg {
                    let z = ((y - sy) as i32 % 4 - 2).abs();
                    let half = (w / 2 - 1) - z - squeeze;
                    let cx = x0 + w / 2;
                    for x in cx - half.max(2)..=cx + half.max(2) {
                        put(ras, x, y, if (x - cx).abs() == half.max(2) { Metal::Dark.lit(0.35, 0) } else { Metal::Strut.lit(0.4, 0) });
                    }
                }
                put(ras, x0 + w / 2, sy + seg / 2, med(k as f64 * 4.0));
            }
        }
        K::Bin => {
            // Its lumps (in the colour of what it eats), sinking as they feed; its grate glowing.
            let level = y0 + hh - 2 - ((t * 0.3) as i32).rem_euclid(6);
            for y in level - 2..level {
                for x in x0 + 3..x0 + w - 3 {
                    if h(x as u64, y as u64, 0xB17) < 0.7 {
                        put(ras, x, y, c.fuel_c);
                    }
                }
            }
            for x in x0 + w / 2 - 2..=x0 + w / 2 + 2 {
                put(ras, x, y0 + 1, med(x as f64));
            }
        }
        K::Turbine => {
            // Its blades' glints turning; steam flecks off its top.
            let n = p.n.max(3);
            for k in 0..n {
                let dy = k * hh / n + 1;
                let half = 3 + k * (w / 2 - 3) / (n - 1).max(1);
                let cx = x0 + w / 2;
                let g = ((t * 6.0) as i32 + k).rem_euclid(4);
                for x in (cx - half + 1..cx + half).filter(|x| (x - cx + g).rem_euclid(4) == 0) {
                    put(ras, x, y0 + dy, Metal::Light.lit(0.7, 1));
                }
            }
            put(ras, x0 + w / 2, y0 + hh + ((t * 3.0) as i32).rem_euclid(5), med_at(Med::Steam, 0.0, c, p.salt));
        }
        K::Gyrotron => {
            // A tube of ring coils, a pulse climbing it.
            let n = p.n.max(3);
            let cx = x0 + w / 2;
            for y in y0 + 2..y0 + hh - 2 {
                put(ras, cx, y, med((y - y0) as f64));
                put(ras, cx + 1, y, med((y - y0) as f64 + 0.5));
            }
            for k in 0..n {
                let y = y0 + 3 + k * (hh - 6) / (n - 1).max(1);
                for x in x0 + 1..x0 + w - 1 {
                    put(ras, x, y, Metal::Bone.lit(0.55, 0));
                }
            }
        }
        K::Penning => {
            // A stack of traps, one mote hopping between them.
            let n = p.n.max(3);
            let seg = (hh - 4) / n;
            let lit = (c.stamp_k as i32).rem_euclid(n);
            for k in 0..n {
                let (cx, cy) = (x0 + w / 2, y0 + 2 + k * seg + seg / 2);
                let r = (seg / 2 - 1).max(2);
                for y in cy - r..=cy + r {
                    for x in cx - r..=cx + r {
                        let d2 = (x - cx).pow(2) + (y - cy).pow(2);
                        if d2 <= r * r && d2 > (r - 1) * (r - 1) {
                            put(ras, x, y, Metal::Bone.lit(0.5, 0));
                        } else if d2 <= 1 && k == lit && c.running {
                            put(ras, x, y, PLASMA.0[1]);
                        }
                    }
                }
            }
        }
        K::Pylons => {
            // ION nodes pulsing down them, toward the hole.
            let n = p.n.max(2);
            for k in 0..n {
                let px = x0 + 2 + k * (w - 3) / (n - 1).max(1);
                let y = y0 + hh - 2 - ((t * 10.0 + k as f64 * 7.0) as i32).rem_euclid(hh - 4);
                if c.running {
                    put(ras, px, y, ION.0[2]);
                    put(ras, px, y + 1, ION.0[3]);
                }
            }
        }
        K::Catcher => {
            // ION field ribs inside the horn.
            for y in y0 + 1..y0 + hh {
                let q = (y - y0) as f64 / hh as f64;
                let half = (2.0 + 6.0 * q) as i32 - 1;
                let cx = x0 + w / 2;
                if (y - (t * 8.0) as i32).rem_euclid(5) == 0 && c.running {
                    for x in cx - half..=cx + half {
                        put(ras, x, y, ION.0[2]);
                    }
                }
            }
        }
    }
}

static LAYOUTS: LazyLock<Mutex<HashMap<(Sheet, (i32, i32), u64), Arc<Layout>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The design for a sheet (made once; `gen` the machine numbers' generation).
pub fn layout_for(geo: &AccGeo, sheet: Sheet, bay: (i32, i32), generation: u64) -> Arc<Layout> {
    let key = (sheet, bay, generation);
    let mut m = LAYOUTS.lock().unwrap();
    if let Some(l) = m.get(&key) {
        return l.clone();
    }
    m.retain(|k, _| k.2 == generation);
    let l = Arc::new(layout(geo, sheet, bay));
    m.insert(key, l.clone());
    l
}

/// Draw a design into the chassis's raster: its still blocks, the media in its glass, and its
/// parts' moving blocks.
pub fn draw(ras: &mut Raster, lay: &Layout, c: &Ctx, lights: &mut Vec<((i32, i32), f64, [f32; 3], f32)>) {
    // The chain: the token's stage this stamp, and the payoff at its last.
    let mut c = c.clone();
    c.chain = lay.chain.max(1);
    c.stage = (c.stamp_k % (c.chain as u64 + 1)) as i32;
    // (R3: the token reaches the receiver in about 1.5 s; its delivery falls down the core to
    // the window by 2.2 s; the window's flare and the wave start there.)
    c.since_payoff = if c.stage == c.chain { (c.since_stamp - DELIVER_S) / c.cascade_k.max(0.1) } else { 1e9 };
    c.stops = lay.stops.clone();
    c.relay_at = if c.stage >= 1 && c.stage < c.chain { lay.relay.get(c.stage as usize - 1).copied().unwrap_or(0) } else { 0 };
    // (Priming at its wake: the media fill the conduits from the heart outward at 25 m/s, and
    // its parts start once it has; a start is a sequence, not a switch: the cinematic critic.)
    let reach = (c.prime * 25.0).min(if c.heat < 1.0 { c.heat * 180.0 } else { 1e9 });
    let parts_on = c.running && c.prime > 1.5;
    // (The lamp's hue against the device's own.)
    let hue = |c3: [f32; 3]| -> f32 {
        let (r, g, b) = (c3[0], c3[1], c3[2]);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        if mx - mn < 1e-4 {
            return 0.0;
        }
        let hh = if mx == r { (g - b) / (mx - mn) } else if mx == g { 2.0 + (b - r) / (mx - mn) } else { 4.0 + (r - g) / (mx - mn) };
        (hh * 60.0).rem_euclid(360.0)
    };
    let dev_hue = match lay.tier { 0 => hue(FIRE.0[3]), 1 => hue(CRIT.0[1]), 2 => hue(HALO.0[2]), 3 => hue(PLASMA.0[1]), _ => hue(ION.0[2]) };
    let dh = (hue(c.lc) - dev_hue).abs();
    c.lamp_clash = dh.min(360.0 - dh) < 40.0;
    // (The parts' still blocks take the hull's finish (linear: its square, near enough).)
    let fin = [c.finish[0] * c.finish[0], c.finish[1] * c.finish[1], c.finish[2] * c.finish[2]];
    for &(x, y, col) in &lay.still {
        ras.put(x as f32, y as f32, [col[0] * fin[0], col[1] * fin[1], col[2] * fin[2], col[3]]);
    }
    let far = c.mpp >= 3.0;
    let flow_c = Ctx { t: c.t * c.flow_k, ..c.clone() };
    // Far off: the window and a 1-block spine of the medium up the core to the maw, at its step 3,
    // dimmer than the window; the black hole none (its core dark over the disk).
    if far && c.running && lay.tier < 4 {
        let col = lin(match lay.tier { 0 => FIRE.0[3], 1 => CRIT.0[3], 2 => HALO.0[3], _ => PLASMA.0[3] });
        let (a, b) = lay.spine;
        for y in a..b {
            if y as f64 - a as f64 > reach {
                break;
            }
            ras.put(0.0, y as f32, col);
        }
    }
    for (ri, r) in lay.routes.iter().enumerate() {
        if far {
            // (Far off the circuit goes quiet: its glass drawn as the conduit's own sinew, a step
            // lighter where it would be lit; no lit U round the cell (the director's answers,
            // round 2).)
            let col = lin(Metal::Sinew.lit(0.62, 0));
            for &(x, y, _) in &r.glass {
                ras.put(x as f32, y as f32, col);
            }
            continue;
        }
        // (The payoff runs out from the cell window through every sight glass in order of
        // distance, at 45 m/s, over about 2.5 s: a cascade, not one flash (the cinematic critic,
        // round 2); how much of the glass it lights is `acc_wave`.)
        let front = if c.since_payoff < 4.0 { c.since_payoff * 45.0 } else { -1e9 };
        let bright = match r.med {
            Med::HotBlast | Med::Heat | Med::OutSlug => FIRE.0[1],
            Med::TopGas => FIRE.0[2],
            Med::Hot | Med::Cold => CRIT.0[0],
            Med::Steam | Med::Frost => STEAM.0[0],
            Med::Halo => HALO.0[0],
            Med::Bottles => PLASMA.0[0],
            Med::Infall => ION.0[0],
            Med::Fuel => YELLOWCAKE[0],
            Med::Lamp => c.lc,
        };
        for &(x, y, s) in &r.glass {
            let d = r.base + s;
            let col = if s > reach {
                Metal::Dark.rgb(0.1)
            } else if (d - front).abs() < 5.0 && h(x as u64, y as u64, 0xAA7) < c.wave_k {
                bright
            } else {
                med_at(r.med, if r.back { -s } else { s }, &flow_c, ri as u64)
            };
            ras.put(x as f32, y as f32, lin(col));
        }
    }
    let pc = Ctx { running: parts_on, ..c.clone() };
    for p in &lay.parts {
        part_live(ras, p, &pc);
        // (The relay: the part the token reaches this stage acts as it arrives, about 1.3 s after
        // the stamp: its frame flashes in its medium's brightest step, in over 0.15 s, out over
        // 1.5 s, and it lights what is round it.)
        if parts_on && pc.relay_at != 0 && p.salt == pc.relay_at {
            let k = pc.since_stamp - 1.3;
            let env = if (0.0..0.15).contains(&k) { k / 0.15 } else if (0.15..1.65).contains(&k) { 1.0 - smooth((k - 0.15) / 1.5) } else { 0.0 };
            if env > 0.05 {
                let col = lin(match p.med {
                    Med::HotBlast | Med::TopGas | Med::Heat | Med::OutSlug => FIRE.0[if env > 0.5 { 1 } else { 3 }],
                    Med::Hot | Med::Cold | Med::Steam | Med::Fuel => CRIT.0[if env > 0.5 { 0 } else { 2 }],
                    Med::Halo | Med::Frost => HALO.0[if env > 0.5 { 1 } else { 3 }],
                    Med::Bottles => PLASMA.0[if env > 0.5 { 1 } else { 3 }],
                    _ => ION.0[if env > 0.5 { 1 } else { 3 }],
                });
                for x in p.x0..p.x0 + p.w {
                    if h(x as u64, p.salt, 0xE1A) < 0.8 {
                        ras.put(x as f32, p.y0 as f32, col);
                        ras.put(x as f32, (p.y0 + p.h - 1) as f32, col);
                    }
                }
                for y in p.y0..p.y0 + p.h {
                    if h(y as u64, p.salt, 0xE1B) < 0.8 {
                        ras.put(p.x0 as f32, y as f32, col);
                        ras.put((p.x0 + p.w - 1) as f32, y as f32, col);
                    }
                }
                lights.push(((p.x0 + p.w / 2, p.y0 + p.h / 2), 30.0, FIRE.0[2], (0.8 * env) as f32));
            }
        }
    }
    // Light from its windows and its lit parts, through the light pass (the art critic: the
    // firebox's 40 x 17 m of fire lit nothing).
    if parts_on {
        let flare = 1.0 + 0.6 * pay_env(&c) as f32;
        for p in &lay.parts {
            let mid = (p.x0 + p.w / 2, p.y0 + p.h / 2);
            match p.k {
                K::Firebox => lights.push(((mid.0, p.y0 + p.h / 4), 50.0, FIRE.0[2], (0.9 + 0.3 * c.beat as f32) * flare)),
                K::Grate => lights.push((mid, 45.0, CRIT.0[2], 0.8 * flare)),
                // (A step under the star it serves (the director's E6, one focus): dimmer since the
                // star hangs below.)
                K::Iris => lights.push((mid, 35.0, HALO.0[3], 0.35 * flare)),
                K::Bubble => lights.push((mid, 35.0, PLASMA.0[2], 0.5 * flare)),
                K::DarkGlass => lights.push((mid, 35.0, ION.0[2], 0.5 * flare)),
                K::Stoves | K::Calorimeter => lights.push((mid, 25.0, FIRE.0[3], 0.5)),
                _ => {}
            }
        }
    }
    // The delivery down the core (R3): from the receiver at the maw to the window, 2 x 2 blocks
    // in the device's medium, at 6-20 m/s by the device.
    if parts_on && c.stage == c.chain && lay.tier < 4 {
        let k = c.since_stamp - 1.45;
        let (top, bot) = (lay.spine.1, lay.spine.0);
        let len = (top - bot).max(1) as f64;
        if (0.0..DELIVER_S - 1.45).contains(&k) {
            let q = k / (DELIVER_S - 1.45);
            let y = top as f64 - len * q * q;
            let col = lin(match lay.tier { 0 => FIRE.0[2], 1 => YELLOWCAKE[1], 2 => HALO.0[1], _ => PLASMA.0[1] });
            for dy in 0..3 {
                for dx in -1..1 {
                    ras.put(dx as f32, (y + dy as f64) as f32, col);
                }
            }
        }
    }
    // The black hole's payoff: the sling's slug splits at the hole; half falls in dull red, half
    // flies out to the catcher (the director's Penrose sling).
    if lay.tier == 4 && parts_on {
        let k = c.since_payoff - 0.6;
        if (0.0..1.4).contains(&k) {
            let q = k / 1.4;
            // (The falling half, 4 wide, stretching from 1 to 6 blocks as it nears the hole,
            // dull red stepping darker; the escaping half a 4 x 4 FIRE 1 streak with a trail
            // stepping down its palette: the cinematic critic, round 2.)
            let fall = q * q * 30.0;
            let len = 1 + (q * 5.0) as i32;
            for d in 0..len {
                for dx in -2..2 {
                    ras.put(dx as f32, -(fall as f32) - d as f32, lin(FIRE.0[(3 + (d * 2 / len.max(1)) as usize).min(5)]));
                }
            }
            if let Some(cat) = lay.parts.iter().find(|p| p.k == K::Catcher) {
                let (tx, ty) = (cat.x0 + cat.w / 2, cat.y0 + cat.h);
                for (tr, step) in [(0.0, 1usize), (0.05, 2), (0.1, 3), (0.16, 4)] {
                    let qq = (q - tr).max(0.0);
                    let (x, y) = ((tx as f64 * qq) as i32, (ty as f64 * qq) as i32);
                    let size = if step == 1 { 4 } else { 3 };
                    for dy in 0..size {
                        for dx in 0..size {
                            ras.put((x + dx) as f32, (y + dy) as f32, lin(FIRE.0[step]));
                        }
                    }
                }
            }
        }
    }
}

/// Whether the chain pays off now (its last stage, in the 1.5 s after the stamp that brought
/// it there): for what the caller draws (the stacks' cough).
/// When the delivery reaches the window after the stamp that brings the token to the receiver.
pub const DELIVER_S: f64 = 2.2;

pub fn payoff_now(lay: &Layout, stamp_k: u64, since_stamp: f64) -> bool {
    let n = lay.chain.max(1) as u64;
    // (The stacks cough last, as the wave reaches them: 0.8 s after the window flares.)
    stamp_k % (n + 1) == n && (DELIVER_S + 0.8..DELIVER_S + 2.3).contains(&since_stamp)
}
