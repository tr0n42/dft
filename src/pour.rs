//! Pour: ground on the move in bulk, for a few seconds a liquid (Benjamin,
//! 29 Nov: falling ground should all move at once and flow almost like a
//! liquid, as in Noita, not drop a step at a time; the science can be put
//! right once it has come to rest).
//!
//! When loose ground gives way in sight, its cells are lifted out of the
//! grid (booked as in the air, as thrown rock is). A column standing over
//! open space falls as a run: one strip, its cells packed as they lay (its
//! beds kept), with one place and speed for all of it, and lands packed; the
//! top of a run that lands hard splashes off as grains. Rubble sliding off a
//! slope goes as grains, each a cell's matter with a place and a speed of
//! its own. (Each falling column as grains, a cell behind the one under it
//! more or less, thinned out as it fell and landed as a sloshing sponge of
//! a heap that took many seconds to come to rest.) Grains fall under a pull of their own
//! (POUR_G: the bodies' real pull is far too weak to watch), land, slide
//! down and aside off what they land on as sand does, and for their first
//! POUR_FLUID_S seconds run on sideways over flat ground as a liquid does,
//! so a collapse pours and levels out rather than stacking in columns. A
//! grain that has stopped is set back into the grid as loose rubble where
//! it lies (from there the ordinary settling carries on). Matter only moves:
//! a grain with nowhere to go at all is sent up to the swarm in space
//! (`World::send_up_aloft`), never lost.
//!
//! Moved several short steps a tick (POUR_SUB), lowest first (so a column
//! falls as one, each grain into the cell the one under it just left). The
//! screen draws each grain gliding from where it was at the last tick to
//! where it is now (`drawn`), so it moves at the screen's frame rate; and
//! for a few ticks after it lands it is still drawn there, while the
//! ground's pictures catch up.

use crate::bodies::AirCell;
use crate::materials::{MatId, VACUUM};
use crate::swarm::CellMap;
use crate::world::World;

type Cell = (i64, i64);

/// Grains' own pull (m/s2), towards the body's centre.
pub const POUR_G: f64 = 45.0;
/// Fastest a grain goes (m/s).
const POUR_VMAX: f64 = 120.0;
/// Short steps a tick.
pub const POUR_SUB: usize = 2;
/// For this long after it starts to move (s) a grain is a liquid: on flat
/// ground it runs on sideways.
pub const POUR_FLUID_S: f32 = 2.0;
/// How fast a liquid grain runs over flat ground (m/s), and what is left of
/// a grain's sideways speed each short step on the ground.
const POUR_RUN: f32 = 14.0;
const POUR_FRICTION: f32 = 0.93;
/// Of its speed down, the share a grain landing on a slope keeps going
/// aside down it.
const POUR_SPLASH: f32 = 0.25;
/// The steepest a grain rests on (degrees), how far that varies by place,
/// how many cells along it looks for the ground dropping away, and the
/// least it then goes along (m/s). (See `step`.)
const POUR_STOP_DEG: f32 = 31.0;
const POUR_STOP_VARY: f32 = 3.0;
const POUR_STOP_LOOK: i64 = 4;
const POUR_STOP_STEP: f32 = 1.0;
const POUR_STOP_AGE: f32 = 2.0;
/// Short steps a grain lies still before it is set back into the ground.
/// (2 tried on 7 Dec: set down sooner on a slope, grains were lifted again
/// and a collapse went on pouring longer.)
const POUR_STILL: u8 = 3;
/// The longest a grain stays a grain (s): then it is set down where it is.
/// (15 until 7 Dec: a big blast's heaps went on sliding for a quarter of
/// a minute; "resolve the settling faster, we don't need to-the-inch
/// accuracy", Benjamin.)
const POUR_AGE_MAX: f32 = 6.0;
/// Most grains at once (more are moved the old way, cell by cell).
pub const POUR_MAX: usize = 3_000_000;
/// Ticks a landed grain is still drawn where it landed.
const GHOST_TICKS: u8 = 5;

/// A run's cells by number are marked in the grid with this bit.
const RUN_BIT: u32 = 1 << 31;
/// Cells of a run landing at speed v (m/s) that splash off its top as
/// grains: v times this, at most a quarter of it.
const SPLASH_PER_MPS: f64 = 0.08;

/// A column falling as one: its cells bottom first (what, and where each
/// was lifted from), where its bottom cell was and which way down is (one
/// of the eight steps), how far it has fallen (cells: now, and at the last
/// tick) and how fast (cells/s).
struct Run {
    cells: Vec<(MatId, Cell, bool)>,
    /// (A big one, for the screen: its number, and each cell's material and
    /// where it was lifted from, bottom first; see `drawn_runs`.)
    id: u64,
    draw: Option<std::sync::Arc<[(Cell, MatId)]>>,
    /// Rock caving into a void (see cave.rs): it lands swollen, `pores`
    /// open cells spread through it (broken rock takes more room than whole
    /// rock), and as cracked rubble, not loose.
    pores: u32,
    cave: bool,
    /// The most cells it falls before it jams and lands where it is
    /// (broken rock wedged between its neighbours: see cave.rs).
    stop: i64,
    base: Cell,
    dn: Cell,
    off: f64,
    prev: f64,
    v: f64,
    alive: bool,
}

impl Run {
    /// Where its cell `k` (0 the bottom) is with its bottom `at` cells down.
    fn cell(&self, at: i64, k: usize) -> Cell {
        let d = at - k as i64;
        (self.base.0 + self.dn.0 * d, self.base.1 + self.dn.1 * d)
    }
}

/// A falling column at least this many cells long is listed for the screen
/// as one (see `drawn_runs`), not cell by cell.
pub const RUN_DRAWN_WHOLE: usize = 256;

/// A big falling column for the screen: its cells (where each was lifted
/// from, and what it is; bottom first) are the same for as long as it
/// falls, so the screen makes their squares once and moves them by `prev`
/// and `off` (cells fallen at the last tick, and now) along `dn` from where
/// its bottom cell was (`base`). Cell k is drawn at base + dn (off - k).
#[derive(Clone)]
pub struct RunDraw {
    pub id: u64,
    pub cells: std::sync::Arc<[(Cell, MatId)]>,
    pub base: Cell,
    pub dn: Cell,
    pub prev: f64,
    pub off: f64,
    /// Not a column but ground already moved, shown falling into place
    /// (see `Pour::show_fall`): each cell where it lies now, drawn `off`
    /// cells back up the way down (`dn`) from there (`base` unused).
    pub settle: bool,
}

