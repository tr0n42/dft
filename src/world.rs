//! The world store: the generated body plus a sparse quadtree of changes.
//!
//! Every node the swarm has touched has an entry. Untouched regions have none
//! below their nearest touched ancestor and are answered by the generator.
//! Each entry carries the cells of each material it still holds, so any
//! region's remaining content is a single read, and a parent always equals the
//! sum of its four children.
//!
//! How totals stay consistent from the first estimate to exact cells:
//! - The root starts with the body's estimate.
//! - When a node is first opened, its children get their own estimates, scaled
//!   so that together they add up exactly to the parent.
//! - When a 64 x 64 leaf is first generated cell by cell, its real counts
//!   replace its share. The difference is booked in the ledger as a
//!   reconciliation and passed up to every ancestor.
//!
//! Entries collapse: a leaf that is fully mined becomes Empty and drops its
//! cells, and four Empty children merge into an Empty parent.

use crate::ledger::Ledger;
use crate::materials::{MatId, VACUUM};
use crate::noise::hash;
use crate::planet::Planet;
use crate::totals::{self, LEAF, Node, Tree};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// A fast hash for node keys (already well-spread Morton codes). The standard
/// hash resists attacks we don't face, at several times the cost.
#[derive(Default)]
pub struct NodeHasher(u64);
impl Hasher for NodeHasher {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (v ^ (v >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}
pub type NodeMap<V> = HashMap<u64, V, BuildHasherDefault<NodeHasher>>;

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// Not yet opened: the generator answers, `totals` is this node's share.
    Untouched,
    /// Opened: the four children have entries.
    Split,
    /// A leaf generated cell by cell: 64 x 64 materials, row by row.
    Dense(Box<[MatId]>),
    /// Fully mined or open space.
    Empty,
    /// Filled with one material (settled rubble, later).
    Uniform(MatId),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub state: State,
    /// Cells of each material still here (index 0, vacuum, stays 0).
    pub totals: Vec<f64>,
}

/// A leaf as stored (see `World::leaf_snapshot`): all one material (empty
/// is all vacuum), or cell by cell, row by row.
#[derive(Debug, Clone)]
pub enum LeafSnap {
    Uniform(MatId),
    Dense(std::sync::Arc<[MatId]>),
}

impl LeafSnap {
    /// The material at offset (i, j) in the leaf.
    pub fn at(&self, i: i64, j: i64) -> MatId {
        match self {
            LeafSnap::Uniform(m) => *m,
            LeafSnap::Dense(c) => c[(j * LEAF + i) as usize],
        }
    }
}

pub struct World {
    /// Numbers being tuned live (src/tune.rs): not saved or hashed.
    pub tune: crate::tune::Tune,
    /// Shared, so a renderer can read the generator while the world runs.
    pub planet: std::sync::Arc<Planet>,
    pub tree: Tree,
    pub nodes: NodeMap<Entry>,
    pub ledger: Ledger,
    /// Where cells changed since a renderer last looked; None (the default)
    /// keeps no record. Not part of the world's state or its hash.
    pub track: Option<Track>,
    /// Living plant tissue, by material (empty: nobody is watching). Cells
    /// of it taken away or set down by a falling body are noted in
    /// `life_notes` for the life cycle (src/life.rs) to act on. Not part of
    /// the world's state or its hash.
    pub life_watch: Vec<bool>,
    pub life_notes: LifeNotes,
    /// How cells look beyond their material: a blast's marks (see `Look`),
    /// by leaf, then by cell. Gone when the cell changes. Not part of the
    /// world's state or its hash (the simulation saves them).
    /// (With the swarm's fast hash: the default hash was a few per cent of
    /// a big blast's settling; 29 Nov.)
    pub looks: crate::swarm::CellMap<LeafLooks>,
    /// What the generator gave for untouched cells looked up lately (it is
    /// the slow part of a lookup there, and the same cells are asked about
    /// over and over: water resting in a lake, ground round a flock). An
    /// untouched cell always generates the same, so this never goes stale.
    /// Not part of the world's state or its hash.
    pub gen_cache: GenCache,
    /// Ground eaten out of sight (see `FarCut`): everything further out than
    /// a sector's level is gone. Part of the world's state.
    pub far: FarCut,
    /// Patches of ground being watched for change (see `watch`): a charge's
    /// crater planned during its countdown is checked against what changed
    /// under it when it goes off. Not part of the world's state or its hash.
    pub watches: Vec<Watch>,
}

/// A patch of ground watched for change (`World::watch`): the cells from
/// (x0, y0) to (x1, y1), both ends in, and how many changes were seen in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watch {
    pub id: u64,
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
    pub changed: u64,
}

/// Ground eaten out of sight, a whole stretch of the surface at a time (the
/// swarm's far field, src/far.rs): the body is cut into sectors by angle,
/// and in each one every cell further from the centre than its level is
/// gone. Cells generated cell by cell are emptied when the level comes down
/// past them (`World::far_lower`); untouched ones (still as generated) read
/// as empty above it, so nothing has to be generated to eat it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FarCut {
    /// Each sector's level (distance from the centre, m); INFINITY: not cut.
    /// Sector k covers angles [k, k+1) * TAU / n from +x, counter-clockwise.
    pub levels: Vec<f32>,
    /// Whether any sector is cut (the lookups skip the rest when not).
    pub any: bool,
    /// Bumped whenever a level changes (for a renderer's copy). Not part of
    /// the world's state.
    pub version: u64,
    /// Squared distance from the centre under which nothing is cut (the
    /// lowest level less the deepest pit), for a quick answer.
    pub floor2: f64,
    /// Sectors far from the camera now (the swarm there works as a count,
    /// and loose matter there waits until someone looks: see the sandbox).
    /// Not part of the world's state.
    pub asleep: Vec<bool>,
}

/// How far a far sector's eaten face rises toward a higher neighbour (m),
/// and how deep its pits go below its level.
pub const FAR_RAMP_M: f64 = 400.0;
pub const FAR_PIT_M: f64 = 24.0;

/// Smooth noise in 0..1 along a line (value noise, eased).
#[inline]
fn value_noise(s: f64, salt: u64) -> f64 {
    let i = s.floor();
    let f = s - i;
    let h = |k: f64| (crate::noise::hash(0xFA2C_17, k as i64, 0, salt) >> 11) as f64 / (1u64 << 53) as f64;
    let u = f * f * (3.0 - 2.0 * f);
    h(i) * (1.0 - u) + h(i + 1.0) * u
}

impl FarCut {
    /// Sectors round a body this big: about `width_m` of surface each.
    pub fn new(radius_m: f64, width_m: f64) -> Self {
        let n = ((std::f64::consts::TAU * radius_m / width_m.max(1.0)).round() as usize).max(16);
        FarCut { levels: vec![f32::INFINITY; n], any: false, version: 0, floor2: f64::INFINITY, asleep: Vec::new() }
    }

    /// The sector holding direction (x, y) from the centre.
    #[inline]
    pub fn sector_of(&self, x: f64, y: f64) -> usize {
        let n = self.levels.len();
        let t = y.atan2(x) / std::f64::consts::TAU;
        let t = if t < 0.0 { t + 1.0 } else { t };
        ((t * n as f64) as usize).min(n - 1)
    }

    /// The level of the sector holding (x, y) (INFINITY: not cut).
    #[inline]
    pub fn level_at(&self, x: f64, y: f64) -> f64 {
        if !self.any {
            return f64::INFINITY;
        }
        self.levels[self.sector_of(x, y)] as f64
    }

    /// The highest anything stands in direction (x, y) of a cut sector (its
    /// level, or where a ramp up to a neighbour reaches; INFINITY: not cut).
    #[inline]
    pub fn top_at(&self, x: f64, y: f64) -> f64 {
        if !self.any {
            return f64::INFINITY;
        }
        let n = self.levels.len();
        let k = self.sector_of(x, y);
        let own = self.levels[k] as f64;
        if !own.is_finite() {
            return f64::INFINITY;
        }
        let (l, r) = (self.levels[(k + n - 1) % n] as f64, self.levels[(k + 1) % n] as f64);
        own.max(l.max(r).min(own + FAR_RAMP_M))
    }

    /// Whether cell (x, y) lies in a sector far from the camera.
    #[inline]
    pub fn asleep_at(&self, x: i64, y: i64) -> bool {
        if self.asleep.is_empty() {
            return false;
        }
        let k = self.sector_of(x as f64 + 0.5, y as f64 + 0.5);
        self.asleep.get(k).copied().unwrap_or(false)
    }

    /// Whether cell (x, y) has been eaten out of sight: further out than
    /// its sector's level where it stands. Not one flat level: toward a
    /// higher neighbour the ground rises to meet it (a ramp over half the
    /// sector, never a wall), and the eaten face is pitted as flocks leave
    /// it (wide shallow bowls, small bites). The ramp only ever raises a
    /// sector's own level, so a sector is never cut lower by its
    /// neighbours.
    #[inline]
    pub fn cut(&self, x: i64, y: i64) -> bool {
        self.state(x, y) == 2
    }

    /// Whether any cell of the leaf with corner (x0, y0) (LEAF cells square)
    /// could be other than generated because of the far field: false only
    /// when nothing is cut, or the whole leaf lies under anything cut.
    pub fn touches_leaf(&self, x0: i64, y0: i64) -> bool {
        if !self.any {
            return false;
        }
        let far2 = [(x0, y0), (x0 + LEAF, y0), (x0, y0 + LEAF), (x0 + LEAF, y0 + LEAF)].iter().map(|&(x, y)| (x as f64).powi(2) + (y as f64).powi(2)).fold(0.0, f64::max);
        far2 >= self.floor2
    }

