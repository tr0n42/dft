//! The swarm's machines as generated designs, drawn on the grid.
//!
//! Benjamin, 13 Dec 2026: "EVERY bot type can be procedurally generated while
//! maintaining identity based on our functional and art vibes"; the style is
//! the mockup's grimy machines (docs/critiques/2026-12-13-cutters-haulers,
//! the art critic's study: one-metre blocks at the ground's grain, upright on
//! the pixel grid with hard edges, the cold-metal palette in look.rs with
//! each block's own grime, no outlines, lights through the light pass, one
//! piece).
//!
//! - **Designs** are made once per body seed from a class's body plan:
//!   identity organs every variant keeps (a cutter's open jaws, eye and cargo
//!   cell; a hauler's hold, head with eyes, segmented tail, vents and
//!   tentacle sockets), and free organs placed by the seed in whole blocks.
//! - **Raster**: every machine is drawn by laying its blocks, in its own
//!   frame, onto upright cells the size of a ground cell (or a whole number of
//!   them zoomed out), its middle snapped to whole pixels: turned machines
//!   keep hard edges instead of rotated, blurred quads. Turns go in steps of
//!   a sixteenth of a circle, held until the machine has turned well past
//!   one (`steady_angle`), so a machine never jitters by small amounts.
//!
//! Self-contained (no other game module), so the machine viewer
//! (src/bin/machineview.rs) draws with exactly this code. The body plans'
//! numbers are in data/machines.toml, read at start and overridable
//! (`set_overrides`, DFT_MACHINES): the viewer can try other numbers without a
//! rebuild.
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// What the machines are drawn on: metres a pixel and the window's size.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub mpp: f64,
    pub w: f32,
    pub h: f32,
}

/// The ground's cells as drawn: a metre, or a pixel's worth of whole metres
/// zoomed out (look::grid_m).
fn grid_m(mpp: f64) -> f64 {
    mpp.ceil().max(1.0)
}

/// A number in [0, 1) from a hash and a salt (rnd::unit's).
fn unit(h: u64, salt: u64) -> f64 {
    let mut z = h ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// The swarm's machines: one cold-metal palette for every class (the
/// mockup's, mockups/swarm-foundry.html `armour`, `strut`, `light`,
/// `darkg`, `sinew`, `bone`; art critic's study, 13 Dec, R3-R4). Each step is
/// a base value and a spread (data/machines.toml `metal.*`); a block's own
/// grime `g` (0-1, from a hash of the block) picks where in the spread it
/// falls. sRGB 0-1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Metal {
    /// The darkest: gaps, seams, empty holds.
    Dark,
    /// Dark cold cable and muscle (blue-tinged).
    Sinew,
    /// The hull's plates.
    Armour,
    /// Frames and cages, a step lighter.
    Strut,
    /// Pale metal: ribs, spines, teeth, joints.
    Bone,
    /// The lightest plates, edges catching the light.
    Light,
}

impl Metal {
    pub fn rgb(self, g: f32) -> [f32; 3] {
        // (Each thread keeps the six steps' numbers, made again when the
        // numbers change. Read from the shared numbers every time, behind
        // their lock and two look-ups by name, every block of every cutter
        // drawn waited on every other thread's: 4.5 ms a frame for 6,000
        // cutters on eleven threads; 14 Dec.)
        thread_local! {
            static STEPS: std::cell::Cell<(u64, [(f32, f32); 6])> = const { std::cell::Cell::new((0, [(0.0, 0.0); 6])) };
        }
        let now = PARAM_GEN.load(std::sync::atomic::Ordering::Relaxed);
        let mut steps = STEPS.get();
        if steps.0 != now || now == 0 {
            let p = params();
            let get = |a: &str, b: &str| (p.get(a) as f32, p.get(b) as f32);
            steps = (
                p.generation,
                [
                    get("metal.dark", "metal.dark_spread"),
                    get("metal.sinew", "metal.sinew_spread"),
                    get("metal.armour", "metal.armour_spread"),
                    get("metal.strut", "metal.strut_spread"),
                    get("metal.bone", "metal.bone_spread"),
                    get("metal.light", "metal.light_spread"),
                ],
            );
            PARAM_GEN.store(p.generation, std::sync::atomic::Ordering::Relaxed);
            STEPS.set(steps);
        }
        let (i, t) = match self {
            Metal::Dark => (0, [1.0, 1.05, 1.03]),
            Metal::Sinew => (1, [0.9, 0.97, 1.14]),
            Metal::Armour => (2, [1.0, 1.06, 1.04]),
            Metal::Strut => (3, [1.0, 1.05, 1.05]),
            Metal::Bone => (4, [0.95, 1.0, 1.05]),
            Metal::Light => (5, [1.0, 1.04, 1.03]),
        };
        let (base, spread) = steps.1[i];
        let k = base + spread * g;
        [(k * t[0]).min(1.0), (k * t[1]).min(1.0), (k * t[2]).min(1.0)]
    }

    /// Its colour at a light step: -1 shadow, 0 as it is, 1 lit
    /// (`LIGHT_STEPS`), a shadow never darker than `SHADOW_FLOOR` (well
    /// above space) unless the material itself is (art critic, 15 Dec: "name
    /// 3 light steps inside each material ... with the flank's floor kept
    /// clearly above space").
    pub fn lit(self, g: f32, step: i32) -> [f32; 3] {
        let c = self.rgb(g);
        let k = LIGHT_STEPS[(step.clamp(-1, 1) + 1) as usize];
        c.map(|x| (x * k).max(SHADOW_FLOOR.min(x)).min(1.0))
    }
}

/// The machine palette's light steps, as a share of each material's own
/// colour: shadow, as it is, lit.
pub const LIGHT_STEPS: [f32; 3] = [0.72, 1.0, 1.25];
/// The darkest a lit material's shadow goes (space is about 0.04).
pub const SHADOW_FLOOR: f32 = 0.12;

/// The generation of the numbers in force (0 until first read), for caches
/// that mustn't take the numbers' lock (`Metal::rgb`).
static PARAM_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A thrust vent's flame, coolest first (FIRE's lower steps, kept short so a
/// vent is never brighter than a blast).
pub const VENT_FLAME: [[f32; 3]; 3] = [[0.82, 0.27, 0.08], [1.0, 0.56, 0.16], [1.0, 0.8, 0.32]];

/// The swarm's compression: kg of matter a hold cell takes (storage ships
/// and haulers alike).
pub const KG_PER_HOLD_CELL: f64 = 150_000.0;

// ---- The body plans' numbers (data/machines.toml) ------------------------

/// The numbers, each with its default (used when the file lacks it).
const DEFAULTS: &[(&str, f64)] = &[
    ("metal.dark", 0.10), ("metal.dark_spread", 0.04),
    ("metal.sinew", 0.11), ("metal.sinew_spread", 0.05),
    ("metal.armour", 0.27), ("metal.armour_spread", 0.07),
    ("metal.strut", 0.34), ("metal.strut_spread", 0.05),
    ("metal.bone", 0.37), ("metal.bone_spread", 0.07),
    ("metal.light", 0.40), ("metal.light_spread", 0.06),
    ("cutter.cell_m", 0.25), ("cutter.variants", 32.0),
    ("cutter.light_plate_p", 0.2), ("cutter.eye_up_p", 0.3), ("cutter.long_jaw_p", 0.35),
    ("cutter.forked_tail_p", 0.35), ("cutter.hump_p", 0.45), ("cutter.keel_p", 0.3),
    ("hauler.variants", 12.0),
    ("hauler.hold_w_min", 6.0), ("hauler.hold_w_max", 9.0),
    ("hauler.spine_every_min", 2.0), ("hauler.spine_every_max", 3.0), ("hauler.tall_spine_p", 0.4),
    ("hauler.head_min", 3.0), ("hauler.head_max", 4.0),
    ("hauler.eyes_min", 2.0), ("hauler.eyes_max", 4.0), ("hauler.second_horn_p", 0.4),
    ("hauler.tail_min", 2.0), ("hauler.tail_max", 4.0),
    ("hauler.arm_short_min", 4.0), ("hauler.arm_short_max", 6.0),
    ("hauler.arm_long_min", 8.0), ("hauler.arm_long_max", 10.0),
    ("hauler.arm_sway", 3.0), ("hauler.arm_spread", 0.45), ("hauler.arm_beat_hz", 0.27),
    ("hauler.vent_flame_min", 2.0), ("hauler.vent_flame_max", 3.0),
    ("hauler.style", 0.0), ("hauler.scale", 1.0), ("hauler.bay_min", 3.0), ("hauler.bay_max", 4.0),
    ("accumulator.variants", 6.0), ("accumulator.length", 200.0),
    ("accumulator.ride", 98.0), ("accumulator.collar_h", 12.0), ("accumulator.collar_r", 32.0), ("accumulator.collar_open", 4.0),
    ("accumulator.hip_ring", 45.0), ("accumulator.core_w", 12.0),
    ("accumulator.lobe_w_min", 32.0), ("accumulator.lobe_w_max", 36.0),
    ("accumulator.lobe_widest", 0.4), ("accumulator.lobe_waist", 0.68), ("accumulator.lobe_top", 0.78), ("accumulator.lobe_depth", 0.9),
    ("accumulator.lobe_h_min", 88.0), ("accumulator.lobe_h_max", 96.0), ("accumulator.rear_lobe", 0.84),
    ("accumulator.band_min", 7.0), ("accumulator.band_max", 12.0),
    ("accumulator.core_recess", 6.0), ("accumulator.rib_every", 6.0), ("accumulator.mouth_h", 18.0), ("accumulator.mouth", 7.0),
    ("accumulator.cleft_from", 0.62), ("accumulator.cleft", 10.0),
    ("accumulator.maw_w_min", 12.0), ("accumulator.maw_w_max", 16.0), ("accumulator.maw_h_min", 10.0), ("accumulator.maw_h_max", 12.0), ("accumulator.teeth", 6.0),
    ("accumulator.cap_steps", 3.0), ("accumulator.cap_step", 6.0), ("accumulator.cap_inset", 2.0), ("accumulator.cap_lamps_every", 4.0),
    ("accumulator.mast_min", 14.0), ("accumulator.mast_max", 22.0),
    ("accumulator.stack_at", 0.8), ("accumulator.stack_base_h", 8.0), ("accumulator.stack_base_pad", 2.0),
    ("accumulator.chimneys_min", 2.0), ("accumulator.chimneys_max", 3.0),
    ("accumulator.chimney_h_min", 30.0), ("accumulator.chimney_h_max", 44.0),
    ("accumulator.chimney_w_min", 3.0), ("accumulator.chimney_w_max", 4.0),
    ("accumulator.tower_h", 36.0), ("accumulator.tower_r", 11.0), ("accumulator.tower_waist", 0.38),
    ("accumulator.ring_r", 11.0), ("accumulator.ring_h", 10.0), ("accumulator.ring_thick", 3.0),
    ("accumulator.horn_h", 40.0), ("accumulator.horn_w", 4.0), ("accumulator.horn_curve", 12.0),
    ("accumulator.crown_r", 10.0), ("accumulator.crown_h", 8.0), ("accumulator.crown_spikes", 7.0),
    ("accumulator.export_pods_min", 4.0), ("accumulator.export_pods_max", 6.0), ("accumulator.pod_r", 4.0),
    ("accumulator.pods_from", 0.14), ("accumulator.pods_to", 0.56),
    ("accumulator.thigh_out", 46.0), ("accumulator.shin_out", 104.0), ("accumulator.pier_out", 16.0),
    ("accumulator.thigh_in", 48.0), ("accumulator.shin_in", 54.0), ("accumulator.pier_in", 12.0),
    ("accumulator.thigh_w", 14.0), ("accumulator.knee_w", 10.0), ("accumulator.shin_w", 6.0), ("accumulator.in_w", 0.85),
    ("accumulator.pier_w", 5.0), ("accumulator.foot_w", 16.0), ("accumulator.foot_h", 4.0),
    ("accumulator.thigh_bow", 0.06), ("accumulator.shin_bow", 0.07), ("accumulator.plate_every", 11.0), ("accumulator.knee_plate", 6.0),
    ("accumulator.heart_r", 18.0), ("accumulator.heart_hang", 12.0), ("accumulator.stalk_w", 5.0), ("accumulator.tendons", 4.0),
    ("accumulator.lift", 9.0), ("accumulator.drop", 4.5), ("accumulator.roll", 0.03),
    ("accumulator.hold", 0.15), ("accumulator.settle_s", 0.45), ("accumulator.recover_s", 2.5), ("accumulator.rebound", 0.15),
    ("accumulator.heart_swing", 0.14), ("accumulator.heart_period", 12.0), ("accumulator.heart_decay", 12.0), ("accumulator.swing", 0.015),
    ("accumulator.yaw", 0.0),
];

/// The body plans' numbers in force.
#[derive(Clone, Debug)]
pub struct Params {
    map: HashMap<String, f64>,
    /// Changes whenever the numbers do (the designs made from them are kept
    /// by it).
    pub generation: u64,
}

impl Params {
    pub fn get(&self, key: &str) -> f64 {
        self.map.get(key).copied().unwrap_or_else(|| DEFAULTS.iter().find(|d| d.0 == key).map_or(0.0, |d| d.1))
    }
    pub fn geti(&self, key: &str) -> i32 {
        self.get(key).round() as i32
    }
    /// These numbers with `set` over them (for tests: no global change).
    #[allow(dead_code)]
    pub fn with(&self, set: &[(&str, f64)]) -> Params {
        let mut map = self.map.clone();
        for &(k, v) in set {
            map.insert(k.to_string(), v);
        }
        Params { map, generation: self.generation }
    }
    /// Every number, in the defaults' order (for the viewer's sheet).
    #[allow(dead_code)]
    pub fn all(&self) -> Vec<(String, f64)> {
        DEFAULTS.iter().map(|d| (d.0.to_string(), self.get(d.0))).collect()
    }
}

/// data/machines.toml: `section` headers and `key = number` lines, keys
/// read as `section.key` (comments after #).
fn parse(text: &str) -> HashMap<String, f64> {
    let mut out = HashMap::new();
    let mut section = String::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if let Ok(v) = v.trim().parse::<f64>() {
                let k = k.trim();
                out.insert(if section.is_empty() { k.to_string() } else { format!("{section}.{k}") }, v);
            }
        }
    }
    out
}

fn data_dir() -> std::path::PathBuf {
    let here = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data");
    if here.exists() {
        return here;
    }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("data"))).unwrap_or_else(|| "data".into())
}

static PARAMS: LazyLock<Mutex<Arc<Params>>> = LazyLock::new(|| Mutex::new(Arc::new(load(std::env::var("DFT_MACHINES").ok().as_deref().unwrap_or(""), 1))));

fn load(overrides: &str, generation: u64) -> Params {
    let mut map = std::fs::read_to_string(data_dir().join("machines.toml")).map(|t| parse(&t)).unwrap_or_default();
    for kv in overrides.split(',') {
        if let Some((k, v)) = kv.split_once('=') {
            if let Ok(v) = v.trim().parse::<f64>() {
                map.insert(k.trim().to_string(), v);
            }
        }
    }
    Params { map, generation }
}

/// The numbers in force.
pub fn params() -> Arc<Params> {
    PARAMS.lock().unwrap().clone()
}