/// Ground the simulation has already moved down (a slump closing up the
/// room under it) shown falling there: its cells where they lie now (bottom
/// first, `dn` the way down), drawn `off` cells over that (at the last tick,
/// and now), closing at `v` cells/s under the pouring's pull until it is
/// there.
struct Settling {
    cells: std::sync::Arc<[(Cell, MatId)]>,
    /// (Cells put in it this tick, sealed into `cells` as it steps.)
    open: Vec<(Cell, MatId)>,
    /// (Its number, for the screen: see `RunDraw`.)
    id: u64,
    dn: Cell,
    off: f64,
    prev: f64,
    v: f64,
}

#[derive(Clone, Copy)]
struct Grain {
    p: (f64, f64),
    prev: (f64, f64),
    v: (f32, f32),
    m: MatId,
    /// Where it was lifted from (its colour on screen), and whether it was
    /// loose rubble there (it lands as loose rubble again).
    home: Cell,
    loose: bool,
    age: f32,
    still: u8,
    alive: bool,
}

/// What a tick of pouring did: grains set back into the grid (where, what),
/// and how many were sent up for want of room.
#[derive(Default)]
pub struct PourTick {
    pub landed: Vec<(Cell, MatId, bool)>,
    /// The tops of runs that landed: to settle on from there (a pillar
    /// left standing on a slope pours down it).
    pub tops: Vec<Cell>,
    pub sent_up: usize,
    /// Cells of rock that caved in and came to rest (cracked rubble now).
    pub caved: Vec<Cell>,
    /// Where what came to rest (or was sent up) was lifted from: the ones
    /// still empty are open space now (see `Sim::pour_lifted`).
    pub left: Vec<Cell>,
}

/// No grain.
const NONE: u32 = u32::MAX;
/// Caved rock's gaps are kept (see `Pour::pores`) only deeper than this
/// under the ground as generated (m): nearer the top, ground falling back on
/// it (a fissure charge's heave) settles into them, or it stood several
/// metres proud.
pub(crate) const PORE_DEEP_M: f64 = 12.0;
/// A grid square's state, as the pouring knows it: not looked at yet,
/// open, or holding something.
const UNKNOWN: u8 = 0;
const OPEN: u8 = 1;
const SOLID: u8 = 2;

/// A 64 x 64 square of the grid where grains are: which grain is in each
/// cell, and what the world's grid has there (looked up once a tick at
/// most; the world's lookups, hashed, were most of the pouring's time).
struct Tile {
    occ: Box<[u32; 4096]>,
    ground: Box<[u8; 4096]>,
}

/// The squares of the grid where grains are, by square, and the last one
/// used (most lookups are in the same square as the last).
#[derive(Default)]
struct Grid {
    tiles: Vec<Tile>,
    index: CellMap<u32>,
    last: ((i64, i64), u32),
}

impl Grid {
    fn at(c: Cell) -> ((i64, i64), usize) {
        ((c.0 >> 6, c.1 >> 6), ((c.1 & 63) * 64 + (c.0 & 63)) as usize)
    }

    fn tile(&self, k: (i64, i64)) -> Option<usize> {
        let (lk, li) = self.last;
        if lk == k && (li as usize) < self.tiles.len() {
            return Some(li as usize);
        }
        self.index.get(&k).map(|&i| i as usize)
    }

    fn tile_mut(&mut self, k: (i64, i64)) -> usize {
        if let Some(i) = self.tile(k) {
            self.last = (k, i as u32);
            return i;
        }
        let i = self.tiles.len() as u32;
        self.tiles.push(Tile { occ: Box::new([NONE; 4096]), ground: Box::new([UNKNOWN; 4096]) });
        self.index.insert(k, i);
        self.last = (k, i);
        i as usize
    }

    fn occ(&self, c: Cell) -> u32 {
        let (k, j) = Self::at(c);
        self.tile(k).map_or(NONE, |t| self.tiles[t].occ[j])
    }

    /// `occ`, the square kept handy for the next.
    fn occ_mut(&mut self, c: Cell) -> u32 {
        let (k, j) = Self::at(c);
        match self.tile(k) {
            Some(t) => {
                self.last = (k, t as u32);
                self.tiles[t].occ[j]
            }
            None => NONE,
        }
    }

    fn set_occ(&mut self, c: Cell, g: u32) {
        let (k, j) = Self::at(c);
        let t = self.tile_mut(k);
        self.tiles[t].occ[j] = g;
    }

    /// Whether the world's grid is open at `c` (looked up once a tick).
    fn open(&mut self, w: &World, c: Cell) -> bool {
        let (k, j) = Self::at(c);
        let t = self.tile_mut(k);
        let s = self.tiles[t].ground[j];
        if s != UNKNOWN {
            return s == OPEN;
        }
        let o = w.in_bounds(c.0, c.1) && w.material(c.0, c.1) == VACUUM;
        self.tiles[t].ground[j] = if o { OPEN } else { SOLID };
        o
    }

    fn set_solid(&mut self, c: Cell) {
        let (k, j) = Self::at(c);
        let t = self.tile_mut(k);
        self.tiles[t].ground[j] = SOLID;
    }

    fn clear(&mut self) {
        self.tiles.clear();
        self.index.clear();
        self.last = ((i64::MIN, i64::MIN), NONE);
    }
}

#[derive(Default)]
pub struct Pour {
    grains: Vec<Grain>,
    free: Vec<u32>,
    alive: usize,
    /// Columns falling as one (see `Run`), and their cells in all.
    runs: Vec<Run>,
    /// Ground already moved, shown falling into place (see `Settling`).
    shown: Vec<Settling>,
    run_cells: usize,
    /// Which grain is in each cell, and what the grid has there.
    grid: Grid,
    /// Grains just landed, still drawn a few ticks: where, what, from
    /// where, ticks left.
    ghosts: Vec<(Cell, MatId, Cell, u8)>,
    /// Big columns just landed, still drawn whole a few ticks where they
    /// landed (see `drawn_runs`), and ticks left.
    run_ghosts: Vec<(RunDraw, u8)>,
    tick: u64,
    /// The last big run's number (see `RunDraw`).
    run_ids: u64,
    /// Ground shown settling put in this tick, by its way down and how far
    /// (see `show_fall`).
    shown_fresh: std::collections::HashMap<(Cell, u64), usize>,
    /// (For the log) grains lifted and landed in all.
    pub lifted_n: u64,
    pub landed_n: u64,
    /// The gaps left in rock that caved in (`Run::pores`): broken rock's
    /// bulking, which nothing falls into (loose rubble over it settled into
    /// them column by column, each by its own gaps, and sheared the beds
    /// over a fissure charge into streaks: 2 Dec). One joined to open space
    /// the swarm knows is open space again (`Sim::open_cell_woken`).
    pub pores: crate::swarm::CellBits,
}