    /// Cell (x, y) as the far field leaves it: 0 in a sector not cut (or
    /// below anything cut), 1 left standing in a cut sector (its plants
    /// went with the surface eaten above it), 2 eaten.
    #[inline]
    pub fn state(&self, x: i64, y: i64) -> u8 {
        if !self.any {
            return 0;
        }
        let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
        if fx * fx + fy * fy < self.floor2 {
            return 0;
        }
        let n = self.levels.len();
        let t = fy.atan2(fx) / std::f64::consts::TAU;
        let t = (if t < 0.0 { t + 1.0 } else { t }) * n as f64;
        let k = (t as usize).min(n - 1);
        let own = self.levels[k] as f64;
        if !own.is_finite() {
            return 0;
        }
        let r2 = fx * fx + fy * fy;
        // (Quick answers well clear of the face: above where a ramp up to
        // either neighbour could reach.)
        let (l, r) = (self.levels[(k + n - 1) % n] as f64, self.levels[(k + 1) % n] as f64);
        let top = own.max(l.max(r).min(own + FAR_RAMP_M));
        if r2 > top * top {
            return 2;
        }
        let low = own - FAR_PIT_M;
        if r2 < low * low {
            return 1;
        }
        let f = t - k as f64;
        let (j, w) = if f < 0.5 { ((k + n - 1) % n, (0.5 - f) * 2.0) } else { ((k + 1) % n, (f - 0.5) * 2.0) };
        let other = (self.levels[j] as f64).min(own + FAR_RAMP_M);
        let w = w * w * (3.0 - 2.0 * w);
        let lvl = if other > own { own + (other - own) * w } else { own };
        // Pits: along the surface (metres round the body, the same either
        // side of a sector's edge), bowls and bites of several sizes.
        let s = t / n as f64 * std::f64::consts::TAU * own.max(1.0);
        let pit = FAR_PIT_M * (0.45 * value_noise(s / 300.0, 1) + 0.3 * value_noise(s / 80.0, 2) + 0.17 * value_noise(s / 15.0, 3) + 0.08 * value_noise(s / 4.0, 4));
        if r2.sqrt() > lvl - pit { 2 } else { 1 }
    }
}

/// See `World::gen_cache`: split in parts by cell, each with its own lock,
/// so the sandbox's threads rarely wait on one another.
pub struct GenCache {
    parts: Vec<std::sync::Mutex<crate::swarm::CellMap<MatId>>>,
}

impl Default for GenCache {
    fn default() -> Self {
        GenCache { parts: (0..GEN_PARTS).map(|_| Default::default()).collect() }
    }
}

/// Parts of the generator cache, and the most cells each keeps (it is
/// emptied when full: about 40 MB in all).
const GEN_PARTS: usize = 16;
const GEN_PART_MAX: usize = 1 << 17;

impl GenCache {
    fn part(&self, x: i64, y: i64) -> &std::sync::Mutex<crate::swarm::CellMap<MatId>> {
        let h = (x.wrapping_mul(0x9E37_79B9) ^ y.wrapping_mul(0x85EB_CA6B)) as u64;
        &self.parts[((h >> 7) as usize) % GEN_PARTS]
    }

    fn get(&self, x: i64, y: i64, make: impl FnOnce() -> MatId) -> MatId {
        let p = self.part(x, y);
        if let Some(&m) = p.lock().unwrap().get(&(x, y)) {
            return m;
        }
        let m = make();
        let mut g = p.lock().unwrap();
        if g.len() >= GEN_PART_MAX {
            g.clear();
        }
        g.insert((x, y), m);
        m
    }
}

/// One leaf's looks (see `Look`): a byte a cell (0: none), from its corner
/// (x0, y0), and how many cells have one. (A map of cells a leaf, as it was,
/// a 100 Mt fissure charge's millions of loosened cells were slow to copy,
/// compare and look through for the screen every publish; 30 Nov.)
#[derive(Clone, PartialEq, Eq)]
pub struct LeafLooks {
    pub x0: i64,
    pub y0: i64,
    pub n: u32,
    cells: Box<[u8]>,
}

impl LeafLooks {
    fn new(x0: i64, y0: i64) -> Self {
        LeafLooks { x0, y0, n: 0, cells: vec![0u8; (LEAF * LEAF) as usize].into_boxed_slice() }
    }

    #[inline]
    fn at(&self, x: i64, y: i64) -> usize {
        ((y - self.y0) * LEAF + (x - self.x0)) as usize
    }

    /// Cell (x, y)'s look (it must be in this leaf).
    #[inline]
    pub fn get(&self, x: i64, y: i64) -> u8 {
        self.cells[self.at(x, y)]
    }

    /// Sets it; whether it changed.
    fn set(&mut self, x: i64, y: i64, v: u8) -> bool {
        let i = self.at(x, y);
        let was = self.cells[i];
        if was == v {
            return false;
        }
        if was == 0 {
            self.n += 1;
        } else if v == 0 {
            self.n -= 1;
        }
        self.cells[i] = v;
        true
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Every cell with a look, and its look.
    pub fn iter(&self) -> impl Iterator<Item = ((i64, i64), u8)> + '_ {
        let (x0, y0) = (self.x0, self.y0);
        self.cells.iter().enumerate().filter(|(_, k)| **k != 0).map(move |(i, &k)| ((x0 + i as i64 % LEAF, y0 + i as i64 / LEAF), k))
    }
}

/// How a cell looks beyond its material, as the sapper proving ground draws
/// what a blast leaves: cracked through, a big piece held together, loose
/// rubble, rubble baked by the heat, molten, and melt cooled to glass.
pub struct Look;
impl Look {
    pub const CRACKED: u8 = 1;
    pub const HELD: u8 = 2;
    pub const RUBBLE: u8 = 3;
    pub const BAKED: u8 = 4;
    pub const MELT: u8 = 5;
    pub const GLASS: u8 = 6;
    /// Ground scorched by a blast's heat flash.
    pub const SCORCHED: u8 = 7;
}

/// What happened to living plant cells since the life cycle last looked.
#[derive(Default, Debug)]
pub struct LifeNotes {
    /// Cells of living tissue taken away (cut, burned, eaten, blown up).
    pub removed: Vec<(i64, i64, MatId)>,
    /// Living tissue set down by a falling body: cut off, it will die.
    pub landed: Vec<(i64, i64, MatId)>,
}

/// Notes kept at most (nobody may be reading them).
const LIFE_NOTES_MAX: usize = 200_000;

/// Changed places, for a renderer: 64 x 64 blocks of cells (cell >> 6) and
/// whole rectangles (x0, x1, y0, y1; ends exclusive) emptied at once; and
/// every cell moved from one place to another (from, to), for the screen to
/// show it going there smoothly between ticks (Benjamin, 3 Dec: ground
/// moving underground stepped at 2 to 3 frames a second; one way for all of
/// it). At most MOVES_MAX kept until taken.
#[derive(Default, Debug)]
pub struct Track {
    pub blocks: std::collections::HashSet<(i64, i64)>,
    pub rects: Vec<[i64; 4]>,
    pub moves: Vec<((i64, i64), (i64, i64))>,
}

/// Moves kept for a renderer at most (see `Track::moves`).
pub const MOVES_MAX: usize = 400_000;

/// Samples per side when estimating a child node, by how far below the root
/// it sits. The few nodes covering big shares of the body are opened rarely
/// and their shares are inherited by everything beneath them, so they get many
/// samples (65,000 for the root's children); the many small ones, about 1,000.
/// (Per level of depth, not size: on a big body the 2 km nodes are small
/// shares, and splitting them was most of the work as the swarm spread.)
fn child_samples(level: u32, root_level: u32) -> i64 {
    match root_level.saturating_sub(level) {
        0..=1 => 256,
        2..=3 => 96,
        _ => 32,
    }
}

pub fn key(n: Node) -> u64 {
    // Level in the top 6 bits, then the Morton code of (ix, iy).
    fn spread(mut v: u64) -> u64 {
        v &= 0x1FFF_FFFF;
        v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
        v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
        v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
        v = (v | (v << 2)) & 0x3333_3333_3333_3333;
        v = (v | (v << 1)) & 0x5555_5555_5555_5555;
        v
    }
    ((n.level as u64) << 58) | spread(n.ix as u64) | (spread(n.iy as u64) << 1)
}

fn nonvacuum(t: &[f64]) -> f64 {
    t[1..].iter().sum()
}

/// Whether a leaf's counts (never negative) hold anything at all: the same
/// answer as `nonvacuum(t) > 0.0`, stopping at the first material found.
fn holds_any(t: &[f64]) -> bool {
    t[1..].iter().any(|&v| v != 0.0)
}

impl World {
    pub fn new(planet: Planet) -> Self {
        Self::shared(std::sync::Arc::new(planet))
    }

    /// A world over a planet someone else also holds (the game's renderer).
    pub fn shared(planet: std::sync::Arc<Planet>) -> Self {
        let tree = Tree::for_planet(&planet);
        let root = tree.root();
        let mut est = totals::estimate(&planet, &tree, root, 1024).cells;
        est[0] = 0.0;
        let initial_kg = est.iter().enumerate().map(|(i, c)| c * planet.mats.get(i as crate::materials::MatId).density).collect();
        let mut nodes = NodeMap::default();
        nodes.insert(key(root), Entry { state: State::Untouched, totals: est });
        World { tune: Default::default(), ledger: Ledger::new(initial_kg), planet, tree, nodes, track: None, life_watch: Vec::new(), life_notes: LifeNotes::default(), looks: Default::default(), gen_cache: GenCache::default(), far: FarCut::default(), watches: Vec::new() }
    }

    /// Note that cell (x, y) changed (if anyone is keeping track).
    #[inline]
    fn mark(&mut self, x: i64, y: i64) {
        if let Some(t) = &mut self.track {
            t.blocks.insert((x >> 6, y >> 6));
        }
        self.watch_note(x, y);
    }

    /// For the renderer only: cell (x, y) looks different, its material
    /// the same (not a change to a watch).
    fn mark_look(&mut self, x: i64, y: i64) {
        if let Some(t) = &mut self.track {
            t.blocks.insert((x >> 6, y >> 6));
        }
    }

    /// A change at cell (x, y), for the watches over it (see `watch`).
    #[inline]
    fn watch_note(&mut self, x: i64, y: i64) {
        for w in self.watches.iter_mut() {
            if x >= w.x0 && x <= w.x1 && y >= w.y0 && y <= w.y1 {
                w.changed += 1;
            }
        }
    }

    /// Start watching the cells from (x0, y0) to (x1, y1) for change; the
    /// watch's id, for `watch_changes` and `unwatch`.
    pub fn watch(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) -> u64 {
        let id = self.watches.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        self.watches.push(Watch { id, x0, y0, x1, y1, changed: 0 });
        id
    }

    /// How many changes a watch has seen (None: no such watch).
    pub fn watch_changes(&self, id: u64) -> Option<u64> {
        self.watches.iter().find(|w| w.id == id).map(|w| w.changed)
    }