/// Read data/machines.toml again with `overrides` ("key=value,...") over
/// it; designs are made afresh from the new numbers.
#[allow(dead_code)]
pub fn set_overrides(overrides: &str) {
    let mut p = PARAMS.lock().unwrap();
    let g = p.generation + 1;
    *p = Arc::new(load(overrides, g));
    PARAM_GEN.store(g, std::sync::atomic::Ordering::Relaxed);
}

/// What a design's block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum B {
    M(Metal),
    /// A light in the swarm's colour.
    Lamp,
    /// A sensor eye: the swarm's colour, dimmer, in clusters.
    Eye,
    /// A thrust vent (its flame is drawn under it in flight).
    Vent,
    /// A hold cell (filled with what the machine carries).
    Hold,
    /// A cutter's one cargo cell.
    Cargo,
}

/// A design in its own frame: u along (its front to +u), w up, whole metres,
/// (0, 0) its lower-left; `mid` is the point it turns about.
#[derive(Clone, Debug, Default)]
pub struct Design {
    pub cells: Vec<(i32, i32, B)>,
    pub w: i32,
    pub h: i32,
    pub mid: (f32, f32),
    /// Where things hang from it (a hauler's tentacles: column, long?).
    pub sockets: Vec<(i32, i32, bool)>,
    /// Its hold cells in the order they fill (bottom row first).
    pub hold: Vec<(i32, i32)>,
    /// A hauler's body baked at each turn step, facing right (the first
    /// TURN_STEPS) then left: (cell x, cell y, block, the design cell it
    /// came from, or i32::MIN for a cell the weld added), metres from its
    /// middle, upright. (Laid out fresh each frame it broke into pieces
    /// at its turns: art critic, 15 Dec.)
    pub turns: Vec<Vec<(i32, i32, B, i32, i32)>>,
    /// A face-on hauler (style 3): its pictures at the seven turns toward
    /// or away from the camera (-45 to 45 degrees), each at the sixteen
    /// steps upright to the body, yaw first: (cell x, cell y, block, hold
    /// index or -1, its colour for hull blocks, linear). Empty for others.
    pub vturns: Vec<Vec<VCell>>,
    /// Each turn's sockets (x, y, long), vents and lamps, before the
    /// upright step (cells from its middle).
    pub vparts: Vec<VParts>,
}

/// One cell of a face-on hauler's picture: (x, y, block, hold index or -1,
/// its colour for hull blocks (linear), the key of the model block it shows).
pub type VCell = (i32, i32, B, i32, [f32; 4], u32);

/// Where a face-on hauler's live parts are in one turn's picture.
#[derive(Clone, Debug, Default)]
pub struct VParts {
    pub sockets: Vec<(f32, f32, bool)>,
    pub vents: Vec<(f32, f32)>,
    pub lamps: Vec<(f32, f32)>,
}

impl Design {
    fn put(&mut self, u: i32, w: i32, b: B) {
        if let Some(c) = self.cells.iter_mut().find(|c| c.0 == u && c.1 == w) {
            c.2 = b;
        } else {
            self.cells.push((u, w, b));
        }
    }
    fn has(&self, u: i32, w: i32) -> bool {
        self.cells.iter().any(|c| c.0 == u && c.1 == w)
    }
    /// Shift so its lowest-leftmost corner is (0, 0), and size it.
    fn finish(&mut self) {
        let (u0, w0) = (self.cells.iter().map(|c| c.0).min().unwrap_or(0), self.cells.iter().map(|c| c.1).min().unwrap_or(0));
        for c in &mut self.cells {
            c.0 -= u0;
            c.1 -= w0;
        }
        for s in &mut self.sockets {
            s.0 -= u0;
            s.1 -= w0;
        }
        for h in &mut self.hold {
            h.0 -= u0;
            h.1 -= w0;
        }
        self.w = self.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
        self.h = self.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
        self.mid = (self.w as f32 / 2.0, self.h as f32 / 2.0);
    }
}

/// Whether a set of cells is one piece, joined edge to edge.
pub fn one_piece(cells: &[(i32, i32)]) -> bool {
    if cells.is_empty() {
        return true;
    }
    let set: std::collections::HashSet<(i32, i32)> = cells.iter().copied().collect();
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![cells[0]];
    seen.insert(cells[0]);
    while let Some((x, y)) = stack.pop() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if set.contains(&n) && seen.insert(n) {
                stack.push(n);
            }
        }
    }
    seen.len() == set.len()
}

/// Join loose pieces to the biggest one with a stepped run of `fill`
/// blocks (the mockup's weld): never diagonal-only contacts.
fn weld(cells: &mut HashMap<(i32, i32), B>, fill: B) {
    for _ in 0..16 {
        let keys: Vec<(i32, i32)> = cells.keys().copied().collect();
        if one_piece(&keys) {
            return;
        }
        // The pieces.
        let set: std::collections::HashSet<(i32, i32)> = keys.iter().copied().collect();
        let mut label: HashMap<(i32, i32), usize> = HashMap::new();
        let mut groups: Vec<Vec<(i32, i32)>> = Vec::new();
        let mut sorted = keys.clone();
        sorted.sort();
        for &k in &sorted {
            if label.contains_key(&k) {
                continue;
            }
            let g = groups.len();
            let mut stack = vec![k];
            label.insert(k, g);
            let mut members = vec![k];
            while let Some((x, y)) = stack.pop() {
                for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if set.contains(&n) && !label.contains_key(&n) {
                        label.insert(n, g);
                        stack.push(n);
                        members.push(n);
                    }
                }
            }
            groups.push(members);
        }
        let main = (0..groups.len()).max_by_key(|&i| (groups[i].len(), usize::MAX - i)).unwrap_or(0);
        for (gi, g) in groups.iter().enumerate() {
            if gi == main {
                continue;
            }
            // The nearest pair, then a stepped run between them.
            let mut best = (i32::MAX, (0, 0), (0, 0));
            for &a in g {
                for &b in &groups[main] {
                    let d = (a.0 - b.0).abs() + (a.1 - b.1).abs();
                    if d < best.0 || (d == best.0 && (a, b) < (best.1, best.2)) {
                        best = (d, a, b);
                    }
                }
            }
            let (_, mut a, b) = best;
            while a != b {
                if a.0 != b.0 {
                    a.0 += (b.0 - a.0).signum();
                } else {
                    a.1 += (b.1 - a.1).signum();
                }
                cells.entry(a).or_insert(fill);
            }
        }
    }
}

/// The turn steps: a sixteenth of a circle.
pub const TURN_STEPS: i32 = 16;

static STEADY: LazyLock<Mutex<HashMap<u64, i32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The angle to draw a machine at (radians): `a` in steps of a sixteenth of
/// a circle, a step kept until `a` is three quarters of a step past it.
/// `key` names the machine (its kind and id).
pub fn steady_angle(key: u64, a: f32) -> f32 {
    let step = std::f32::consts::TAU / TURN_STEPS as f32;
    let ideal = a / step;
    let mut m = STEADY.lock().unwrap();
    if m.len() > 200_000 {
        m.clear();
    }
    let cur = m.entry(key).or_insert(ideal.round() as i32);
    // (Nearest way round.)
    let mut d = ideal - *cur as f32;
    let n = TURN_STEPS as f32;
    d = (d + n / 2.0).rem_euclid(n) - n / 2.0;
    if d.abs() > 0.75 {
        *cur = ideal.round() as i32;
    }
    *cur as f32 * step
}

/// Machine blocks laid onto upright cells: see the module notes. A block put
/// later over the same cell wins (as painting would).
pub struct Raster {
    /// The blocks laid, in order (a later one over the same cell wins):
    /// a plain list, laid onto a grid the machine's size when drawn (a hash
    /// map per machine was most of the haulers' cost; 13 Dec).
    puts: Vec<(i32, i32, [f32; 4])>,
    /// Each block's rank over the cell it lands on, beside puts: a higher layer wins; in one
    /// layer, the block laid nearer the cell's middle (put_at), else the later.
    rank: Vec<(u32, f32)>,
    /// The layer blocks are laid in now (`next_layer`).
    layer: u32,
    /// The machine's middle on screen, snapped to whole pixels.
    ox: f32,
    oy: f32,
    /// A cell's size on screen (px), and how many metres a cell is.
    cell: f32,
    g: f32,
    /// The grid cells on screen (`clip_box`), and whether blocks off the screen are dropped
    /// (`clipped`; only for what is laid out fresh every frame).
    clip: (f32, f32, f32, f32),
    clip_flush: bool,
    cos: f32,
    sin: f32,
}

impl Raster {
    /// For a machine whose middle is at `p` on screen, turned by `angle`.
    pub fn new(v: &Screen, p: Vec2, angle: f32) -> Raster {
        // The ground's cells as drawn: a metre, or a pixel's worth of whole
        // metres zoomed out.
        let g = grid_m(v.mpp) as f32;
        let cell = g / v.mpp as f32;
        // (Pixel edges sit at whole numbers from the window's edge.)
        let (fx, fy) = ((v.w * 0.5).fract(), (v.h * 0.5).fract());
        let ox = (p.x - fx).round() + fx;
        let oy = (p.y - fy).round() + fy;
        Raster { puts: Vec::with_capacity(256), rank: Vec::with_capacity(256), layer: 0, ox, oy, cell, g, cos: angle.cos(), sin: angle.sin(), clip: NO_CLIP, clip_flush: false }
    }

    /// As `new`, from a cell's size on screen (`cell_px`, a metre's) rather
    /// than the view (the units' pens), the angle rounded to a step.
    pub fn px(p: Vec2, cell_px: f32, angle: f32) -> Raster {
        let g = if cell_px >= 1.0 { 1.0 } else { (1.0 / cell_px).ceil() };
        let cell = g * cell_px;
        let (fx, fy) = px_origin();
        let ox = (p.x - fx).round() + fx;
        let oy = (p.y - fy).round() + fy;
        let step = std::f32::consts::TAU / TURN_STEPS as f32;
        let a = (angle / step).round() * step;
        Raster { puts: Vec::with_capacity(256), rank: Vec::with_capacity(256), layer: 0, ox, oy, cell, g, cos: a.cos(), sin: a.sin(), clip: NO_CLIP, clip_flush: false }
    }

    /// Blocks off the screen dropped as they are laid and not sent (the performance critic, 21
    /// Dec: a storage ship half off the screen sent all its blocks). Only for a picture laid out
    /// afresh every frame at its place on this frame's screen: on every raster, pictures laid
    /// out once and moved or reused as the view scrolled kept the blocks that had been off the
    /// screen missing, and flocks and couriers vanished while scrolling (Benjamin, 21 Dec,
    /// recorded).
    pub fn clipped(mut self) -> Raster {
        self.clip = clip_box(self.ox, self.oy, self.cell);
        self.clip_flush = true;
        self
    }

    /// The block whose lower-left corner is (u, w) in the machine's frame
    /// (metres from its middle), in colour `c` (linear, for the mesh).
    /// How many metres a drawn cell is (1 close in; a pixel's worth of whole metres zoomed out).
    pub fn grid(&self) -> f32 {
        self.g
    }

    pub fn put(&mut self, u: f32, w: f32, c: [f32; 4]) {
        let (cu, cw) = (u + 0.5, w + 0.5);
        let x = cu * self.cos - cw * self.sin;
        let y = cu * self.sin + cw * self.cos;
        self.puts.push(((x / self.g).floor() as i32, (y / self.g).floor() as i32, c));
        self.rank.push((self.layer, 0.0));
    }

    /// From here on, blocks lie over everything laid before, whatever their place.
    pub fn next_layer(&mut self) {
        self.layer += 1;
    }

    /// A block for the exact point (u, w) (metres from the middle, the machine's frame): of the
    /// blocks laid this way in one layer, the cell takes the one whose point is nearest its
    /// middle, whatever the order. A shape sampled densely and moving a little then keeps its
    /// colours cell by cell, where put's later-wins flipped them as the samples slid
    /// (Benjamin, 20 Dec: the Accumulator's legs "flash and shimmer").
    pub fn put_at(&mut self, u: f32, w: f32, c: [f32; 4]) {
        let x = (u * self.cos - w * self.sin) / self.g;
        let y = (u * self.sin + w * self.cos) / self.g;
        let (cx, cy) = (x.floor(), y.floor());
        if cx < self.clip.0 || cx > self.clip.1 || cy < self.clip.2 || cy > self.clip.3 {
            return;
        }
        let (dx, dy) = (x - cx - 0.5, y - cy - 0.5);
        self.puts.push((cx as i32, cy as i32, c));
        self.rank.push((self.layer, dx * dx + dy * dy));
    }

    /// A cell already turned onto the grid (metres from the middle, the
    /// world's axes), folded as `put`'s are zoomed out.
    pub fn put_cell(&mut self, x: i32, y: i32, c: [f32; 4]) {
        self.puts.push(((x as f32 / self.g).floor() as i32, (y as f32 / self.g).floor() as i32, c));
        self.rank.push((self.layer, 0.0));
    }