/// Length of (x, y) (`f64::hypot` guards against overflow it can't meet
/// here, and was a quarter of the pouring's time).
#[inline]
fn len2(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

fn mid(c: Cell) -> (f64, f64) {
    (c.0 as f64 + 0.5, c.1 as f64 + 0.5)
}

fn cell_of(p: (f64, f64)) -> Cell {
    (p.0.floor() as i64, p.1.floor() as i64)
}

/// The nearest of the eight steps to the unit vector `u`.
fn step8(u: (f64, f64)) -> Cell {
    let s = |x: f64| if x > 0.38 { 1 } else if x < -0.38 { -1 } else { 0 };
    (s(u.0), s(u.1))
}

fn hash(a: u64, b: u64, c: u64) -> u64 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ c.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 32)
}

impl Pour {
    /// Cells pouring, as grains and in falling columns.
    pub fn len(&self) -> usize {
        self.alive + self.run_cells
    }

    pub fn is_empty(&self) -> bool {
        self.alive == 0 && self.run_cells == 0
    }

    /// Whether cells just landed are still drawn where they landed (they
    /// count down only in `step`, which is wanted while any are).
    pub fn has_ghosts(&self) -> bool {
        !self.ghosts.is_empty() || !self.run_ghosts.is_empty()
    }

    /// Room for `n` more cells.
    pub fn room(&self, n: usize) -> bool {
        self.len() + n <= POUR_MAX
    }

    /// Whether a grain or a falling column is in cell `c` (the grid has it
    /// open).
    pub fn holds(&self, c: Cell) -> bool {
        !self.is_empty() && self.grid.occ(c) != NONE
    }

    /// Cells the simulation has just moved `d` cells down (`dn`: one of the
    /// eight steps) all at once, where they are now: shown falling there
    /// from where they were, under the pouring's pull (the ground's pictures
    /// show them where they are; these are drawn over them until they get
    /// there). The simulation's work done at once, only the screen's eased.
    pub fn show_fall(&mut self, cells: Vec<(Cell, MatId)>, dn: Cell, d: f64) {
        if cells.is_empty() || d <= 0.0 {
            return;
        }
        // (With the others moved as far the same way this tick: they fall
        // alike, so they are one for the screen. A slump hands over a
        // stretch of a column at a time, tens of thousands; one each, a
        // 100 Mt fissure charge's slump was listed cell by cell, 200 ms of
        // every publish; 30 Nov.)
        let key = (dn, d.to_bits());
        if let Some(&i) = self.shown_fresh.get(&key) {
            self.shown[i].open.extend(cells);
            return;
        }
        self.run_ids += 1;
        self.shown_fresh.insert(key, self.shown.len());
        self.shown.push(Settling { cells: std::sync::Arc::from(Vec::new()), open: cells, id: self.run_ids, dn, off: d, prev: d, v: 0.0 });
    }

    /// What every cell pouring is made of (they are booked as in the air).
    pub fn mats(&self) -> Vec<MatId> {
        let mut v: Vec<MatId> = self.grains.iter().filter(|g| g.alive).map(|g| g.m).collect();
        for r in self.runs.iter().filter(|r| r.alive) {
            v.extend(r.cells.iter().map(|c| c.0));
        }
        v
    }

    /// Whether ground is still being shown falling into place.
    pub fn showing(&self) -> bool {
        !self.shown.is_empty()
    }

    /// The ground shown falling into place, a tick on.
    pub fn step_shown(&mut self, dt: f64) {
        self.shown_fresh.clear();
        for f in self.shown.iter_mut() {
            if !f.open.is_empty() {
                f.cells = std::sync::Arc::from(std::mem::take(&mut f.open));
            }
            f.prev = f.off;
            let l = ((f.dn.0 * f.dn.0 + f.dn.1 * f.dn.1) as f64).sqrt();
            f.v = (f.v + POUR_G * dt / l).min(POUR_VMAX / l);
            f.off = (f.off - f.v * dt).max(0.0);
        }
        // (Kept a tick at its place, so the last step is drawn too.)
        self.shown.retain(|f| f.prev > 0.0);
    }

    /// A column of cells (bottom first, each over the last, `dn` the way
    /// down, one of the eight steps), already lifted out of the grid and
    /// booked as in the air, set falling as one from rest.
    pub fn add_run(&mut self, cells: &[(Cell, MatId, bool)], dn: Cell) {
        self.add_run_with(cells, dn, 0, false);
    }

    /// `add_run`, for rock caving into a void: it lands with `pores` open
    /// cells spread through it, as cracked rubble (see `Run::pores`).
    pub fn add_run_with(&mut self, cells: &[(Cell, MatId, bool)], dn: Cell, pores: u32, cave: bool) {
        self.add_run_jam(cells, dn, pores, cave, i64::MAX);
    }

    /// `add_run_with`, falling at most `stop` cells (see `Run::stop`).
    pub fn add_run_jam(&mut self, cells: &[(Cell, MatId, bool)], dn: Cell, pores: u32, cave: bool, stop: i64) {
        if cells.is_empty() {
            return;
        }
        let i = self.runs.len() as u32;
        for &(c, _, _) in cells {
            self.grid.set_occ(c, RUN_BIT | i);
        }
        self.run_cells += cells.len();
        self.lifted_n += cells.len() as u64;
        let (id, draw) = if cells.len() >= RUN_DRAWN_WHOLE {
            self.run_ids += 1;
            (self.run_ids, Some(cells.iter().map(|&(c, m, _)| (c, m)).collect::<std::sync::Arc<[(Cell, MatId)]>>()))
        } else {
            (0, None)
        };
        self.runs.push(Run { cells: cells.iter().map(|&(c, m, l)| (m, c, l)).collect(), id, draw, pores, cave, stop, base: cells[0].0, dn, off: 0.0, prev: 0.0, v: 0.0, alive: true });
    }

    /// A grain of `m` (already lifted out of the grid at `c`, booked as in
    /// the air) set moving at `v` (m/s).
    pub fn add(&mut self, c: Cell, m: MatId, loose: bool, v: (f64, f64)) {
        let g = Grain { p: mid(c), prev: mid(c), v: (v.0 as f32, v.1 as f32), m, home: c, loose, age: 0.0, still: 0, alive: true };
        let i = match self.free.pop() {
            Some(i) => {
                self.grains[i as usize] = g;
                i
            }
            None => {
                self.grains.push(g);
                (self.grains.len() - 1) as u32
            }
        };
        self.grid.set_occ(c, i);
        self.alive += 1;
        self.lifted_n += 1;
    }