    /// Stop a watch.
    pub fn unwatch(&mut self, id: u64) {
        self.watches.retain(|w| w.id != id);
    }

    /// Give cell (x, y) a look (0: none).
    pub fn set_look(&mut self, x: i64, y: i64, look: u8) {
        let k = self.leaf_of(x, y);
        if look == 0 {
            if let Some(l) = self.looks.get_mut(&k) {
                if l.set(x, y, 0) {
                    if l.is_empty() {
                        self.looks.remove(&k);
                    }
                    self.mark_look(x, y);
                }
            }
            return;
        }
        let (x0, y0) = self.leaf_corner(k.0, k.1);
        self.looks.entry(k).or_insert_with(|| LeafLooks::new(x0, y0)).set(x, y, look);
        self.mark_look(x, y);
    }

    /// Many cells given the same look (not 0) at once: as `set_look` for
    /// each, the leaf found once for each run of cells in it (cells given
    /// in rows, as a shell or a band walks them, mostly come in such runs).
    pub fn set_looks(&mut self, cells: &[(i64, i64)], look: u8) {
        debug_assert!(look != 0);
        let mut i = 0;
        while i < cells.len() {
            let k = self.leaf_of(cells[i].0, cells[i].1);
            let mut e = i + 1;
            while e < cells.len() && self.leaf_of(cells[e].0, cells[e].1) == k {
                e += 1;
            }
            let (x0, y0) = self.leaf_corner(k.0, k.1);
            let l = self.looks.entry(k).or_insert_with(|| LeafLooks::new(x0, y0));
            let mut changed = false;
            for &(x, y) in &cells[i..e] {
                changed |= l.set(x, y, look);
            }
            if changed {
                if let Some(t) = &mut self.track {
                    let mut last = None;
                    for &(x, y) in &cells[i..e] {
                        let b = (x >> 6, y >> 6);
                        if last != Some(b) {
                            t.blocks.insert(b);
                            last = Some(b);
                        }
                    }
                }
            }
            i = e;
        }
    }

    /// Cell (x, y)'s look (0: none).
    pub fn look(&self, x: i64, y: i64) -> u8 {
        self.looks.get(&self.leaf_of(x, y)).map_or(0, |l| l.get(x, y))
    }

    /// A changed cell loses its look.
    #[inline]
    fn clear_look(&mut self, x: i64, y: i64) {
        if !self.looks.is_empty() {
            let k = self.leaf_of(x, y);
            if let Some(l) = self.looks.get_mut(&k) {
                l.set(x, y, 0);
                if l.is_empty() {
                    self.looks.remove(&k);
                }
            }
        }
    }

    #[inline]
    fn watched(&self, m: MatId) -> bool {
        self.life_watch.get(m as usize).copied().unwrap_or(false)
    }

    #[inline]
    fn note_removed(&mut self, x: i64, y: i64, from: MatId) {
        if self.watched(from) && self.life_notes.removed.len() < LIFE_NOTES_MAX {
            self.life_notes.removed.push((x, y, from));
        }
    }

    /// Life changing cell (x, y) to `to`: a plant growing into open space or
    /// water, or tissue wilting and rotting. The difference in mass is
    /// taken from (or given back to) the air and water life lives on, and
    /// booked as grown. Not noted for the life cycle. Returns what was there.
    pub fn life_cell(&mut self, x: i64, y: i64, to: MatId) -> Option<MatId> {
        if !self.in_bounds(x, y) || self.material(x, y) == to {
            return None;
        }
        let watch = std::mem::take(&mut self.life_watch);
        let put = self.put(x, y, to);
        self.life_watch = watch;
        let (leaf, from) = put?;
        let mats = &self.planet.mats;
        self.ledger.grown[from as usize] -= mats.get(from).density;
        self.ledger.grown[to as usize] += mats.get(to).density;
        if to == VACUUM {
            self.collapse_from(leaf);
        }
        Some(from)
    }

    fn nm(&self) -> usize {
        self.planet.mats.len()
    }

    /// The node at `level` containing cell (x, y), or None outside the root.
    pub fn node_at(&self, level: u32, x: i64, y: i64) -> Option<Node> {
        let (dx, dy) = (x - self.tree.origin, y - self.tree.origin);
        let side = LEAF << self.tree.root_level;
        if dx < 0 || dy < 0 || dx >= side || dy >= side {
            return None;
        }
        Some(Node { level, ix: dx >> (6 + level), iy: dy >> (6 + level) })
    }

    fn parent(&self, n: Node) -> Option<Node> {
        (n.level < self.tree.root_level).then(|| Node { level: n.level + 1, ix: n.ix >> 1, iy: n.iy >> 1 })
    }

    /// What occupies cell (x, y) now.
    pub fn material(&self, x: i64, y: i64) -> MatId {
        self.material_with(x, y, false)
    }

    /// Like `material`, but where the world is untouched it gives the bare
    /// ground without any plants (cheap: no flora is grown to answer). For
    /// probes that only want the lie of the land.
    pub fn material_bare(&self, x: i64, y: i64) -> MatId {
        self.material_with(x, y, true)
    }

    fn material_with(&self, x: i64, y: i64, bare: bool) -> MatId {
        // Fast path: most lookups land in a leaf that already has its own
        // entry (near the digging). A leaf entry only exists while every
        // ancestor is split, so it is the answer.
        if let Some(n) = self.node_at(0, x, y) {
            if let Some(e) = self.nodes.get(&key(n)) {
                match &e.state {
                    State::Dense(c) => {
                        let (x0, _, y0, _) = self.tree.bounds(n);
                        return c[((y - y0) * LEAF + (x - x0)) as usize];
                    }
                    State::Empty => return VACUUM,
                    State::Uniform(m) => return if self.far.cut(x, y) { VACUUM } else { *m },
                    State::Untouched => return self.untouched(x, y, bare),
                    State::Split => {}
                }
            }
        }
        let mut level = self.tree.root_level;
        loop {
            let n = match self.node_at(level, x, y) {
                Some(n) => n,
                None => return VACUUM,
            };
            match self.nodes.get(&key(n)).map(|e| &e.state) {
                None | Some(State::Untouched) => return self.untouched(x, y, bare),
                Some(State::Empty) => return VACUUM,
                Some(State::Uniform(m)) => return if self.far.cut(x, y) { VACUUM } else { *m },
                Some(State::Dense(c)) => {
                    let (x0, _, y0, _) = self.tree.bounds(n);
                    return c[((y - y0) * LEAF + (x - x0)) as usize];
                }
                Some(State::Split) => level -= 1,
            }
        }
    }

    /// Like `material_bare`, with the bare generated ground (where the cell
    /// is untouched and not eaten out of sight) asked of `made`, a caller's
    /// own cache of `Planet::base_material` (which never changes).
    pub fn material_bare_by(&self, x: i64, y: i64, made: impl FnOnce() -> MatId) -> MatId {
        let untouched = move || if self.far.state(x, y) == 2 { VACUUM } else { made() };
        if let Some(n) = self.node_at(0, x, y) {
            if let Some(e) = self.nodes.get(&key(n)) {
                match &e.state {
                    State::Dense(c) => {
                        let (x0, _, y0, _) = self.tree.bounds(n);
                        return c[((y - y0) * LEAF + (x - x0)) as usize];
                    }
                    State::Empty => return VACUUM,
                    State::Uniform(m) => return if self.far.cut(x, y) { VACUUM } else { *m },
                    State::Untouched => return untouched(),
                    State::Split => {}
                }
            }
        }
        let mut level = self.tree.root_level;
        loop {
            let n = match self.node_at(level, x, y) {
                Some(n) => n,
                None => return VACUUM,
            };
            match self.nodes.get(&key(n)).map(|e| &e.state) {
                None | Some(State::Untouched) => return untouched(),
                Some(State::Empty) => return VACUUM,
                Some(State::Uniform(m)) => return if self.far.cut(x, y) { VACUUM } else { *m },
                Some(State::Dense(c)) => {
                    let (x0, _, y0, _) = self.tree.bounds(n);
                    return c[((y - y0) * LEAF + (x - x0)) as usize];
                }
                Some(State::Split) => level -= 1,
            }
        }
    }

    /// An untouched cell: as generated (plants and all unless `bare`), less
    /// what the far field ate (and, in a sector it cut, without plants:
    /// they went with the surface).
    #[inline]
    fn untouched(&self, x: i64, y: i64, bare: bool) -> MatId {
        match self.far.state(x, y) {
            2 => VACUUM,
            1 => self.planet.base_material(x, y),
            _ if bare => self.planet.base_material(x, y),
            _ => self.gen_cache.get(x, y, || self.planet.material(x, y)),
        }
    }

    /// What occupies cell (x, y), if the store already knows without asking
    /// the generator: None where the cell is still as generated (untouched).
    /// Lets a renderer keep its own cache of generated cells.
    pub fn material_stored(&self, x: i64, y: i64) -> Option<MatId> {
        self.stored(x, y, true)
    }

    /// Whether the whole leaf (LEAF cells square) holding cell (x, y) is
    /// still as generated: nothing stored for it, nothing eaten out of sight
    /// in it, without asking the generator. (Lets a scan skip ground no blast
    /// has reached; performance sub-milestone, 10 Dec.)
    pub fn leaf_untouched(&self, x: i64, y: i64) -> bool {
        let (x0, y0) = (x.div_euclid(LEAF) * LEAF, y.div_euclid(LEAF) * LEAF);
        self.stored(x0, y0, false).is_none() && !self.far.touches_leaf(x0, y0)
    }

    /// Whether nothing is stored for the leaf holding cell (x, y): its cells
    /// are the generator's, less any the far field has eaten (which only
    /// ever makes ground open). Over the generated sky (the surface and the
    /// plants' reach) such a leaf is air. (`leaf_untouched` also asks the far
    /// field, and on a body the swarm eats out of sight that is every leaf
    /// at the surface: a stray scan asked the generator for every cell of
    /// them; 11 Dec.)
    pub fn leaf_unstored(&self, x: i64, y: i64) -> bool {
        let (x0, y0) = (x.div_euclid(LEAF) * LEAF, y.div_euclid(LEAF) * LEAF);
        self.stored(x0, y0, false).is_none()
    }