    /// Fill single-cell holes the turn left (a cell with three or four of
    /// its sides filled), then draw every cell.
    pub fn flush(self, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
        if self.puts.is_empty() {
            return 0;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &(x, y, _) in &self.puts {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        let (w, h) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        // (A machine is never this big; if it were, draw nothing rather than
        // allocate a huge grid.)
        if w * h > 1 << 20 {
            return 0;
        }
        // (Each cell the number of the last block laid on it, 0 for none: 4 bytes a cell, not a
        // colour's 20, over the machine's whole box (the performance pass, 18 Dec: an
        // Accumulator's legs were 1.7 MB of grid a frame).)
        let mut grid: Vec<u32> = vec![0; w * h];
        for (k, &(x, y, _)) in self.puts.iter().enumerate() {
            let i = (y - y0) as usize * w + (x - x0) as usize;
            let cur = grid[i];
            if cur != 0 {
                let (a, b) = (self.rank[cur as usize - 1], self.rank[k]);
                if b.0 < a.0 || (b.0 == a.0 && b.1 > a.1) {
                    continue;
                }
            }
            grid[i] = k as u32 + 1;
        }
        // Single-cell holes the turn left (three or four sides filled).
        let mut add = Vec::new();
        for y in 0..h {
            let row = y * w;
            for x in 0..w {
                if grid[row + x] != 0 {
                    continue;
                }
                let mut n = 0;
                let mut first = 0u32;
                let mut look = |i: usize| {
                    let v = grid[i];
                    if v != 0 {
                        n += 1;
                        if first == 0 {
                            first = v;
                        }
                    }
                };
                if x + 1 < w {
                    look(row + x + 1);
                }
                if x > 0 {
                    look(row + x - 1);
                }
                if y + 1 < h {
                    look(row + w + x);
                }
                if y > 0 {
                    look(row - w + x);
                }
                if n >= 3 {
                    add.push((row + x, first));
                }
            }
        }
        for (i, v) in add {
            grid[i] = v;
        }
        let mut n = 0;
        let (hw, hh) = if self.clip_flush { *SCREEN_HALF.lock().unwrap() } else { (f32::MAX, f32::MAX) };
        for y in 0..h {
            let gy = y0 + y as i32;
            let ay = (self.oy + gy as f32 * self.cell).round_ties_even_px(self.oy);
            let by = (self.oy + (gy + 1) as f32 * self.cell).round_ties_even_px(self.oy);
            if by <= ay || by < -hh || ay > hh {
                continue;
            }
            for x in 0..w {
                let v = grid[y * w + x];
                if v == 0 {
                    continue;
                }
                let c = self.puts[v as usize - 1].2;
                let gx = x0 + x as i32;
                let ax = (self.ox + gx as f32 * self.cell).round_ties_even_px(self.ox);
                let bx = (self.ox + (gx + 1) as f32 * self.cell).round_ties_even_px(self.ox);
                if bx <= ax || bx < -hw || ax > hw {
                    continue;
                }
                pos.extend_from_slice(&[[ax, ay, 0.0], [bx, ay, 0.0], [bx, by, 0.0], [ax, ay, 0.0], [bx, by, 0.0], [ax, by, 0.0]]);
                col.extend_from_slice(&[c; 6]);
                n += 1;
            }
        }
        n
    }
}

static PX_ORIGIN: Mutex<(f32, f32)> = Mutex::new((0.0, 0.0));

/// Where pixel edges sit on screen this frame (the window's half size's
/// fraction): set by the drones' draw each frame.
pub fn set_px_origin(v: &Screen) {
    *PX_ORIGIN.lock().unwrap() = ((v.w * 0.5).fract(), (v.h * 0.5).fract());
    // (A quarter of the screen to spare: a picture laid out while the view scrolls is shown a
    // frame on, a fast scroll a hundred pixels away.)
    *SCREEN_HALF.lock().unwrap() = (v.w * 0.75 + 2.0, v.h * 0.75 + 2.0);
}

/// The margin round the window, in screen pixels, inside which things are still drawn (cull.rs
/// has the rule; here so the ships, shared with the machine viewer, can use it too).
pub const EDGE_PX: f64 = 48.0;

const NO_CLIP: (f32, f32, f32, f32) = (f32::MIN, f32::MAX, f32::MIN, f32::MAX);

/// Half the window (px, with a margin): blocks past it are not sent (the performance critic,
/// 21 Dec: a ship half off the screen sent all its blocks).
static SCREEN_HALF: Mutex<(f32, f32)> = Mutex::new((f32::MAX, f32::MAX));

/// The grid cells (lowest and highest x, then y) that land on the screen, with 2 cells to spare
/// for the hole fill; blocks past them are dropped as they are laid.
fn clip_box(ox: f32, oy: f32, cell: f32) -> (f32, f32, f32, f32) {
    let (hw, hh) = *SCREEN_HALF.lock().unwrap();
    if hw == f32::MAX || cell <= 0.0 {
        return (f32::MIN, f32::MAX, f32::MIN, f32::MAX);
    }
    ((-hw - ox) / cell - 3.0, (hw - ox) / cell + 3.0, (-hh - oy) / cell - 3.0, (hh - oy) / cell + 3.0)
}

fn px_origin() -> (f32, f32) {
    *PX_ORIGIN.lock().unwrap()
}

/// Rounding a cell's edge onto the pixel grid that `origin` (already on it)
/// sits on.
trait PxRound {
    fn round_ties_even_px(self, origin: f32) -> f32;
}
impl PxRound for f32 {
    fn round_ties_even_px(self, origin: f32) -> f32 {
        let f = origin - origin.floor();
        (self - f).round() + f
    }
}

/// sRGB 0-1 to the mesh's linear colour.
pub fn lin(c: [f32; 3]) -> [f32; 4] {
    let k = Color::srgb(c[0], c[1], c[2]).to_linear();
    [k.red, k.green, k.blue, 1.0]
}

/// A block's own grime, 0-1.
pub fn grime(id: u64, u: i32, w: i32) -> f32 {
    dft_sim::noise::unit(dft_sim::noise::hash(id, u as i64, w as i64, 0x6A1E)) as f32
}

// ---- Cutters ----------------------------------------------------------

/// A cutter's body plan (front to +u, 4-5 cells long and 3-4 high, each
/// CUTTER_CELL_M). Identity
/// organs, in every variant: open jaws at the front (two pale teeth with the
/// mouth between, where it bites the face), one eye in the swarm's colour,
/// the cargo cell behind it that shows what it carries, a vane at the tail.
/// Free organs, in whole blocks by the seed: longer jaws, a hump or a fin on
/// top, a keel below, a forked tail, the eye forward or up, light plates.
fn cutter_design(seed: u64, p: &Params) -> Design {
    let r = |s: u64| unit(seed, s);
    let mut d = Design::default();
    let hull = |k: u64| if unit(seed, 100 + k) < p.get("cutter.light_plate_p") { B::M(Metal::Light) } else { B::M(Metal::Armour) };
    // The body: two over two, the cargo and the eye between.
    d.put(1, 2, hull(0));
    d.put(2, 2, hull(1));
    d.put(1, 0, hull(2));
    d.put(2, 0, hull(3));
    d.put(1, 1, B::Cargo);
    let eye_up = r(1) < p.get("cutter.eye_up_p");
    if eye_up {
        d.put(2, 1, hull(4));
        d.put(2, 2, B::Lamp);
    } else {
        d.put(2, 1, B::Lamp);
    }
    // The jaws: teeth top and bottom, the mouth open between.
    let long = r(2) < p.get("cutter.long_jaw_p");
    d.put(3, 2, B::M(Metal::Bone));
    d.put(3, 0, B::M(Metal::Bone));
    if long {
        d.put(4, 2, B::M(Metal::Bone));
        d.put(4, 0, B::M(Metal::Bone));
    }
    // The tail: one vane, or forked.
    if r(3) < p.get("cutter.forked_tail_p") {
        d.put(0, 2, B::M(Metal::Strut));
        d.put(0, 0, B::M(Metal::Strut));
    } else {
        d.put(0, 1, B::M(Metal::Strut));
    }
    // A hump or fin on top, a keel below.
    if r(4) < p.get("cutter.hump_p") {
        d.put(if r(5) < 0.5 { 1 } else { 2 }, 3, if r(6) < 0.5 { B::M(Metal::Strut) } else { hull(5) });
    }
    if r(7) < p.get("cutter.keel_p") {
        d.put(1, -1, B::M(Metal::Dark));
    }
    d.finish();
    d
}

/// A cutter design baked at each turn step: (cell x, cell y, block), cells
/// in metres from its middle, upright.
pub struct Baked {
    pub steps: Vec<Vec<(i8, i8, B)>>,
}

fn bake(d: &Design) -> Baked {
    let mut steps = Vec::new();
    for s in 0..TURN_STEPS {
        let a = s as f32 * std::f32::consts::TAU / TURN_STEPS as f32;
        let (sn, cs) = a.sin_cos();
        let mut m: HashMap<(i32, i32), B> = HashMap::new();
        // (Metal first, then the organs over it: two cells landing on one
        // never lose an eye or the cargo cell; an organ landing on another
        // takes the nearest free cell beside it.)
        let organ = |b: B| !matches!(b, B::M(_));
        for pass in 0..2 {
            for &(u, w, b) in &d.cells {
                if organ(b) != (pass == 1) {
                    continue;
                }
                let (cu, cw) = (u as f32 + 0.5 - d.mid.0, w as f32 + 0.5 - d.mid.1);
                let (x, y) = (cu * cs - cw * sn, cu * sn + cw * cs);
                let k = (x.floor() as i32, y.floor() as i32);
                let k = if pass == 1 && m.get(&k).is_some_and(|&o| organ(o)) {
                    // The free side nearest where it would have been.
                    let mut opts: Vec<((i32, i32), f32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|&(dx, dy)| ((k.0 + dx, k.1 + dy), ((k.0 + dx) as f32 + 0.5 - x).powi(2) + ((k.1 + dy) as f32 + 0.5 - y).powi(2))).filter(|(c, _)| !m.get(c).is_some_and(|&o| organ(o))).collect();
                    opts.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                    opts.first().map(|o| o.0).unwrap_or(k)
                } else {
                    k
                };
                m.insert(k, b);
            }
        }
        weld(&mut m, B::M(Metal::Armour));
        let mut v: Vec<(i8, i8, B)> = m.into_iter().map(|((x, y), b)| (x as i8, y as i8, b)).collect();
        v.sort_unstable_by_key(|c| (c.1, c.0));
        steps.push(v);
    }
    Baked { steps }
}

/// A cutter's cell (m; data/machines.toml `cutter.cell_m`, 0.25). Benjamin, 13 Dec 2026: "I think you can maintain the
/// complexity of them if you draw them on a different scale than the
/// blocks. I think this would be the only unit type we violate the art rule
/// for given how many we need to have and how small I meant for them to be
/// in the first place." A design 4-5 cells long is 1-1.25 m.
pub fn cutter_cell_m() -> f32 {
    params().get("cutter.cell_m") as f32
}

static CUTTERS: LazyLock<Mutex<HashMap<(u64, u64), Arc<Vec<Baked>>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The body's cutter designs, baked (made once per body seed and numbers).
pub fn cutters(seed: u64) -> Arc<Vec<Baked>> {
    let p = params();
    let mut m = CUTTERS.lock().unwrap();
    m.entry((seed, p.generation)).or_insert_with(|| Arc::new(cutter_designs(seed).iter().map(bake).collect())).clone()
}

/// The designs themselves (for tests and the viewer).
pub fn cutter_designs(seed: u64) -> Vec<Design> {
    let p = params();
    let n = p.get("cutter.variants").max(1.0) as usize;
    (0..n).map(|k| cutter_design(dft_sim::noise::hash(seed, k as i64, 0, 0xC077), &p)).collect()
}

/// A cutter design baked at each turn (for the viewer).
#[allow(dead_code)]
pub fn bake_design(d: &Design) -> Baked {
    bake(d)
}

/// One cutter: middle at `p` on screen, facing `dir` (its flight), state
/// (0 waiting, 1 out, 2 home), its eye at strength `lamp` in colour `lc`,
/// its cargo cell `cargo` (sRGB) when carrying.
#[allow(clippy::too_many_arguments)]
pub fn draw_cutter(designs: &[Baked], v: &Screen, p: Vec2, id: u64, dir: (f32, f32), state: u8, lc: [f32; 3], lamp: f32, cargo: Option<[f32; 3]>, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let k = (dft_sim::noise::hash(id, 0, 0, 0xC0_77) % designs.len() as u64) as usize;
    let a = dir.1.atan2(dir.0);
    let step = ((a / (std::f32::consts::TAU / TURN_STEPS as f32)).round() as i32).rem_euclid(TURN_STEPS) as usize;
    let cells = &designs[k].steps[step];
    // A cutter's cells are CUTTER_CELL_M, finer than the ground's metre
    // (Benjamin's exception, 13 Dec): never under a pixel, folded several to
    // a block zoomed out, edges on the pixel grid all the same.
    let cell_px = cutter_cell_m() / v.mpp as f32;
    let g = if cell_px >= 1.0 { 1.0 } else { (1.0 / cell_px).ceil() };
    let cell = g * cell_px;
    let (fx, fy) = ((v.w * 0.5).fract(), (v.h * 0.5).fract());
    let ox = (p.x - fx).round() + fx;
    let oy = (p.y - fy).round() + fy;
    let lamp_c = if state == 0 { lin([lc[0] * 0.35, lc[1] * 0.35, lc[2] * 0.35]) } else { lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]) };
    let cargo_c = lin(cargo.unwrap_or(Metal::Dark.rgb(0.2)));
    let mut last = (i32::MIN, i32::MIN);
    for &(x, y, b) in cells {
        // (Zoomed out, several cells fold into one block.)
        let (gx, gy) = ((x as f32 / g).floor() as i32, (y as f32 / g).floor() as i32);
        if (gx, gy) == last {
            continue;
        }
        last = (gx, gy);
        let c = match b {
            B::M(m) => lin(m.rgb(grime(id, x as i32, y as i32))),
            B::Lamp | B::Eye => lamp_c,
            B::Cargo => cargo_c,
            _ => lin(Metal::Armour.rgb(0.5)),
        };
        let ax = (ox + gx as f32 * cell).round_ties_even_px(ox);
        let bx = (ox + (gx + 1) as f32 * cell).round_ties_even_px(ox);
        let ay = (oy + gy as f32 * cell).round_ties_even_px(oy);
        let by = (oy + (gy + 1) as f32 * cell).round_ties_even_px(oy);
        if bx <= ax || by <= ay {
            continue;
        }
        pos.extend_from_slice(&[[ax, ay, 0.0], [bx, ay, 0.0], [bx, by, 0.0], [ax, ay, 0.0], [bx, by, 0.0], [ax, by, 0.0]]);
        col.extend_from_slice(&[c; 6]);
    }
}

// ---- Haulers ----------------------------------------------------------

/// A hauler's hold in cells: what it carries at the swarm's compression
/// (storage::KG_PER_HOLD_CELL a cell, as the storage ships hold it; accuracy
/// critic, 13 Dec: one drawn cell for what one cell holds).
pub fn hauler_hold_cells(capacity_kg: f64) -> usize {
    (capacity_kg / KG_PER_HOLD_CELL).ceil().max(1.0) as usize
}