    /// One tick (`dt` s) of pouring. Grains that come to rest are set into
    /// the grid (booked back out of the air).
    pub fn step(&mut self, w: &mut World, dt: f64) -> PourTick {
        let mut out = PourTick::default();
        self.tick += 1;
        self.run_ghosts.retain_mut(|g| {
            g.1 = g.1.saturating_sub(1);
            g.1 > 0
        });
        self.ghosts.retain_mut(|g| {
            g.3 = g.3.saturating_sub(1);
            g.3 > 0
        });
        if self.is_empty() {
            if !self.grains.is_empty() || !self.runs.is_empty() {
                self.grains.clear();
                self.free.clear();
                self.runs.clear();
                self.grid.clear();
            }
            return out;
        }
        // The squares where grains and falling columns are, made anew: what
        // the world has there is looked up afresh this tick.
        self.grid.clear();
        self.runs.retain(|r| r.alive);
        for ri in 0..self.runs.len() {
            let r = &self.runs[ri];
            let at = r.off.floor() as i64;
            let cs: Vec<Cell> = (0..r.cells.len()).map(|k| r.cell(at, k)).collect();
            for c in cs {
                self.grid.set_occ(c, RUN_BIT | ri as u32);
            }
        }
        for (i, g) in self.grains.iter().enumerate() {
            if g.alive {
                self.grid.set_occ(cell_of(g.p), i as u32);
            }
        }
        self.step_runs(w, dt, &mut out);
        // Lowest first (nearest the centre), sorted by the metre.
        let mut order: Vec<u32> = Vec::with_capacity(self.alive);
        if self.alive > 0 {
            let (mut lo, mut hi) = (i64::MAX, i64::MIN);
            for g in self.grains.iter().filter(|g| g.alive) {
                let r = len2(g.p.0, g.p.1) as i64;
                lo = lo.min(r);
                hi = hi.max(r);
            }
            let span = (hi - lo + 1).max(1) as usize;
            let mut count = vec![0u32; span + 1];
            for g in self.grains.iter().filter(|g| g.alive) {
                count[(len2(g.p.0, g.p.1) as i64 - lo) as usize + 1] += 1;
            }
            for k in 1..=span {
                count[k] += count[k - 1];
            }
            order.resize(self.alive, 0);
            for (i, g) in self.grains.iter().enumerate() {
                if g.alive {
                    let k = (len2(g.p.0, g.p.1) as i64 - lo) as usize;
                    order[count[k] as usize] = i as u32;
                    count[k] += 1;
                }
            }
        }
        for &i in &order {
            let g = &mut self.grains[i as usize];
            g.prev = g.p;
        }
        let h = dt / POUR_SUB as f64;
        for sub in 0..POUR_SUB {
            for &i in &order {
                let i = i as usize;
                if !self.grains[i].alive {
                    continue;
                }
                self.move_grain(w, i, h, sub as u64);
                let g = self.grains[i];
                // Set back into the ground once still, on ground (not on a
                // grain: set down on grains that then moved on, it was left
                // hanging, and lifted again). Lowest first, so a still heap
                // goes down into the ground from the bottom up in one step.
                // (At the body's very middle, down is nowhere: down a chasm
                // all the way, it would jitter there for good.)
                let at_core = g.p.0 * g.p.0 + g.p.1 * g.p.1 < 9.0;
                if (g.still >= POUR_STILL && self.on_ground(w, g.p)) || g.age > POUR_AGE_MAX || at_core {
                    self.set_down(w, i, &mut out);
                }
            }
        }
        out
    }

    /// The falling columns one tick on, lowest first: each falls as one
    /// until its bottom meets something, and then lands packed where it is
    /// (its top splashing off as grains if it came down hard).
    fn step_runs(&mut self, w: &mut World, dt: f64, out: &mut PourTick) {
        if self.runs.is_empty() {
            return;
        }
        let mut order: Vec<usize> = (0..self.runs.len()).collect();
        order.sort_by_key(|&i| {
            let r = &self.runs[i];
            let c = r.cell(r.off.floor() as i64, 0);
            c.0 * c.0 + c.1 * c.1
        });
        for &ri in &order {
            self.runs[ri].prev = self.runs[ri].off;
        }
        let h = dt / POUR_SUB as f64;
        for _ in 0..POUR_SUB {
            for &ri in &order {
                if !self.runs[ri].alive {
                    continue;
                }
                let (dn, len) = (self.runs[ri].dn, self.runs[ri].cells.len());
                let l = ((dn.0 * dn.0 + dn.1 * dn.1) as f64).sqrt();
                let v = (self.runs[ri].v + POUR_G * h / l).min(POUR_VMAX / l);
                let off = self.runs[ri].off;
                let want = off + v * h;
                let (from, to) = (off.floor() as i64, want.floor() as i64);
                // Its bottom down cell by cell, while there is room.
                let mut at = from;
                let mut landed = false;
                let stop = self.runs[ri].stop;
                while at < to {
                    let next = self.runs[ri].cell(at + 1, 0);
                    if at < stop && self.free_cell(w, next) {
                        // (The bottom moves on, the top cell is left.)
                        let top = self.runs[ri].cell(at, len - 1);
                        self.grid.set_occ(top, NONE);
                        self.grid.set_occ(next, RUN_BIT | ri as u32);
                        at += 1;
                    } else {
                        landed = true;
                        break;
                    }
                }
                let r = &mut self.runs[ri];
                if landed {
                    r.off = at as f64;
                    let impact = r.v * l;
                    r.v = 0.0;
                    self.land_run(w, ri, impact, out);
                } else {
                    r.off = want;
                    r.v = v;
                }
            }
        }
    }