    /// The cells of the leaf holding cell (x, y), row by row, and its corner,
    /// if it is stored cell by cell (as `material` reads them: the same
    /// answers, its place in the tree looked up once for a whole leaf).
    pub fn leaf_dense(&self, x: i64, y: i64) -> Option<(&[MatId], i64, i64)> {
        let n = self.node_at(0, x, y)?;
        match self.nodes.get(&key(n)) {
            Some(Entry { state: State::Dense(c), .. }) => {
                let (x0, _, y0, _) = self.tree.bounds(n);
                Some((&c[..], x0, y0))
            }
            _ => None,
        }
    }

    /// Whether the leaf holding cell (x, y) is stored and holds nothing but
    /// air (by its own count of what is in it), so a scan can pass over it
    /// without reading its cells. (A big blast's touched leaves high over
    /// its crater, read cell by cell, held a stray scan 80-120 ms every two
    /// seconds: the performance critic, 11 Dec.)
    pub fn leaf_air(&self, x: i64, y: i64) -> bool {
        let (x0, y0) = (x.div_euclid(LEAF) * LEAF, y.div_euclid(LEAF) * LEAF);
        if let Some(n) = self.node_at(0, x0, y0) {
            match self.nodes.get(&key(n)) {
                Some(Entry { state: State::Empty, .. }) => return true,
                Some(Entry { state: State::Uniform(m), .. }) => return *m == VACUUM,
                Some(Entry { state: State::Dense(_), totals }) => return totals.iter().skip(1).all(|&t| t <= 0.0),
                Some(Entry { state: State::Untouched, .. }) => return false,
                _ => {}
            }
        }
        // (Or inside a bigger node that is all open space: a blast's sky
        // over its crater is kept so, and every cell of it was looked up
        // from the top of the tree, one by one.)
        let mut level = self.tree.root_level;
        loop {
            let Some(n) = self.node_at(level, x0, y0) else { return false };
            match self.nodes.get(&key(n)).map(|e| &e.state) {
                Some(State::Empty) => return true,
                Some(State::Uniform(m)) => return *m == VACUUM,
                Some(State::Split) if level > 0 => level -= 1,
                _ => return false,
            }
        }
    }

    /// `material_stored`, with or without ground eaten out of sight (see
    /// `FarCut`) applied to what is still as generated.
    fn stored(&self, x: i64, y: i64, far: bool) -> Option<MatId> {
        let cut = |x: i64, y: i64| far && self.far.cut(x, y);
        if let Some(n) = self.node_at(0, x, y) {
            if let Some(e) = self.nodes.get(&key(n)) {
                match &e.state {
                    State::Dense(c) => {
                        let (x0, _, y0, _) = self.tree.bounds(n);
                        return Some(c[((y - y0) * LEAF + (x - x0)) as usize]);
                    }
                    State::Empty => return Some(VACUUM),
                    State::Uniform(m) => return Some(if cut(x, y) { VACUUM } else { *m }),
                    State::Untouched => return if cut(x, y) { Some(VACUUM) } else { None },
                    State::Split => {}
                }
            }
        }
        let mut level = self.tree.root_level;
        loop {
            let n = self.node_at(level, x, y)?;
            match self.nodes.get(&key(n)).map(|e| &e.state) {
                None | Some(State::Untouched) => return if cut(x, y) { Some(VACUUM) } else { None },
                Some(State::Empty) => return Some(VACUUM),
                Some(State::Uniform(m)) => return Some(if cut(x, y) { VACUUM } else { *m }),
                Some(State::Dense(c)) => {
                    let (x0, _, y0, _) = self.tree.bounds(n);
                    return Some(c[((y - y0) * LEAF + (x - x0)) as usize]);
                }
                Some(State::Split) => level -= 1,
            }
        }
    }

    /// The 64 x 64 cells of the leaf with origin (x0, y0), if it has been
    /// generated cell by cell.
    pub fn dense_leaf(&self, x0: i64, y0: i64) -> Option<&[MatId]> {
        let n = self.node_at(0, x0, y0)?;
        match self.nodes.get(&key(n)).map(|e| &e.state) {
            Some(State::Dense(c)) => Some(c),
            _ => None,
        }
    }

    /// Generate the leaf holding cell (x, y) cell by cell now, if it isn't
    /// yet (as the first change in it would): a blast does this a leaf at a
    /// time ahead of the ground it will throw, so that no one tick pays for
    /// many. True if it had to.
    pub fn generate_leaf(&mut self, x: i64, y: i64) -> bool {
        if self.dense_leaf(x, y).is_some() {
            return false;
        }
        self.leaf_for_edit(x, y).is_some()
    }

    /// The leaf (64 x 64 cells, on the tree's grid) holding cell (x, y).
    pub fn leaf_of(&self, x: i64, y: i64) -> (i64, i64) {
        let o = self.tree.origin;
        ((x - o).div_euclid(LEAF), (y - o).div_euclid(LEAF))
    }

    /// The first cell of leaf (lx, ly).
    pub fn leaf_corner(&self, lx: i64, ly: i64) -> (i64, i64) {
        let o = self.tree.origin;
        (o + lx * LEAF, o + ly * LEAF)
    }

    /// What leaf (lx, ly) holds now, as stored, for a renderer keeping its
    /// own copy: None if it is as generated.
    pub fn leaf_snapshot(&self, lx: i64, ly: i64) -> Option<LeafSnap> {
        let (x0, y0) = self.leaf_corner(lx, ly);
        if let Some(c) = self.dense_leaf(x0, y0) {
            return Some(LeafSnap::Dense(c.into()));
        }
        // (Ground eaten out of sight is left to the renderer: see FarCut.)
        self.stored(x0, y0, false).map(LeafSnap::Uniform)
    }