/// A hauler's body plan (front to +u). Identity organs, in every variant:
/// the hold you can see into, `hold_n` cells filling bottom row first,
/// behind a carapace rim of overlapping plates; a head at the front with a
/// cluster of eyes and a horn; a segmented tail tapering behind; thrust
/// vents under the belly with a sagging cable between; six tentacle sockets
/// (the two in the middle the long feeding arms); two telltale lamps. Free
/// organs by the seed, in whole blocks: the hold's proportions, the rim's
/// plate pattern, spine processes along the back, the head's size and eye
/// count, the tail's length, a second horn.
fn hauler_design_v1(seed: u64, hold_n: usize, p: &Params) -> Design {
    let r = |s: u64| unit(seed, s);
    let ri = |s: u64, lo: i32, hi: i32| lo + (r(s) * (hi - lo + 1) as f64).floor().min((hi - lo) as f64) as i32;
    let mut d = Design::default();
    // The hold: rows of hw cells, as many rows as it takes.
    let hw = ri(1, p.geti("hauler.hold_w_min"), p.geti("hauler.hold_w_max")).max(((hold_n as f64).sqrt() * 1.1).round() as i32);
    let hh = ((hold_n as i32 + hw - 1) / hw).max(3);
    let (hx0, hy0) = (0, 1);
    let mut k = 0usize;
    for y in 0..hh {
        for x in 0..hw {
            let (u, w) = (hx0 + x, hy0 + y);
            if k < hold_n {
                d.put(u, w, B::Hold);
                d.hold.push((u, w));
                k += 1;
            } else {
                // (The top row's spare places are its cage.)
                d.put(u, w, B::M(Metal::Strut));
            }
        }
    }
    // The rim: plates round the hold, light on the top edge in runs that
    // overlap (a light block, then two armour, staggered by the seed), a dark
    // seam now and then.
    let stagger = ri(2, 0, 2);
    let seam = ri(3, 4, 7);
    // (A step lighter than a cutter's hull, so a hauler reads apart from the
    // cutters round it.)
    for x in -1..=hw {
        let top = if (x + stagger).rem_euclid(3) == 0 { Metal::Light } else { Metal::Strut };
        d.put(hx0 + x, hy0 + hh, B::M(top));
        d.put(hx0 + x, hy0 - 1, B::M(if (x + stagger).rem_euclid(seam) == 0 { Metal::Dark } else { Metal::Strut }));
    }
    for y in 0..hh {
        let side = if (y + stagger).rem_euclid(3) == 1 { Metal::Light } else { Metal::Strut };
        d.put(hx0 - 1, hy0 + y, B::M(side));
        d.put(hx0 + hw, hy0 + y, B::M(side));
    }
    // Spine processes along the back: pale stubs every two or three.
    let every = ri(4, p.geti("hauler.spine_every_min"), p.geti("hauler.spine_every_max")).max(1);
    let tall = r(5) < p.get("hauler.tall_spine_p");
    for x in (0..hw).step_by(every as usize) {
        d.put(hx0 + x, hy0 + hh + 1, B::M(Metal::Bone));
        if tall && x % (2 * every) == 0 {
            d.put(hx0 + x, hy0 + hh + 2, B::M(Metal::Bone));
        }
    }
    // The head, in front: a rounded block, eyes clustered at its front.
    let hd = ri(6, p.geti("hauler.head_min"), p.geti("hauler.head_max")).max(2);
    let head_h = (hh + 1).min(hh + 2);
    let fx = hx0 + hw + 1;
    for x in 0..hd {
        let cut = if x == hd - 1 { 1 } else { 0 };
        for y in cut..(head_h - cut) {
            d.put(fx + x, hy0 - 1 + y + if x == hd - 1 { 0 } else { 0 }, B::M(if y == head_h - 1 - cut { Metal::Light } else { Metal::Armour }));
        }
    }
    let eyes = ri(7, p.geti("hauler.eyes_min"), p.geti("hauler.eyes_max")).clamp(1, 4);
    let ey = hy0 - 1 + head_h / 2;
    let spots = [(fx + hd - 1, ey), (fx + hd - 2, ey + 1), (fx + hd - 1, ey - 1), (fx + hd - 2, ey - 1)];
    for &(u, w) in spots.iter().take(eyes as usize) {
        d.put(u, w, B::Eye);
    }
    // A horn up and forward off the head, stepped (never diagonal).
    let hu = fx + hd - 2;
    let top = hy0 - 1 + head_h;
    d.put(hu, top, B::M(Metal::Bone));
    d.put(hu + 1, top, B::M(Metal::Bone));
    d.put(hu + 1, top + 1, B::M(Metal::Bone));
    if r(8) < p.get("hauler.second_horn_p") {
        d.put(hu - 1, top, B::M(Metal::Bone));
        d.put(hu - 1, top + 1, B::M(Metal::Bone));
    }
    // The tail, behind: two to four segments, each two blocks long and
    // shorter than the last (never under two high), drooping a block at a
    // time, a dark vertebra between each, a pale spike at the end.
    let segs = ri(9, p.geti("hauler.tail_min"), p.geti("hauler.tail_max")).max(0);
    let mut x = hx0 - 2;
    let mut sh = hh;
    let mut mid = hy0 + hh / 2;
    for s in 0..segs {
        let lo = mid - sh / 2;
        for dx in 0..2 {
            for w in lo..lo + sh {
                d.put(x - dx, w, B::M(if s % 2 == 0 { Metal::Armour } else { Metal::Strut }));
            }
        }
        x -= 2;
        // The joint: a dark vertebra, a block shorter than the segment.
        for w in (mid - (sh - 1) / 2)..=(mid + (sh - 2).max(0) / 2) {
            d.put(x, w, B::M(Metal::Dark));
        }
        x -= 1;
        sh = (sh - 1).max(2);
        if s % 2 == 0 {
            mid -= 1;
        }
    }
    d.put(x, mid, B::M(Metal::Bone));
    d.put(x + 1, mid, B::M(Metal::Bone));
    // The belly: two vents, a cable sagging between them, the sockets.
    let (v0, v1) = (hx0 + 1, hx0 + hw - 2);
    d.put(v0, hy0 - 2, B::Vent);
    d.put(v1, hy0 - 2, B::Vent);
    for u in (v0 + 1)..v1 {
        let sag = if u > v0 + 1 && u < v1 - 1 { 1 } else { 0 };
        d.put(u, hy0 - 2 - sag, B::M(Metal::Sinew));
        if sag == 1 {
            d.put(u, hy0 - 2, B::M(Metal::Sinew));
        }
    }
    // Lamps: one at each end of the back.
    d.put(hx0 - 1, hy0 + hh, B::Lamp);
    d.put(hx0 + hw, hy0 + hh, B::Lamp);
    // Six sockets spread under the belly, the middle two long.
    let cols: Vec<i32> = (0..6).map(|i| hx0 + (i * (hw - 1) + 2) / 5).collect();
    for (i, &c) in cols.iter().enumerate() {
        d.sockets.push((c, hy0 - 3, i == 2 || i == 3));
    }
    // (One piece: join anything the plan left loose.)
    let mut m: HashMap<(i32, i32), B> = d.cells.iter().map(|&(u, w, b)| ((u, w), b)).collect();
    weld(&mut m, B::M(Metal::Armour));
    d.cells = m.into_iter().map(|((u, w), b)| (u, w, b)).collect();
    d.cells.sort_unstable_by_key(|c| (c.1, c.0));
    d.finish();
    let _ = d.has(0, 0);
    d
}

/// A hauler's design in the style `hauler.style` asks for, baked at every
/// turn: 0 the 13 Dec design as it was; 1 the same with the storage ships'
/// light and dark (a near-black shell lit along its top, its lower edges in
/// shadow, so the hold leads; art and cinematic critics, 15 Dec); 2 the
/// redesign (`hauler_design_e`).
#[allow(dead_code)]
fn hauler_design(seed: u64, hold_n: usize, p: &Params) -> Design {
    hauler_design_t(seed, &[hold_n; 5], [0; HAULER_LEVER_N], p)
}

/// A hauler's design at lever tiers `tiers` (cargo, flight speed, agility),
/// `holds` its hold cells at each cargo tier. (Styles 0-2 just take the
/// tier's hold.)
fn hauler_design_t(seed: u64, holds: &[usize], tiers: HaulerTiers, p: &Params) -> Design {
    let style = p.geti("hauler.style");
    if style >= 3 {
        return hauler_design_vox(seed, holds, tiers, p);
    }
    let hold_n = holds.get(tiers[0] as usize).or(holds.first()).copied().unwrap_or(1);
    let mut d = match style {
        2 => hauler_design_e(seed, hold_n, p),
        _ => hauler_design_v1(seed, hold_n, p),
    };
    if style == 1 {
        for c in &mut d.cells {
            c.2 = match c.2 {
                B::M(Metal::Light) => B::M(Metal::Armour),
                B::M(Metal::Strut) | B::M(Metal::Armour) => B::M(Metal::Sinew),
                b => b,
            };
        }
    }
    // (The redesign a step lighter than the storage ships: out in the open
    // against black space, with no haze since 15 Dec, a near-black shell
    // vanished; in the game, filmed.)
    match style {
        1 => lit_from_above(&mut d, Metal::Armour, Metal::Dark),
        2.. => lit_from_above(&mut d, Metal::Light, Metal::Sinew),
        _ => {}
    }
    d.turns = bake_hauler(&d);
    d
}

/// The storage ships' light: in each column the topmost shell block lit
/// (Armour), the lowest in shadow (Dark). Bone, organs and the hold kept.
fn lit_from_above(d: &mut Design, lit: Metal, shadow: Metal) {
    let shell = |b: B| matches!(b, B::M(Metal::Sinew) | B::M(Metal::Armour) | B::M(Metal::Strut) | B::M(Metal::Dark) | B::M(Metal::Light));
    let mut top: HashMap<i32, i32> = HashMap::new();
    let mut bot: HashMap<i32, i32> = HashMap::new();
    for &(u, w, b) in &d.cells {
        if shell(b) {
            let t = top.entry(u).or_insert(w);
            *t = (*t).max(w);
            let o = bot.entry(u).or_insert(w);
            *o = (*o).min(w);
        }
    }
    for c in &mut d.cells {
        if !shell(c.2) {
            continue;
        }
        if top.get(&c.0) == Some(&c.1) {
            c.2 = B::M(lit);
        } else if bot.get(&c.0) == Some(&c.1) && top.get(&c.0) != Some(&c.1) {
            c.2 = B::M(shadow);
        }
    }
}

/// A hauler's body at every turn step and both facings, welded into one
/// piece each (the cutters' way, `bake`), each cell knowing the design cell
/// it came from.
fn bake_hauler(d: &Design) -> Vec<Vec<(i32, i32, B, i32, i32)>> {
    let mut out = Vec::new();
    for right in [true, false] {
        for s in 0..TURN_STEPS {
            let a = s as f32 * std::f32::consts::TAU / TURN_STEPS as f32;
            let (sn, cs) = a.sin_cos();
            let mut m: HashMap<(i32, i32), (B, i32, i32)> = HashMap::new();
            let organ = |b: B| !matches!(b, B::M(_));
            for pass in 0..2 {
                for &(u, w, b) in &d.cells {
                    if organ(b) != (pass == 1) {
                        continue;
                    }
                    let fu = if right { u as f32 - d.mid.0 } else { d.mid.0 - u as f32 - 1.0 };
                    let (cu, cw) = (fu + 0.5, w as f32 - d.mid.1 + 0.5);
                    let (x, y) = (cu * cs - cw * sn, cu * sn + cw * cs);
                    let k = (x.floor() as i32, y.floor() as i32);
                    let k = if pass == 1 && m.get(&k).is_some_and(|o| organ(o.0)) {
                        let mut opts: Vec<((i32, i32), f32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|&(dx, dy)| ((k.0 + dx, k.1 + dy), ((k.0 + dx) as f32 + 0.5 - x).powi(2) + ((k.1 + dy) as f32 + 0.5 - y).powi(2))).filter(|(c, _)| !m.get(c).is_some_and(|o| organ(o.0))).collect();
                        opts.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                        opts.first().map(|o| o.0).unwrap_or(k)
                    } else {
                        k
                    };
                    m.insert(k, (b, u, w));
                }
            }
            // (Welded: what the turn left loose joined to the rest.)
            let mut shape: HashMap<(i32, i32), B> = m.iter().map(|(k, v)| (*k, v.0)).collect();
            weld(&mut shape, B::M(Metal::Sinew));
            let mut v: Vec<(i32, i32, B, i32, i32)> = shape.into_iter().map(|(k, b)| {
                let (su, sw) = m.get(&k).map_or((i32::MIN, i32::MIN), |o| (o.1, o.2));
                (k.0, k.1, b, su, sw)
            }).collect();
            v.sort_unstable_by_key(|c| (c.1, c.0));
            out.push(v);
        }
    }
    out
}

/// The hauler redesigned (style 2; the art critic's "Option E", 15 Dec):
/// the same grain and about the same size (`hauler.scale` grows every organ
/// but the hold), the storage ships' light and dark, fewer and bigger
/// organs. Front to +u. The hold: its cells in bays of `hauler.bay_min` to
/// `bay_max` columns with a pale rib between (ribs beside the ore, never on
/// it: the accuracy critic), the ribs rising through the back as spine
/// processes; a near-black shell round it. A heavy head with a jaw line and
/// one 2 x 2 eye cluster in a dark socket, a stepped horn. A tail of
/// vertebrae, each segment shorter than the last, a narrower dark joint
/// between, a pale process on each. Two vents and a sagging cable under the
/// belly; four sockets (the middle two the long feeding arms); one lamp.
fn hauler_design_e(seed: u64, hold_n: usize, p: &Params) -> Design {
    let r = |s: u64| unit(seed, s);
    let ri = |s: u64, lo: i32, hi: i32| lo + (r(s) * (hi - lo + 1) as f64).floor().min((hi - lo).max(0) as f64) as i32;
    let sc = p.get("hauler.scale").clamp(0.6, 2.0);
    let scale = |n: i32| ((n as f64) * sc).round().max(1.0) as i32;
    let mut d = Design::default();
    let hw = ri(1, p.geti("hauler.hold_w_min"), p.geti("hauler.hold_w_max")).max(((hold_n as f64).sqrt() * 1.1).round() as i32);
    let hh = ((hold_n as i32 + hw - 1) / hw).max(3);
    let bay = ri(2, p.geti("hauler.bay_min"), p.geti("hauler.bay_max")).max(2);
    // Hold column x at u: a rib after every `bay` columns.
    let col = |x: i32| x + x / bay;
    let width = col(hw - 1) + 1;
    let ribs: Vec<i32> = (1..hw).filter(|x| x % bay == 0).map(|x| col(x) - 1).collect();
    let y0 = 1;
    let mut k = 0usize;
    for y in 0..hh {
        for x in 0..hw {
            let (u, w) = (col(x), y0 + y);
            if k < hold_n {
                d.put(u, w, B::Hold);
                d.hold.push((u, w));
                k += 1;
            } else {
                d.put(u, w, B::M(Metal::Dark));
            }
        }
    }
    for &u in &ribs {
        for w in y0..y0 + hh {
            d.put(u, w, B::M(Metal::Bone));
        }
        // (Up through the back as a spine process.)
        d.put(u, y0 + hh, B::M(Metal::Bone));
        d.put(u, y0 + hh + 1, B::M(Metal::Bone));
    }
    // The shell: a block all round, a second under the belly.
    for u in -1..=width {
        if !d.has(u, y0 + hh) {
            d.put(u, y0 + hh, B::M(Metal::Armour));
        }
        d.put(u, y0 - 1, B::M(Metal::Armour));
    }
    for u in 0..width {
        d.put(u, y0 - 2, B::M(Metal::Armour));
    }
    for w in y0..y0 + hh {
        d.put(-1, w, B::M(Metal::Armour));
        d.put(width, w, B::M(Metal::Armour));
    }
    // The head: heavy, its front rounded, a jaw line, the eyes in a socket.
    let hd = scale(ri(6, 4, 5));
    let (fx, hb, ht) = (width + 1, y0 - 2, y0 + hh + 1);
    for x in 0..hd {
        let front = x >= hd - 2;
        let cut = if x == hd - 1 { 2 } else if x == hd - 2 { 1 } else { 0 };
        for w in (hb + cut)..=(ht - cut) {
            let _ = front;
            d.put(fx + x, w, B::M(Metal::Armour));
        }
    }
    // (The jaw: a dark line along its lower third, open at the tip.)
    let jaw = hb + ((ht - hb) / 3).max(1);
    for x in 0..hd - 1 {
        d.put(fx + x, jaw, B::M(Metal::Dark));
    }
    // (Eyes: 2 x 2 in a dark socket, high and forward.)
    let (ex, ey) = (fx + hd - 3, ht - 3);
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (2, -1), (-1, 0), (2, 0), (-1, 1), (2, 1), (-1, 2), (0, 2), (1, 2), (2, 2)] {
        if d.has(ex + dx, ey + dy) {
            d.put(ex + dx, ey + dy, B::M(Metal::Dark));
        }
    }
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        d.put(ex + dx, ey + dy, B::Eye);
    }
    // (A horn, stepped up and forward off the brow.)
    let hu = fx + hd / 2;
    d.put(hu, ht + 1, B::M(Metal::Bone));
    d.put(hu + 1, ht + 1, B::M(Metal::Bone));
    d.put(hu + 1, ht + 2, B::M(Metal::Bone));
    // The tail: vertebrae.
    let segs = scale(ri(9, 2, 3)).clamp(1, 6);
    let seg_len = scale(2);
    let mut x = -2;
    let mut sh = (hh + 1).max(3);
    let mut mid = y0 + hh / 2;
    for s in 0..segs {
        let lo = mid - sh / 2;
        for dx in 0..seg_len {
            for w in lo..lo + sh {
                d.put(x - dx, w, B::M(Metal::Armour));
            }
        }
        // (A pale process on top of each.)
        d.put(x - seg_len / 2, lo + sh, B::M(Metal::Bone));
        x -= seg_len;
        // (The joint: dark, two blocks shorter than the segment.)
        let jh = (sh - 2).max(1);
        for w in (mid - jh / 2)..(mid - jh / 2 + jh) {
            d.put(x, w, B::M(Metal::Dark));
        }
        x -= 1;
        sh = (sh - 2).max(2);
        if s % 2 == 0 {
            mid -= 1;
        }
    }
    d.put(x, mid, B::M(Metal::Bone));
    d.put(x - 1, mid, B::M(Metal::Bone));
    // The belly: two vents, a cable sagging between.
    let (v0, v1) = (1, width - 2);
    d.put(v0, y0 - 3, B::Vent);
    d.put(v1, y0 - 3, B::Vent);
    for u in (v0 + 1)..v1 {
        let sag = if u > v0 + 1 && u < v1 - 1 { 1 } else { 0 };
        d.put(u, y0 - 3 - sag, B::M(Metal::Armour));
        if sag == 1 {
            d.put(u, y0 - 3, B::M(Metal::Armour));
        }
    }
    // One lamp, at the front of the back.
    d.put(width, y0 + hh, B::Lamp);
    // Four sockets under the belly, the middle two long.
    let cols: Vec<i32> = (0..4).map(|i| (i * (width - 1) + 1) / 3).collect();
    for (i, &c) in cols.iter().enumerate() {
        d.sockets.push((c, y0 - 3, i == 1 || i == 2));
    }
    let mut m: HashMap<(i32, i32), B> = d.cells.iter().map(|&(u, w, b)| ((u, w), b)).collect();
    weld(&mut m, B::M(Metal::Armour));
    d.cells = m.into_iter().map(|((u, w), b)| (u, w, b)).collect();
    d.cells.sort_unstable_by_key(|c| (c.1, c.0));
    d.finish();
    d
}

