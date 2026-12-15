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
}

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
    fn geti(&self, key: &str) -> i32 {
        self.get(key).round() as i32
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
    /// The machine's middle on screen, snapped to whole pixels.
    ox: f32,
    oy: f32,
    /// A cell's size on screen (px), and how many metres a cell is.
    cell: f32,
    g: f32,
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
        Raster { puts: Vec::with_capacity(256), ox, oy, cell, g, cos: angle.cos(), sin: angle.sin() }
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
        Raster { puts: Vec::with_capacity(256), ox, oy, cell, g, cos: a.cos(), sin: a.sin() }
    }

    /// The block whose lower-left corner is (u, w) in the machine's frame
    /// (metres from its middle), in colour `c` (linear, for the mesh).
    pub fn put(&mut self, u: f32, w: f32, c: [f32; 4]) {
        let (cu, cw) = (u + 0.5, w + 0.5);
        let x = cu * self.cos - cw * self.sin;
        let y = cu * self.sin + cw * self.cos;
        self.puts.push(((x / self.g).floor() as i32, (y / self.g).floor() as i32, c));
    }

    /// A cell already turned onto the grid (metres from the middle, the
    /// world's axes), folded as `put`'s are zoomed out.
    pub fn put_cell(&mut self, x: i32, y: i32, c: [f32; 4]) {
        self.puts.push(((x as f32 / self.g).floor() as i32, (y as f32 / self.g).floor() as i32, c));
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
        let mut grid: Vec<Option<[f32; 4]>> = vec![None; w * h];
        for &(x, y, c) in &self.puts {
            grid[(y - y0) as usize * w + (x - x0) as usize] = Some(c);
        }
        // Single-cell holes the turn left (three or four sides filled).
        let mut add = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if grid[y * w + x].is_some() {
                    continue;
                }
                let mut n = 0;
                let mut first = None;
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        if let Some(c) = grid[ny as usize * w + nx as usize] {
                            n += 1;
                            first.get_or_insert(c);
                        }
                    }
                }
                if n >= 3 {
                    add.push((y * w + x, first.unwrap()));
                }
            }
        }
        for (i, c) in add {
            grid[i] = Some(c);
        }
        let mut n = 0;
        for y in 0..h {
            let gy = y0 + y as i32;
            let ay = (self.oy + gy as f32 * self.cell).round_ties_even_px(self.oy);
            let by = (self.oy + (gy + 1) as f32 * self.cell).round_ties_even_px(self.oy);
            if by <= ay {
                continue;
            }
            for x in 0..w {
                let Some(c) = grid[y * w + x] else { continue };
                let gx = x0 + x as i32;
                let ax = (self.ox + gx as f32 * self.cell).round_ties_even_px(self.ox);
                let bx = (self.ox + (gx + 1) as f32 * self.cell).round_ties_even_px(self.ox);
                if bx <= ax {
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
fn hauler_design(seed: u64, hold_n: usize, p: &Params) -> Design {
    let style = p.geti("hauler.style");
    let mut d = match style {
        2.. => hauler_design_e(seed, hold_n, p),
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

static HAULERS: LazyLock<Mutex<HashMap<(u64, usize, u64), Arc<Vec<Design>>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The body's hauler designs (made once per body seed, hold size and numbers).
pub fn haulers(seed: u64, hold_n: usize) -> Arc<Vec<Design>> {
    let p = params();
    let n = p.get("hauler.variants").max(1.0) as usize;
    let mut m = HAULERS.lock().unwrap();
    m.entry((seed, hold_n, p.generation)).or_insert_with(|| Arc::new((0..n).map(|k| hauler_design(dft_sim::noise::hash(seed, k as i64, 1, 0x4A11), hold_n, &p)).collect())).clone()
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
}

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
    let angle = if d.turns.is_empty() { look.angle } else { step as f32 * tstep };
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
    let tt = look.t as f32;
    let ext = look.ext;
    let swim = 1.0 - ext;
    let hid = dft_sim::noise::hash(id as u64, 0, 0, 0x7E47);
    let beat = 0.5 + 0.5 * (tt * pr.get("hauler.arm_beat_hz") as f32 * std::f32::consts::TAU + unit(hid, 1) as f32 * 6.283).sin();
    let flare = swim * (0.3 + 1.2 * beat) + ext * 0.7;
    let mid_u = d.sockets.iter().map(|s| s.0).sum::<i32>() as f32 / d.sockets.len().max(1) as f32;
    let span = d.sockets.iter().map(|s| (s.0 as f32 - mid_u).abs()).fold(1.0f32, f32::max);
    let (smin, smax) = (pr.geti("hauler.arm_short_min"), pr.geti("hauler.arm_short_max"));
    let (lmin, lmax) = (pr.geti("hauler.arm_long_min"), pr.geti("hauler.arm_long_max"));
    let (sway_k, spread_k) = (pr.get("hauler.arm_sway") as f32, pr.get("hauler.arm_spread") as f32);
    for (ti, &(colm, root_w, long)) in d.sockets.iter().enumerate() {
        let rr = |s: u64| unit(hid, 16 + ti as u64 * 8 + s) as f32;
        let (lo, hi) = if long { (lmin, lmax) } else { (smin, smax) };
        let len = (lo as f32 + ((hi - lo + 1).max(1) as f32 * rr(0)).floor()).min(hi as f32).max(1.0) as i32;
        // (Reaching for a cutter coming in: the long arms bend toward it and
        // stretch to meet it, up to twice their length.)
        let reach = look.reach.filter(|_| long).map(|(tx, ty, g)| {
            let down = (fw(root_w) - ty).max(1.0);
            let len2 = (len as f32 + (down - len as f32).clamp(0.0, len as f32) * g).round() as i32;
            (len2, tx - fu(colm), g)
        });
        let len = reach.map_or(len, |r| r.0);
        let arm_len = len;
        let ph = rr(1) * 6.283;
        let curl = if rr(2) < 0.5 { -1.0 } else { 1.0 } * (0.6 + rr(3)) * if long { 1.5 } else { 1.0 };
        // Outer arms spread most, the middle ones hardly at all.
        let spread = (colm as f32 - mid_u) / span * if right { 1.0 } else { -1.0 };
        let put = |ras: &mut Raster, dx: i32, k: i32| {
            let h = dft_sim::noise::unit(dft_sim::noise::hash(id as u64, ti as i64 * 64 + k as i64, dx as i64, 0x51E7)) as f32;
            // (Bone bands staggered arm to arm, so neighbouring arms never
            // line up into one pale bar.)
            // (The redesign: sinew all along, bone only at the socket, two
            // blocks wide over its first third: the art critic, 15 Dec, "the
            // tentacles are speckle".)
            let bone = if style2 { k == 0 } else { k > 0 && (k + ti as i32 * 2) % 4 == 0 };
            let c = if bone { Metal::Bone.rgb(h) } else { Metal::Sinew.rgb(h) };
            ras.put(fu(colm) + dx as f32, fw(root_w) - k as f32, lin(c));
            if style2 && k * 3 <= arm_len {
                ras.put(fu(colm) + dx as f32 + 1.0, fw(root_w) - k as f32, lin(Metal::Sinew.rgb(h)));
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
            ras.put(fu(colm) + px as f32, fw(root_w) - (len + 1) as f32, lampc);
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
        for seed in [1u64, 77001] {
            for n in [10usize, 34, 60] {
                for d in haulers(seed, n).iter() {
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