    /// Every leaf that isn't as generated (for a renderer starting its copy,
    /// as after loading a save).
    pub fn stored_leaves(&self) -> Vec<(i64, i64)> {
        fn unspread(mut v: u64) -> u64 {
            v &= 0x5555_5555_5555_5555;
            v = (v | (v >> 1)) & 0x3333_3333_3333_3333;
            v = (v | (v >> 2)) & 0x0F0F_0F0F_0F0F_0F0F;
            v = (v | (v >> 4)) & 0x00FF_00FF_00FF_00FF;
            v = (v | (v >> 8)) & 0x0000_FFFF_0000_FFFF;
            v = (v | (v >> 16)) & 0x0000_0000_FFFF_FFFF;
            v
        }
        let mut out = Vec::new();
        for (k, e) in &self.nodes {
            if matches!(e.state, State::Untouched | State::Split) {
                continue;
            }
            let level = (k >> 58) as u32;
            let m = k & ((1u64 << 58) - 1);
            let (ix, iy) = (unspread(m) as i64, unspread(m >> 1) as i64);
            let n = 1i64 << level;
            for dy in 0..n {
                for dx in 0..n {
                    out.push((ix * n + dx, iy * n + dy));
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// A reader for many lookups close together: it remembers the last leaf.
    pub fn reader(&self) -> Reader<'_> {
        Reader { w: self, leaf: None }
    }

    /// True if (x, y) lies in a region recorded as Empty (mined out whole, or
    /// open space), without generating anything.
    pub fn in_empty_region(&self, x: i64, y: i64) -> bool {
        // A leaf with its own entry has every ancestor split: the leaf's own
        // state is the answer.
        if let Some(n) = self.node_at(0, x, y) {
            if let Some(e) = self.nodes.get(&key(n)) {
                return e.state == State::Empty;
            }
        }
        let mut level = self.tree.root_level;
        loop {
            let Some(n) = self.node_at(level, x, y) else { return true };
            match self.nodes.get(&key(n)).map(|e| &e.state) {
                Some(State::Empty) => return true,
                Some(State::Split) if level > 0 => level -= 1,
                _ => return false,
            }
        }
    }

    /// Open an Untouched, Empty or Uniform node so its children have entries.
    fn split(&mut self, n: Node) {
        let e = self.nodes.get(&key(n)).expect("split: no entry").clone();
        let kids = n.children();
        let nm = self.nm();
        let child_entries: Vec<Entry> = match &e.state {
            State::Split => return,
            State::Empty => kids.iter().map(|_| Entry { state: State::Empty, totals: vec![0.0; nm] }).collect(),
            State::Uniform(m) => kids
                .iter()
                .map(|_| {
                    let mut t = vec![0.0; nm];
                    t[*m as usize] = e.totals[*m as usize] / 4.0;
                    Entry { state: State::Uniform(*m), totals: t }
                })
                .collect(),
            State::Untouched => {
                let ests: Vec<Vec<f64>> = kids
                    .iter()
                    .map(|&c| {
                        let mut t = totals::estimate(&self.planet, &self.tree, c, child_samples(c.level, self.tree.root_level).min(c.side())).cells;
                        t[0] = 0.0;
                        t
                    })
                    .collect();
                let holders: Vec<bool> = ests.iter().map(|t| nonvacuum(t) > 0.0).collect();
                let n_holders = holders.iter().filter(|h| **h).count();
                let mut shares = vec![vec![0.0; nm]; 4];
                for m in 1..nm {
                    let want = e.totals[m];
                    if want == 0.0 {
                        continue;
                    }
                    let sum: f64 = ests.iter().map(|t| t[m]).sum();
                    for k in 0..4 {
                        // Scale the children's estimates to add up to the parent.
                        // A material the children's samples all missed is spread
                        // evenly over the children that hold anything at all.
                        shares[k][m] = if sum > 0.0 {
                            want * ests[k][m] / sum
                        } else if n_holders == 0 {
                            want / 4.0
                        } else if holders[k] {
                            want / n_holders as f64
                        } else {
                            0.0
                        };
                    }
                }
                kids.iter()
                    .zip(shares)
                    .map(|(&c, t)| {
                        let (x0, x1, y0, y1) = self.tree.bounds(c);
                        let outside = {
                            let nx = 0i64.clamp(x0, x1 - 1) as f64;
                            let ny = 0i64.clamp(y0, y1 - 1) as f64;
                            nx * nx + ny * ny > (self.planet.max_radius + 2.0).powi(2)
                        };
                        let state = if outside && nonvacuum(&t) == 0.0 { State::Empty } else { State::Untouched };
                        Entry { state, totals: t }
                    })
                    .collect()
            }
            State::Dense(_) => panic!("split: a leaf has no children"),
        };
        for (c, ce) in kids.iter().zip(child_entries) {
            self.nodes.insert(key(*c), ce);
        }
        self.nodes.get_mut(&key(n)).unwrap().state = State::Split;
    }

    /// Add `delta` cells of material `m` to every ancestor of `n` (not `n` itself).
    fn adjust_ancestors(&mut self, n: Node, m: usize, delta: f64) {
        let mut p = self.parent(n);
        while let Some(pn) = p {
            self.nodes.get_mut(&key(pn)).unwrap().totals[m] += delta;
            p = self.parent(pn);
        }
    }

    /// Turn a leaf into Dense cells. Generating it exactly for the first time
    /// reconciles its estimated share with its real content.
    fn materialize(&mut self, leaf: Node) {
        // Already cell by cell: nothing to do (and no copy of its cells).
        if matches!(self.nodes.get(&key(leaf)).unwrap().state, State::Dense(_)) {
            return;
        }
        let e = self.nodes.get(&key(leaf)).unwrap().clone();
        let (x0, _, y0, _) = self.tree.bounds(leaf);
        let cells: Box<[MatId]> = match e.state {
            State::Dense(_) => return,
            State::Empty => vec![VACUUM; (LEAF * LEAF) as usize].into_boxed_slice(),
            State::Uniform(m) => {
                let mut c = vec![m; (LEAF * LEAF) as usize];
                if self.far.any {
                    for (i, o) in c.iter_mut().enumerate() {
                        if self.far.cut(x0 + i as i64 % LEAF, y0 + i as i64 / LEAF) {
                            *o = VACUUM;
                        }
                    }
                }
                c.into_boxed_slice()
            }
            State::Untouched => {
                // Row by row side by side (the generator only reads, and
                // is the same on any thread: a leaf is 4,096 of its calls,
                // most of the cost of the first cut in fresh ground).
                use rayon::prelude::*;
                let planet = &*self.planet;
                let far = &self.far;
                let mut c = vec![VACUUM; (LEAF * LEAF) as usize];
                c.par_chunks_mut(LEAF as usize).enumerate().for_each(|(row, out)| Self::gen_row(planet, far, x0, y0 + row as i64, out));
                c.into_boxed_slice()
            }
            State::Split => panic!("materialize: leaves never split"),
        };
        self.install(leaf, e, cells);
    }

    /// Row `y` of a leaf from `x0`, as generated (less what the far field
    /// ate).
    fn gen_row(planet: &Planet, far: &FarCut, x0: i64, y: i64, out: &mut [MatId]) {
        for (i, o) in out.iter_mut().enumerate() {
            let x = x0 + i as i64;
            *o = match far.state(x, y) {
                2 => VACUUM,
                1 => planet.base_material(x, y),
                _ => planet.material(x, y),
            };
        }
    }

    /// The leaves holding these cells that are still as generated, made
    /// cell by cell now, many side by side on all cores: ground about to be
    /// read and edited in bulk (a fissure charge's loosened ground). The
    /// world is the same, only built sooner. (Left as generated, each of
    /// its cells was asked of the generator one by one as it was loosened,
    /// then each leaf made when the slump first moved a cell in it: a
    /// 100 Mt fissure charge held single steps for seconds; 30 Nov.)
    pub fn prepare_leaves(&mut self, cells: &[(i64, i64)]) {
        let mut seen: std::collections::HashSet<u64, BuildHasherDefault<NodeHasher>> = Default::default();
        let mut todo: Vec<Node> = Vec::new();
        let mut last = (i64::MIN, i64::MIN);
        for &(x, y) in cells {
            let k = self.leaf_of(x, y);
            if k == last {
                continue;
            }
            last = k;
            let Some(leaf) = self.node_at(0, x, y) else { continue };
            if !seen.insert(key(leaf)) {
                continue;
            }
            if self.nodes.get(&key(leaf)).is_some_and(|e| !matches!(e.state, State::Untouched)) {
                continue;
            }
            // Open the way down to it, as for an edit.
            let mut level = self.tree.root_level;
            while level > 0 {
                let Some(n) = self.node_at(level, x, y) else { break };
                match self.nodes.get(&key(n)).map(|e| &e.state) {
                    Some(State::Split) => {}
                    Some(State::Untouched) => self.split(n),
                    // (Empty, or one material throughout: nothing to make.)
                    _ => break,
                }
                level -= 1;
            }
            if level == 0 && self.nodes.get(&key(leaf)).is_some_and(|e| matches!(e.state, State::Untouched)) {
                todo.push(leaf);
            }
        }
        if todo.is_empty() {
            return;
        }
        use rayon::prelude::*;
        let made: Vec<Box<[MatId]>> = {
            let (planet, far, tree) = (&*self.planet, &self.far, &self.tree);
            todo.par_iter()
                .map(|&leaf| {
                    let (x0, _, y0, _) = tree.bounds(leaf);
                    let mut c = vec![VACUUM; (LEAF * LEAF) as usize];
                    for (row, out) in c.chunks_mut(LEAF as usize).enumerate() {
                        Self::gen_row(planet, far, x0, y0 + row as i64, out);
                    }
                    c.into_boxed_slice()
                })
                .collect()
        };
        for (leaf, cells) in todo.into_iter().zip(made) {
            let e = self.nodes.get(&key(leaf)).unwrap().clone();
            self.install(leaf, e, cells);
        }
    }

    /// A leaf's cells, made: its share of the estimate reconciled with what
    /// it really holds.
    fn install(&mut self, leaf: Node, e: Entry, cells: Box<[MatId]>) {
        let nm = self.nm();
        let mut counts = vec![0.0; nm];
        for &m in cells.iter() {
            counts[m as usize] += 1.0;
        }
        counts[0] = 0.0;
        self.ledger.generated += counts.iter().enumerate().map(|(i, c)| c * self.planet.mats.get(i as crate::materials::MatId).density).sum::<f64>();
        for m in 1..nm {
            let delta = counts[m] - e.totals[m];
            if delta != 0.0 {
                self.ledger.reconcile(&self.planet.mats, m as crate::materials::MatId, delta);
                self.adjust_ancestors(leaf, m, delta);
            }
        }
        self.nodes.insert(key(leaf), Entry { state: State::Dense(cells), totals: counts });
    }

    /// Walk from the root to the leaf holding (x, y), opening nodes on the way.
    fn leaf_for_edit(&mut self, x: i64, y: i64) -> Option<Node> {
        // Fast path: a leaf already generated cell by cell has every ancestor
        // split, so there is nothing to open on the way.
        let leaf = self.node_at(0, x, y)?;
        if let Some(e) = self.nodes.get(&key(leaf)) {
            if matches!(e.state, State::Dense(_)) {
                return Some(leaf);
            }
        }
        let mut level = self.tree.root_level;
        loop {
            let n = self.node_at(level, x, y)?;
            if level == 0 {
                self.materialize(n);
                return Some(n);
            }
            if self.nodes.get(&key(n)).unwrap().state != State::Split {
                self.split(n);
            }
            level -= 1;
        }
    }

    /// Mine one cell. Returns what was there, or None if it was already empty.
    pub fn mine_cell(&mut self, x: i64, y: i64) -> Option<MatId> {
        let leaf = self.node_at(0, x, y)?;
        // Fast path: nothing to mine in a region already known to be empty.
        if self.material(x, y) == VACUUM {
            return None;
        }
        let leaf2 = self.leaf_for_edit(x, y)?;
        debug_assert_eq!(leaf, leaf2);
        let (x0, _, y0, _) = self.tree.bounds(leaf);
        let i = ((y - y0) * LEAF + (x - x0)) as usize;
        let e = self.nodes.get_mut(&key(leaf)).unwrap();
        let m = match &mut e.state {
            State::Dense(c) => {
                let m = c[i];
                c[i] = VACUUM;
                m
            }
            _ => unreachable!(),
        };
        e.totals[m as usize] -= 1.0;
        self.adjust_ancestors(leaf, m as usize, -1.0);
        self.mark(x, y);
        self.note_removed(x, y, m);
        self.clear_look(x, y);
        self.ledger.mine(&self.planet.mats, m, 1.0);
        self.ledger.cell_ops += 1;
        self.collapse_from(leaf);
        Some(m)
    }

    /// The box (lowest x and y, then highest, in cells, corners included)
    /// round every cell that sector k coming down from `from` to `to` can
    /// empty: the sector's two edges and middle, at both radii, and half its
    /// neighbours (whose ramps lean on its level). None for no such sector.
    pub fn far_band(&self, k: usize, from: f64, to: f64) -> Option<(i64, i64, i64, i64)> {
        let n = self.far.levels.len();
        if k >= n {
            return None;
        }
        let tau = std::f64::consts::TAU;
        let (a0, a1) = (tau * (k as f64 - 0.5) / n as f64, tau * (k as f64 + 1.5) / n as f64);
        let to = to - FAR_PIT_M;
        // (Up to where its neighbours' ramps reach, at most.)
        let hi = |j: usize| self.far.levels[j] as f64;
        let from = from.max(hi((k + n - 1) % n).min(from + FAR_RAMP_M)).max(hi((k + 1) % n).min(from + FAR_RAMP_M)) + 1.0;
        let (mut bx0, mut bx1, mut by0, mut by1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for a in [a0, a1, 0.5 * (a0 + a1)] {
            for r in [to - 1.0, from + 1.0] {
                let (x, y) = (a.cos() * r, a.sin() * r);
                bx0 = bx0.min(x);
                bx1 = bx1.max(x);
                by0 = by0.min(y);
                by1 = by1.max(y);
            }
        }
        Some((bx0.floor() as i64 - 1, by0.floor() as i64 - 1, bx1.ceil() as i64 + 1, by1.ceil() as i64 + 1))
    }

    /// Sector k's level comes down to `to`, from `from` (its old level, or
    /// the highest ground in it when first cut): every cell already
    /// generated cell by cell further out than that, in the sector, is
    /// emptied (all of them in `far_band`), and the cells emptied are
    /// returned (per material) for the swarm to book as eaten out of sight.
    /// Untouched cells need nothing: they read as empty above the level
    /// (see `FarCut`).
    pub fn far_lower(&mut self, k: usize, from: f64, to: f64) -> Vec<f64> {
        let nm = self.nm();
        let mut eaten = vec![0.0; nm];
        let n = self.far.levels.len();
        if k >= n {
            return eaten;
        }
        self.far.levels[k] = to as f32;
        self.far.any = true;
        self.far.version += 1;
        let low = (to - FAR_PIT_M - 1.0).max(0.0);
        self.far.floor2 = self.far.floor2.min(low * low);
        let Some((x0, y0, x1, y1)) = self.far_band(k, from, to) else { return eaten };
        let to = to - FAR_PIT_M;
        let (lx0, ly0) = self.leaf_of(x0, y0);
        let (lx1, ly1) = self.leaf_of(x1, y1);
        let to2 = to * to;
        for ly in ly0..=ly1 {
            for lx in lx0..=lx1 {
                let (cx, cy) = self.leaf_corner(lx, ly);
                let Some(leaf) = self.node_at(0, cx, cy) else { continue };
                let far = &self.far;
                let cells: Vec<usize> = match self.nodes.get(&key(leaf)).map(|e| &e.state) {
                    Some(State::Dense(c)) => (0..(LEAF * LEAF) as usize)
                        .filter(|&i| c[i] != VACUUM)
                        .filter(|&i| {
                            let (x, y) = (cx + i as i64 % LEAF, cy + i as i64 / LEAF);
                            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                            fx * fx + fy * fy > to2 && far.cut(x, y)
                        })
                        .collect(),
                    _ => continue,
                };
                if cells.is_empty() {
                    continue;
                }
                let e = self.nodes.get_mut(&key(leaf)).unwrap();
                let mut gone = vec![0.0; nm];
                let mut taken = Vec::with_capacity(cells.len());
                if let State::Dense(c) = &mut e.state {
                    for &i in &cells {
                        gone[c[i] as usize] += 1.0;
                        taken.push((cx + i as i64 % LEAF, cy + i as i64 / LEAF, c[i]));
                        c[i] = VACUUM;
                    }
                }
                for m in 1..nm {
                    e.totals[m] -= gone[m];
                }
                for m in 1..nm {
                    if gone[m] != 0.0 {
                        self.adjust_ancestors(leaf, m, -gone[m]);
                        eaten[m] += gone[m];
                    }
                }
                for &(x, y, m) in &taken {
                    self.mark(x, y);
                    self.note_removed(x, y, m);
                    self.clear_look(x, y);
                }
                self.ledger.cell_ops += taken.len() as u64;
                self.collapse_from(leaf);
            }
        }
        // (A renderer learns of untouched ground eaten from the levels
        // themselves: see `version`. Cells emptied above were marked.)
        eaten
    }

    /// Write material `to` into cell (x, y), keeping every node's counts right.
    /// No booking in the ledger: callers move or change matter, never make it.
    fn put(&mut self, x: i64, y: i64, to: MatId) -> Option<(Node, MatId)> {
        let leaf = self.leaf_for_edit(x, y)?;
        self.mark(x, y);
        let (x0, _, y0, _) = self.tree.bounds(leaf);
        let i = ((y - y0) * LEAF + (x - x0)) as usize;
        let e = self.nodes.get_mut(&key(leaf)).unwrap();
        let from = match &mut e.state {
            State::Dense(c) => std::mem::replace(&mut c[i], to),
            _ => unreachable!(),
        };
        if from != to {
            e.totals[from as usize] -= 1.0;
            e.totals[to as usize] += 1.0;
            self.note_removed(x, y, from);
            self.clear_look(x, y);
            // One walk up for both materials (each count changes exactly as
            // two separate walks would change it).
            let mut p = self.parent(leaf);
            while let Some(pn) = p {
                let t = &mut self.nodes.get_mut(&key(pn)).unwrap().totals;
                t[from as usize] -= 1.0;
                t[to as usize] += 1.0;
                p = self.parent(pn);
            }
        }
        Some((leaf, from))
    }

    /// True if (x, y) is inside the stored world (cells beyond it are open space).
    pub fn in_bounds(&self, x: i64, y: i64) -> bool {
        self.node_at(0, x, y).is_some()
    }

    /// Swap the contents of two cells: matter moves, none is made or lost.
    pub fn swap_cells(&mut self, a: (i64, i64), b: (i64, i64)) -> bool {
        self.swap_cells_with(a, b, true)
    }

    /// `swap_cells`, the cells' looks left where they are (for moves that
    /// sort the looks out themselves: a falling column of rubble, all one
    /// look, only changes its ends).
    pub fn swap_cells_bare(&mut self, a: (i64, i64), b: (i64, i64)) -> bool {
        self.swap_cells_with(a, b, false)
    }

    /// The cells of `run` each moved by `d` into open space, in order (each
    /// one's target open when its turn comes: a column moved bottom first,
    /// say, or a row toward the open cell at its head), as `swap_cells` one
    /// at a time would (the same cells, totals and marks), but each leaf
    /// found once a cell rather than over and over, and leaves that may
    /// have emptied looked at once at the end (a slump moves a million
    /// cells a step: cell by cell, half a microsecond each; 29 Nov). Looks
    /// go with the cells if `with_looks`. Stops at the first that can't
    /// move (its target not open, or past the world). Returns how many
    /// moved.
    pub fn shift_cells(&mut self, run: &[(i64, i64)], d: (i64, i64), with_looks: bool) -> usize {
        let mut n = 0;
        let mut emptied: Vec<Node> = Vec::new();
        let mut last_block = (i64::MIN, i64::MIN);
        for &p in run {
            let t = (p.0 + d.0, p.1 + d.1);
            let (Some(lp), Some(lt)) = (self.node_at(0, p.0, p.1), self.node_at(0, t.0, t.1)) else { break };
            let dense = |w: &Self, l: Node| matches!(w.nodes.get(&key(l)).map(|e| &e.state), Some(State::Dense(_)));
            if !dense(self, lp) || (lt != lp && !dense(self, lt)) {
                // (A leaf not yet cell by cell: the usual way.)
                let m = self.material(p.0, p.1);
                if m == VACUUM || self.material(t.0, t.1) != VACUUM || !self.swap_cells_with(p, t, with_looks) {
                    break;
                }
                n += 1;
                continue;
            }
            let (px, _, py, _) = self.tree.bounds(lp);
            let ip = ((p.1 - py) * LEAF + (p.0 - px)) as usize;
            let (tx, _, ty, _) = self.tree.bounds(lt);
            let it = ((t.1 - ty) * LEAF + (t.0 - tx)) as usize;
            let m;
            if lp == lt {
                let e = self.nodes.get_mut(&key(lp)).unwrap();
                let State::Dense(c) = &mut e.state else { unreachable!() };
                m = c[ip];
                if m == VACUUM || c[it] != VACUUM {
                    break;
                }
                c[it] = m;
                c[ip] = VACUUM;
            } else {
                {
                    let e = self.nodes.get(&key(lt)).unwrap();
                    let State::Dense(c) = &e.state else { unreachable!() };
                    if c[it] != VACUUM {
                        break;
                    }
                }
                let e = self.nodes.get_mut(&key(lp)).unwrap();
                let State::Dense(c) = &mut e.state else { unreachable!() };
                m = c[ip];
                if m == VACUUM {
                    break;
                }
                c[ip] = VACUUM;
                e.totals[m as usize] -= 1.0;
                e.totals[VACUUM as usize] += 1.0;
                let e = self.nodes.get_mut(&key(lt)).unwrap();
                let State::Dense(c) = &mut e.state else { unreachable!() };
                c[it] = m;
                e.totals[VACUUM as usize] -= 1.0;
                e.totals[m as usize] += 1.0;
                let (mut pa, mut pb) = (self.parent(lp), self.parent(lt));
                while let (Some(na), Some(nb)) = (pa, pb) {
                    if na == nb {
                        break;
                    }
                    let tt = &mut self.nodes.get_mut(&key(na)).unwrap().totals;
                    tt[m as usize] -= 1.0;
                    tt[VACUUM as usize] += 1.0;
                    let tt = &mut self.nodes.get_mut(&key(nb)).unwrap().totals;
                    tt[VACUUM as usize] -= 1.0;
                    tt[m as usize] += 1.0;
                    pa = self.parent(na);
                    pb = self.parent(nb);
                }
                if emptied.last() != Some(&lp) {
                    emptied.push(lp);
                }
            }
            for c in [p, t] {
                let b = (c.0 >> 6, c.1 >> 6);
                if b != last_block {
                    self.mark(c.0, c.1);
                    last_block = b;
                }
            }
            // (Every cell for the watches: told once a 64-cell block, as
            // the renderer is, a column sliding through a watched crater
            // counted as a change or two.)
            if !self.watches.is_empty() {
                self.watch_note(p.0, p.1);
                self.watch_note(t.0, t.1);
            }
            if with_looks && !self.looks.is_empty() {
                let l = self.look(p.0, p.1);
                if l != 0 {
                    self.set_look(p.0, p.1, 0);
                    self.set_look(t.0, t.1, l);
                }
            }
            self.note_move(p, t);
            n += 1;
        }
        emptied.sort_unstable_by_key(|l| (l.ix, l.iy));
        emptied.dedup();
        for l in emptied {
            self.collapse_from(l);
        }
        n
    }

    fn swap_cells_with(&mut self, a: (i64, i64), b: (i64, i64), with_looks: bool) -> bool {
        let (ma, mb) = (self.material(a.0, a.1), self.material(b.0, b.1));
        if ma == mb || !self.in_bounds(a.0, a.1) || !self.in_bounds(b.0, b.1) {
            return false;
        }
        // (For the screen: each cell that is something went to the other's
        // place.)
        if ma != VACUUM {
            self.note_move(a, b);
        }
        if mb != VACUUM {
            self.note_move(b, a);
        }
        // (A look goes with the cell that had it.)
        if with_looks && !self.looks.is_empty() {
            let (la, lb) = (self.look(a.0, a.1), self.look(b.0, b.1));
            if la != lb {
                self.set_look(a.0, a.1, lb);
                self.set_look(b.0, b.1, la);
            }
        }
        // A swap moves one cell of each material between the two leaves, so
        // only the nodes holding one leaf and not the other change: below
        // their first shared ancestor (none at all within one leaf). Leaving
        // shared nodes alone also keeps them free of round-off from -1 +1.
        // (Only when both leaves are already cell by cell: generating one
        // books its first count against the ancestors, and that has to come
        // in its usual place among the other changes.)
        let dense = |w: &Self, c: (i64, i64)| w.node_at(0, c.0, c.1).and_then(|n| w.nodes.get(&key(n))).is_some_and(|e| matches!(e.state, State::Dense(_)));
        if !dense(self, a) || !dense(self, b) {
            let (la, _) = self.put(a.0, a.1, mb).unwrap();
            let (lb, _) = self.put(b.0, b.1, ma).unwrap();
            self.collapse_from(la);
            if lb != la {
                self.collapse_from(lb);
            }
            return true;
        }
        let la = self.node_at(0, a.0, a.1).unwrap();
        let lb = self.node_at(0, b.0, b.1).unwrap();
        self.mark(a.0, a.1);
        self.mark(b.0, b.1);
        for (leaf, (x, y), to) in [(la, a, mb), (lb, b, ma)] {
            let (x0, _, y0, _) = self.tree.bounds(leaf);
            let i = ((y - y0) * LEAF + (x - x0)) as usize;
            let e = self.nodes.get_mut(&key(leaf)).unwrap();
            let from = match &mut e.state {
                State::Dense(c) => std::mem::replace(&mut c[i], to),
                _ => unreachable!(),
            };
            if la != lb {
                e.totals[from as usize] -= 1.0;
                e.totals[to as usize] += 1.0;
            }
        }
        let (mut pa, mut pb) = (self.parent(la), self.parent(lb));
        while let (Some(na), Some(nb)) = (pa, pb) {
            if na == nb {
                break;
            }
            let t = &mut self.nodes.get_mut(&key(na)).unwrap().totals;
            t[ma as usize] -= 1.0;
            t[mb as usize] += 1.0;
            let t = &mut self.nodes.get_mut(&key(nb)).unwrap().totals;
            t[mb as usize] -= 1.0;
            t[ma as usize] += 1.0;
            pa = self.parent(na);
            pb = self.parent(nb);
        }
        // A leaf can only have emptied if vacuum moved into it.
        if mb == VACUUM {
            self.collapse_from(la);
        }
        if ma == VACUUM && lb != la {
            self.collapse_from(lb);
        }
        true
    }

    /// Change several cells at once (a reaction or phase change). The cells'
    /// total mass before and after must match: matter changes form, never amount.
    pub fn change_cells(&mut self, cells: &[((i64, i64), MatId)]) {
        let (mut before, mut after) = (0.0, 0.0);
        let olds: Vec<MatId> = cells.iter().map(|((x, y), _)| self.material(*x, *y)).collect();
        for (((_, _), to), from) in cells.iter().zip(&olds) {
            before += self.planet.mats.get(*from).density;
            after += self.planet.mats.get(*to).density;
        }
        assert!((before - after).abs() < 1e-9, "a change must keep mass: {before} kg became {after} kg");
        for (((x, y), to), from) in cells.iter().zip(olds) {
            if from == *to {
                continue;
            }
            let (leaf, _) = self.put(*x, *y, *to).unwrap();
            self.ledger.change(&self.planet.mats, from, *to);
            self.collapse_from(leaf);
        }
    }

    /// A gas cell drifting off into space: it leaves the body for good, and the
    /// ledger books it as vented.
    pub fn vent_cell(&mut self, x: i64, y: i64) -> Option<MatId> {
        let m = self.material(x, y);
        if m == VACUUM {
            return None;
        }
        let (leaf, _) = self.put(x, y, VACUUM)?;
        self.ledger.vented[m as usize] += self.planet.mats.get(m).density;
        self.collapse_from(leaf);
        Some(m)
    }

    /// `put` without walking up to the leaf's ancestors' counts: the leaf
    /// and what was there. (The change is added to `deltas`, and the caller
    /// walks up once for all the cells it set in a leaf: see `flush_up`.)
    fn put_in_leaf(&mut self, x: i64, y: i64, to: MatId, deltas: &mut Vec<(MatId, f64)>) -> Option<(Node, MatId)> {
        let leaf = self.leaf_for_edit(x, y)?;
        self.mark(x, y);
        let (x0, _, y0, _) = self.tree.bounds(leaf);
        let i = ((y - y0) * LEAF + (x - x0)) as usize;
        let e = self.nodes.get_mut(&key(leaf)).unwrap();
        let from = match &mut e.state {
            State::Dense(c) => std::mem::replace(&mut c[i], to),
            _ => unreachable!(),
        };
        if from != to {
            e.totals[from as usize] -= 1.0;
            e.totals[to as usize] += 1.0;
            self.note_removed(x, y, from);
            self.clear_look(x, y);
            for (m, d) in [(from, -1.0), (to, 1.0)] {
                match deltas.iter_mut().find(|e| e.0 == m) {
                    Some(e) => e.1 += d,
                    None => deltas.push((m, d)),
                }
            }
        }
        Some((leaf, from))
    }

    /// The counts of `leaf`'s ancestors moved by `deltas` in one walk up
    /// (and, with `collapse`, the leaf merged away if it is now empty).
    fn flush_up(&mut self, leaf: Node, deltas: &mut Vec<(MatId, f64)>, collapse: bool) {
        if !deltas.is_empty() {
            let mut p = self.parent(leaf);
            while let Some(pn) = p {
                let t = &mut self.nodes.get_mut(&key(pn)).unwrap().totals;
                for &(m, d) in deltas.iter() {
                    t[m as usize] += d;
                }
                p = self.parent(pn);
            }
            deltas.clear();
        }
        if collapse {
            self.collapse_from(leaf);
        }
    }

    /// `lift_cell` for each of `cells` in turn, up to the first that is
    /// empty: what each held. The same as lifting them one by one, but each
    /// leaf's ancestors are walked once for all its cells in a row, not once
    /// a cell (a falling column's cells are mostly in the leaf of the one
    /// before; one by one, walking the tree was much of the cost of setting
    /// a 700,000-cell collapse falling; 30 Nov).
    pub fn lift_run(&mut self, cells: &[(i64, i64)]) -> Vec<MatId> {
        let mut out = Vec::with_capacity(cells.len());
        let mut deltas = Vec::new();
        let mut cur: Option<Node> = None;
        for &(x, y) in cells {
            let m = self.material(x, y);
            if m == VACUUM {
                break;
            }
            if let Some(c) = cur.filter(|&c| self.node_at(0, x, y) != Some(c)) {
                self.flush_up(c, &mut deltas, true);
                cur = None;
            }
            let Some((leaf, _)) = self.put_in_leaf(x, y, VACUUM, &mut deltas) else { break };
            cur = Some(leaf);
            self.ledger.aloft[m as usize] += self.planet.mats.get(m).density;
            out.push(m);
        }
        if let Some(c) = cur {
            self.flush_up(c, &mut deltas, true);
        }
        out
    }

    /// `land_cell` for each of `cells` in turn: whether each landed. The
    /// same as landing them one by one, each leaf's ancestors walked once
    /// for its cells in a row (see `lift_run`).
    pub fn land_many(&mut self, cells: &[((i64, i64), MatId)]) -> Vec<bool> {
        let mut out = Vec::with_capacity(cells.len());
        let mut deltas = Vec::new();
        let mut cur: Option<Node> = None;
        for &((x, y), m) in cells {
            if self.material(x, y) != VACUUM || !self.in_bounds(x, y) {
                out.push(false);
                continue;
            }
            if let Some(c) = cur.filter(|&c| self.node_at(0, x, y) != Some(c)) {
                self.flush_up(c, &mut deltas, false);
                cur = None;
            }
            let Some((leaf, _)) = self.put_in_leaf(x, y, m, &mut deltas) else {
                out.push(false);
                continue;
            };
            cur = Some(leaf);
            self.ledger.aloft[m as usize] -= self.planet.mats.get(m).density;
            if self.watched(m) && self.life_notes.landed.len() < LIFE_NOTES_MAX {
                self.life_notes.landed.push((x, y, m));
            }
            out.push(true);
        }
        if let Some(c) = cur {
            self.flush_up(c, &mut deltas, false);
        }
        out
    }

    /// Lift a cell out of the grid into a flying rigid body: the cell becomes
    /// open space and its mass is booked as aloft until it lands.
    pub fn lift_cell(&mut self, x: i64, y: i64) -> Option<MatId> {
        let m = self.material(x, y);
        if m == VACUUM {
            return None;
        }
        let (leaf, _) = self.put(x, y, VACUUM)?;
        self.ledger.aloft[m as usize] += self.planet.mats.get(m).density;
        self.collapse_from(leaf);
        Some(m)
    }

    /// A flying cell taken out of the air by a drone: booked as mined.
    pub fn mine_aloft(&mut self, m: MatId) {
        self.ledger.aloft[m as usize] -= self.planet.mats.get(m).density;
        self.ledger.mine(&self.planet.mats, m, 1.0);
    }

    /// A flying cell drifted off into space for good: booked as vented.
    pub fn lose_aloft(&mut self, m: MatId) {
        let d = self.planet.mats.get(m).density;
        self.ledger.aloft[m as usize] -= d;
        self.ledger.vented[m as usize] += d;
    }

    /// A flying cell (booked as in the air) sent up to the swarm in space:
    /// it leaves the body, booked as vented and as sent up.
    pub fn send_up_aloft(&mut self, m: MatId) {
        let d = self.planet.mats.get(m).density;
        self.ledger.aloft[m as usize] -= d;
        self.ledger.vented[m as usize] += d;
        if self.ledger.sent_up.len() <= m as usize {
            self.ledger.sent_up.resize(self.ledger.aloft.len().max(m as usize + 1), 0.0);
        }
        self.ledger.sent_up[m as usize] += d;
    }

    /// A cell moved from `a` to `b` (an open cell), noted for the screen
    /// (see `Track::moves`): true if it moved. The same as lifting it and
    /// setting it down, the books unchanged.
    pub fn move_cell(&mut self, a: (i64, i64), b: (i64, i64)) -> bool {
        if self.material(b.0, b.1) != VACUUM || !self.in_bounds(b.0, b.1) {
            return false;
        }
        let Some(m) = self.lift_cell(a.0, a.1) else { return false };
        if self.land_cell(b.0, b.1, m) {
            self.note_move(a, b);
            true
        } else {
            self.land_cell(a.0, a.1, m);
            false
        }
    }

    /// Notes a cell's move for the screen, if anyone is watching.
    #[inline]
    pub fn note_move(&mut self, a: (i64, i64), b: (i64, i64)) {
        if let Some(t) = self.track.as_mut() {
            if t.moves.len() < MOVES_MAX {
                t.moves.push((a, b));
            }
        }
    }

    /// Set a flying cell down into open cell (x, y).
    pub fn land_cell(&mut self, x: i64, y: i64, m: MatId) -> bool {
        if self.material(x, y) != VACUUM || !self.in_bounds(x, y) {
            return false;
        }
        self.put(x, y, m);
        self.ledger.aloft[m as usize] -= self.planet.mats.get(m).density;
        if self.watched(m) && self.life_notes.landed.len() < LIFE_NOTES_MAX {
            self.life_notes.landed.push((x, y, m));
        }
        true
    }

    /// Add matter from outside the body (a wrecked drone) into open cell (x, y).
    pub fn deposit_cell(&mut self, x: i64, y: i64, m: MatId) -> bool {
        if self.material(x, y) != VACUUM || !self.in_bounds(x, y) {
            return false;
        }
        self.put(x, y, m);
        self.ledger.deposited[m as usize] += self.planet.mats.get(m).density;
        true
    }

    /// Turn one cell into another material of the same density in place
    /// (lava cooling to rock). Returns what was there.
    pub fn change_cell(&mut self, x: i64, y: i64, to: MatId) -> Option<MatId> {
        let from = self.material(x, y);
        if from == VACUUM || from == to {
            return None;
        }
        assert!(
            (self.planet.mats.get(from).density - self.planet.mats.get(to).density).abs() < 1e-9,
            "a cell can only change into a material of the same density"
        );
        let leaf = self.leaf_for_edit(x, y)?;
        let (x0, _, y0, _) = self.tree.bounds(leaf);
        let i = ((y - y0) * LEAF + (x - x0)) as usize;
        let e = self.nodes.get_mut(&key(leaf)).unwrap();
        if let State::Dense(c) = &mut e.state {
            c[i] = to;
        }
        e.totals[from as usize] -= 1.0;
        e.totals[to as usize] += 1.0;
        self.adjust_ancestors(leaf, from as usize, -1.0);
        self.adjust_ancestors(leaf, to as usize, 1.0);
        self.mark(x, y);
        self.note_removed(x, y, from);
        self.ledger.change(&self.planet.mats, from, to);
        Some(from)
    }

    /// Mine a whole node at once (what off-screen swarm packets do). Pays out
    /// whatever the node still holds and leaves it Empty. Returns kg per material.
    pub fn mine_node(&mut self, n: Node) -> Vec<f64> {
        // Open every ancestor so this node has its own entry.
        let mut path = Vec::new();
        let mut p = self.parent(n);
        while let Some(pn) = p {
            path.push(pn);
            p = self.parent(pn);
        }
        for a in path.iter().rev() {
            if self.nodes.get(&key(*a)).unwrap().state != State::Split {
                self.split(*a);
            }
        }
        let e = self.nodes.get(&key(n)).unwrap().clone();
        let nm = self.nm();
        let mut paid = vec![0.0; nm];
        for m in 1..nm {
            let c = e.totals[m];
            if c != 0.0 {
                self.ledger.mine(&self.planet.mats, m as crate::materials::MatId, c);
                self.adjust_ancestors(n, m, -c);
                paid[m] = c * self.planet.mats.get(m as crate::materials::MatId).density;
            }
        }
        self.ledger.node_ops += 1;
        if self.track.is_some() || !self.watches.is_empty() {
            let (x0, x1, y0, y1) = self.tree.bounds(n);
            if let Some(t) = self.track.as_mut() {
                t.rects.push([x0, x1, y0, y1]);
            }
            for w in self.watches.iter_mut() {
                let (ix, iy) = (x1.min(w.x1) - x0.max(w.x0) + 1, y1.min(w.y1) - y0.max(w.y0) + 1);
                if ix > 0 && iy > 0 {
                    w.changed += (ix * iy) as u64;
                }
            }
        }
        self.remove_descendants(n);
        self.nodes.insert(key(n), Entry { state: State::Empty, totals: vec![0.0; nm] });
        self.collapse_from(n);
        paid
    }

    fn remove_descendants(&mut self, n: Node) {
        if n.level == 0 {
            return;
        }
        if let Some(e) = self.nodes.get(&key(n)) {
            if e.state == State::Split {
                for c in n.children() {
                    self.remove_descendants(c);
                    self.nodes.remove(&key(c));
                }
            }
        }
    }

    /// A leaf with nothing left becomes Empty; four Empty children merge upward.
    fn collapse_from(&mut self, n: Node) {
        if let Some(e) = self.nodes.get_mut(&key(n)) {
            if matches!(e.state, State::Dense(_)) && !holds_any(&e.totals) {
                e.state = State::Empty;
            }
            // Only an Empty node can start a merge upward.
            if e.state != State::Empty {
                return;
            }
        }
        let mut cur = n;
        while let Some(p) = self.parent(cur) {
            let all_empty = p.children().iter().all(|c| matches!(self.nodes.get(&key(*c)).map(|e| &e.state), Some(State::Empty)));
            if !all_empty {
                break;
            }
            for c in p.children() {
                self.nodes.remove(&key(c));
            }
            let pe = self.nodes.get_mut(&key(p)).unwrap();
            pe.state = State::Empty;
            cur = p;
        }
    }

    /// kg per material still in the body, read from the root.
    pub fn remaining_kg(&self) -> Vec<f64> {
        let t = &self.nodes[&key(self.tree.root())].totals;
        t.iter().enumerate().map(|(i, c)| c * self.planet.mats.get(i as crate::materials::MatId).density).collect()
    }

    /// Cells of each material still in node `n` (from its entry, or its
    /// nearest ancestor's share if it has none yet).
    pub fn node_totals(&self, n: Node) -> Option<&Vec<f64>> {
        self.nodes.get(&key(n)).map(|e| &e.totals)
    }

    /// One number that changes if anything about the world or the books does.
    ///
    /// Each stored node is hashed on its own (its key, state, cells and
    /// totals) and the results added: no order to sort, so the nodes are
    /// hashed side by side on every core, and the sum is the same on any
    /// number of threads. (Hashed one after another in key order, a game's
    /// recording spent some 20 ms of every game second on this after a big
    /// blast, outside every timer: the code review of 14 Dec 2026.) A
    /// dense leaf's cells go four to a word (a material is 16 bits: eight
    /// to a word at 8 bits each, materials past 255 overlapped).
    pub fn state_hash(&self) -> u64 {
        use rayon::prelude::*;
        #[inline]
        fn fold(h: u64, v: u64) -> u64 {
            (h ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
        }
        let node = |k: u64, e: &Entry| -> u64 {
            let mut h = fold(0xD7D7_D7D7, k);
            h = match &e.state {
                State::Untouched => fold(h, 1),
                State::Split => fold(h, 2),
                State::Empty => fold(h, 3),
                State::Uniform(m) => fold(h, 4 + ((*m as u64) << 8)),
                State::Dense(c) => {
                    let mut h = fold(h, 5);
                    for ch in c.chunks(4) {
                        let mut v = 0u64;
                        for (i, b) in ch.iter().enumerate() {
                            v |= (*b as u64) << (16 * i);
                        }
                        h = fold(h, v);
                    }
                    h
                }
            };
            for t in &e.totals {
                h = fold(h, t.to_bits());
            }
            hash(h, k as i64, 0, 0xD8)
        };
        let nodes: u64 = self.nodes.par_iter().map(|(k, e)| node(*k, e)).reduce(|| 0, u64::wrapping_add);
        let mut h = hash(self.planet.spec.seed, 0, 0, 0xD7);
        let mut mix = |v: u64| h = hash(h, v as i64, 0, 1);
        mix(nodes);
        mix(self.nodes.len() as u64);
        let l = &self.ledger;
        for v in l.initial.iter().chain(&l.mined).chain(&l.reconciled) {
            mix(v.to_bits());
        }
        mix(l.credited.to_bits());
        mix(l.bonus.to_bits());
        mix(l.generated.to_bits());
        mix(l.cell_ops);
        mix(l.node_ops);
        // (Only once something is eaten out of sight, so fingerprints from
        // before the far field are unchanged.)
        if self.far.any {
            for v in &self.far.levels {
                mix(v.to_bits() as u64);
            }
        }
        h
    }

    /// Entry counts by state, and bytes held by dense leaves.
    pub fn stats(&self) -> (usize, usize, usize, usize, usize) {
        let (mut untouched, mut split, mut dense, mut empty) = (0, 0, 0, 0);
        for e in self.nodes.values() {
            match e.state {
                State::Untouched => untouched += 1,
                State::Split => split += 1,
                State::Dense(_) => dense += 1,
                State::Empty | State::Uniform(_) => empty += 1,
            }
        }
        (untouched, split, dense, empty, dense * (LEAF * LEAF) as usize)
    }
}

/// Fast repeated lookups near one another (flood fills, collider building):
/// remembers the last generated leaf it read from.
pub struct Reader<'a> {
    w: &'a World,
    leaf: Option<(i64, i64, &'a [MatId])>,
}

impl<'a> Reader<'a> {
    /// True if the leaf holding (x, y) has been generated cell by cell
    /// (something has happened near it).
    pub fn touched(&mut self, x: i64, y: i64) -> bool {
        let o = self.w.tree.origin;
        let (ax, ay) = ((x - o).div_euclid(LEAF) * LEAF + o, (y - o).div_euclid(LEAF) * LEAF + o);
        if let Some((lx, ly, _)) = self.leaf {
            if lx == ax && ly == ay {
                return true;
            }
        }
        match self.w.dense_leaf(ax, ay) {
            Some(c) => {
                self.leaf = Some((ax, ay, c));
                true
            }
            None => false,
        }
    }

    pub fn get(&mut self, x: i64, y: i64) -> MatId {
        // Leaves sit on a grid offset by the tree origin.
        let o = self.w.tree.origin;
        let (ax, ay) = ((x - o).div_euclid(LEAF) * LEAF + o, (y - o).div_euclid(LEAF) * LEAF + o);
        if let Some((lx, ly, c)) = self.leaf {
            if lx == ax && ly == ay {
                return c[((y - ay) * LEAF + (x - ax)) as usize];
            }
        }
        if let Some(c) = self.w.dense_leaf(ax, ay) {
            self.leaf = Some((ax, ay, c));
            return c[((y - ay) * LEAF + (x - ax)) as usize];
        }
        self.w.material(x, y)
    }
}