    /// Run `ri` set down packed where it is; the top `impact` (m/s) times
    /// SPLASH_PER_MPS of it (at most a quarter) splashing off as grains.
    fn land_run(&mut self, w: &mut World, ri: usize, impact: f64, out: &mut PourTick) {
        let at = self.runs[ri].off.floor() as i64;
        let n = self.runs[ri].cells.len();
        let cave = self.runs[ri].cave;
        // (Caving rock lands swollen and doesn't splash.)
        let splash = if cave { 0 } else { ((impact * SPLASH_PER_MPS) as usize).min(n / 4) };
        let dn = self.runs[ri].dn;
        let side = (-dn.1, dn.0);
        // Where each of its cells comes to rest: packed, or with its pores
        // through it (as far as the room over it, where it fell from, is
        // still open).
        let mut pores = self.runs[ri].pores as usize;
        while pores > 0 && !(n..n + pores).all(|j| self.free_cell(w, self.runs[ri].cell(at, j)) || self.grid.occ(self.runs[ri].cell(at, j)) == (RUN_BIT | ri as u32)) {
            pores -= 1;
        }
        let span = n + pores;
        // In pockets of two to five cells at random heights in its top part,
        // as broken rock's gaps are (spread one by one, evenly or jittered,
        // every column read as a line of dashes: 30 Nov).
        let b0 = self.runs[ri].base;
        let mut open = vec![false; span];
        let (mut left, mut k) = (pores, 0u64);
        while left > 0 && k < 96 {
            let h = hash(b0.0 as u64, b0.1 as u64, k);
            k += 1;
            let size = (2 + (h % 4) as usize).min(left);
            // (In its top part, under the roof it fell from, where the next
            // cave-in would start: spread all through it, the caved ground
            // read as dark streaks.)
            let low = span - (span * 2 / 5).max(pores + 2).min(span);
            let start = low + ((h >> 8) as usize) % (span - low - size + 1).max(1);
            if (start..start + size).all(|j| !open[j]) {
                open[start..start + size].iter_mut().for_each(|o| *o = true);
                left -= size;
            }
        }
        let mut slot = Vec::with_capacity(n);
        for (j, &o) in open.iter().enumerate() {
            if !o && slot.len() < n {
                slot.push(j as i64);
            }
        }
        while slot.len() < n {
            slot.push(slot.last().map_or(0, |l| l + 1));
        }
        let cells: Vec<(Cell, MatId, Cell, bool)> = (0..n).map(|k| (self.runs[ri].cell(at, slot[k] as usize), self.runs[ri].cells[k].0, self.runs[ri].cells[k].1, self.runs[ri].cells[k].2 && !cave)).collect();
        self.runs[ri].alive = false;
        self.run_cells -= n;
        // (A big one stays on the screen whole where it landed a few ticks,
        // as one, not cell by cell: see `drawn_runs`.)
        let whole = self.runs[ri].draw.is_some();
        if let Some(d) = self.runs[ri].draw.clone() {
            let r = &self.runs[ri];
            let at = r.off.floor();
            self.run_ghosts.push((RunDraw { id: r.id, cells: d, base: r.base, dn: r.dn, prev: at, off: at, settle: false }, GHOST_TICKS));
        }
        for &(c, _, _, _) in &cells {
            self.grid.set_occ(c, NONE);
        }
        if n > splash {
            out.tops.push(cells[n - splash - 1].0);
        }
        // (Set into the world all at once: see `World::land_many`.)
        let set: Vec<(Cell, MatId)> = cells[..n - splash].iter().map(|&(c, m, _, _)| (c, m)).collect();
        let landed = w.land_many(&set);
        // (Its gaps kept as such, deep in the ground: see `pores`.)
        if cave {
            let (at, r) = (at, &self.runs[ri]);
            let gaps: Vec<Cell> = open.iter().enumerate().filter(|e| *e.1).map(|(j, _)| r.cell(at, j)).collect();
            for g in gaps {
                let (fx, fy) = (g.0 as f64 + 0.5, g.1 as f64 + 0.5);
                let l = fx.hypot(fy).max(1.0);
                if w.material(g.0, g.1) == crate::materials::VACUUM && w.planet.surface_radius(fx / l, fy / l) - l > PORE_DEEP_M {
                    self.pores.insert(g);
                }
            }
        }
        for (k, &(c, m, home, loose)) in cells.iter().enumerate() {
            if k >= n - splash {
                // Splashing off aside, either way, as fast as a share of
                // the fall.
                let sg = if hash(c.0 as u64, c.1 as u64, self.tick) & 1 == 0 { 1.0 } else { -1.0 };
                let sv = impact * (0.15 + 0.1 * (k + splash - n) as f64 / splash.max(1) as f64) * sg;
                let i = self.add_grain(c, m, home, loose, (side.0 as f64 * sv, side.1 as f64 * sv));
                self.grains[i].age = 0.0;
                continue;
            }
            if landed[k] {
                self.grid.set_solid(c);
                self.landed_n += 1;
                out.landed.push((c, m, loose));
                if cave {
                    out.caved.push(c);
                }
                out.left.push(home);
                if !whole {
                    self.ghosts.push((c, m, home, GHOST_TICKS));
                }
            } else {
                // (Its cell taken meanwhile: it goes on as a grain.)
                self.add_grain(c, m, home, loose, (0.0, 0.0));
            }
        }
    }

    /// A grain of `m` in open cell `c` (lifted from `home`), moving at `v`.
    fn add_grain(&mut self, c: Cell, m: MatId, home: Cell, loose: bool, v: (f64, f64)) -> usize {
        let g = Grain { p: mid(c), prev: mid(c), v: (v.0 as f32, v.1 as f32), m, home, loose, age: 0.0, still: 0, alive: true };
        let i = match self.free.pop() {
            Some(i) => {
                self.grains[i as usize] = g;
                i
            }
            None => {
                self.grains.push(g);
                (self.grains.len() - 1) as u32
            }
        };
        self.grid.set_occ(c, i);
        self.alive += 1;
        i as usize
    }

    /// Whether the cell under `p` is ground (the grid's, not a grain).
    fn on_ground(&mut self, w: &World, p: (f64, f64)) -> bool {
        let r = len2(p.0, p.1).max(1.0);
        let dn = step8((-p.0 / r, -p.1 / r));
        let c = cell_of(p);
        let b = (c.0 + dn.0, c.1 + dn.1);
        self.grid.occ_mut(b) == NONE && !self.grid.open(w, b)
    }

    fn free_cell(&mut self, w: &World, c: Cell) -> bool {
        self.grid.occ_mut(c) == NONE && self.grid.open(w, c) && !self.pores.contains(&c)
    }

    fn go(&mut self, i: usize, from: Cell, to: Cell) {
        self.grid.set_occ(from, NONE);
        self.grid.set_occ(to, i as u32);
    }