// ---- Block models (voxels): face-on machines ---------------------------
//
// Benjamin, 15 Dec 2026: "let's make them "face-on" because most of our
// creations will be from the front. I'd like to add some rotational
// generation as well so the sprites can turn a bit and face up to 45 degress
// away from the camera"; "so we're baking the 3d objects like Donkey Kong
// Country, right?" A machine is generated as a model of 1 m blocks and
// photographed once onto the world's grid at a few turns (yaw) and tilts;
// in play only the photograph for its angle is drawn.

/// A machine as a model of 1 m blocks: x across (right +), y up, z toward
/// the viewer (its front +z).
#[derive(Clone, Debug, Default)]
pub struct Vox {
    pub cells: HashMap<(i32, i32, i32), B>,
    /// Hold cells in fill order (bottom row first); their front faces show.
    pub hold: Vec<(i32, i32, i32)>,
    /// Arm sockets: (x, y, z, long).
    pub sockets: Vec<(i32, i32, i32, bool)>,
    /// The point its pictures are lined up on (x, y): the same at every
    /// tier, so a refit's new parts land where its old ones were.
    pub anchor: (i32, i32),
}

impl Vox {
    pub fn put(&mut self, x: i32, y: i32, z: i32, b: B) {
        self.cells.insert((x, y, z), b);
    }
    pub fn fill(&mut self, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32, b: B) {
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    self.put(x, y, z, b);
                }
            }
        }
    }
    pub fn has(&self, x: i32, y: i32, z: i32) -> bool {
        self.cells.contains_key(&(x, y, z))
    }
}

/// A face-on hauler as a block model (15 Dec, after the design critics):
/// the hold the biggest, brightest thing on its front (its cells, one per
/// 150 t as today, in bays with pale ribs standing proud between them,
/// beside the ore, never over it); a smaller head above it, its 2 x 2 eyes
/// flush in a dark ring under a brow, horns off its top; flanks with their
/// own organs (ribs, a pod with a vent) that show when it turns; plates
/// with dark seams; spine processes along its back; vents, a sagging cable
/// and four arm sockets under it; one lamp. No tail (Benjamin, 15 Dec).
pub use dft_sim::swarm::{HaulerTiers, HAULER_LEVER_N};

pub fn hauler_vox(seed: u64, holds: &[usize], tiers: HaulerTiers, p: &Params) -> Vox {
    let r = |s: u64| unit(seed, s);
    let ri = |s: u64, lo: i32, hi: i32| lo + (r(s) * (hi - lo + 1) as f64).floor().min((hi - lo).max(0) as f64) as i32;
    let mut v = Vox::default();
    // (The body is laid out for the tier-0 hold, the same at every tier;
    // more hold comes as pods welded on: the art critic, 15 Dec, "a new tier
    // only adds cells ... and never moves the head, eyes or old hold cells".)
    let hold_n = holds.first().copied().unwrap_or(1).max(1);
    let hw = ri(1, p.geti("hauler.hold_w_min"), p.geti("hauler.hold_w_max")).max(((hold_n as f64).sqrt() * 1.1).round() as i32);
    let hh = ((hold_n as i32 + hw - 1) / hw).max(3);
    let bay = ri(2, p.geti("hauler.bay_min"), p.geti("hauler.bay_max")).max(2);
    let col = |x: i32| x + x / bay;
    let win = col(hw - 1) + 1;
    let flank = ri(3, 2, 3);
    let depth = ri(4, 7, 9);
    let zf = depth - 1;
    // Across: flank, frame, window, frame, flank.
    let x0 = flank + 1;
    let width = win + 2 * flank + 2;
    let (by0, by1) = (2, 2 + hh + 1);
    // The body: a box, its back corners cut.
    v.fill(0, width - 1, by0, by1, 0, zf, B::M(Metal::Armour));
    for y in by0..=by1 {
        v.cells.remove(&(0, y, 0));
        v.cells.remove(&(width - 1, y, 0));
    }
    // Plates on the front frame and flanks: a dark seam every third row.
    // (Fewer parts, the lever every unit has: fewer, larger plates, so the
    // seams go a row a tier, from the top.)
    let seams: Vec<i32> = (by0 + 1..by1).filter(|y| (y - by0) % 3 == 0).collect();
    let keep = seams.len().saturating_sub(tiers[4] as usize);
    for &y in seams.iter().take(keep) {
        for x in 0..flank {
            v.put(x, y, zf, B::M(Metal::Dark));
            v.put(width - 1 - x, y, zf, B::M(Metal::Dark));
        }
        for z in 1..zf {
            v.put(0, y, z, B::M(Metal::Dark));
            v.put(width - 1, y, z, B::M(Metal::Dark));
        }
    }
    // The hold: its cells on the front face, a dark inside behind them.
    let mut k = 0usize;
    for row in 0..hh {
        for c in 0..hw {
            let (x, y) = (x0 + col(c), by0 + 1 + row);
            v.fill(x, x, y, y, zf - 2, zf - 1, B::M(Metal::Dark));
            if k < hold_n {
                v.put(x, y, zf, B::Hold);
                v.hold.push((x, y, zf));
                k += 1;
            } else {
                v.put(x, y, zf, B::M(Metal::Dark));
            }
        }
    }
    // Ribs between the bays, standing a block proud, rising over the top.
    for c in (bay..hw).step_by(bay as usize) {
        let x = x0 + col(c) - 1;
        for y in by0 + 1..=by1 {
            v.put(x, y, zf, B::M(Metal::Bone));
            v.put(x, y, zf + 1, B::M(Metal::Bone));
        }
    }
    // The flanks: pale ribs down each side, a pod with a vent under it.
    let rib_z: Vec<i32> = (1..zf).filter(|z| z % 3 == 1).collect();
    for &z in &rib_z {
        for y in by0 + 1..by1 {
            v.put(-1, y, z, B::M(Metal::Bone));
            v.put(width, y, z, B::M(Metal::Bone));
        }
    }
    let pod_y = by0 + hh / 2;
    for (px, out) in [(-1, -1), (width, 1)] {
        let pz = zf / 2;
        v.fill(px + out, px + out, pod_y, pod_y + 2, pz - 1, pz + 1, B::M(Metal::Armour));
        v.put(px + out, pod_y - 1, pz, B::Vent);
    }
    // The head: above the hold, smaller than it, standing a block forward.
    let head_w = ri(5, 5, 7).min(win);
    let head_h = ri(6, 4, 5);
    let hx = x0 + (win - head_w) / 2;
    let (hy0, hy1) = (by1 + 1, by1 + head_h);
    let hz0 = (zf - 4).max(1);
    let hzf = zf + 1;
    v.fill(hx, hx + head_w - 1, hy0, hy1, hz0, hzf, B::M(Metal::Armour));
    for &(x, y) in &[(hx, hy1), (hx + head_w - 1, hy1)] {
        v.cells.remove(&(x, y, hzf));
    }
    // The eyes: 2 x 2, flush with the face, in a dark ring.
    let ex = hx + head_w / 2 - 1;
    let ey = hy0 + 1;
    for x in ex - 1..=ex + 2 {
        for y in ey - 1..=ey + 2 {
            if v.has(x, y, hzf) {
                v.put(x, y, hzf, B::M(Metal::Dark));
            }
        }
    }
    for x in ex..=ex + 1 {
        for y in ey..=ey + 1 {
            v.put(x, y, hzf, B::Eye);
        }
    }
    // The brow: a pale ledge across the top of the face.
    for x in hx + 1..hx + head_w - 1 {
        v.put(x, hy1, hzf, B::M(Metal::Strut));
    }
    // Horns: up and out off the head's top corners, stepped.
    for (x, out) in [(hx, -1), (hx + head_w - 1, 1)] {
        v.put(x, hy1 + 1, hzf - 1, B::M(Metal::Bone));
        v.put(x + out, hy1 + 2, hzf - 1, B::M(Metal::Bone));
        if r(7) < 0.5 {
            v.put(x + out, hy1 + 3, hzf - 1, B::M(Metal::Bone));
        }
    }
    // Spine processes along the back, behind the head.
    let every = ri(8, 2, 3);
    for x in (1..width - 1).step_by(every as usize) {
        if x >= hx && x < hx + head_w {
            continue;
        }
        v.put(x, by1 + 1, zf / 2, B::M(Metal::Bone));
        if r(10 + x as u64) < 0.4 {
            v.put(x, by1 + 2, zf / 2, B::M(Metal::Bone));
        }
    }
    // Under: a belly plate, two vents, a sagging cable, four sockets.
    v.fill(x0 - 1, x0 + win, by0 - 1, by0 - 1, 1, zf - 1, B::M(Metal::Sinew));
    let (v0, v1) = (x0, x0 + win - 1);
    v.put(v0, by0 - 2, zf - 2, B::Vent);
    v.put(v1, by0 - 2, zf - 2, B::Vent);
    for x in v0 + 1..v1 {
        let sag = if x > v0 + 1 && x < v1 - 1 { 1 } else { 0 };
        v.put(x, by0 - 2 - sag, zf - 1, B::M(Metal::Sinew));
        if sag == 1 {
            v.put(x, by0 - 2, zf - 1, B::M(Metal::Sinew));
        }
    }
    let sx: Vec<i32> = (0..4).map(|i| x0 + (i * (win - 1) + 1) / 3).collect();
    v.sockets = sx.iter().enumerate().map(|(i, &x)| (x, by0 - 2, if i == 1 || i == 2 { zf } else { zf - 3 }, i == 1 || i == 2)).collect();
    // One lamp, on the head.
    v.put(hx + head_w / 2, hy1, hz0, B::Lamp);
    v.anchor = (x0 + win / 2, by0 + (by1 - by0) / 2);
    // Cargo tiers: a rounded pod each, welded on outside the flanks (left,
    // right, then further out each side), its window showing the cells the
    // tier adds, one per 150 t like the rest; the hold fills the body's
    // window first, then the pods in order.
    let (mut left_x, mut right_x) = (-3, width + 2);
    let mid_y = by0 + (by1 - by0) / 2;
    for k in 1..=(tiers[0] as usize).min(holds.len().saturating_sub(1)) {
        let n = holds[k].saturating_sub(holds[k - 1]).max(1) as i32;
        // (Rounded and about as tall as wide: a vessel, not a bar.)
        let ph = (((n as f64).sqrt() * 1.15).round() as i32).clamp(3, hh + 4);
        let pw = (n + ph - 1) / ph;
        let left = k % 2 == 1;
        // Its window's columns, then a rounded shell a block round it.
        let wx0 = if left { left_x - pw } else { right_x + 1 };
        let wy0 = mid_y - ph / 2;
        let (sx0, sx1, sy0, sy1) = (wx0 - 1, wx0 + pw, wy0 - 1, wy0 + ph);
        for x in sx0..=sx1 {
            for y in sy0..=sy1 {
                let corner = (x == sx0 || x == sx1) && (y == sy0 || y == sy1);
                if !corner {
                    v.fill(x, x, y, y, zf - 3, zf, B::M(Metal::Armour));
                }
            }
        }
        let mut c = 0;
        for row in 0..ph {
            for col in 0..pw {
                if c >= n {
                    break;
                }
                let (x, y) = (wx0 + col, wy0 + row);
                v.put(x, y, zf - 1, B::M(Metal::Dark));
                v.put(x, y, zf, B::Hold);
                v.hold.push((x, y, zf));
                c += 1;
            }
        }
        // (Joined to the body by a neck of shell.)
        let (nx0, nx1) = if left { (sx1, left_x + 2) } else { (right_x - 2, sx0) };
        v.fill(nx0.min(nx1), nx0.max(nx1), mid_y - 1, mid_y, zf - 3, zf - 1, B::M(Metal::Armour));
        if left {
            left_x = sx0 - 1;
        } else {
            right_x = sx1 + 1;
        }
    }
    // Agility tiers: a vent more under it each tier (thrust is acceleration:
    // the accuracy critic), in a fixed order along the belly; and finned side
    // jets low on each side, sinew lobes gaining a pale rib a tier (the art
    // critic: ribs, not length), a jet at each tip.
    // (Thrusters, one upgrade for all its movement: Benjamin, 15 Dec.)
    let ag = (tiers[1] as i32).min(3);
    let slots = [x0 + win / 2, x0 + win / 2 - 3, x0 + win / 2 + 3];
    for &x in slots.iter().take(ag.max(0) as usize) {
        v.put(x, by0 - 2, zf - 2, B::Vent);
    }
    if ag > 0 {
        for (side, out) in [(-1, -1), (width, 1)] {
            for dy in 0..4 {
                for dx in 1..=3 {
                    let round = dx == 3 && (dy == 0 || dy == 3);
                    if !round {
                        v.put(side + out * dx, by0 - 1 + dy, zf - 2, B::M(Metal::Sinew));
                    }
                }
            }
            for k in 0..ag.min(3) {
                v.put(side + out * (1 + k), by0 - 1 + 1 + (k % 2), zf - 1, B::M(Metal::Bone));
            }
            v.put(side + out * 3, by0, zf - 2, B::Vent);
        }
    }
    // Loading and unloading: a long feeding arm more each tier (the arms
    // are what take the cutters' loads in), each from a bone collar under
    // the body: under the flanks first, then at the belly's ends. (A mouth
    // in the frame was tried: under the light from above it read as nothing.)
    let extra = [1, width - 2, x0 - 2, x0 + win + 1];
    for &x in extra.iter().take(tiers[2].min(4) as usize) {
        v.put(x, by0 - 1, zf - 1, B::M(Metal::Bone));
        v.put(x, by0 - 1, zf - 2, B::M(Metal::Bone));
        v.sockets.push((x, by0 - 2, zf - 1, true));
    }
    // Durability: pale armour plates laid over its front frame, from the top
    // down, a quarter more of it each tier.
    let d = tiers[3].min(4) as i32;
    if d > 0 {
        let rows = ((by1 - by0 + 1) * d + 3) / 4;
        for y in (by1 + 1 - rows)..=by1 {
            for x in 0..flank {
                v.put(x, y, zf, B::M(Metal::Light));
                v.put(width - 1 - x, y, zf, B::M(Metal::Light));
            }
        }
    }
    v
}

/// A hauler's hold cells at each cargo tier (0 to 4): its tier-0 hold of
/// `cap0_kg` grown by `per_tier` a tier, one cell per KG_PER_HOLD_CELL.
pub fn hauler_holds(cap0_kg: f64, per_tier: f64) -> [usize; 5] {
    let mut h = [0usize; 5];
    for (t, x) in h.iter_mut().enumerate() {
        *x = hauler_hold_cells(cap0_kg * per_tier.powi(t as i32));
    }
    h
}

/// The turn steps a face-on hauler is drawn at (15 degrees each; 0 face
/// on), and how many.
pub const VOX_TURN_MOST: i32 = 3;
#[allow(dead_code)]
pub const VOX_TURNS: usize = (2 * VOX_TURN_MOST + 1) as usize;

/// A face-on hauler (style 3): its block model's pictures at every turn
/// (`vox_turn`), each turned onto the grid at the sixteen steps upright to
/// the body and welded, its hold whole in every one (the accuracy critic:
/// one cell for every 150 t, at every turn).
fn hauler_design_vox(seed: u64, holds: &[usize], tiers: HaulerTiers, p: &Params) -> Design {
    let v = hauler_vox(seed, holds, tiers, p);
    let mut d = Design::default();
    let pics: Vec<_> = (-VOX_TURN_MOST..=VOX_TURN_MOST).map(|k| vox_turn(&v, k, seed)).collect();
    // The face-on picture as the plain design (its size, its hold's cells
    // in fill order, for the hold's colours).
    let (c0, s0) = &pics[VOX_TURN_MOST as usize];
    let mut hold2: Vec<(i32, i32, i32)> = Vec::new();
    for &(x, y, b, hi, _, _, _) in c0 {
        d.cells.push((x, y, b));
        if hi >= 0 {
            hold2.push((hi, x, y));
        }
    }
    hold2.sort();
    d.hold = hold2.iter().map(|h| (h.1, h.2)).collect();
    d.sockets = s0.iter().map(|s| (s.0 as i32, s.1 as i32, s.3)).collect();
    d.finish();
    for (cells, socks) in &pics {
        d.vparts.push(VParts {
            sockets: socks.iter().map(|s| (s.0 - 0.5, s.1, s.3)).collect(),
            vents: cells.iter().filter(|c| c.2 == B::Vent).map(|c| (c.0 as f32, c.1 as f32)).collect(),
            lamps: cells.iter().filter(|c| c.2 == B::Lamp).map(|c| (c.0 as f32, c.1 as f32)).collect(),
        });
        let coloured: Vec<VCell> = cells.iter().map(|&(x, y, b, hi, step, g, key)| {
            let c = match b {
                B::M(m) => lin(m.lit(g, step as i32)),
                _ => [0.0; 4],
            };
            (x, y, b, hi, c, key)
        }).collect();
        for s in 0..TURN_STEPS {
            d.vturns.push(turn_cells(&coloured, s as f32 * std::f32::consts::TAU / TURN_STEPS as f32));
        }
    }
    d
}

/// Cells (x, y, block, hold index, colour) turned by `a` about their middle
/// onto the grid: hull first, then the organs over it, an organ landing on
/// another taking the nearest free cell (out to two away), so no hold cell
/// or eye is lost; then welded into one piece.
fn turn_cells(cells: &[VCell], a: f32) -> Vec<VCell> {
    let (sn, cs) = a.sin_cos();
    let organ = |b: B| !matches!(b, B::M(_));
    let mut m: HashMap<(i32, i32), (B, i32, [f32; 4], u32)> = HashMap::new();
    for pass in 0..2 {
        for &(x, y, b, hi, c, key) in cells {
            if organ(b) != (pass == 1) {
                continue;
            }
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (rx, ry) = (fx * cs - fy * sn, fx * sn + fy * cs);
            let mut k = (rx.floor() as i32, ry.floor() as i32);
            if pass == 1 && m.get(&k).is_some_and(|o| organ(o.0)) {
                let mut best: Option<((i32, i32), f32)> = None;
                for dy in -2..=2i32 {
                    for dx in -2..=2i32 {
                        let c2 = (k.0 + dx, k.1 + dy);
                        if m.get(&c2).is_some_and(|o| organ(o.0)) {
                            continue;
                        }
                        let dd = (c2.0 as f32 + 0.5 - rx).powi(2) + (c2.1 as f32 + 0.5 - ry).powi(2);
                        if best.is_none_or(|b| dd < b.1 || (dd == b.1 && c2 < b.0)) {
                            best = Some((c2, dd));
                        }
                    }
                }
                if let Some(bc) = best {
                    k = bc.0;
                }
            }
            m.insert(k, (b, hi, c, key));
        }
    }
    let mut shape: HashMap<(i32, i32), B> = m.iter().map(|(k, v)| (*k, v.0)).collect();
    weld(&mut shape, B::M(Metal::Sinew));
    let weld_c = lin(Metal::Sinew.lit(0.5, -1));
    let mut out: Vec<VCell> = shape.into_iter().map(|(k, b)| match m.get(&k) {
        Some(o) => (k.0, k.1, o.0, o.1, o.2, o.3),
        None => (k.0, k.1, b, -1, weld_c, (k.0 as u32).wrapping_mul(0x9E37_79B9) ^ (k.1 as u32)),
    }).collect();
    out.sort_unstable_by_key(|c| (c.1, c.0));
    out
}

/// A front-on block model's picture at turn step `k` (-3 to 3, 15 degrees
/// a step; + turns its front toward +x), turned in whole columns (the art
/// critic's way, 15 Dec: "turn in whole columns, not in degrees"): its
/// front as seen straight on, with front columns dropped in a fixed order
/// as cos shrinks (never one with hold or eyes in it, nor its two edges)
/// and its flank's columns joined on the side it turns from as sin grows,
/// front-most first. Each cell shaded by the model's smoothed surface
/// there, lit from above (its own up). Cells: (x, y from its middle, the
/// block, its hold index or -1, its light step -1/0/1, its grime).
/// A block's key in its model, the same at every tier and turn (a refit
/// tells new blocks from old by it).
/// A block type's part of a picture cell's key, so a block that changes
/// material in a refit counts as refitted.
fn block_key(b: B) -> u32 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    b.hash(&mut h);
    h.finish() as u32
}

pub fn vox_key(x: i32, y: i32, z: i32) -> u32 {
    (dft_sim::noise::hash(x as u64, y as i64, z as i64, 0xB10C) & 0xFFFF_FFFF) as u32
}

pub fn vox_turn(v: &Vox, k: i32, seed: u64) -> (Vec<(i32, i32, B, i32, i8, f32, u32)>, Vec<(f32, f32, f32, bool)>) {
    let (mut x0, mut x1, mut y0, mut y1, mut z0, mut z1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for &(x, y, z) in v.cells.keys() {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
        z0 = z0.min(z);
        z1 = z1.max(z);
    }
    let hold_ix: HashMap<(i32, i32, i32), i32> = v.hold.iter().enumerate().map(|(i, &c)| (c, i as i32)).collect();
    // The front: for each (x, y) the front-most block and its depth.
    let mut front: HashMap<(i32, i32), (B, i32)> = HashMap::new();
    for (&(x, y, z), &b) in &v.cells {
        let e = front.entry((x, y)).or_insert((b, z));
        if z > e.1 {
            *e = (b, z);
        }
    }
    // The body's edges: the outermost columns at least 40% as full as the
    // fullest (beyond them only organs that stand out from a flank).
    let fill_of = |x: i32| (y0..=y1).filter(|&y| front.contains_key(&(x, y))).count();
    let most = (x0..=x1).map(fill_of).max().unwrap_or(1).max(1);
    let edge_l = (x0..=x1).find(|&x| fill_of(x) * 10 >= most * 4).unwrap_or(x0);
    let edge_r = (x0..=x1).rev().find(|&x| fill_of(x) * 10 >= most * 4).unwrap_or(x1);
    // A flank: for each (z, y) the outermost block on that side and its x,
    // only its outer skin (within three blocks of the body's edge or past
    // it: the head, horns and spines inside are not on the flank).
    let flank = |left: bool| {
        let mut f: HashMap<(i32, i32), (B, i32)> = HashMap::new();
        for (&(x, y, z), &b) in &v.cells {
            if (left && x > edge_l + 2) || (!left && x < edge_r - 2) {
                continue;
            }
            let e = f.entry((z, y)).or_insert((b, x));
            if (left && x < e.1) || (!left && x > e.1) {
                *e = (b, x);
            }
        }
        f
    };
    let theta = (k.abs() as f32 * 15.0).to_radians();
    let wcols = x1 - x0 + 1;
    let dcols = z1 - z0 + 1;
    let drop_n = ((wcols as f32) * (1.0 - theta.cos())).round() as usize;
    let flank_n = ((dcols as f32) * theta.sin()).round() as i32;
    // The columns that may drop, in a fixed order by the design's seed.
    let keep = |x: i32| x <= edge_l || x >= edge_r || x == v.anchor.0 || (y0..=y1).any(|y| matches!(front.get(&(x, y)), Some((B::Hold | B::Eye, _))));
    let mut order: Vec<i32> = (x0..=x1).filter(|&x| !keep(x)).collect();
    order.sort_by_key(|&x| dft_sim::noise::hash(seed, x as i64, 0, 0xC011));
    let dropped: std::collections::HashSet<i32> = order.into_iter().take(drop_n).collect();
    // (Turning, the columns standing out past the body on the side coming
    // into view give way to its flank, where they are seen side on.)
    let front_cols: Vec<i32> = (x0..=x1).filter(|&x| !dropped.contains(&x) && !(k > 0 && x < edge_l) && !(k < 0 && x > edge_r)).collect();
    // Screen columns: the flank (front-most next to the front), then the
    // front's kept columns; mirrored for the other way.
    let left = k > 0;
    let fl = flank(left);
    let mut cols: Vec<(bool, i32)> = Vec::new();
    // (The flank's own depths, front-most first: past the hull's front
    // only ribs and the head stand, not on its skin.)
    let mut skin_z: Vec<i32> = fl.keys().map(|k| k.0).collect();
    skin_z.sort_unstable_by(|a, b| b.cmp(a));
    skin_z.dedup();
    let flank_zs: Vec<i32> = skin_z.into_iter().take(flank_n.max(0) as usize).collect();
    if left {
        for &z in flank_zs.iter().rev() {
            cols.push((true, z));
        }
        for &x in &front_cols {
            cols.push((false, x));
        }
    } else {
        for &x in &front_cols {
            cols.push((false, x));
        }
        for &z in &flank_zs {
            cols.push((true, z));
        }
    }
    // Shading: the front's depth smoothed, its slope giving the surface.
    let depth = |x: i32, y: i32| -> f32 { front.get(&(x, y)).map_or((z0 - 2) as f32, |e| e.1 as f32) };
    let smooth = |x: i32, y: i32| -> f32 {
        let mut s = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                s += depth(x + dx, y + dy);
            }
        }
        s / 9.0
    };
    // (Lined up on the model's anchor: its column stays put at every turn,
    // and at every tier.)
    let ym = v.anchor.1;
    let ai = cols.iter().position(|&(f, c)| !f && c >= v.anchor.0).unwrap_or(cols.len() / 2) as i32;
    let mut out = Vec::new();
    let mut xmap: HashMap<i32, i32> = HashMap::new();
    for (sx, &(is_flank, c)) in cols.iter().enumerate() {
        let sx = sx as i32 - ai;
        if !is_flank {
            xmap.insert(c, sx);
        }
        for y in y0..=y1 {
            let cell = if is_flank { fl.get(&(c, y)).map(|e| (e.0, e.1, c)) } else { front.get(&(c, y)).map(|e| (e.0, c, e.1)) };
            let Some((b, vx, vz)) = cell else { continue };
            let g = grime(seed, vx * 131 + vz, y);
            let step: i8 = match b {
                B::M(_) if is_flank => {
                    // (A flank faces aside: its shadow step, lit along its top.)
                    if fl.contains_key(&(c, y + 1)) { -1 } else { 0 }
                }
                B::M(_) => {
                    let gy = (smooth(c, y + 1) - smooth(c, y - 1)) * 0.5;
                    let gx = (smooth(c + 1, y) - smooth(c - 1, y)) * 0.5;
                    // (Normal (-gx, -gy, 1); light from above and in front.)
                    let (nx, ny, nz) = (-gx, -gy, 1.0f32);
                    let l = (nx * 0.0 + ny * 0.7 + nz * 0.7) / (nx * nx + ny * ny + nz * nz).sqrt();
                    // (Dithered in patches of a few blocks, never cell by cell.)
                    let patch = (unit(dft_sim::noise::hash(seed, (vx / 3) as i64, (y / 3) as i64, 0xD17), 0) as f32 - 0.5) * 0.08;
                    let l = l + patch;
                    if l > 0.82 { 1 } else if l < 0.6 { -1 } else { 0 }
                }
                _ => 0,
            };
            let hi = if matches!(b, B::Hold) && !is_flank { hold_ix.get(&(vx, y, vz)).copied().unwrap_or(-1) } else { -1 };
            // (The hold shows only on the front; on a flank it is hull.)
            let b = if is_flank && matches!(b, B::Hold | B::Eye | B::Cargo) { B::M(Metal::Dark) } else { b };
            out.push((sx, y - ym, b, hi, step, g, vox_key(vx, y, vz) ^ block_key(b)));
        }
    }
    // Sockets: their columns as placed, their depth for in front or behind.
    let socks = v.sockets.iter().map(|&(x, y, z, long)| {
        let sx = xmap.get(&x).copied().unwrap_or(0) as f32 + 0.5;
        (sx, (y - ym) as f32, z as f32, long)
    }).collect();
    (out, socks)
}

static HAULERS: LazyLock<Mutex<HashMap<HaulerKey, Arc<Vec<Design>>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The body's hauler designs (made once per body seed, hold size and numbers).
#[allow(dead_code)]
pub fn haulers(seed: u64, hold_n: usize) -> Arc<Vec<Design>> {
    haulers_t(seed, [hold_n; 5], [0; HAULER_LEVER_N])
}

/// The body's hauler designs at lever tiers `tiers` (`holds`: hold cells at
/// each cargo tier), made now if not made yet.
pub fn haulers_t(seed: u64, holds: [usize; 5], tiers: HaulerTiers) -> Arc<Vec<Design>> {
    let p = params();
    let key = (seed, holds, tiers, p.generation);
    if let Some(d) = HAULERS.lock().unwrap().get(&key) {
        return d.clone();
    }
    let d = Arc::new(make_haulers(seed, holds, tiers, &p));
    let mut m = HAULERS.lock().unwrap();
    // (Only the newest numbers' designs kept: the viewer remakes them on
    // every save of the numbers; the performance critic, 15 Dec.)
    m.retain(|k, _| k.3 == p.generation);
    m.entry(key).or_insert(d).clone()
}