    /// One short step for grain `i`.
    fn move_grain(&mut self, w: &World, i: usize, h: f64, sub: u64) {
        let mut g = self.grains[i];
        g.age += h as f32;
        let r = len2(g.p.0, g.p.1).max(1.0);
        let u = (-g.p.0 / r, -g.p.1 / r);
        let s = (-u.1, u.0);
        let (dn, sd) = (step8(u), step8(s));
        // Falling: its pull, its speed kept under the most.
        let mut v = (g.v.0 as f64 + u.0 * POUR_G * h, g.v.1 as f64 + u.1 * POUR_G * h);
        let sp = len2(v.0, v.1);
        if sp > POUR_VMAX {
            v = (v.0 * POUR_VMAX / sp, v.1 * POUR_VMAX / sp);
        }
        // Along its way half a cell at a time, until something is in it.
        let d = (v.0 * h, v.1 * h);
        let n = ((len2(d.0, d.1) / 0.5).ceil() as usize).max(1);
        let start = cell_of(g.p);
        let mut cur = start;
        let mut pos = g.p;
        let mut hit = false;
        let mut blocker = None;
        // (Lying still on something: it stays put, rather than creeping
        // down within its cell a little every step and never counting as
        // still.)
        // (Not if what it lies on is a grain starting to fall: a heap of
        // grains goes down together, not a grain at a time from the bottom.)
        let under = (cur.0 + dn.0, cur.1 + dn.1);
        let resting = g.still > 0 && !self.free_cell(w, under) && {
            let o = self.grid.occ_mut(under);
            o == NONE || (o & RUN_BIT == 0 && {
                let og = self.grains[o as usize];
                (og.v.0 as f64 * u.0 + og.v.1 as f64 * u.1) < 0.5
            })
        };
        if resting {
            hit = true;
            v = (0.0, 0.0);
        }
        for k in 1..=n {
            if resting {
                break;
            }
            let t = k as f64 / n as f64;
            let q_pos = (g.p.0 + d.0 * t, g.p.1 + d.1 * t);
            let q = cell_of(q_pos);
            if q != cur {
                if self.free_cell(w, q) {
                    self.go(i, cur, q);
                    cur = q;
                } else {
                    hit = true;
                    // (Only a grain right under it: one beside it, met going
                    // aside, just stops it going aside.)
                    let o = self.grid.occ(q);
                    blocker = (o != NONE && q == (cur.0 + dn.0, cur.1 + dn.1)).then_some(o);
                    break;
                }
            }
            pos = q_pos;
        }
        // Run into a grain that is itself on the move: it goes along behind
        // it at its speed, not as if it had landed (taken for ground, a
        // falling mass jostled and braked itself to a crawl).
        if let Some(j) = blocker {
            let (alive, ov) = if j & RUN_BIT != 0 {
                let r = &self.runs[(j & !RUN_BIT) as usize];
                let l = ((r.dn.0 * r.dn.0 + r.dn.1 * r.dn.1) as f64).sqrt();
                (r.alive, (r.dn.0 as f64 * r.v * l, r.dn.1 as f64 * r.v * l))
            } else {
                let o = self.grains[j as usize];
                (o.alive, (o.v.0 as f64, o.v.1 as f64))
            };
            let von = ov.0 * u.0 + ov.1 * u.1;
            if alive && von > 0.5 {
                let vn = (v.0 * u.0 + v.1 * u.1).min(von.max(0.0));
                let vt = v.0 * s.0 + v.1 * s.1;
                v = (u.0 * vn + s.0 * vt * 0.9, u.1 * vn + s.1 * vt * 0.9);
                // (Kept within its own cell.)
                let c = mid(cur);
                g.p = (pos.0.clamp(c.0 - 0.49, c.0 + 0.49), pos.1.clamp(c.1 - 0.49, c.1 + 0.49));
                g.v = (v.0 as f32, v.1 as f32);
                g.still = 0;
                self.grains[i] = g;
                return;
            }
        }
        if hit {
            let vn = (v.0 * u.0 + v.1 * u.1) as f32;
            let mut vt = (v.0 * s.0 + v.1 * s.1) as f32;
            let below = (cur.0 + dn.0, cur.1 + dn.1);
            let mut moved = false;
            if self.free_cell(w, below) {
                // Struck aside, with room under it: it falls on, its speed
                // aside gone.
                v = (u.0 * vn as f64, u.1 * vn as f64);
                pos = mid(cur);
            } else {
                // On something: down a slope if it can (either side, the
                // way it was going first, else at random), its fall turned
                // aside down it.
                let rnd = if hash(i as u64, self.tick, sub) & 1 == 0 { 1.0 } else { -1.0 };
                let pref = if vt.abs() > 0.5 { vt.signum() } else { rnd };
                for sg in [pref, -pref] {
                    let k = sg as i64;
                    let side = (cur.0 + sd.0 * k, cur.1 + sd.1 * k);
                    let dg = (side.0 + dn.0, side.1 + dn.1);
                    if self.free_cell(w, side) && self.free_cell(w, dg) {
                        self.go(i, cur, dg);
                        cur = dg;
                        vt = sg * vt.abs().max(vn.max(0.0) * POUR_SPLASH).min(POUR_RUN);
                        // (Not pushed out over a drop: tried 8 Dec for a
                        // kinetic rod's steep heap, which it did not cure,
                        // grains pushed across narrow slots never came to
                        // rest and tunnelers stalled at the magma layer;
                        // taken out 9 Dec.)
                        moved = true;
                        break;
                    }
                }
                // Broken rock rests well under 45 degrees: at the top of a
                // step two across, two over and one down (as
                // `Sim::settle` does; at 45 a big blast's fallen-back
                // heaps stood as spikes: 7 Dec).
                if !moved && self.free_cell(w, (cur.0 - dn.0, cur.1 - dn.1)) {
                    for sg in [pref, -pref] {
                        let k = sg as i64;
                        let side = (cur.0 + sd.0 * k, cur.1 + sd.1 * k);
                        let side2 = (cur.0 + sd.0 * 2 * k, cur.1 + sd.1 * 2 * k);
                        let dg2 = (side2.0 + dn.0, side2.1 + dn.1);
                        if self.free_cell(w, side) && self.free_cell(w, side2) && self.free_cell(w, dg2) {
                            self.go(i, cur, dg2);
                            cur = dg2;
                            vt = sg * vt.abs().max(vn.max(0.0) * POUR_SPLASH).min(POUR_RUN);
                            moved = true;
                            break;
                        }
                    }
                }
                // Nor does it rest on a slope steeper than broken rock
                // rests at (POUR_STOP_DEG, a few degrees either way by
                // place): open along the top of it for a few cells, the
                // ground there dropping away faster than that, it goes a
                // cell along toward the drop. (Resting wherever its next
                // step was blocked, grains came to rest on 45 degree
                // staircases, and a slope lifted to slide came back as
                // steep as it was; the accuracy critic, 9 Dec: a grain may
                // set down only below the stop angle.)
                // (In its first POUR_STOP_AGE s only: on and on, grains in a
                // narrow slot stepped back and forth and a collapse never
                // came to rest.)
                if !moved && g.age < POUR_STOP_AGE && self.free_cell(w, (cur.0 - dn.0, cur.1 - dn.1)) {
                    let vary = POUR_STOP_VARY * (2.0 * crate::noise::unit(crate::noise::hash(0x57A9, cur.0 >> 3, cur.1 >> 3, 0)) as f32 - 1.0);
                    let tan = (POUR_STOP_DEG + vary).to_radians().tan();
                    'way: for sg in [pref, -pref] {
                        let k = sg as i64;
                        for j in 1..=POUR_STOP_LOOK {
                            let side = (cur.0 + sd.0 * k * j, cur.1 + sd.1 * k * j);
                            if !self.free_cell(w, side) {
                                break;
                            }
                            // (How far the ground drops there under this level.)
                            let mut drop = 0;
                            let mut q = (side.0 + dn.0, side.1 + dn.1);
                            while drop < POUR_STOP_LOOK + 2 && self.free_cell(w, q) {
                                drop += 1;
                                q = (q.0 + dn.0, q.1 + dn.1);
                            }
                            if drop as f32 > tan * j as f32 {
                                let first = (cur.0 + sd.0 * k, cur.1 + sd.1 * k);
                                self.go(i, cur, first);
                                cur = first;
                                vt = sg * vt.abs().max(POUR_STOP_STEP);
                                moved = true;
                                break 'way;
                            }
                        }
                    }
                }
                let mut vn2 = if moved { vn.max(0.0) * 0.3 } else { 0.0 };
                if !moved {
                    // Flat under it: a liquid runs on aside; else it stops.
                    // (Only at the top: buried in a heap it just settles;
                    // run on everywhere, a heap sloshed about as a sponge
                    // full of holes and never came to rest.)
                    // (And only on pouring ground, a heap still on the move:
                    // on ground at rest it stops where it lands, as thrown
                    // ground comes down near where it was; running on over
                    // bare ground, it skated off tens of metres.)
                    let over = (cur.0 - dn.0, cur.1 - dn.1);
                    let on_pour = self.grid.occ_mut(below) != NONE;
                    if g.age < POUR_FLUID_S && on_pour && self.free_cell(w, over) {
                        if vt.abs() < 1.0 {
                            vt = pref * POUR_RUN;
                        }
                        let k = vt.signum() as i64;
                        let side = (cur.0 + sd.0 * k, cur.1 + sd.1 * k);
                        if self.free_cell(w, side) {
                            self.go(i, cur, side);
                            cur = side;
                            moved = true;
                            vt *= POUR_FRICTION;
                        } else {
                            vt = -vt * 0.5;
                        }
                    } else {
                        vt *= 0.5;
                    }
                    vn2 = 0.0;
                }
                v = (u.0 * vn2 as f64 + s.0 * vt as f64, u.1 * vn2 as f64 + s.1 * vt as f64);
                pos = mid(cur);
            }
            g.still = if moved { 0 } else { g.still.saturating_add(1) };
        } else if cur != start {
            g.still = 0;
        }
        g.p = pos;
        g.v = (v.0 as f32, v.1 as f32);
        self.grains[i] = g;
    }

    /// Grain `i` set back into the grid where it is (or, its cell taken by
    /// something else meanwhile, the nearest open cell over it; with none,
    /// sent up to the swarm in space).
    fn set_down(&mut self, w: &mut World, i: usize, out: &mut PourTick) {
        let g = self.grains[i];
        let c = cell_of(g.p);
        self.grid.set_occ(c, NONE);
        self.grains[i].alive = false;
        self.free.push(i as u32);
        self.alive -= 1;
        self.landed_n += 1;
        let mut at = None;
        if w.land_cell(c.0, c.1, g.m) {
            at = Some(c);
        } else {
            let r = len2(g.p.0, g.p.1).max(1.0);
            let up = step8((g.p.0 / r, g.p.1 / r));
            let mut q = c;
            for _ in 0..64 {
                q = (q.0 + up.0, q.1 + up.1);
                if self.grid.occ(q) == NONE && w.land_cell(q.0, q.1, g.m) {
                    at = Some(q);
                    break;
                }
            }
        }
        out.left.push(g.home);
        match at {
            Some(t) => {
                self.grid.set_solid(t);
                out.landed.push((t, g.m, g.loose));
                self.ghosts.push((t, g.m, g.home, GHOST_TICKS));
            }
            None => {
                w.send_up_aloft(g.m);
                out.sent_up += 1;
            }
        }
    }

    /// Every grain set down at once (before a save).
    pub fn settle_all(&mut self, w: &mut World, blocked: &crate::swarm::CellSet) -> PourTick {
        let mut out = PourTick::default();
        self.drop_down(w, blocked, &|_| true, &mut out);
        self.ghosts.clear();
        self.run_ghosts.clear();
        out
    }

    /// What is pouring out of sight (`seen`: whether a cell is in sight)
    /// comes straight down where it would land, at once (as thrown rock out
    /// of sight does).
    pub fn land_unseen(&mut self, w: &mut World, seen: &dyn Fn(Cell) -> bool) -> PourTick {
        let mut out = PourTick::default();
        if !self.is_empty() {
            self.drop_down(w, &crate::swarm::CellSet::default(), seen, &mut out);
        }
        out
    }

    /// Every run and grain whose cell `pick` picks, straight down as far as
    /// it would fall (not into `blocked` cells: rock in the air there), and
    /// set down there, lowest first. (Set down where it hung, a run caught
    /// falling before a save was left in the air.)
    fn drop_down(&mut self, w: &mut World, blocked: &crate::swarm::CellSet, pick: &dyn Fn(Cell) -> bool, out: &mut PourTick) {
        let mut order: Vec<usize> = (0..self.runs.len()).filter(|&i| self.runs[i].alive && pick(self.runs[i].cell(self.runs[i].off.floor() as i64, 0))).collect();
        order.sort_by_key(|&i| {
            let r = &self.runs[i];
            let c = r.cell(r.off.floor() as i64, 0);
            c.0 * c.0 + c.1 * c.1
        });
        for ri in order {
            let len = self.runs[ri].cells.len();
            let mut at = self.runs[ri].off.floor() as i64;
            for _ in 0..100_000 {
                let next = self.runs[ri].cell(at + 1, 0);
                if at >= self.runs[ri].stop || blocked.contains(&next) || !self.free_cell(w, next) {
                    break;
                }
                let top = self.runs[ri].cell(at, len - 1);
                self.grid.set_occ(top, NONE);
                self.grid.set_occ(next, RUN_BIT | ri as u32);
                at += 1;
            }
            self.runs[ri].off = at as f64;
            self.land_run(w, ri, 0.0, out);
        }
        let mut gorder: Vec<usize> = (0..self.grains.len()).filter(|&i| self.grains[i].alive && pick(cell_of(self.grains[i].p))).collect();
        gorder.sort_by(|&a, &b| {
            let (pa, pb) = (self.grains[a].p, self.grains[b].p);
            (pa.0 * pa.0 + pa.1 * pa.1).total_cmp(&(pb.0 * pb.0 + pb.1 * pb.1))
        });
        for i in gorder {
            let p = self.grains[i].p;
            let r = len2(p.0, p.1).max(1.0);
            let dn = step8((-p.0 / r, -p.1 / r));
            let mut c = cell_of(p);
            for _ in 0..100_000 {
                let b = (c.0 + dn.0, c.1 + dn.1);
                if blocked.contains(&b) || !self.free_cell(w, b) {
                    break;
                }
                self.go(i, c, b);
                c = b;
            }
            self.grains[i].p = mid(c);
            self.set_down(w, i, out);
        }
    }

    /// The grains for the screen (`dt`: a tick, s): each from where it was
    /// at the last tick, at the speed that brings it to where it is now; and
    /// the grains just landed, where they landed.
    pub fn drawn(&self, dt: f64) -> Vec<AirCell> {
        self.drawn_but(dt, false)
    }

    /// The big falling columns for the screen, each as one (see `RunDraw`).
    pub fn drawn_runs(&self) -> Vec<RunDraw> {
        self.runs
            .iter()
            .filter(|r| r.alive)
            .filter_map(|r| r.draw.as_ref().map(|d| RunDraw { id: r.id, cells: d.clone(), base: r.base, dn: r.dn, prev: r.prev, off: r.off, settle: false }))
            .chain(self.run_ghosts.iter().map(|g| g.0.clone()))
            .chain(self.shown.iter().filter(|f| f.cells.len() >= RUN_DRAWN_WHOLE).map(|f| RunDraw { id: f.id, cells: f.cells.clone(), base: (0, 0), dn: f.dn, prev: f.prev, off: f.off, settle: true }))
            .collect()
    }

    /// `drawn`, less the big falling columns when `whole_runs` (the screen
    /// has them from `drawn_runs`).
    pub fn drawn_but(&self, dt: f64, whole_runs: bool) -> Vec<AirCell> {
        self.drawn_but_at(dt, whole_runs, 1)
    }

    /// `drawn_but`, the ground shown falling zoomed out (see `show_fall`)
    /// drawn as squares of the screen's block `block` (about a pixel): one
    /// for each block of that grid its cells are in, the rest left out. (Cell
    /// by cell, a 10 Gt crater's walls falling in were 35 ms a second of the
    /// simulation's own thread listing cells a twenty-fourth of a pixel
    /// across; 1 Dec.)
    pub fn drawn_but_at(&self, dt: f64, whole_runs: bool, block: i64) -> Vec<AirCell> {
        let mut out = Vec::with_capacity(self.alive + self.run_cells + self.ghosts.len());
        let b = block.clamp(1, 32);
        let half = 0.5 * (b - 1) as f64;
        let mut taken: std::collections::HashSet<((i64, i64), u64)> = Default::default();
        for (fi, f) in self.shown.iter().enumerate().filter(|(_, f)| !(whole_runs && f.cells.len() >= RUN_DRAWN_WHOLE)) {
            let (dx, dy) = (f.dn.0 as f64, f.dn.1 as f64);
            let (vx, vy) = ((dx * (f.prev - f.off) / dt) as f32, (dy * (f.prev - f.off) / dt) as f32);
            for &(c, m) in f.cells.iter() {
                if b == 1 {
                    let p = mid(c);
                    out.push(AirCell { x: p.0 - dx * f.prev, y: p.1 - dy * f.prev, angle: 0.0, home: c, m, vx, vy, spin: 0.0, between: true, size: 1 });
                    continue;
                }
                // (One square for each block a fall's cells are in, at the
                // block's middle: each fall has its own, as they move apart.)
                let k = (c.0.div_euclid(b), c.1.div_euclid(b));
                if !taken.insert((k, fi as u64)) {
                    continue;
                }
                let (x, y) = ((k.0 * b) as f64 + 0.5 + half, (k.1 * b) as f64 + 0.5 + half);
                out.push(AirCell { x: x - dx * f.prev, y: y - dy * f.prev, angle: 0.0, home: (k.0 * b, k.1 * b), m, vx, vy, spin: 0.0, between: true, size: b as u8 });
            }
        }
        // (The falling columns side by side on all cores: a big collapse is
        // hundreds of thousands of cells, listed every tick; one by one it
        // was 30 ms of every tick.)
        let run_cells = |r: &Run, out: &mut Vec<AirCell>| {
            let (dx, dy) = (r.dn.0 as f64, r.dn.1 as f64);
            let (vx, vy) = ((dx * (r.off - r.prev) / dt) as f32, (dy * (r.off - r.prev) / dt) as f32);
            let b = mid(r.base);
            for (k, &(m, home, _)) in r.cells.iter().enumerate() {
                let d = r.prev - k as f64;
                out.push(AirCell { x: b.0 + dx * d, y: b.1 + dy * d, angle: 0.0, home, m, vx, vy, spin: 0.0, between: true, size: 1 });
            }
        };
        if self.run_cells >= 50_000 {
            use rayon::prelude::*;
            let parts: Vec<Vec<AirCell>> = self
                .runs
                .par_chunks(64)
                .map(|rs| {
                    let mut v = Vec::new();
                    for r in rs.iter().filter(|r| r.alive && !(whole_runs && r.draw.is_some())) {
                        run_cells(r, &mut v);
                    }
                    v
                })
                .collect();
            for p in parts {
                out.extend(p);
            }
        } else {
            for r in self.runs.iter().filter(|r| r.alive && !(whole_runs && r.draw.is_some())) {
                run_cells(r, &mut out);
            }
        }
        for g in self.grains.iter().filter(|g| g.alive) {
            out.push(AirCell { x: g.prev.0, y: g.prev.1, angle: 0.0, home: g.home, m: g.m, vx: ((g.p.0 - g.prev.0) / dt) as f32, vy: ((g.p.1 - g.prev.1) / dt) as f32, spin: 0.0, between: true, size: 1 });
        }
        for &(c, m, home, _) in &self.ghosts {
            let p = mid(c);
            out.push(AirCell { x: p.0, y: p.1, angle: 0.0, home, m, vx: 0.0, vy: 0.0, spin: 0.0, between: true, size: 1 });
        }
        out
    }
}