/// As `haulers_t`, but never waiting: designs not made yet are made on a
/// thread of their own, a design at a time (the performance critic, 15 Dec:
/// "cook on job_pool, one design at a time ... draw the old design until the
/// new one is ready"), and meanwhile None.
pub fn haulers_ready(seed: u64, holds: [usize; 5], tiers: HaulerTiers) -> Option<Arc<Vec<Design>>> {
    let p = params();
    let key = (seed, holds, tiers, p.generation);
    if let Some(d) = HAULERS.lock().unwrap().get(&key) {
        return Some(d.clone());
    }
    let mut cooking = COOKING.lock().unwrap();
    if cooking.insert(key) {
        std::thread::spawn(move || {
            let p = params();
            let n = p.get("hauler.variants").max(1.0) as usize;
            let v: Vec<Design> = (0..n).map(|k| hauler_design_t(dft_sim::noise::hash(seed, k as i64, 1, 0x4A11), &holds, tiers, &p)).collect();
            HAULERS.lock().unwrap().insert(key, Arc::new(v));
            COOKING.lock().unwrap().remove(&key);
        });
    }
    None
}

type HaulerKey = (u64, [usize; 5], HaulerTiers, u64);
static COOKING: LazyLock<Mutex<std::collections::HashSet<HaulerKey>>> = LazyLock::new(|| Mutex::new(std::collections::HashSet::new()));

fn make_haulers(seed: u64, holds: [usize; 5], tiers: HaulerTiers, p: &Params) -> Vec<Design> {
    let n = p.get("hauler.variants").max(1.0) as usize;
    // (Made side by side, a design a thread: a face-on design's 112
    // pictures take about 10 ms.)
    let mut v: Vec<Option<Design>> = (0..n).map(|_| None).collect();
    std::thread::scope(|sc| {
        for (k, slot) in v.iter_mut().enumerate() {
            let holds = &holds;
            sc.spawn(move || *slot = Some(hauler_design_t(dft_sim::noise::hash(seed, k as i64, 1, 0x4A11), holds, tiers, p)));
        }
    });
    v.into_iter().map(|d| d.unwrap_or_default()).collect()
}

/// A hauler's longest arm and its tip light, below its belly (m): how high
/// it must hover for its arms never to touch the ground.
pub fn hauler_reach_down() -> f64 {
    params().get("hauler.arm_long_max") + 2.0
}

/// How a hauler is drawn this frame.
pub struct HaulerLook<'a> {
    pub id: u32,
    /// Facing +u (else mirrored), and its turn (radians, already in steps).
    pub right: bool,
    pub angle: f32,
    /// How settled it is over its flock (0 flying, 1 hovering).
    pub ext: f32,
    /// Its vents firing.
    pub thrust: bool,
    /// Hold cells filled, and the hold's colours (its hold's bounding box,
    /// rows from the bottom, sRGB bytes).
    pub full: usize,
    pub ore: &'a [[u8; 3]],
    /// The swarm's light colour and its pulse now; real time (s).
    pub lc: [f32; 3],
    pub lamp: f32,
    pub t: f64,
    /// A cutter coming in to hand over its load: where it is from the
    /// hauler's middle (m, along its turned width and up), and how hard the
    /// long arms reach for it (0 to 1). Statistical cutters stage 2: the
    /// hand-over, its arms meeting the cutter.
    pub reach: Option<(f32, f32, f32)>,
    /// A face-on hauler's turn toward (+) or away from the camera, in steps
    /// of 15 degrees (-VOX_TURN_MOST to VOX_TURN_MOST); others ignore it.
    pub yaw: i32,
    /// Its lever tiers (`dft_sim::swarm::HAULER_LEVERS`): thrusters show
    /// in its flames (longer, wider at the root).
    pub tiers: HaulerTiers,
    /// A refit under way: the design it had, and how far the couriers'
    /// work on it has gone (below 0 they are still coming down; 0 to 1
    /// building). `d` is then the design it is becoming.
    pub refit: Option<(&'a Design, f32)>,
}

/// How far into a refit's work (0 to 1) a block of key `key` is fitted (or,
/// for one taken off, removed): each in its own seeded turn.
pub fn refit_turn(key: u32) -> f32 {
    unit(key as u64, 0x2EF1) as f32 * 0.92 + 0.04
}

/// A face-on hauler's refit at turn `yi` and upright step `step`: the cells
/// being fitted (in `new`, not in `old`) and those being taken off (in
/// `old`, not in `new`), each with its turn (`refit_turn`): (x, y, turn,
/// fitted?).
/// (Each with its block's own number, the same at every turn: a courier keeps to one block.)
pub fn refit_cells(old: &Design, new: &Design, yi: usize, step: usize) -> Vec<(i32, i32, f32, bool, u32)> {
    let i = yi * TURN_STEPS as usize + step;
    let (Some(a), Some(b)) = (old.vturns.get(i), new.vturns.get(i)) else { return Vec::new() };
    let ka: std::collections::HashSet<u32> = a.iter().map(|c| c.5).collect();
    let kb: std::collections::HashSet<u32> = b.iter().map(|c| c.5).collect();
    let mut out: Vec<(i32, i32, f32, bool, u32)> = b.iter().filter(|c| !ka.contains(&c.5)).map(|c| (c.0, c.1, refit_turn(c.5), true, c.5)).collect();
    out.extend(a.iter().filter(|c| !kb.contains(&c.5)).map(|c| (c.0, c.1, refit_turn(c.5), false, c.5)));
    out
}

/// A courier (one painter for every courier: refits, and in time the
/// storage ships' and the flocks'; the art critic, 15 Dec): a small
/// biomechanical carrier in the machine palette, its own shape (a hunched
/// shell over a pale spine plate, two sinew legs hanging, one eye in the
/// swarm's light), in cells of `COURIER_CELL_M`, facing `dir`.
pub fn draw_courier(scr: &Screen, p: Vec2, id: u32, dir: (f32, f32), lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    const SHAPE: [(i32, i32, u8); 9] = [(0, 1, 1), (1, 1, 1), (2, 1, 2), (0, 2, 3), (1, 2, 3), (-1, 1, 1), (0, 0, 4), (2, 0, 4), (3, 1, 5)];
    let cell_px = COURIER_CELL_M / scr.mpp as f32;
    let a = dir.1.atan2(dir.0);
    let mut ras = Raster::px(p, cell_px, a);
    for &(x, y, k) in &SHAPE {
        let g = grime(id as u64, x, y);
        let c = match k {
            1 => lin(Metal::Armour.lit(g, 0)),
            2 => lin(Metal::Armour.lit(g, 1)),
            3 => lin(Metal::Bone.rgb(g)),
            4 => lin(Metal::Sinew.rgb(g)),
            _ => lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]),
        };
        ras.put(x as f32 - 1.0, y as f32 - 1.0, c);
    }
    ras.flush(pos, col);
}

/// A courier's cell (m): finer than the ground's, as the cutters' are (it
/// is a small, numerous carrier: Benjamin's cutters-only exception covers
/// the swarm's small fliers drawn as stand-ins).
pub const COURIER_CELL_M: f32 = 0.4;

/// A hauler's hold box: lowest corner and size, in its design's cells.
pub fn hold_box(d: &Design) -> (i32, i32, usize, usize) {
    let (x0, y0) = (d.hold.iter().map(|h| h.0).min().unwrap_or(0), d.hold.iter().map(|h| h.1).min().unwrap_or(0));
    let w = (d.hold.iter().map(|h| h.0).max().unwrap_or(0) - x0 + 1) as usize;
    let h = (d.hold.iter().map(|h| h.1).max().unwrap_or(0) - y0 + 1) as usize;
    (x0, y0, w, h)
}

/// A light a machine gives this frame: where (metres from its middle, the
/// world's axes), its reach (m), colour (sRGB 0-255) and strength.
pub type MachineLight = ((f32, f32), f32, [f32; 3], f32);

/// One hauler: its design `d` at `p` on screen as `look` says, blocks into
/// `pos`/`col`, its lights into `lights`. Its tentacles, squid-like: six arms
/// of dark sinew banded with bone, hanging from its sockets in whole blocks
/// joined edge to edge, curling and swaying at the tips; in flight they beat
/// like a swimming squid's, settled they drift half spread; the two long
/// middle arms carry a light at the tip.
pub fn draw_hauler(scr: &Screen, p: Vec2, d: &Design, look: &HaulerLook, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<MachineLight>) -> usize {
    let pr = params();
    let id = look.id;
    let right = look.right;
    // (At its turn step: the body is baked at the sixteen steps, and the
    // arms and flames go with it.)
    let tstep = std::f32::consts::TAU / TURN_STEPS as f32;
    let step = ((look.angle / tstep).round() as i32).rem_euclid(TURN_STEPS as i32) as usize;
    let vox = !d.vturns.is_empty();
    let angle = if d.turns.is_empty() && !vox { look.angle } else { step as f32 * tstep };
    let (sn, cs) = angle.sin_cos();
    let mut ras = Raster::new(scr, p, angle);
    let style2 = pr.geti("hauler.style") >= 2;
    let fu = |u: i32| -> f32 { if right { u as f32 - d.mid.0 } else { d.mid.0 - u as f32 - 1.0 } };
    let fw = |w: i32| -> f32 { w as f32 - d.mid.1 };
    let world = |uu: f32, ww: f32| -> (f32, f32) { ((uu + 0.5) * cs - (ww + 0.5) * sn, (uu + 0.5) * sn + (ww + 0.5) * cs) };
    let (hx0, hy0, hw, _hh) = hold_box(d);
    let filled: std::collections::HashSet<(i32, i32)> = d.hold.iter().take(look.full).copied().collect();
    let lc = look.lc;
    let lamp = look.lamp;
    let lampc = lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]);
    let eye = 0.5 + 0.25 * lamp;
    let eyec = lin([lc[0] * eye, lc[1] * eye, lc[2] * eye]);
    let (fmin, fmax) = (pr.geti("hauler.vent_flame_min").max(1), pr.geti("hauler.vent_flame_max").max(1));
    let yi = (look.yaw.clamp(-VOX_TURN_MOST, VOX_TURN_MOST) + VOX_TURN_MOST) as usize;
    if vox {
        let pidx = yi * TURN_STEPS as usize + step;
        let cells = &d.vturns[pidx];
        // (A refit: coming down, the old body as it was; building, the old
        // body's blocks being taken off fade out in their turn, and the new
        // ones are fitted in theirs, each glowing a moment as it goes on.)
        let (old, prog) = match look.refit {
            Some((o, p)) if !o.vturns.is_empty() => (Some(o), p),
            _ => (None, 1.0),
        };
        let hold_c = |hi: i32| -> [f32; 4] {
            if hi >= 0 && (hi as usize) < look.full && !look.ore.is_empty() {
                let o = look.ore[hi as usize % look.ore.len()];
                lin([o[0] as f32 / 255.0, o[1] as f32 / 255.0, o[2] as f32 / 255.0])
            } else {
                lin(Metal::Dark.rgb(0.0))
            }
        };
        let (new_keys, old_keys): (std::collections::HashSet<u32>, std::collections::HashSet<u32>) = match old {
            Some(o) => (cells.iter().map(|c| c.5).collect(), o.vturns[pidx].iter().map(|c| c.5).collect()),
            None => Default::default(),
        };
        if let Some(o) = old {
            for &(cx, cy, bk, hi, c, key) in &o.vturns[pidx] {
                let gone = !new_keys.contains(&key);
                if prog >= 0.0 && gone && refit_turn(key) <= prog {
                    continue;
                }
                if prog < 0.0 || gone {
                    let c = match bk {
                        B::M(_) => c,
                        B::Hold => hold_c(hi),
                        B::Eye => eyec,
                        B::Lamp => lampc,
                        _ => lin(Metal::Dark.rgb(0.1)),
                    };
                    ras.put_cell(cx, cy, c);
                }
            }
        }
        let glow_c = lin([lc[0], lc[1], lc[2]]);
        for &(cx, cy, bk, hi, c, key) in cells {
            if old.is_some() {
                if prog < 0.0 && !old_keys.contains(&key) {
                    continue;
                }
                if prog < 0.0 {
                    continue;
                }
                if !old_keys.contains(&key) {
                    let t = refit_turn(key);
                    if t > prog {
                        continue;
                    }
                    // (Just fitted: glowing in the swarm's light, cooling to
                    // its own colour.)
                    let since = ((prog - t) / 0.08).clamp(0.0, 1.0);
                    if since < 1.0 {
                        let base = if let B::M(_) = bk { c } else { lin(Metal::Light.rgb(0.5)) };
                        let k = 1.0 - since;
                        ras.put_cell(cx, cy, [base[0] + (glow_c[0] - base[0]) * k, base[1] + (glow_c[1] - base[1]) * k, base[2] + (glow_c[2] - base[2]) * k, 1.0]);
                        continue;
                    }
                }
            }
            let c = match bk {
                B::M(_) => c,
                B::Lamp => lampc,
                B::Eye => eyec,
                B::Vent => lin(if look.thrust { VENT_FLAME[2] } else { Metal::Dark.rgb(0.1) }),
                // (Each hold cell's colour by its place in the fill order, the
                // same at every tier: a refit keeps the load as it was.)
                B::Hold => hold_c(hi),
                B::Cargo => lin(Metal::Dark.rgb(0.0)),
            };
            ras.put_cell(cx, cy, c);
        }
        let parts = &d.vparts[yi];
        for &(lx, ly) in &parts.lamps {
            lights.push((world(lx, ly), 5.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.55 * lamp));
        }
        if look.thrust {
            // (Flight speed: exhaust speed, so longer flames, a block more a
            // tier and wider at the root from tier 2; the flicker a block at a
            // time at the tip, never the whole flame.)
            let sp = look.tiers[1] as i32;
            for (vi, &(vx, vy)) in parts.vents.iter().enumerate() {
                let len = fmin + 2 * sp + ((look.t * 7.0 + id as f64 * 1.3 + vi as f64).sin() > 0.2) as i32 * (fmax - fmin).max(0);
                for k in 1..=len {
                    let st = ((len - k) * 3 / len.max(1)).min(2) as usize;
                    ras.put(vx, vy - k as f32, lin(VENT_FLAME[st]));
                    if sp >= 2 && k * 2 <= len {
                        ras.put(vx + 1.0, vy - k as f32, lin(VENT_FLAME[st.saturating_sub(1)]));
                    }
                }
                lights.push((world(vx, vy - len as f32), 6.0 + 2.0 * sp as f32, [255.0, 160.0, 70.0], 0.8));
            }
        }
    } else {
        let fallback: Vec<(i32, i32, B, i32, i32)>;
        let baked: &[(i32, i32, B, i32, i32)] = match d.turns.get(if right { step } else { TURN_STEPS as usize + step }) {
            Some(t) => t,
            None => {
                fallback = d.cells.iter().map(|&(u, w, b)| (i32::MIN, i32::MIN, b, u, w)).collect();
                &fallback
            }
        };
        for &(bx, by, bk, u, w) in baked {
            // (A cell the weld added: shell.)
            let (u, w, bk) = if u == i32::MIN { (bx, by, if bk == B::Hold { B::M(Metal::Dark) } else { bk }) } else { (u, w, bk) };
            let c = match bk {
                B::M(m) => lin(m.rgb(grime(id as u64, u, w))),
                B::Lamp => {
                    lights.push((world(fu(u), fw(w)), 5.0, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], 0.55 * lamp));
                    lampc
                }
                B::Eye => eyec,
                B::Vent => lin(if look.thrust { VENT_FLAME[2] } else { Metal::Dark.rgb(0.1) }),
                B::Hold => {
                    if filled.contains(&(u, w)) {
                        let o = look.ore.get((w - hy0) as usize * hw + (u - hx0) as usize).copied().unwrap_or([60, 55, 50]);
                        lin([o[0] as f32 / 255.0, o[1] as f32 / 255.0, o[2] as f32 / 255.0])
                    } else {
                        lin(Metal::Dark.rgb(0.0))
                    }
                }
                B::Cargo => lin(Metal::Dark.rgb(0.0)),
            };
            if bx == i32::MIN {
                ras.put(fu(u), fw(w), c);
            } else {
                ras.put_cell(bx, by, c);
            }
            // A vent's flame under it, hottest at the vent, flickering slowly
            // (never at random frame to frame).
            if bk == B::Vent && look.thrust {
                let len = fmin + ((look.t * 7.0 + id as f64 * 1.3 + u as f64).sin() > 0.2) as i32 * (fmax - fmin).max(0);
                for k in 1..=len {
                    let step = (len - k).min(2) as usize;
                    ras.put(fu(u), fw(w - k), lin(VENT_FLAME[step]));
                }
                lights.push((world(fu(u), fw(w - len)), 6.0, [255.0, 160.0, 70.0], 0.8));
            }
        }
    }
    let tt = look.t as f32;
    let ext = look.ext;
    let swim = 1.0 - ext;
    let hid = dft_sim::noise::hash(id as u64, 0, 0, 0x7E47);
    let beat = 0.5 + 0.5 * (tt * pr.get("hauler.arm_beat_hz") as f32 * std::f32::consts::TAU + unit(hid, 1) as f32 * 6.283).sin();
    let flare = swim * (0.3 + 1.2 * beat) + ext * 0.7;
    // Where each arm hangs from (cells from the middle, before the turn),
    // the column that sets its spread, and whether long.
    let roots: Vec<(f32, f32, f32, bool)> = if vox {
        d.vparts[yi].sockets.iter().map(|&(x, y, long)| (x, y, x, long)).collect()
    } else {
        d.sockets.iter().map(|&(c, w, long)| (fu(c), fw(w), c as f32, long)).collect()
    };
    let mirror = if vox || right { 1.0 } else { -1.0 };
    let mid_u = roots.iter().map(|s| s.2).sum::<f32>() / roots.len().max(1) as f32;
    let span = roots.iter().map(|s| (s.2 - mid_u).abs()).fold(1.0f32, f32::max);
    let (smin, smax) = (pr.geti("hauler.arm_short_min"), pr.geti("hauler.arm_short_max"));
    let (lmin, lmax) = (pr.geti("hauler.arm_long_min"), pr.geti("hauler.arm_long_max"));
    let (sway_k, spread_k) = (pr.get("hauler.arm_sway") as f32, pr.get("hauler.arm_spread") as f32);
    let style2 = style2 || vox;
    for (ti, &(rx, ry, colm, long)) in roots.iter().enumerate() {
        let rr = |s: u64| unit(hid, 16 + ti as u64 * 8 + s) as f32;
        let (lo, hi) = if long { (lmin, lmax) } else { (smin, smax) };
        let len = (lo as f32 + ((hi - lo + 1).max(1) as f32 * rr(0)).floor()).min(hi as f32).max(1.0) as i32;
        // (Reaching for a cutter coming in: the long arms bend toward it and
        // stretch to meet it, up to twice their length.)
        let reach = look.reach.filter(|_| long).map(|(tx, ty, g)| {
            let down = (ry - ty).max(1.0);
            let len2 = (len as f32 + (down - len as f32).clamp(0.0, len as f32) * g).round() as i32;
            (len2, tx - rx, g)
        });
        let len = reach.map_or(len, |r| r.0);
        let arm_len = len;
        let ph = rr(1) * 6.283;
        let curl = if rr(2) < 0.5 { -1.0 } else { 1.0 } * (0.6 + rr(3)) * if long { 1.5 } else { 1.0 };
        // Outer arms spread most, the middle ones hardly at all.
        let spread = (colm - mid_u) / span * mirror;
        let put = |ras: &mut Raster, dx: i32, k: i32| {
            let h = dft_sim::noise::unit(dft_sim::noise::hash(id as u64, ti as i64 * 64 + k as i64, dx as i64, 0x51E7)) as f32;
            // (Bone bands staggered arm to arm, so neighbouring arms never
            // line up into one pale bar.)
            // (The redesign: sinew all along, bone only at the socket, two
            // blocks wide over its first third: the art critic, 15 Dec, "the
            // tentacles are speckle".)
            let bone = if style2 { k == 0 } else { k > 0 && (k + ti as i32 * 2) % 4 == 0 };
            let c = if bone { Metal::Bone.rgb(h) } else { Metal::Sinew.rgb(h) };
            ras.put(rx + dx as f32, ry - k as f32, lin(c));
            if style2 && k * 3 <= arm_len {
                ras.put(rx + dx as f32 + 1.0, ry - k as f32, lin(Metal::Sinew.rgb(h)));
            }
        };
        put(&mut ras, 0, 0);
        let mut px = 0i32;
        for k in 1..=len {
            let f = k as f32 / len as f32;
            let sway = (tt * 0.7 + ph + k as f32 * 0.3).sin() * curl * f * f * sway_k * (0.4 + 0.6 * ext);
            let out = spread * (flare + 0.4) * f * len as f32 * spread_k;
            // Reaching for a cutter it still sways (half at least) and sags a
            // block or two at mid-length, sinew, not a rod (art critic, 13
            // Dec: "no long straight rigid bars").
            let nx = match reach {
                Some((_, dx, g)) => {
                    let sag = (f * std::f32::consts::PI).sin() * 1.5 * g * if dx < 0.0 { 1.0 } else { -1.0 };
                    (out * (1.0 - g) + sway * (1.0 - 0.5 * g) + dx * f * g + sag).round() as i32
                }
                None => (out + sway).round() as i32,
            };
            // A sideways step: blocks along the row above first.
            for sx in px.min(nx)..=px.max(nx) {
                if sx != px {
                    put(&mut ras, sx, k - 1);
                }
            }
            put(&mut ras, nx, k);
            px = nx;
        }
        if long && !style2 {
            ras.put(rx + px as f32, ry - (len + 1) as f32, lampc);
        }
    }
    ras.flush(pos, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cutter_is_one_piece_with_its_organs_at_every_turn() {
        for seed in [1u64, 77001, 9_000_000_007] {
            for d in cutter_designs(seed) {
                let cells: Vec<(i32, i32)> = d.cells.iter().map(|c| (c.0, c.1)).collect();
                assert!(one_piece(&cells), "design not one piece: {:?}", d.cells);
                // Identity: teeth, an eye, the cargo cell, and the mouth open.
                assert!(d.cells.iter().filter(|c| c.2 == B::M(Metal::Bone)).count() >= 2);
                assert_eq!(d.cells.iter().filter(|c| c.2 == B::Lamp).count(), 1);
                assert_eq!(d.cells.iter().filter(|c| c.2 == B::Cargo).count(), 1);
                let b = bake(&d);
                for s in &b.steps {
                    let cells: Vec<(i32, i32)> = s.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
                    assert!(one_piece(&cells), "baked step not one piece");
                    assert!(s.iter().any(|c| c.2 == B::Lamp) && s.iter().any(|c| c.2 == B::Cargo), "an organ lost in the turn");
                }
                assert!(d.w >= 4 && d.w <= 5 && d.h >= 3 && d.h <= 5, "size {}x{}", d.w, d.h);
            }
        }
    }

    #[test]
    fn every_hauler_is_one_piece_and_holds_what_it_carries() {
        // (The 13 Dec design, style 0; the others have tests of their own.)
        let p = load("hauler.style=0", 0);
        for seed in [1u64, 77001] {
            for n in [10usize, 34, 60] {
                for d in (0..12).map(|k| hauler_design(dft_sim::noise::hash(seed, k as i64, 1, 0x4A11), n, &p)) {
                    let d = &d;
                    let cells: Vec<(i32, i32)> = d.cells.iter().map(|c| (c.0, c.1)).collect();
                    assert!(one_piece(&cells));
                    assert_eq!(d.hold.len(), n);
                    assert_eq!(d.cells.iter().filter(|c| c.2 == B::Hold).count(), n);
                    assert!(d.cells.iter().filter(|c| c.2 == B::Eye).count() >= 2);
                    assert_eq!(d.cells.iter().filter(|c| c.2 == B::Vent).count(), 2);
                    assert_eq!(d.sockets.len(), 6);
                }
            }
        }
    }

    /// Every hauler, in every style and at both sizes, is one piece at every
    /// turn step and facing, its hold whole (the art critic's blocking
    /// finding, 15 Dec: laid out fresh each frame it broke apart at 22.5,
    /// 45 and 67.5 degrees).
    #[test]
    fn every_hauler_is_one_piece_at_every_turn_in_every_style() {
        for (style, scale) in [(0, 1.0), (1, 1.0), (2, 1.0), (2, 1.3)] {
            let p = load(&format!("hauler.style={style},hauler.scale={scale}"), 0);
            for seed in [1u64, 77001, 9_000_000_007] {
                for n in [5usize, 34, 80] {
                    let d = hauler_design(dft_sim::noise::hash(seed, n as i64, 1, 0x4A11), n, &p);
                    assert_eq!(d.hold.len(), n, "style {style}: hold of {} for {n}", d.hold.len());
                    assert_eq!(d.turns.len(), 2 * TURN_STEPS as usize);
                    for (k, t) in d.turns.iter().enumerate() {
                        let cells: Vec<(i32, i32)> = t.iter().map(|c| (c.0, c.1)).collect();
                        assert!(one_piece(&cells), "style {style} scale {scale} seed {seed} n {n}: turn {k} in pieces");
                    }
                    if style == 2 {
                        assert_eq!(d.cells.iter().filter(|c| c.2 == B::Eye).count(), 4, "the 2 x 2 eye cluster");
                        assert_eq!(d.sockets.len(), 4);
                    }
                }
            }
        }
    }

    /// Face-on haulers (style 3): every picture, at every turn and every
    /// step upright to the body, is one piece and shows the whole hold (the
    /// accuracy critic: one cell for every 150 t in every picture) and the
    /// four eye cells; and the bake takes milliseconds, not a frame's worth
    /// (the performance critic: it runs when the designs are first wanted).
    #[test]
    fn face_on_haulers_are_whole_at_every_turn() {
        let p = load("hauler.style=3", 0);
        for seed in [1u64, 77001, 9_000_000_007] {
            for n in [5usize, 34, 80] {
                let t0 = std::time::Instant::now();
                let d = hauler_design(dft_sim::noise::hash(seed, n as i64, 1, 0x4A11), n, &p);
                let ms = t0.elapsed().as_secs_f64() * 1e3;
                assert_eq!(d.vturns.len(), VOX_TURNS * TURN_STEPS as usize);
                assert_eq!(d.hold.len(), n);
                for (k, t) in d.vturns.iter().enumerate() {
                    let cells: Vec<(i32, i32)> = t.iter().map(|c| (c.0, c.1)).collect();
                    assert!(one_piece(&cells), "seed {seed} n {n}: picture {k} in pieces");
                    let mut holds: Vec<i32> = t.iter().filter(|c| c.2 == B::Hold).map(|c| c.3).collect();
                    holds.sort_unstable();
                    holds.dedup();
                    assert_eq!(holds.len(), n, "seed {seed} n {n}: picture {k} shows {} of {n} hold cells", holds.len());
                    assert_eq!(t.iter().filter(|c| c.2 == B::Eye).count(), 4, "seed {seed} n {n}: picture {k} eyes");
                }
                println!("face-on hauler seed {seed} hold {n}: baked {} pictures in {ms:.1} ms", d.vturns.len());
            }
        }
    }

    #[test]
    fn tiered_haulers_are_whole_and_refits_have_blocks_to_fit() {
        // Every lever tier a face-on hauler can show (cargo pods, flight
        // speed, agility fins): each picture in one piece, all its tier's hold
        // cells shown, and a refit to it from a tier lower fitting new blocks.
        let p = load("hauler.style=3", 0);
        let holds = hauler_holds(5.0e6, 1.5);
        for w in holds.windows(2) {
            assert!(w[1] > w[0], "holds grow with the cargo tier: {holds:?}");
        }
        for seed in [1u64, 77001] {
            let s = dft_sim::noise::hash(seed, 0, 1, 0x4A11);
            let mut ms_most = 0.0f64;
            for t in [[0u8, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0], [2, 1, 1, 1, 1, 0], [4, 0, 0, 0, 0, 0], [0, 4, 4, 0, 0, 0], [0, 0, 0, 4, 4, 0], [4, 4, 4, 4, 4, 0]] {
                let t0 = std::time::Instant::now();
                let d = hauler_design_t(s, &holds, t, &p);
                ms_most = ms_most.max(t0.elapsed().as_secs_f64() * 1e3);
                let n = holds[t[0] as usize];
                assert_eq!(d.hold.len(), n, "seed {seed} tiers {t:?}");
                for (k, pic) in d.vturns.iter().enumerate() {
                    let cells: Vec<(i32, i32)> = pic.iter().map(|c| (c.0, c.1)).collect();
                    assert!(one_piece(&cells), "seed {seed} tiers {t:?}: picture {k} in pieces");
                    let mut hs: Vec<i32> = pic.iter().filter(|c| c.2 == B::Hold).map(|c| c.3).collect();
                    hs.sort_unstable();
                    hs.dedup();
                    assert_eq!(hs.len(), n, "seed {seed} tiers {t:?}: picture {k} shows {} of {n} hold cells", hs.len());
                }
                if t != [0; 6] {
                    let from = t.map(|x| x.saturating_sub(1));
                    let o = hauler_design_t(s, &holds, from, &p);
                    let fit = refit_cells(&o, &d, VOX_TURN_MOST as usize, 0).iter().filter(|c| c.3).count();
                    assert!(fit > 0, "seed {seed}: a refit {from:?} -> {t:?} fits nothing");
                }
            }
            println!("tiered haulers seed {seed}: slowest design {ms_most:.1} ms");
        }
    }

    #[test]
    fn variants_differ_and_repeat_by_seed() {
        let a = cutter_designs(77001);
        let b = cutter_designs(77001);
        assert!(a.iter().zip(&b).all(|(x, y)| x.cells == y.cells));
        let mut shapes: Vec<Vec<(i32, i32, B)>> = a.iter().map(|d| {
            let mut c = d.cells.clone();
            c.sort_unstable_by_key(|c| (c.1, c.0));
            c
        }).collect();
        shapes.sort_by_key(|c| format!("{c:?}"));
        shapes.dedup();
        assert!(shapes.len() >= 10, "only {} different cutters", shapes.len());
    }

    #[test]
    fn steady_angle_holds_until_well_past_a_step() {
        let step = std::f32::consts::TAU / TURN_STEPS as f32;
        let a = steady_angle(42, 0.0);
        assert_eq!(a, 0.0);
        assert_eq!(steady_angle(42, 0.6 * step), 0.0);
        assert!((steady_angle(42, 0.8 * step) - step).abs() < 1e-6);
    }
}
