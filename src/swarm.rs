//! The swarm: the seed swarm, its drones, the economy loop and launch.
//!
//! Drones run on events: each one is only processed when it arrives, finishes
//! cutting, or delivers. The order of events is (tick, drone id), so the run is
//! identical every time. Logic ticks at 10 per second of game time.
//!
//! M3 simplifications, stated plainly:
//! - Drones fly in straight lines at their speed; tunnels don't constrain them yet.
//! - Each trip cuts one cell (one cubic metre) and carries it home.
//! - A drone that wears out at a delivery point is refined on the spot: its body
//!   returns as Mass, its empty tank as no energy.
//! - Refiners don't wear out.

use crate::economy::Economy;
use crate::materials::{MatId, State, VACUUM};
use crate::bodies::Bodies;
use crate::sandbox::{Change, Sandbox};
use crate::noise::hash;
use crate::flow::FlowField;
use crate::world::World;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

// The units: each in its own file under src/units/, on the platform
// (units/platform.rs and this file).
#[path = "units/platform.rs"]
mod platform;
#[path = "units/arrival.rs"]
mod arrival;
pub use arrival::ArrivalView;
#[path = "units/cutter.rs"]
mod cutter;
#[path = "units/hauler.rs"]
mod hauler;
#[path = "units/fleet.rs"]
mod fleet;
#[path = "units/sapper.rs"]
mod sapper;
#[path = "units/fissure.rs"]
mod fissure;
#[path = "units/cave.rs"]
mod cave;
#[path = "units/kinetic.rs"]
mod kinetic;
#[path = "units/talus.rs"]
mod talus;
#[path = "units/immolate.rs"]
mod immolate;
pub use immolate::MotherStrike;
#[path = "units/ion.rs"]
mod ion;
pub use ion::{IonBeam, IonEvent, IonEventKind, IonNow, IonShow};
#[path = "units/salvo.rs"]
mod salvo;
#[path = "units/tunneler.rs"]
mod tunneler;
#[path = "units/opener.rs"]
mod opener;
#[path = "units/heatsink.rs"]
mod heatsink;
#[path = "units/accumulator.rs"]
mod accumulator;
#[path = "units/furnace.rs"]
mod furnace;
#[path = "units/cargo.rs"]
mod cargo;
#[path = "units/research.rs"]
pub mod research;
#[path = "units/prize.rs"]
mod prize;
#[path = "units/exit.rs"]
mod exit;
pub use exit::{depart_shape, ExitView, Phase as ExitPhase};
pub use prize::PrizeView;
pub use research::{BranchView, LevelView, LineView};
pub use accumulator::{feet_round, stride_order, stride_s, walk_on_flat, AccEventKind, AccView, StoreView};
#[path = "units/rigs.rs"]
mod rigs;
pub use rigs::{RigKind, RigView, Tier, TAKEOVER_S, RIG_DESCEND, RIG_LEAVE, RIG_TAKEOVER};
#[path = "units/tiers.rs"]
mod tiers;
pub use tiers::{Hull, HULL_N};
#[path = "units/hulls.rs"]
pub mod hulls;
#[path = "units/rig_tiller.rs"]
mod rig_tiller;
#[path = "units/rig_fracker.rs"]
mod rig_fracker;
#[path = "units/rig_express.rs"]
mod rig_express;
#[path = "units/rig_dowser.rs"]
mod rig_dowser;
#[path = "units/rig_tender.rs"]
mod rig_tender;
#[path = "units/rig_siphon.rs"]
mod rig_siphon;
#[path = "units/rig_helios.rs"]
mod rig_helios;
#[path = "units/rig_maw.rs"]
mod rig_maw;
#[path = "units/rig_necromancer.rs"]
mod rig_necromancer;
#[path = "units/rig_phage.rs"]
mod rig_phage;
#[path = "units/rig_shepherd.rs"]
mod rig_shepherd;
#[path = "units/rig_eater.rs"]
mod rig_eater;
#[path = "units/forester.rs"]
mod forester;
#[path = "units/abductor.rs"]
mod abductor;
#[path = "fauna.rs"]
mod fauna;
#[path = "units/far.rs"]
mod far;
#[path = "units/slots.rs"]
mod slots;
pub use slots::{slot_id, SlotCloud, SlotTripView, SLOT_LOST, SLOT_RETIRED};
pub use far::{Far, COVER_PER_M, FAR_BUDGET, FAR_MPP, SECTOR_M};
pub use fauna::AnimalView;
#[allow(unused_imports)]
use {abductor::*, cutter::*, fauna::*, forester::*, heatsink::*, opener::*, platform::*, rigs::*, sapper::*, tiers::*, tunneler::*};
pub use fleet::{Call, FleetBooks};
pub use hauler::{Hauler, HaulerState, HaulerTiers, HaulerView, HAULER_LEVERS, HAULER_LEVER_N};
use crate::energy::{Source, Use};
pub use platform::{GroundReport, Skills, UnitView};
pub use fissure::{Fissures, FISSURE_GROUND_N, FISSURE_POOL, FISSURE_POOL_M, FISSURE_R_PER_CBRT_KT, FISSURE_CRACKED_S, FISSURE_DET_RUN_S, FISSURE_DET_S, FISSURE_FALL_S, FISSURE_FILL_S, FISSURE_FULL_S, FISSURE_IN_S, FISSURE_SLUMP_AFTER, FISSURE_TIP, FISSURE_CAVE_S};
pub use kinetic::{Impactor, Incoming, HYDRO_MPS, KT_J, VAPOUR_MPS};
pub use salvo::{Pattern, Salvo, SalvoDrop, SALVO_MAX, SALVO_TOTAL_MAX, SALVO_WAVES_MAX};
pub use sapper::{AirFront, AirReport, BlastTimeline, CraterKind, FlashReport, SPALL_FALLOFF, SURGE_LIFE_S, SURGE_MPS, SURGE_RADII};

/// A small, fast, deterministic hash for cell coordinates. The standard one is
/// built to resist attacks, which costs time we don't need to spend here.
#[derive(Default)]
pub struct CellHasher(u64);
impl Hasher for CellHasher {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn write_i64(&mut self, v: i64) {
        self.0 = (self.0.rotate_left(26) ^ v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    fn write_u64(&mut self, v: u64) {
        self.write_i64(v as i64);
    }
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}
pub type Fast = BuildHasherDefault<CellHasher>;
pub type CellMap<V> = HashMap<(i64, i64), V, Fast>;
pub type CellSet = HashSet<(i64, i64), Fast>;

/// A set of cells stored as one bit per cell in 64 x 64 tiles: far smaller
/// and quicker than a hash set when the set is large and clustered (all the
/// open space the swarm has made or broken into, the rubble and cracked rock
/// round a blast). A tile emptied is let go, so a set worked away shrinks.
#[derive(Default)]
pub struct CellBits {
    tiles: HashMap<(i64, i64), Box<[u64; 64]>, Fast>,
    len: usize,
}

impl CellBits {
    fn at(c: (i64, i64)) -> ((i64, i64), usize, u64) {
        ((c.0.div_euclid(64), c.1.div_euclid(64)), c.1.rem_euclid(64) as usize, 1u64 << c.0.rem_euclid(64))
    }
    pub fn contains(&self, c: &(i64, i64)) -> bool {
        let (t, row, bit) = Self::at(*c);
        self.tiles.get(&t).is_some_and(|b| b[row] & bit != 0)
    }
    /// True if it wasn't there before.
    pub fn insert(&mut self, c: (i64, i64)) -> bool {
        let (t, row, bit) = Self::at(c);
        let b = self.tiles.entry(t).or_insert_with(|| Box::new([0u64; 64]));
        let was = b[row] & bit != 0;
        b[row] |= bit;
        self.len += !was as usize;
        !was
    }
    /// True if it was there.
    pub fn remove(&mut self, c: &(i64, i64)) -> bool {
        let (t, row, bit) = Self::at(*c);
        let Some(b) = self.tiles.get_mut(&t) else { return false };
        if b[row] & bit == 0 {
            return false;
        }
        b[row] &= !bit;
        self.len -= 1;
        if b[row] == 0 && b.iter().all(|&r| r == 0) {
            self.tiles.remove(&t);
        }
        true
    }
    pub fn len(&self) -> usize {
        self.len
    }
    /// Each of `cells` put in, the tile found once for each run of them in
    /// the same tile (cells in rows mostly come so); those that weren't
    /// there before pushed onto `new`, in order.
    pub fn insert_all(&mut self, cells: &[(i64, i64)], new: &mut Vec<(i64, i64)>) {
        let mut i = 0;
        while i < cells.len() {
            let (t, _, _) = Self::at(cells[i]);
            let b = self.tiles.entry(t).or_insert_with(|| Box::new([0u64; 64]));
            while i < cells.len() {
                let (t2, row, bit) = Self::at(cells[i]);
                if t2 != t {
                    break;
                }
                if b[row] & bit == 0 {
                    b[row] |= bit;
                    self.len += 1;
                    new.push(cells[i]);
                }
                i += 1;
            }
        }
    }
    /// Each of `cells` taken out, the tile found once for each run of them
    /// in the same tile.
    pub fn remove_all(&mut self, cells: &[(i64, i64)]) {
        let mut i = 0;
        while i < cells.len() {
            let (t, _, _) = Self::at(cells[i]);
            let Some(b) = self.tiles.get_mut(&t) else {
                while i < cells.len() && Self::at(cells[i]).0 == t {
                    i += 1;
                }
                continue;
            };
            while i < cells.len() {
                let (t2, row, bit) = Self::at(cells[i]);
                if t2 != t {
                    break;
                }
                if b[row] & bit != 0 {
                    b[row] &= !bit;
                    self.len -= 1;
                }
                i += 1;
            }
            if b.iter().all(|&r| r == 0) {
                self.tiles.remove(&t);
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.len = 0;
    }
    /// The tiles, sorted, each as its corner cell and its rows (bit x of row
    /// y is the cell corner + (x, y)).
    pub fn tiles(&self) -> impl Iterator<Item = ((i64, i64), &[u64; 64])> + '_ {
        let mut keys: Vec<(i64, i64)> = self.tiles.keys().copied().collect();
        keys.sort_unstable();
        keys.into_iter().map(move |t| ((t.0 * 64, t.1 * 64), &*self.tiles[&t]))
    }
    /// Every cell, in a fixed order: tile by tile (sorted by tile), then
    /// row by row, then left to right. (A hash set's order depends on its
    /// history; this depends only on what is in the set.)
    pub fn iter(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.tiles().flat_map(|(o, rows)| {
            rows.iter().enumerate().flat_map(move |(y, &r)| {
                let mut bits = r;
                std::iter::from_fn(move || {
                    if bits == 0 {
                        return None;
                    }
                    let x = bits.trailing_zeros() as i64;
                    bits &= bits - 1;
                    Some((o.0 + x, o.1 + y as i64))
                })
            })
        })
    }
    /// The whole rows of a tile at once (`corner`: the tile's corner cell,
    /// a multiple of 64 each way), joined to what is there.
    pub fn insert_tile(&mut self, corner: (i64, i64), rows: &[u64; 64]) {
        let (t, _, _) = Self::at(corner);
        let b = self.tiles.entry(t).or_insert_with(|| Box::new([0u64; 64]));
        for (r, &n) in b.iter_mut().zip(rows) {
            self.len += (n & !*r).count_ones() as usize;
            *r |= n;
        }
        if b.iter().all(|&r| r == 0) {
            self.tiles.remove(&t);
        }
    }
    /// Drops the cells in the box from (x0, y0) to (x1, y1), corners
    /// included, that `keep` turns down, and lets go of tiles emptied. Only
    /// the tiles that reach into the box are looked at, so a small box in a
    /// big set is cheap.
    pub fn retain_in(&mut self, (x0, y0, x1, y1): (i64, i64, i64, i64), mut keep: impl FnMut((i64, i64)) -> bool) {
        let (tx0, ty0, tx1, ty1) = (x0.div_euclid(64), y0.div_euclid(64), x1.div_euclid(64), y1.div_euclid(64));
        let mut emptied = Vec::new();
        for (&t, rows) in self.tiles.iter_mut() {
            if t.0 < tx0 || t.0 > tx1 || t.1 < ty0 || t.1 > ty1 {
                continue;
            }
            for (y, row) in rows.iter_mut().enumerate() {
                let cy = t.1 * 64 + y as i64;
                if cy < y0 || cy > y1 {
                    continue;
                }
                let mut bits = *row;
                while bits != 0 {
                    let x = bits.trailing_zeros();
                    bits &= bits - 1;
                    let cx = t.0 * 64 + x as i64;
                    if cx >= x0 && cx <= x1 && !keep((cx, cy)) {
                        *row &= !(1u64 << x);
                        self.len -= 1;
                    }
                }
            }
            if rows.iter().all(|&r| r == 0) {
                emptied.push(t);
            }
        }
        for t in emptied {
            self.tiles.remove(&t);
        }
    }
    /// Drops every cell `keep` turns down (see `retain_in`).
    pub fn retain(&mut self, keep: impl FnMut((i64, i64)) -> bool) {
        self.retain_in((i64::MIN, i64::MIN, i64::MAX, i64::MAX), keep);
    }
    /// The memory it holds (bytes): its map's slots and its tiles.
    pub fn held_bytes(&self) -> usize {
        let cap = self.tiles.capacity();
        let slots = if cap == 0 { 0 } else { (cap * 8 / 7).next_power_of_two() };
        slots * (std::mem::size_of::<((i64, i64), Box<[u64; 64]>)>() + 1) + self.tiles.len() * std::mem::size_of::<[u64; 64]>()
    }
}

/// A set of cells that remembers the order they were added in and empties all
/// at once: a list plus a bit-tile set to keep out repeats. For the sandbox's
/// per-tick sets, which are filled, read and emptied over and over.
#[derive(Default)]
pub struct CellQueue {
    list: Vec<(i64, i64)>,
    bits: CellBits,
}

impl CellQueue {
    pub fn insert(&mut self, c: (i64, i64)) -> bool {
        let new = self.bits.insert(c);
        if new {
            self.list.push(c);
        }
        new
    }
    pub fn contains(&self, c: &(i64, i64)) -> bool {
        self.bits.contains(c)
    }
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, (i64, i64)> {
        self.list.iter()
    }
    /// Everything in it, emptying it.
    pub fn drain(&mut self) -> Vec<(i64, i64)> {
        self.bits.clear();
        std::mem::take(&mut self.list)
    }
    /// What in it `take` says to take (in the order they came), leaving the
    /// rest in order.
    pub fn drain_where(&mut self, take: impl Fn(&(i64, i64)) -> bool) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        let bits = &mut self.bits;
        self.list.retain(|c| {
            if take(c) {
                bits.remove(c);
                out.push(*c);
                false
            } else {
                true
            }
        });
        out
    }
}

/// Cells taken out smallest first by a key (as a BTreeSet of (key, cell)
/// would give them, in the same order), for far less than a tree costs: a
/// heap, and a bit per member; an entry left over from a cell taken out by
/// `remove` (or put in again) is skipped when it comes up. (The bodies'
/// cells to look at for rock come free and the blasts' cells settling were
/// tree sets: a 100 Mt fissure charge's slump spent an eighth of its time
/// putting cells in them; 29 Nov.)
pub struct MinCells<K: Ord + Copy> {
    heap: BinaryHeap<Reverse<(K, (i64, i64))>>,
    member: CellBits,
}

impl<K: Ord + Copy> Default for MinCells<K> {
    fn default() -> Self {
        MinCells { heap: BinaryHeap::new(), member: CellBits::default() }
    }
}

impl<K: Ord + Copy> MinCells<K> {
    /// True if it wasn't there before.
    pub fn insert(&mut self, c: (i64, i64), key: K) -> bool {
        if !self.member.insert(c) {
            return false;
        }
        self.heap.push(Reverse((key, c)));
        true
    }
    /// True if it was there.
    pub fn remove(&mut self, c: &(i64, i64)) -> bool {
        let was = self.member.remove(c);
        // (Left-over entries trimmed once they outnumber the members.)
        if was && self.heap.len() > 2 * self.member.len() + 4096 {
            let mut keep = CellBits::default();
            let v: Vec<Reverse<(K, (i64, i64))>> = std::mem::take(&mut self.heap).into_vec().into_iter().filter(|e| self.member.contains(&e.0.1) && keep.insert(e.0.1)).collect();
            self.heap = BinaryHeap::from(v);
        }
        was
    }
    pub fn contains(&self, c: &(i64, i64)) -> bool {
        self.member.contains(c)
    }
    /// The `n` smallest (at most) taken out, smallest first. Where that is
    /// a good share of them, by picking them out of the whole heap at once
    /// and building it again from the rest (taken one by one, 200,000 out
    /// of half a million settling cells cost some 20 ms a tick: 2 Dec).
    pub fn take_first(&mut self, n: usize) -> Vec<(i64, i64)> {
        if n == 0 || self.member.is_empty() {
            return Vec::new();
        }
        if n * 8 < self.heap.len() {
            let mut out = Vec::with_capacity(n);
            while out.len() < n {
                let Some((_, c)) = self.pop_first() else { break };
                out.push(c);
            }
            return out;
        }
        // (Left-over entries dropped, and each member once: the earliest
        // entry of a cell put in again is as good as any.)
        let mut seen = CellBits::default();
        let mut v: Vec<(K, (i64, i64))> = std::mem::take(&mut self.heap).into_vec().into_iter().map(|e| e.0).filter(|e| self.member.contains(&e.1) && seen.insert(e.1)).collect();
        let rest = if v.len() > n {
            v.select_nth_unstable(n);
            v.split_off(n)
        } else {
            Vec::new()
        };
        v.sort_unstable();
        for e in &v {
            self.member.remove(&e.1);
        }
        self.heap = BinaryHeap::from(rest.into_iter().map(Reverse).collect::<Vec<_>>());
        v.into_iter().map(|e| e.1).collect()
    }

    /// The smallest taken out.
    pub fn pop_first(&mut self) -> Option<(K, (i64, i64))> {
        while let Some(Reverse((k, c))) = self.heap.pop() {
            if self.member.remove(&c) {
                return Some((k, c));
            }
        }
        None
    }
    pub fn len(&self) -> usize {
        self.member.len()
    }
    pub fn is_empty(&self) -> bool {
        self.member.is_empty()
    }
}

const BUCKET: i64 = 16;
/// How far over the highest ground haulers fly on long trips (m).
const HAULER_CLEAR_M: f64 = 40.0;
/// How many times faster haulers fly round the body, high over the ground,
/// than climbing and coming down.
pub const HAULER_CRUISE_X: f64 = 4.0;
/// Scouts, Refiners and Tunnelers are parked while drone behaviour is rebuilt
/// around flocks and haulers (they come back in the economy pass): the
/// scripted player doesn't unlock them.
const LEGACY_UNITS: bool = false;
/// How hot an explosion leaves the ground it reaches (kelvin).
const BLAST_K: f64 = 1200.0;
/// The longest a new cutter takes to drop from the mother swarm (seconds).
const DROP_S: f64 = 20.0;
/// The steepest the ground is taken to rise between two samples (for
/// finding the highest point without looking at every metre).
const SLOPE: f64 = 0.3;
/// At most this many candidate cells are weighed per target choice.
const CANDIDATES: usize = 48;
/// The director hands out the pool of drones out of work this often (s).
const POOL_EVERY_S: f64 = 5.0;
/// Drones a flock has work for per face cell it can reach (each face takes
/// a drone at a time, and drones are also flying to and from it).
const DRONES_PER_FACE: f64 = 1.5;
/// With at least this many drones left in the pool after handing out, the
/// director opens new flocks on faces no flock works (at most
/// NEW_FLOCKS_PER_ROUND a round, at least NEW_FLOCK_GAP_M from any other).
const POOL_OPEN: usize = 200;
/// Most drones one flock gets from the pool in a round.
const POOL_SEND_MAX: u32 = 60;
const NEW_FLOCKS_PER_ROUND: usize = 4;
const NEW_FLOCK_GAP_M: f64 = 200.0;
/// Most flocks the director will open.
const MAX_FLOCKS: usize = 3000;
/// Each flock's flow field is swept again this often (s), and at once if
/// its hauler has moved more than FIELD_DRIFT_M; a field swept within that
/// of where a search starts is used for it. (Ground dug since a sweep is
/// open space the field doesn't know yet: cells beside it are still
/// reached through the squares next to it, see `FlowField::reach_m`.)
const FIELD_EVERY_S: u64 = 15;
const FIELD_DRIFT_M: f64 = 12.0;
/// How high over the ground a flock's field reaches (m).
const FIELD_SKY_M: f64 = 40.0;
/// How long the swarm director remembers a flock's waits and deliveries (s).
const DIRECTOR_MEMORY_S: f64 = 180.0;
/// How many of the best cells a drone checks it can see before giving up.
const LOS_TRIES: usize = 16;
/// Metres of solid ground a drone's short hop from the cell it just cut to
/// the next may cross (bumps and ribs it slips round). Flights from the
/// hauler follow the flock's flow field instead.
const LOS_SOLID: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubKind {
    Seed,
    Refiner,
    /// A staging point a Tunneler leaves down its shaft, so the flock can work deep.
    Shaft,
}

#[derive(Debug, Clone)]
pub struct Hub {
    pub x: f64,
    pub y: f64,
    pub kind: HubKind,
    /// For the seed swarm's landing points: which point of the orbit ring.
    pub ring: Option<usize>,
}

/// What a load is made of, roughly: up to six materials and their kg (the
/// least of them dropped as others come), for drawing cargo in its colours.
pub type Mix6 = [(crate::materials::MatId, f32); 6];

/// Add `kg` of material `m` to a mix.
pub fn mix_add(mix: &mut Mix6, m: crate::materials::MatId, kg: f32) {
    if kg <= 0.0 {
        return;
    }
    if let Some(e) = mix.iter_mut().find(|e| e.1 > 0.0 && e.0 == m) {
        e.1 += kg;
        return;
    }
    let (i, least) = mix.iter().enumerate().fold((0, f32::MAX), |b, (i, e)| if e.1 < b.1 { (i, e.1) } else { b });
    if least < kg {
        mix[i] = (m, kg);
    }
}

/// The mother swarm: one long cloud high over the ground, spreading both
/// ways around the body from where it arrived as it grows.
#[derive(Debug, Clone, Copy)]
pub struct Mother {
    /// The direction of its middle (radians, as atan2), and how far it
    /// reaches either side (radians; pi covers the whole body).
    pub centre: f64,
    pub half: f64,
    /// Mass put into growing it (kg).
    pub grown_kg: f64,
    /// Its distance from the body's centre: a circle mother_alt_m above the
    /// highest ground. It comes down as the highest ground is eaten away.
    pub radius: f64,
    /// Mass handed back to the swarm by coming down (kg).
    pub returned_kg: f64,
    /// Mass of its own lost to blasts that engulfed it (kg; Benjamin, 13
    /// Dec: "recoalesce, thinning itself a bit to re-establish coverage"):
    /// it keeps its reach, thinner, until growth makes the loss good. (Not
    /// saved: a loaded game starts it again at 0.)
    pub lost_kg: f64,
}

/// What a flock has been doing lately (decaying averages), for the swarm's
/// decisions: where its cutters cut, how fast, and how hard the going is.
#[derive(Debug, Clone, Copy, Default)]
pub struct FlockStats {
    /// Weighted sum of where recent cuts were, and the weight.
    sx: f64,
    sy: f64,
    w: f64,
    /// kg cut lately, and seconds spent cutting it.
    kg: f64,
    dig_s: f64,
    /// Searches lately that found nothing to cut.
    dry: f64,
    /// Seconds since this flock last split, moved help, or was made.
    calm_s: f64,
    /// Merged into another flock, or left with no cutters: no longer used.
    dead: bool,
    /// Seconds it has had no cutters.
    empty_s: f64,
    /// For the swarm director (see `direct`), over the last few minutes
    /// (each fades by DIRECTOR_MEMORY_S): cutter-seconds spent waiting with a
    /// full hold and nowhere to put it, and kg handed to its haulers; and its
    /// haulers' round trip to the mother swarm and back (seconds, smoothed;
    /// 0 until one has made it).
    wait_cs: f64,
    filled: f64,
    trip_s: f64,
    /// Haulers the director wants it to have.
    want: u32,
}

/// The dome of ground over a buried charge bursts and its gas vents
/// (docs/explosion-sequence.md), for the screen: where (the ground over the
/// charge), how wide the crater is (m), when (game s), and whether the
/// charge was nuclear (a glow of hot gas and glowing rock) or conventional
/// (a puff of fumes, and on a body with air, `air`, a sharp second pulse of
/// pressure as its gas comes out).
#[derive(Debug, Clone, Copy)]
pub struct Vent {
    pub x: f64,
    pub y: f64,
    pub size_m: f32,
    pub t: f64,
    pub nuclear: bool,
    pub air: bool,
}

/// A buried blast's crater beginning to be lifted out (for the screen):
/// which blast (`Boom::seed`), when it starts (game s) and how long its
/// ground takes to go, the top layer first and the bottom last (s). The
/// screen draws the gas under its rising dome only where the ground has
/// gone (guessed, it was drawn over rock still in place).
#[derive(Debug, Clone, Copy)]
pub struct Lift {
    pub seed: u64,
    pub t: f64,
    pub dur: f64,
}

/// A blast's air blast reaching a machine (docs/explosion-sequence.md), for
/// the screen: which (`kind` 0 a cutter by its drone number, 1 a hauler by
/// its own number, `HaulerView::id`, 2 a walker by its id), when the front gets there (game s),
/// and how far it is thrown (m, away from the blast) at how much speed
/// (m/s). The screen draws it flung there, slowing, then flying back to
/// where the simulation has it, at `back` m/s.
#[derive(Debug, Clone, Copy)]
pub struct Push {
    pub kind: u8,
    pub id: u32,
    pub t: f64,
    pub dx: f32,
    pub dy: f32,
    pub speed: f32,
    pub back: f32,
}

/// The base surge of a blast that throws out a crater, on a body with air:
/// a low cloud of dust rolling out along the ground from the crater, slowing
/// (for the screen only). Where it starts (the ground over the charge),
/// when (game s), how far it rolls in the end (m either side), how long it
/// takes to get most of the way (s), how long it is seen (s), and whether
/// it was nuclear (greyer, with steam) or conventional (browner).
#[derive(Debug, Clone, Copy)]
pub struct Surge {
    pub x: f64,
    pub y: f64,
    pub t: f64,
    pub reach_m: f32,
    pub tau_s: f32,
    pub life_s: f32,
    pub nuclear: bool,
    /// Dust off a slope that slid (the screen's own; never from a blast).
    pub slide: bool,
}

/// Something blew up: where, and how big (metres across), for the screen.
#[derive(Debug, Clone, Copy)]
pub struct Boom {
    pub x: f64,
    pub y: f64,
    pub size_m: f32,
    /// A sapper's charge going off underground: a flash, a shock ring and
    /// the heat it leaves, rather than a fireball in the open.
    pub buried: bool,
    /// When it went off (game s): the screen draws what follows from its own
    /// game clock, so it agrees with the simulation at any game speed.
    pub t: f64,
    /// A charge's blast (0 for anything else): how fast its shock runs
    /// through the ground (m/s), when that reaches the ground over it and
    /// when the dome of ground over it bursts (s after `t`; see
    /// `BlastTimeline`), how deep it went off (m under the ground, less than
    /// 0 in the air), and whether it was nuclear.
    pub shock_mps: f32,
    pub t_surface: f32,
    pub t_vent: f32,
    pub depth_m: f32,
    pub nuclear: bool,
    /// What kind of charge it was (Nuclear for anything else).
    pub charge: crate::charge::Charge,
    /// An antimatter charge in the open on a body with air: how far the air
    /// its gamma rays light up glows (m; 0 for none).
    pub glow_m: f32,
    /// A charge in the open on a body with air: how far its fireball reaches
    /// (m; 0 for none) and when it is full size (s after `t`).
    pub fireball_m: f32,
    pub fireball_s: f32,
    /// A charge's air blast, on a body with air: where its front leaves from
    /// (the ground over a buried charge, or the charge), when the front that
    /// does its work leaves (s after `t`: a buried conventional charge's
    /// when its dome bursts), and how far out it blows machines away (m; 0
    /// for none). The screen draws a ring of dust running out along the
    /// ground at the front's own speed to there.
    pub air_x: f64,
    pub air_y: f64,
    pub air_t: f32,
    pub air_m: f32,
    /// How fast its front runs out from `air_t` on (faster close in, by its
    /// strength: see `AirFront`).
    pub air_front: sapper::AirFront,
    /// A buried charge's: how far either side of over it the ground jumps
    /// (m; 0 for none), for the dust it throws up as the shock gets there
    /// (drawn on a body with no air, which has no air blast to draw).
    pub spall_m: f32,
    /// How fast the top of a buried charge's dome rises over it, from
    /// `t_surface` until `t_vent` (m/s; 0 for none).
    pub dome_mps: f32,
    /// Its crater, if it throws one: how far it reaches either side of over
    /// it, and how deep in its middle (m).
    pub hole_m: [f32; 2],
    /// A fissure charge: how far its fissures reach (m; 0 for anything
    /// else), and its roll of the dice (see `Fissures::new`). Its `t` is
    /// when its dart was shot, its `x`, `y` where the dart stops.
    pub fissure_m: f64,
    pub seed: u64,
    /// A fissure charge's ground when its dart was shot (see
    /// `fissure::FISSURE_GROUND_N`; zeros for anything else).
    pub fissure_ground: [f32; fissure::FISSURE_GROUND_N],
    /// A kinetic strike's projectile (0s for anything else): how fast it hit
    /// (m/s), how steeply (radians over the level), which way along the
    /// ground (+1 or -1), and how long it was (m).
    pub impact: [f32; 4],
    /// Its crater's middle along the ground from over where it went off (m,
    /// the way the angle grows; 0 but for a kinetic strike's, which runs
    /// along its channel).
    pub hole_x: f32,
    /// A buried charge's room it melts and blows round itself (m; 0: not
    /// known, see cine.rs).
    pub cavity_m: f32,
    /// The body's pull where it went off (m/s2; 0 not known): what its hot
    /// gas rises by (cine.rs `thermal_rise`).
    pub pull: f32,
}

/// Something worth a look happened (for the camera director).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happening {
    /// A full hauler lifting off for the mother swarm.
    HaulerLift,
    /// A flock set down where there was none: dropped by the mother swarm,
    /// or split off another.
    NewFlock,
    Merge,
    Explosion,
    /// Cutters broke into a cave, or into lava or a sea.
    Breach,
    /// Rich ore being cut.
    RichOre,
    /// Drones lost (burned, crushed, run dry).
    Losses,
}

/// Angle between two directions (radians, 0 to pi).
fn ang_dist(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(std::f64::consts::TAU);
    d.min(std::f64::consts::TAU - d)
}

/// How high (distance from the centre) a hauler flies from `from` to `to`:
/// a long way, clear over the highest ground (`top`); a short hop, a
/// little above the higher end.
pub fn route_cruise(from: (f64, f64), to: (f64, f64), top: f64) -> f64 {
    let (r0, r1) = ((from.0 * from.0 + from.1 * from.1).sqrt(), (to.0 * to.0 + to.1 * to.1).sqrt());
    let arc = ang_dist(from.1.atan2(from.0), to.1.atan2(to.0)) * r0.max(r1);
    if arc > 60.0 {
        r0.max(r1).max(top + HAULER_CLEAR_M)
    } else {
        r0.max(r1) + 10.0
    }
}

/// The three parts of a hauler's way: straight up to `cruise`, round the
/// body at that height, straight down. Lengths (m).
fn route_parts(from: (f64, f64), to: (f64, f64), cruise: f64) -> (f64, f64, f64, f64, f64) {
    let (r0, r1) = ((from.0 * from.0 + from.1 * from.1).sqrt(), (to.0 * to.0 + to.1 * to.1).sqrt());
    let (a0, a1) = (from.1.atan2(from.0), to.1.atan2(to.0));
    let mut da = a1 - a0;
    while da > std::f64::consts::PI {
        da -= std::f64::consts::TAU;
    }
    while da < -std::f64::consts::PI {
        da += std::f64::consts::TAU;
    }
    ((cruise - r0).max(0.0), cruise * da.abs(), (cruise - r1).max(0.0), a0, da)
}

/// Length (m) of a hauler's way from `from` to `to` flying at `cruise`, as
/// metres at climbing speed (the way round counts less: it is flown faster).
pub fn route_len(from: (f64, f64), to: (f64, f64), cruise: f64) -> f64 {
    let (up, across, down, _, _) = route_parts(from, to, cruise);
    up + across / HAULER_CRUISE_X + down
}

/// Lava freezing over liquid counts as loose (and falls) only where the
/// liquid under it hangs over open space within this many cells: a blob
/// in the air, not a magma layer.
const FROZEN_BLOB_DEEP: usize = 8;

/// Where a hauler is a share `k` (0 to 1) of the way along.
pub fn route_at(from: (f64, f64), to: (f64, f64), cruise: f64, k: f64) -> (f64, f64) {
    let (up, across, down, a0, da) = route_parts(from, to, cruise);
    let across = across / HAULER_CRUISE_X;
    let total = up + across + down;
    if total < 1e-9 {
        return to;
    }
    let s = k.clamp(0.0, 1.0) * total;
    if s <= up {
        let u = (from.0 * from.0 + from.1 * from.1).sqrt().max(1e-9);
        let r = u + s;
        return (from.0 / u * r, from.1 / u * r);
    }
    if s <= up + across {
        let a = a0 + da * ((s - up) / across.max(1e-9));
        return (a.cos() * cruise, a.sin() * cruise);
    }
    let v = (to.0 * to.0 + to.1 * to.1).sqrt().max(1e-9);
    let r = v + (total - s);
    (to.0 / v * r, to.1 / v * r)
}

#[derive(Debug, Clone, Default)]
pub struct Sample {
    pub t: f64,
    pub harvesters: u32,
    pub packet: u64,
    pub scouts: u32,
    pub refiners: u32,
    pub on_trips: u32,
    pub energy: f64,
    pub mass_available: f64,
    pub credited_total: f64,
    pub consumed: f64,
    pub mass_rate: f64,
    pub avg_haul_m: f64,
    pub hubs: u32,
    pub brownout_share: f64,
}

pub struct Sim {
    pub world: World,
    pub eco: Economy,
    pub tick: u64,
    /// The energy reserve (E): the grid's pool, capped at `grid.cap`.
    pub energy: f64,
    /// The energy grid's books: who makes and who spends, the delta, the
    /// stall (src/energy.rs).
    pub grid: crate::energy::Grid,
    /// The accumulators (units/accumulator.rs): the swarm's energy
    /// converters; the first comes free with the swarm (`acc_dropped`).
    pub(crate) accumulators: Vec<accumulator::Accumulator>,
    pub(crate) acc_dropped: bool,
    /// The arrival on this body (units/arrival.rs): inactive for the old instant start.
    pub(crate) arrival: arrival::State,
    /// The furnace ship (units/furnace.rs), the cargo ships (units/cargo.rs), the run tree
    /// (units/research.rs) and the core, the prize (units/prize.rs).
    pub furnace: furnace::State,
    pub cargo_ships: Vec<cargo::CargoShip>,
    /// Energy put by toward the next cargo ship (E).
    pub cargo_paid_e: f64,
    /// A hauler called for and not yet affordable: cutters wait till it is (cheap cutters spent
    /// every joule as it came, and a dear hauler was never paid for: 3 haulers to 4,000 cutters on
    /// the 1 km tutorial asteroid).
    pub hauler_owed: bool,
    pub research: research::State,
    pub prize: Option<prize::State>,
    /// The exit, once the core is harvested (units/exit.rs).
    pub exit: exit::State,
    /// The furnace ship broken down (units/exit.rs).
    pub exit_furnace_gone: bool,
    /// Fuel (with its oxygen) taken down to the accumulators, and burnt to
    /// exhaust, in all (kg; the exhaust leaves to space as its smoke).
    pub acc_fuel_kg: f64,
    pub acc_exhaust_kg: f64,
    /// What the black hole has eaten (kg: cutters, loose ground, rubble),
    /// turned to energy; cutters antimatter has zapped (kg, vaporised).
    pub acc_eaten_kg: f64,
    pub acc_zapped_kg: f64,
    /// Fuel set aside for the accumulators from each delivery (kg, by
    /// element): what their couriers take down.
    pub fuel_bunker: Vec<f64>,
    /// The energy storage ships and what their tanks hold, by cell kind (the
    /// reserve's cap is theirs; src/cells.rs).
    pub store: crate::cells::Store,
    /// Mass delivered and credited, minus everything spent.
    pub mass: f64,
    /// Elements delivered to the mother swarm, kept to build cutters and
    /// haulers from (see recipes.rs), and those on their way to it.
    pub stock: crate::recipes::Stock,
    pub transit: crate::recipes::Transit,
    /// Parts made from the stockpile and not yet built into anything (see
    /// recipes.rs).
    pub parts: crate::recipes::Parts,
    /// The fabricator, the factory's bays and the director's orders (see
    /// production.rs).
    pub prod: crate::production::Production,
    /// The same by material (kg, by material id), for showing what was
    /// brought up in its own colours: on its way, and delivered lately
    /// (fading, a few minutes' worth).
    transit_mats: Vec<f64>,
    transit_mats_total: f64,
    /// What each flock has been cutting lately (for its haulers' cargo).
    flock_mix: Vec<Mix6>,
    recent_mats: Vec<f64>,
    /// All delivered, by material, ever (kg): what the swarm has collected.
    pub collected_mats: Vec<f64>,
    /// Blasts on the mother swarm (units/immolate.rs): strikes, resting
    /// cutters wrecked, kg of stockpile fallen to the ground, kg burnt up
    /// (its own body and stockpile that made no cell).
    pub mother_harm: [f64; 4],
    mother_strikes: Vec<MotherStrike>,
    /// Swarm matter falling to the ground (immolate.rs `Falling`).
    falling: immolate::FallingQueue,
    /// Strikes' falls still to be worked out, a few thousand a tick
    /// (immolate.rs `FallJob`).
    fall_jobs: Vec<immolate::FallJob>,
    /// Drones the flocks had room for at the pool's last round (economy on:
    /// no more are built than there is work for).
    pub last_room: u64,
    /// The cutter as the economy file has it, before its levers; and the
    /// levers now in `eco.harvester` (see `apply_cutter_levers`).
    pub(crate) cutter_base: crate::economy::Harvester,
    pub(crate) cutter_applied: crate::economy::CutterLevers,
    /// Slots with nothing to cut and nowhere to go, as the director's last
    /// round left them (none while there are, new cutters are not flown
    /// down to flocks: see `try_build`).
    pub slot_spare: u64,
    /// kg taken out of the stockpile to build with, all told.
    pub stock_spent: f64,
    /// What the refinery's fuser has made.
    pub fuser: crate::fuser::Fuser,
    pub delivered_credited: f64,
    pub spent_mass: f64,
    pub recovered_mass: f64,
    pub levels: Vec<u32>,
    pub scout_unlocked: bool,
    pub refiner_unlocked: bool,
    pub scouts: u32,
    pub hubs: Vec<Hub>,
    ring: Vec<(f64, f64)>,
    /// Direction of each orbit point, and the landing point dropped there (if any).
    ring_dir: Vec<(f64, f64)>,
    ring_hub: Vec<Option<usize>>,
    /// The landing point under the seed swarm right now: new drones start here.
    orbit_hub: usize,
    /// Drones based at each delivery point, so work can be shared out evenly.
    hub_load: Vec<u32>,
    /// Hubs where a search just found nothing free: drones don't search
    /// there again until free work appears within reach (see `work_near`).
    hub_dry: Vec<bool>,
    /// Bumped whenever a hub opens, dries up, ends or appears.
    hub_gen: u64,
    /// Haulers by site (indices into `haulers`, ascending), so a drone finds
    /// its flock's hauler without scanning every hauler. Rebuilt at the top
    /// of a step when `haulers_moved`; while stale, lookups scan instead.
    hauler_by_site: Vec<Vec<usize>>,
    haulers_moved: bool,
    /// Hubs by square of `search_m`, so `work_near` checks only the hubs
    /// near a cell. Rebuilt when `hubs_moved` or the count changes.
    hub_grid: HashMap<(i64, i64), Vec<usize>, Fast>,
    hub_grid_n: usize,
    hubs_moved: bool,
    /// Drones waiting for work because every hub was dry (each at its own hub).
    parked: Vec<u32>,
    /// The haulers, and per flock the cutters waiting to unload; and the
    /// number the next hauler gets (its own for its life, where its place
    /// in the list shifts as others retire; not saved, numbered afresh).
    pub haulers: Vec<Hauler>,
    next_hauler_id: u32,
    site_wait: Vec<Vec<u32>>,
    /// Cutters lost when their energy ran out, and haulers broken down.
    pub starved: u64,
    pub haulers_lost: u64,
    /// kg of cargo burned by drones for their own energy.
    pub fuel_kg: f64,
    pub mother: Mother,
    /// The swarm far from the camera, a sector of surface at a time (see
    /// units/far.rs).
    pub far: Far,
    /// The ground's height in evenly spaced directions, as last checked
    /// (it only goes down), for finding the highest point.
    pub(crate) peaks: Vec<f64>,
    /// Around the highest of those, the highest ground found between each
    /// direction and the next (NaN: not looked at yet).
    pub(crate) fine_peaks: Vec<f64>,
    /// Where the sweep over `peaks` has got to, and how many sweeps done.
    peaks_cursor: usize,
    pub peaks_version: u64,
    /// Where blasts went off lately (game time, place, how far round their
    /// ground changes, m): the ground's heights there looked at again every
    /// couple of seconds for a minute (see `Sim::heights_near`).
    pub(crate) fresh_spots: Vec<(f64, (f64, f64), f64)>,
    /// Plants whose ground settled from under them, to look at for hanging
    /// (see `Sim::hang_queued`).
    pub(crate) hang_queue: Vec<(i64, i64)>,
    /// Blasts' scars to lay again once what they threw has come down (game
    /// time, and the scar: see `Sim::blast_scar`).
    pub(crate) scars: Vec<(f64, (f64, f64, f64, f64))>,
    flock: Vec<FlockStats>,
    /// Flocks split off, merged, and cutters sent to help.
    pub splits: u64,
    pub merges: u64,
    pub helpers_sent: u64,
    pub haulers_retired: u64,
    /// Explosions since the screen last looked.
    booms: Vec<Boom>,
    /// Happenings since the screen last looked (at most a few hundred).
    happenings: Vec<(Happening, f64, f64)>,
    pub explosions: u64,
    drones: Vec<Drone>,
    /// Cutters as slots, by flock (units/slots.rs), their events, the trips
    /// set off since the game last asked, and whether the clouds changed.
    slot_flocks: Vec<slots::SlotFlock>,
    slot_events: std::collections::BinaryHeap<std::cmp::Reverse<(u64, u32, u32, u16)>>,
    slot_views: Vec<SlotTripView>,
    slot_clouds_changed: bool,
    /// The next number a new slot gets: a slot keeps its number for life,
    /// whatever flock it is given to (flock flow v2: the screen follows each
    /// one by it; not saved: set past every number in use on loading).
    slot_uid: u32,
    /// Slots that left a flock other than by a trip, since the screen last
    /// took them: (slot, the flock it left, the flock it joined); joined
    /// `SLOT_RETIRED`: worn out and recycled into its hauler; `SLOT_LOST`:
    /// lost out of its cloud. For the screen only (it flies each into or out
    /// of a hauler rather than have it jump).
    slot_moves: Vec<(u32, u32, u32)>,
    /// (Tests) trips planned: count, kg, seconds, stops.
    slot_stats: (u64, f64, f64, f64),
    /// (Tests) slot-seconds: all, out on a trip, waiting, in a flock marked dry.
    slot_busy: (f64, f64, f64, f64),
    events: EventQueue,
    /// Diggable cells: what they are made of, and the smell of ore behind them.
    frontier: CellMap<Face>,
    /// The dig face again, by 16 m bucket, with each cell's details, for the
    /// target search (kept exactly in step with `frontier`).
    buckets: CellMap<Vec<((i64, i64), Face)>>,
    /// Dig-face cells that are liquid (lava on the face).
    liquid_faces: usize,
    /// Scratch space for the target search, reused between searches.
    cands: Vec<((i64, i64), f64, f64)>,
    /// Drones currently headed to each cell (up to four, one per face).
    reserved: CellMap<u8>,
    open: CellBits,
    /// Open cells known to be outside the body (not natural voids).
    outside: CellBits,
    /// Landing points over open liquid, where no drones are dropped.
    wet_hubs: std::collections::BTreeSet<usize>,
    next_free_build: u64,
    avg_haul: f64,
    last_far_cell: Option<(i64, i64)>,
    pub brownout_ticks: u64,
    window_mined: f64,
    window_brownout: u64,
    pub samples: Vec<Sample>,
    pub launched_at: Option<f64>,
    pub seed_mass: f64,
    pub harvesters_built: u64,
    pub deaths: u64,
    /// Why cells in reach were passed over in searches: too far, taken,
    /// unreachable through open space, not worth it; and taken (diagnostic).
    pub passed: [std::sync::atomic::AtomicU64; 5],
    /// Directions (milliradians) where open_flocks has surveyed new ground.
    zones_opened: std::collections::BTreeSet<i64>,
    /// Worn-out cutters taken aboard their hauler as scrap.
    pub recycled: u64,
    /// Cutters built because the flocks had room for them.
    pub cutters_built_for_room: u64,
    pub purchases: Vec<(f64, String)>,
    /// Harvesters beyond the individual cap, working as one packet.
    pub packet: u64,
    packet_budget: f64,
    packet_deaths: f64,
    packet_hub: usize,
    /// Calibration: kg per second delivered by one individual Harvester.
    pub rate_per_drone: f64,
    window_delivered: f64,
    pub packet_leaves: u64,
    packet_last: Option<(i64, i64)>,
    alive_count: u32,
    on_trip_count: u32,
    /// Times a flock moved its hauler away from lava.
    pub site_moves: u64,
    /// Each flock's flow field (see `flow`), by hub, and a count bumped
    /// whenever one is rebuilt (for the screen).
    pub fields: Vec<Option<std::sync::Arc<FlowField>>>,
    pub fields_version: u64,
    /// Work each flock has room for (see `free_faces`), counted with its
    /// field; drones in the pool by the flock they last belonged to; and
    /// when the pool was last handed out.
    capacity: Vec<u32>,
    pooled_at: Vec<u32>,
    pub pool_sent: u64,
    pool_noted: u64,
    pub flocks_opened: u64,
    pub flow_s: f64,
    pub sweeps: u64,
    /// The swarm director's last few calls (see `direct`), haulers it has
    /// built, and when each flock may next note a call it didn't act on.
    pub director_log: std::collections::VecDeque<String>,
    pub haulers_built: u64,
    director_quiet: Vec<u64>,
    /// How hot each liquid was when last blasted out of a vent (0: never).
    eject_k: Vec<f64>,
    /// Times the dead were cleared from the drone list, and how many dead
    /// there must be first.
    pub compactions: u64,
    pub compact_min: usize,
    /// kg already cut from cells that take several trips.
    progress: CellMap<f64>,
    /// Starting advantages bought with Seed Mass.
    pub perks: Vec<String>,
    perk_cargo: f64,
    perk_speed: f64,
    perk_dig: f64,
    perk_energy: f64,
    /// When the launch threshold was reached; the player launches at their next check-in.
    pub ready_at: Option<f64>,
    pub check_ins: u32,
    /// Cargo multiplier from upgrades and perks, kept current for target choice.
    up_cached_cargo: f64,
    /// The hauler lever tiers the swarm has unlocked (`HAULER_LEVERS`; units/hauler.rs `update_hauler_tiers`): haulers take them
    /// when couriers refit them.
    pub(crate) hauler_tiers: HaulerTiers,
    /// How well the swarm sees each cell's effort and value right now (0 = blind, 1 = exact).
    pub sense_effort: f64,
    pub sense_value: f64,
    /// Falling sand, heat and reactions.
    pub sandbox: Sandbox,
    /// Loose rigid bodies: rock cut free, and wrecked drones.
    pub bodies: Bodies,
    /// Ground pouring: grains of loose ground on the move in bulk (see
    /// pour.rs).
    pub pour: crate::pour::Pour,
    /// Drones wrecked by lava or heat, and crushed by falling rock.
    pub burned: u64,
    pub crushed: u64,
    /// Which drones are out working each cell (so falling rock can find them).
    working: CellMap<Vec<u32>>,
    /// Loads of lava swallowed by drones.
    pub lava_swallowed: u64,
    pub tunneler_unlocked: bool,
    tunnelers: Vec<Bore>,
    /// Rock cracked by a blast's shock or a Tunneler's passing: quicker to
    /// cut, and no depth penalty. (Bit tiles, as `loose`: a big blast cracks
    /// and loosens hundreds of thousands of cells, packed close together.)
    fractured: CellBits,
    /// Loose debris (blast rubble, thrown and fallen rock): cutters pick it
    /// up in `harvester.loose_s` a cell, whatever it is.
    loose: CellBits,
    /// Materials that are always loose (dead plant matter).
    loose_mat: Vec<bool>,
    /// Melt from sapper blasts, cooling: (tick it turns to glass, cell).
    melt: std::collections::VecDeque<(u64, (i64, i64))>,
    /// Loose rubble and melt that may still move: it falls, slides down
    /// slopes, and melt runs sideways into cracks (the proving ground's
    /// settling), a cell or two a tick.
    settling: sapper::Settling,
    /// Loose cells out of sight that would settle: they wait, and settle
    /// once the view comes over them (as sand does).
    /// (By square, so a view coming over some finds them quickly: a set
    /// walked whole at every change of view, after a 100 Mt fissure charge
    /// millions of cells out of sight, was 200 ms of every game second.)
    settle_wait: crate::sandbox::Waiting,
    /// Loose cells in ground a fissure charge is still to slump: they wait
    /// for it (its slump moves them), and settle once it is done.
    fissure_held: CellSet,
    /// Broken rock in the air on its way out of a plume, thrown a little at
    /// a time: (tick, from, material, velocity).
    plume_out: std::collections::VecDeque<(u64, (f64, f64), MatId, (f64, f64))>,
    /// Ground over a blast to be thrown out of its crater, a layer at a
    /// time, lifted only as it goes (so the crater opens as it is thrown),
    /// in pieces of a cell or a clump (see `sapper::Ejecta`). Not saved:
    /// what is left of it stays put.
    eject: crate::dueq::DueQueue<sapper::Ejecta>,
    /// The last crater thrown: its cells, and how deep its bowl was planned
    /// at the middle (m), for the timings and tests.
    pub last_crater: (usize, f64),
    /// The last blast on screen with held pieces: how many it held, how
    /// many it threw out whole as rock bodies, and how many cells those
    /// were (for the timings and tests).
    pub last_chunks: (usize, usize, usize),
    /// The last blast's shock field (see `sapper::ShockField`): its nodes,
    /// the work it took and how long (s), for the timings and tests.
    pub last_field: (usize, u64, f64),
    /// Chunks of the plant overlay a blast will read, still to be built
    /// ahead of it (see Flora::prepare), nearest its crater first.
    pub(crate) flora_todo: std::collections::VecDeque<(i64, i64)>,
    /// Sappers caught in a blast, going off a moment later: (tick, where).
    chain: Vec<(u64, (f64, f64), f64, f64)>,
    /// Blasts going off, their shock fronts running out over the ticks
    /// (see `sapper::BlastJob`). Not saved: `finish_blasts` before a save.
    blast_jobs: Vec<sapper::BlastJob>,
    /// Charges counting down, their craters worked out ahead (see
    /// `prime_blast`).
    primed: Vec<sapper::Primed>,
    /// The sand's count of cells stepped when last logged (DFT_BLAST_LOG).
    sand_logged: u64,
    /// The most time a tick charges counting down may take being worked
    /// out (s), in the game (see `primes_advance`); None: their budget
    /// only, as in the tests, which must come out the same every run. Not
    /// saved.
    pub prime_time_s: Option<f64>,
    /// What is left this tick of the blasts' fronts' own budget
    /// (sapper::FRONT_BUDGET), and when this tick's fronts began (clock s).
    pub(crate) front_left: u64,
    pub(crate) front_t0: f64,
    /// The most time a tick blasts' fronts may take (s), in the game; None:
    /// their budget only, as in the tests. Not saved.
    pub front_time_s: Option<f64>,
    /// This tick's settling, for DFT_BLAST_LOG: falls and cells in them,
    /// slumps and cells, single moves, cells looked at.
    pub(crate) settle_log: [u64; 6],
    /// Fissure charges from when their darts are shot until their ground
    /// has slumped (see `fissure::FissureJob`). Not saved either.
    fissure_jobs: Vec<fissure::FissureJob>,
    next_tunnel_k: usize,
    /// Metres of shaft bored, shafts finished, and kg the drills cut.
    pub tunnel_m: u64,
    pub tunnels_done: u64,
    pub tunnel_kg: f64,
    /// What this body offers the specialists, and the specialists out (see
    /// specialists.rs).
    pub skills: Skills,
    units: platform::Units,
    /// Placeholder animals (bodies with a [fauna] section: the Dev planet).
    fauna: fauna::Fauna,
    /// (Profiling) seconds spent on the animals.
    pub fauna_prof: f64,
    /// Profiling (native builds): seconds spent in each part of a step, named
    /// in PROF_NAMES. The first four add up to the whole step; the rest are
    /// parts of those.
    pub prof: [f64; 8],
    /// (Profiling) finer timings: break_free_big, break_free, bodies step,
    /// rock landed, sandbox step, sandbox changes applied, blast tick, the rest.
    pub prof2: [f64; 12],
    /// (Profiling) blast rubble settling: seconds in all, the dearest tick's
    /// seconds, and cells moved.
    pub settle_prof: [f64; 8],
    /// (Profiling) the per-second work: packets, site safety, waiting
    /// cutters' heat, flow fields, the pool, (spare).
    pub prof3: [f64; 6],
    /// (Profiling) the fleet commander's second: catch-up, books, matter
    /// adrift, drop-off points, calls, answers.
    pub prof4: [f64; 6],
    /// (Profiling) drop-off points moved, and drones turned for them.
    pub moved_docks: u64,
    /// Cutters flying a load home, by (flock, drop-off point), for
    /// `hauler_filled` (may hold some no longer flying there: each is
    /// checked). Stale after drones are renumbered or a save is loaded:
    /// then rebuilt from every drone.
    pub(super) inbound_idx: HashMap<(usize, usize), Vec<u32>, Fast>,
    pub(super) inbound_stale: bool,
    /// This tick's searches for work made ahead, side by side (drone ->
    /// the reach and cells weighed), see `prefetch_searches`.
    pub(super) prefetched: HashMap<u32, (f64, Vec<((i64, i64), f64, f64)>), Fast>,
    /// The work searches made for this second's waves, by flock (see
    /// `slot_wave_searches`); empty between.
    pub(super) slot_wave_cands: std::collections::HashMap<usize, slots::WaveList>,
    /// The same for the less picky search, made when first needed.
    pub(super) slot_wave_loose: std::collections::HashMap<usize, slots::WaveList>,
    /// (Profiling) a cut: mining the cell from the world, opening it (face,
    /// sandbox, bodies), the whole cut, the whole far trip, (spare), cells mined.
    pub prof5: [f64; 6],
    pub turned: u64,
    /// Where cutters are simulated cell by cell (see `set_focus`): None
    /// everywhere (tests and tools); Some(None) nowhere (zoomed out); else
    /// flocks whose hauler is in this rectangle of cells. Elsewhere a cutter's
    /// whole trip is worked out at once (`far_trip`).
    pub(super) focus: crate::sandbox::Attention,
    /// Cutter trips worked out at once, and cell by cell (for the F1 panel).
    pub far_trips: u64,
    pub near_trips: u64,
    /// For each flock, the tick it came into the focus (None: out of it),
    /// and whether its cutters have been caught up since (see `catch_up`).
    pub(super) focus_since: Vec<Option<u64>>,
    pub(super) caught_up: Vec<bool>,
    /// Cutters brought home early by `catch_up` (for the bench).
    pub caught: u64,
    /// The only specialists the replicator orders (None: any with a bay).
    /// The game sets it from economy.toml's `game_deploys`; not saved.
    pub deploy_only: Option<Vec<crate::production::Unit>>,
    /// Build units the moment they're ordered, straight from the stockpile
    /// (raw or refined: refining is taken as done) and energy, with no
    /// fabricator or bay times (`build_now`). The game, until production
    /// is put together; not saved.
    pub instant_build: bool,
    /// The fleet commander's (units/fleet.rs): each flock's drop-off
    /// points, the calls for haulers waiting (newest last, answered first),
    /// and its books. Worked out again from the flocks, not saved.
    pub(super) docks: Vec<Vec<(f64, f64)>>,
    pub(super) calls: Vec<Call>,
    /// kg on its way to each drop-off point (flock, point) in cutters'
    /// holds (see `Drone::promised`): a hauler that these would fill is
    /// no longer a place to go. Not saved (loaded drones start idle).
    pub(super) incoming: HashMap<(usize, usize), f64, Fast>,
    pub fleet_books: FleetBooks,
    /// Bodies adrift near each flock that no cutter has gone for yet
    /// (sorted each second; see units/cutter.rs `sort_adrift`).
    pub(super) adrift: Vec<Vec<crate::bodies::Adrift>>,
    /// Bodies a cutter is on its way to grab (drone -> body), and the
    /// bodies claimed so.
    pub(super) grabs: HashMap<u32, u64>,
    pub(super) claimed: std::collections::HashSet<u64>,
    /// Bodies cutters have taken out of the air.
    pub grabbed: u64,
    /// Whether cutters go for loose bodies adrift at all (on; benches
    /// switch it off to compare).
    pub grab_adrift: bool,
    /// (Profiling) seconds spent in each unit's own code (units/*.rs), named
    /// in UNIT_NAMES, so each unit's cost shows on its own.
    pub unit_prof: [f64; 7],
    /// How often things happened, named in COUNT_NAMES.
    pub counts: [u64; 6],
    /// Economy off (a test mode for the game): drones cost nothing and the
    /// swarm grows to this many, all simulated one by one; no purchases, no
    /// launch. None (the default) is the real game. Not saved or hashed.
    pub free_drones: Option<u64>,
    /// (Benchmarks, with `free_drones`) specialists kept at these counts for
    /// free: one launched a second while short (see src/bin/unitbench.rs).
    pub free_units: Vec<(crate::production::Unit, u32)>,
    /// A recording under way (src/replay.rs), and how paced work asks the
    /// clock (`Sim::paced`). Not saved or hashed.
    pub(crate) recording: Option<crate::replay::Recorder>,
    pub(crate) pace: std::sync::Mutex<crate::replay::Pace>,
    /// For a renderer keeping its own copy of every drone's flight leg: the
    /// drones whose leg changed since it last looked. None keeps no record.
    pub leg_track: Option<LegTrack>,
    /// The plants' life cycle (src/life.rs), if anything lives here.
    pub life: Option<crate::life::Life>,
    /// Sapper plumes since the screen last looked: where the broken rock
    /// blasts out of the ground, and how hard (for the dust column).
    pub plumes: Vec<(f64, f64, f32)>,
    /// Slopes of loose ground that failed since the screen last looked
    /// (talus.rs): where the slide comes down, how many cells, and how far
    /// it dropped (m), for the dust it raises.
    pub slides: Vec<(f64, f64, f32, f32)>,
    /// Animals burst by abductors' lasers (or flung by a blast) since the
    /// screen last looked: where, and their kg (for the red burst).
    pub gore: Vec<(f64, f64, f32)>,
    /// Kinetic strikes called in since the screen last looked (to draw them
    /// coming in), and the projectiles of strikes still to go off, by the
    /// cell their blast goes off in (see units/kinetic.rs).
    pub strikes: Vec<Incoming>,
    impacts: Vec<((i64, i64), Impactor, f64)>,
    /// Kinetic strikes called in and still on their way: when they hit, on
    /// what, and what.
    kinetic_calls: Vec<(f64, (f64, f64), Impactor)>,
    /// Kinetic projectiles boring into the ground (units/kinetic.rs).
    kinetic_jobs: Vec<kinetic::KineticJob>,
    /// Ion cannon beams (units/ion.rs): at work, and for the screen, those
    /// called in, each tick's, and what they did.
    ion_jobs: Vec<ion::IonJob>,
    ion_shows: Vec<IonShow>,
    ion_now: Vec<IonNow>,
    ion_events: Vec<IonEvent>,
    /// Impact craters growing (units/kinetic.rs).
    impact_flows: Vec<kinetic::ImpactFlow>,
    /// Charges called in by a salvo and still on their way: when they go
    /// off, over what, how big, what kind, how deep (see units/salvo.rs).
    charge_calls: Vec<(f64, (f64, f64), f64, crate::charge::Charge, f64)>,
    /// Where thrown ground has landed, if asked (for tests: None, not kept).
    pub landed_log: Option<Vec<(i64, i64)>>,
    /// Blasts' domes bursting since the screen last looked.
    pub vents: Vec<Vent>,
    /// Blasts' craters beginning to be lifted out, likewise.
    pub lifts: Vec<Lift>,
    /// Machines blasts' air blasts reach, and their base surges, since the
    /// screen last looked.
    pub pushes: Vec<Push>,
    pub surges: Vec<Surge>,
    /// The latest blast's air blast, as it has got so far (for tests).
    pub air_last: Option<AirReport>,
    /// The latest nuclear blast in the open's fireball and flash, as they
    /// have got so far (for tests).
    pub flash_last: Option<FlashReport>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn clock() -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}
#[cfg(target_arch = "wasm32")]
pub(crate) fn clock() -> f64 {
    0.0
}

/// cos and sin of 2*pi/n from their power series: plain arithmetic, so the same
/// on every machine (library trig functions are not guaranteed to be).
fn turn(n: u32) -> (f64, f64) {
    let a = 2.0 * std::f64::consts::PI / n as f64;
    let (mut c, mut s, mut term_c, mut term_s) = (0.0, 0.0, 1.0, a);
    for k in 0..12 {
        c += term_c;
        s += term_s;
        let k2 = (2 * k + 1) as f64;
        term_c *= -a * a / (k2 * (k2 + 1.0));
        term_s *= -a * a / ((k2 + 1.0) * (k2 + 2.0));
    }
    (c, s)
}

/// cos and sin of an angle in degrees, from their power series (plain
/// arithmetic, the same on every machine).
fn cos_sin_deg(deg: f64) -> (f64, f64) {
    let a = deg * std::f64::consts::PI / 180.0;
    let (mut c, mut s, mut tc, mut ts) = (0.0, 0.0, 1.0, a);
    for k in 0..12 {
        c += tc;
        s += ts;
        let k2 = (2 * k + 1) as f64;
        tc *= -a * a / (k2 * (k2 + 1.0));
        ts *= -a * a / ((k2 + 1.0) * (k2 + 2.0));
    }
    (c, s)
}

fn unit(x: f64, y: f64) -> (f64, f64) {
    let l = (x * x + y * y).sqrt().max(1e-12);
    (x / l, y / l)
}

fn dist2(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// A cell on the dig face, as the swarm knows it.
#[derive(Debug, Clone, Copy)]
struct Face {
    mat: MatId,
    /// Average extra worth (multiplier above 1) of the rock within a few metres
    /// behind this cell, and further out (only Scouts smell that far).
    near: f32,
    far: f32,
}

/// Directions sampled when smelling for ore: 8 compass points (unit-ish steps).
const NOSE: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Smell the rock around cell c: average extra worth of solid rock at 3 and 6 m
/// (near) and, for Scouts, at 12 and 20 m (far).
fn scent(world: &World, c: (i64, i64), far: bool) -> (f32, f32) {
    let rd = std::cell::RefCell::new(world.reader());
    let worth = |r: i64| -> f64 {
        NOSE.iter()
            .map(|(dx, dy)| {
                let mat = world.planet.mats.get(rd.borrow_mut().get(c.0 + dx * r, c.1 + dy * r));
                if mat.state == State::Solid { (mat.multiplier - 1.0).max(0.0) } else { 0.0 }
            })
            .sum::<f64>()
            / NOSE.len() as f64
    };
    let near = (worth(3) + worth(6)) / 2.0;
    let far = if far { (worth(12) + worth(20)) / 2.0 } else { 0.0 };
    (near as f32, far as f32)
}



/// The most cells of a big spill thrown one by one (see `spill_cargo_as`).
const SPILL_THROWN: usize = 200;

/// DFT_SLOW: an explosion's time (ns in all): its crater, the rest before its scrap, its scrap.
pub(crate) static EXPLODE_NS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

impl Sim {
    pub fn new(world: World, eco: Economy) -> Self {
        Self::with_perks(world, eco, &[])
    }

    /// Start a body with starting advantages bought with Seed Mass.
    pub fn with_perks(world: World, eco: Economy, perks: &[String]) -> Self {
        let mut sim = Self::blank(world, eco);
        sim.spawn_fauna();
        // (An arrival brings its seed material in the swarm, loaded into the stockpile later:
        // units/arrival.rs.)
        let arriving = sim.eco.arrival.enabled;
        // The fleet's storage ship brings refined elements to build from.
        if sim.prod.on() && !arriving {
            for (s, kg) in &sim.eco.production.start_refined {
                if let Some(i) = sim.world.planet.mats.elements.index(s) {
                    sim.stock.kg[i] += kg;
                    sim.stock.refined[i] += kg;
                }
            }
            // (With the Accumulator the starting pool is the energy storage
            // ships' charge alone.)
            if !sim.eco.accumulator.enabled {
                sim.energy += sim.eco.production.start_energy;
            }
        }
        // The mother swarm arrives over the highest ground on the body (the
        // most to eat, the shortest climb), and the ring of landing points
        // starts under it.
        if sim.eco.seed_swarm.highest_start {
            sim.mother.centre = sim.highest_dir();
        }
        // (Begun before the first flock opens, which sends its hauler: kept till the cargo ship is
        // loaded.)
        sim.arrival_begin(0);
        sim.cargo_begin();
        sim.hulls_begin();
        sim.research_begin();
        sim.prize_begin();
        sim.build_ring();
        sim.mother_work();
        sim.seed_frontier();
        let mut extra = 0;
        for name in perks.iter() {
            let p = sim.eco.perk.iter().find(|p| &p.name == name).expect("unknown perk").clone();
            extra += p.start_extra;
            sim.perks.push(name.clone());
        }
        sim.apply_perks();
        sim.up_cached_cargo = sim.perk_cargo;
        sim.update_sense();
        // (With an arrival the first cutters come down once the cargo ship is loaded.)
        if sim.arrival.active {
            sim.arrival.cutters = sim.eco.seed_swarm.start_harvesters + extra;
        } else {
            for _ in 0..sim.eco.seed_swarm.start_harvesters + extra {
                sim.spawn_harvester();
            }
        }
        sim.next_free_build = sim.ticks(sim.eco.seed_swarm.free_build_every_s);
        sim
    }

    /// The perks' multipliers, from their names.
    fn apply_perks(&mut self) {
        (self.perk_cargo, self.perk_speed, self.perk_dig, self.perk_energy) = (1.0, 1.0, 1.0, 1.0);
        for name in self.perks.clone() {
            if let Some(p) = self.eco.perk.iter().find(|p| p.name == name) {
                self.perk_cargo *= p.cargo;
                self.perk_speed *= p.speed;
                self.perk_dig *= p.dig;
                self.perk_energy *= p.energy_cost;
            }
        }
    }

    /// A swarm with nothing yet: no ring, no dig face, no drones.
    fn blank(mut world: World, eco: Economy) -> Self {
        let n_up = eco.upgrade.len();
        // Dead plant matter is always loose debris.
        let loose_mat = ["deadwood", "leaf litter", "humus"].iter().fold(vec![false; world.planet.mats.len()], |mut v, n| {
            if let Ok(m) = world.planet.mats.id(n) {
                v[m as usize] = true;
            }
            v
        });
        let life = crate::life::Life::new(&world);
        if let Some(l) = &life {
            world.life_watch = l.watch();
        }
        let sandbox = Sandbox::new(&world);
        let bodies = Bodies::new(&world);
        let stock = crate::recipes::Stock::new(&world.planet.mats.elements);
        let transit = crate::recipes::Transit::new(&world.planet.mats.elements);
        let parts = crate::recipes::Parts::new(&eco.recipe);
        // The Universal Drone Replicator's bays: only for the specialists
        // this body has a use for.
        let skills = Skills::of(&world, eco.units.heatsink.min_freeze_k);
        let mut units = platform::Units::default();
        units.prepare(&world, eco.units.heatsink.min_freeze_k);
        let extra: Vec<crate::production::BaySpec> = if eco.units.universal_replicator { eco.units.bay.iter().filter(|b| skills.useful(b.unit)).cloned().collect() } else { Vec::new() };
        let prod = if eco.recipe.part.is_empty() { crate::production::Production::default() } else { crate::production::Production::new(&eco.production, &extra) };
        // The cutters' levers, on this simulation's own copy of the cutter
        // (see `apply_cutter_levers`).
        let cutter_base = eco.harvester.clone();
        let mut eco = eco;
        let cutter_applied = eco.cutter_levers.live(|k, d| world.tune.get(k, d));
        cutter_applied.apply(&cutter_base, &mut eco.harvester);
        let sim = Sim {
            cutter_base,
            cutter_applied,
            stock,
            transit,
            parts,
            prod,
            transit_mats: vec![0.0; world.planet.mats.len()],
            transit_mats_total: 0.0,
            flock_mix: Vec::new(),
            recent_mats: vec![0.0; world.planet.mats.len()],
            collected_mats: vec![0.0; world.planet.mats.len()],
            mother_harm: [0.0; 4],
            mother_strikes: Vec::new(),
            falling: Default::default(),
            fall_jobs: Vec::new(),
            last_room: 0,
            slot_spare: 0,
            stock_spent: 0.0,
            fuser: crate::fuser::Fuser::default(),
            world,
            energy: if eco.accumulator.enabled { eco.energy.start().1 } else { eco.seed_swarm.start_energy },
            grid: crate::energy::Grid::new(if eco.accumulator.enabled { eco.energy.start().0 } else { eco.energy.reserve_e.max(50_000.0) }),
            accumulators: Vec::new(),
            acc_dropped: false,
            arrival: arrival::State::default(),
            furnace: Default::default(),
            cargo_ships: Vec::new(),
            cargo_paid_e: 0.0,
            hauler_owed: false,
            research: Default::default(),
            prize: None,
            exit: Default::default(),
            exit_furnace_gone: false,
            acc_fuel_kg: 0.0,
            acc_eaten_kg: 0.0,
            acc_zapped_kg: 0.0,
            acc_exhaust_kg: 0.0,
            fuel_bunker: Vec::new(),
            store: if eco.accumulator.enabled { crate::cells::Store::arrive(eco.energy.start_ships, eco.energy.start_segs, eco.energy.segs) } else { crate::cells::Store::default() },
            eco,
            tick: 0,
            mass: 0.0,
            delivered_credited: 0.0,
            spent_mass: 0.0,
            recovered_mass: 0.0,
            levels: vec![0; n_up],
            scout_unlocked: false,
            refiner_unlocked: false,
            scouts: 0,
            hubs: Vec::new(),
            ring: Vec::new(),
            ring_dir: Vec::new(),
            ring_hub: Vec::new(),
            orbit_hub: 0,
            hub_load: Vec::new(),
            hub_dry: Vec::new(),
            hub_gen: 0,
            hauler_by_site: Vec::new(),
            haulers_moved: true,
            hub_grid: HashMap::default(),
            hub_grid_n: usize::MAX,
            hubs_moved: true,
            parked: Vec::new(),
            haulers: Vec::new(),
            next_hauler_id: 0,
            site_wait: Vec::new(),
            starved: 0,
            haulers_lost: 0,
            fuel_kg: 0.0,
            mother: Mother { centre: std::f64::consts::FRAC_PI_2, half: 0.0, grown_kg: 0.0, radius: 0.0, returned_kg: 0.0, lost_kg: 0.0 },
            far: Far::default(),
            peaks: Vec::new(),
            fine_peaks: Vec::new(),
            fresh_spots: Vec::new(),
            hang_queue: Vec::new(),
            scars: Vec::new(),
            peaks_cursor: 0,
            peaks_version: 0,
            booms: Vec::new(),
            happenings: Vec::new(),
            explosions: 0,
            flock: Vec::new(),
            splits: 0,
            merges: 0,
            helpers_sent: 0,
            haulers_retired: 0,
            drones: Vec::new(),
            slot_flocks: Vec::new(),
            slot_events: std::collections::BinaryHeap::new(),
            slot_views: Vec::new(),
            slot_clouds_changed: false,
            slot_uid: 0,
            slot_moves: Vec::new(),
            slot_stats: (0, 0.0, 0.0, 0.0),
            slot_busy: (0.0, 0.0, 0.0, 0.0),
            events: EventQueue::default(),
            frontier: CellMap::default(),
            buckets: CellMap::default(),
            liquid_faces: 0,
            cands: Vec::new(),
            reserved: CellMap::default(),
            open: CellBits::default(),
            outside: CellBits::default(),
            wet_hubs: Default::default(),
            next_free_build: 0,
            avg_haul: 0.0,
            last_far_cell: None,
            brownout_ticks: 0,
            window_mined: 0.0,
            window_brownout: 0,
            samples: Vec::new(),
            launched_at: None,
            seed_mass: 0.0,
            harvesters_built: 0,
            deaths: 0,
            recycled: 0,
            cutters_built_for_room: 0,
            passed: Default::default(),
            zones_opened: Default::default(),
            purchases: Vec::new(),
            packet: 0,
            packet_budget: 0.0,
            packet_deaths: 0.0,
            packet_hub: 0,
            rate_per_drone: 0.0,
            window_delivered: 0.0,
            packet_leaves: 0,
            packet_last: None,
            alive_count: 0,
            on_trip_count: 0,
            site_moves: 0,
            fields: Vec::new(),
            fields_version: 0,
            capacity: Vec::new(),
            pooled_at: Vec::new(),
            pool_sent: 0,
            pool_noted: 0,
            flocks_opened: 0,
            flow_s: 0.0,
            sweeps: 0,
            director_log: Default::default(),
            haulers_built: 0,
            director_quiet: Vec::new(),
            eject_k: Vec::new(),
            compactions: 0,
            compact_min: 50_000,
            progress: CellMap::default(),
            perks: Vec::new(),
            perk_cargo: 1.0,
            perk_speed: 1.0,
            perk_dig: 1.0,
            perk_energy: 1.0,
            ready_at: None,
            check_ins: 0,
            up_cached_cargo: 1.0,
            hauler_tiers: [0; HAULER_LEVER_N],
            sense_effort: 0.0,
            sense_value: 0.0,
            sandbox,
            bodies,
            pour: Default::default(),
            burned: 0,
            crushed: 0,
            working: CellMap::default(),
            lava_swallowed: 0,
            tunneler_unlocked: false,
            tunnelers: Vec::new(),
            fractured: CellBits::default(),
            loose: CellBits::default(),
            loose_mat,
            melt: Default::default(),
            settling: Default::default(),
            settle_wait: Default::default(),
            fissure_held: CellSet::default(),
            plume_out: Default::default(),
            eject: Default::default(),
            last_crater: (0, 0.0),
            last_chunks: (0, 0, 0),
            last_field: (0, 0, 0.0),
            flora_todo: std::collections::VecDeque::new(),
            chain: Vec::new(),
            blast_jobs: Vec::new(),
            primed: Vec::new(),
            sand_logged: 0,
            prime_time_s: None,
            front_left: 0,
            front_t0: 0.0,
            front_time_s: None,
            settle_log: [0; 6],
            fissure_jobs: Vec::new(),
            next_tunnel_k: 0,
            tunnel_m: 0,
            tunnels_done: 0,
            tunnel_kg: 0.0,
            skills,
            units,
            fauna: fauna::Fauna::default(),
            fauna_prof: 0.0,
            prof: [0.0; 8],
            prof2: [0.0; 12],
            settle_prof: [0.0; 8],
            prof3: [0.0; 6],
            prof4: [0.0; 6],
            moved_docks: 0,
            inbound_idx: HashMap::default(),
            inbound_stale: true,
            prefetched: HashMap::default(),
            slot_wave_cands: Default::default(),
            slot_wave_loose: Default::default(),
            prof5: [0.0; 6],
            turned: 0,
            focus: None,
            far_trips: 0,
            focus_since: Vec::new(),
            caught_up: Vec::new(),
            caught: 0,
            near_trips: 0,
            deploy_only: None,
            instant_build: false,
            docks: Vec::new(),
            calls: Vec::new(),
            incoming: HashMap::default(),
            fleet_books: FleetBooks::default(),
            adrift: Vec::new(),
            grabs: HashMap::new(),
            claimed: Default::default(),
            grabbed: 0,
            grab_adrift: true,
            unit_prof: [0.0; 7],
            counts: [0; 6],
            free_drones: None,
            free_units: Vec::new(),
            recording: None,
            pace: Default::default(),
            leg_track: None,
            life,
            plumes: Vec::new(),
            slides: Vec::new(),
            gore: Vec::new(),
            strikes: Vec::new(),
            impacts: Vec::new(),
            kinetic_calls: Vec::new(),
            kinetic_jobs: Vec::new(),
            ion_jobs: Vec::new(),
            ion_shows: Vec::new(),
            ion_now: Vec::new(),
            ion_events: Vec::new(),
            impact_flows: Vec::new(),
            charge_calls: Vec::new(),
            landed_log: None,
            vents: Vec::new(),
            lifts: Vec::new(),
            pushes: Vec::new(),
            surges: Vec::new(),
            air_last: None,
            flash_last: None,
        };
        sim
    }

    pub fn ticks(&self, s: f64) -> u64 {
        (s / self.eco.tick_s).ceil().max(1.0) as u64
    }

    /// Ticks run so far.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn time(&self) -> f64 {
        self.tick as f64 * self.eco.tick_s
    }

    /// An upgrade's level (0 if there is no such upgrade).
    pub(crate) fn level_of(&self, name: &str) -> u32 {
        self.eco.upgrade.iter().position(|u| u.name == name).map_or(0, |i| self.levels[i])
    }

    /// The cells the swarm packs energy into now (0 combustible .. 4 the
    /// singularity jet: the "cell density" level), and how much more each
    /// kind holds than the last (src/cells.rs).
    pub fn cell_level(&self) -> usize {
        (self.level_of("cell density") as usize).min(crate::cells::KINDS - 1)
    }
    pub fn cell_mult(&self) -> f64 {
        self.eco.energy.density_mult * self.up("density multiplier")
    }

    pub(crate) fn up(&self, name: &str) -> f64 {
        match self.eco.upgrade.iter().position(|u| u.name == name) {
            Some(i) => crate::noise::powi(self.eco.upgrade[i].effect, self.levels[i] as i32),
            None => 1.0,
        }
    }

    /// Re-read how well the swarm judges cells: the "swarm intelligence" level,
    /// plus a few levels while Scouts are out.
    fn update_sense(&mut self) {
        let it = &self.eco.intelligence;
        let mut level = self.eco.upgrade.iter().position(|u| u.name == "swarm intelligence").map_or(0, |i| self.levels[i]);
        if self.scouts > 0 {
            level += it.scout_bonus_levels;
        }
        let at = |v: &Vec<f64>| v.get(level as usize).or(v.last()).copied().unwrap_or(0.0);
        self.sense_effort = at(&it.effort);
        self.sense_value = at(&it.value);
    }

    // ---- The seed swarm's landing points ----

    /// The direction (radians, as atan2) of the highest ground on the body:
    /// the highest of evenly spaced samples (as the mother swarm's own
    /// sweep), then closer looks around it.
    fn highest_dir(&mut self) -> f64 {
        self.lower_mother();
        let n = self.peaks.len();
        if n == 0 {
            return std::f64::consts::FRAC_PI_2;
        }
        let tau = std::f64::consts::TAU;
        let at = |k: usize| self.peaks[k].max(if self.fine_peaks[k].is_nan() { 0.0 } else { self.fine_peaks[k] });
        let best = (0..n).max_by(|&a, &b| at(a).total_cmp(&at(b)).then(b.cmp(&a))).unwrap_or(0);
        // Closer and closer looks, a sample's width either side.
        let (mut a, mut h) = (tau * best as f64 / n as f64, self.peaks[best]);
        let mut w = tau / n as f64;
        while w * self.world.planet.max_radius > 1.0 {
            let mut top = (a, h);
            for j in -16..=16 {
                let b = a + w * j as f64 / 16.0;
                let g = self.ground_near(b, self.world.planet.surface_radius(b.cos(), b.sin()));
                if g > top.1 {
                    top = (b, g);
                }
            }
            (a, h) = top;
            w /= 8.0;
        }
        let a = a.rem_euclid(tau);
        if a > std::f64::consts::PI { a - tau } else { a }
    }

    fn build_ring(&mut self) {
        let n = self.eco.seed_swarm.hub_ring;
        let (c, s) = turn(n);
        let (mut ux, mut uy) = (self.mother.centre.cos(), self.mother.centre.sin());
        for _ in 0..n {
            let r = self.ground_radius(ux, uy, self.world.planet.max_radius + 1.0) + self.eco.seed_swarm.hover_m;
            self.ring.push((ux * r, uy * r));
            self.ring_dir.push((ux, uy));
            self.ring_hub.push(None);
            let (nx, ny) = (ux * c - uy * s, ux * s + uy * c);
            let l = (nx * nx + ny * ny).sqrt();
            ux = nx / l;
            uy = ny / l;
        }
    }

    /// Radius of the first solid cell met marching inward from `from` along
    /// (ux, uy): the actual ground, craters and digging included.
    fn ground_radius(&self, ux: f64, uy: f64, from: f64) -> f64 {
        let mut r = from;
        while r > 0.0 && self.world.material_bare((ux * r).floor() as i64, (uy * r).floor() as i64) == VACUUM {
            r -= 1.0;
        }
        r.max(0.0)
    }

    /// The mother swarm grows with the mass put into it, spreading both ways
    /// from where it arrived. Each landing point of the ring it comes over
    /// gets a flock (and a hauler), and the ground there opens up. New
    /// drones go to the flock on land with the fewest.
    fn mother_work(&mut self) {
        // (Leaving orbit: the exit moves it, units/exit.rs.)
        if self.exit_mother() || self.exiting() {
            return;
        }
        self.lower_mother();
        let ss = &self.eco.seed_swarm;
        let mut len = ss.mother_start_m + (self.mother.grown_kg + self.mother.lost_kg) / ss.mother_kg_per_m.max(1e-9);
        if ss.mother_max_m > 0.0 {
            len = len.min(ss.mother_max_m);
        }
        self.mother.half = (len / (2.0 * self.mother.radius.max(1.0))).min(std::f64::consts::PI);
        for k in 0..self.ring.len() {
            if self.ring_hub[k].is_some() {
                continue;
            }
            let (ux, uy) = self.ring_dir[k];
            if ang_dist(uy.atan2(ux), self.mother.centre) > self.mother.half {
                continue;
            }
            let (x, y) = self.ring[k];
            self.hubs.push(Hub { x, y, kind: HubKind::Seed, ring: Some(k) });
            self.hub_load.push(0);
            self.hub_dry.push(false);
            self.hub_gen += 1;
            self.site_wait.push(Vec::new());
            self.flock.push(FlockStats::default());
            self.ring_hub[k] = Some(self.hubs.len() - 1);
            // The mother swarm drops a hauler for the new flock.
            self.send_hauler(self.hubs.len() - 1);
            self.happen(Happening::NewFlock, (x, y));
            // On a big body, this is where the ground first opens up.
            if !self.surveyed_whole() {
                let solid = self.survey_zone(ux, uy);
                // Over open liquid (a sea) there is nothing to dig yet.
                if solid == 0 {
                    self.wet_hubs.insert(self.hubs.len() - 1);
                    self.hub_gen += 1;
                }
            }
        }
        if let Some(best) = (0..self.hubs.len()).filter(|i| !self.flock[*i].dead && !self.hub_dry[*i] && !self.wet_hubs.contains(i)).min_by_key(|&i| (self.hub_load[i], i)) {
            self.orbit_hub = best;
        } else if !self.hubs.is_empty() {
            self.orbit_hub = self.orbit_hub.min(self.hubs.len() - 1);
        }
    }

    /// The ground's height (distance from the centre) in evenly spaced
    /// directions round the body, the first from +x, counter-clockwise, as
    /// of the last sweep (for the screen's backdrop).
    pub fn ground_heights(&self) -> &[f64] {
        &self.peaks
    }

    /// The mother swarm's distance from the body's centre: a circle
    /// mother_alt_m above the highest ground anywhere on the body.
    pub fn mother_radius(&self) -> f64 {
        self.mother.radius
    }

    /// The ground's height in direction `a` (radians), looking down from `from`.
    /// At most 256 m at a time: deeper, it carries on from there next time
    /// (only the highest ground matters, and that is near where it looks).
    fn ground_down(&self, a: f64, from: f64) -> f64 {
        let (ux, uy) = (a.cos(), a.sin());
        let mut r = from;
        let stop = (from - 256.0).max(0.0);
        while r > stop && self.world.material_bare((ux * r).floor() as i64, (uy * r).floor() as i64) == VACUUM {
            r -= 1.0;
        }
        r
    }

    /// The highest ground between turns t0 and t1 (fractions of a full turn)
    /// whose ends stand at h0 and h1, looking closer wherever it could still
    /// reach `top`: 8 samples a step, down to about 8 m apart.
    fn refine_peak(&self, t0: f64, t1: f64, h0: f64, h1: f64, r: f64, top: f64) -> f64 {
        let tau = std::f64::consts::TAU;
        let width = (t1 - t0) * tau * r;
        let mut best = h0.max(h1);
        if width <= 8.0 {
            return best;
        }
        const PARTS: usize = 8;
        let mut h = [0.0f64; PARTS + 1];
        h[0] = h0;
        h[PARTS] = h1;
        for (j, hj) in h.iter_mut().enumerate().take(PARTS).skip(1) {
            let a = tau * (t0 + (t1 - t0) * j as f64 / PARTS as f64);
            *hj = self.ground_near(a, self.world.planet.surface_radius(a.cos(), a.sin()));
            best = best.max(*hj);
        }
        let top = top.max(best);
        let sub = width / PARTS as f64;
        for j in 0..PARTS {
            if h[j].max(h[j + 1]) >= top - SLOPE * sub {
                let (a, b) = (t0 + (t1 - t0) * j as f64 / PARTS as f64, t0 + (t1 - t0) * (j + 1) as f64 / PARTS as f64);
                best = best.max(self.refine_peak(a, b, h[j], h[j + 1], r, top));
            }
        }
        best
    }

    /// The ground's height in direction `a`, starting from a guess near it:
    /// up while solid (rough ground stands a few metres proud of the
    /// surface), else down to the ground.
    fn ground_near(&self, a: f64, guess: f64) -> f64 {
        let (ux, uy) = (a.cos(), a.sin());
        let solid = |r: f64| self.world.material_bare((ux * r).floor() as i64, (uy * r).floor() as i64) != VACUUM;
        if solid(guess) {
            let mut r = guess;
            while r < guess + 64.0 && solid(r + 1.0) {
                r += 1.0;
            }
            r
        } else {
            self.ground_down(a, guess)
        }
    }

    /// Bring the mother swarm down to mother_alt_m over the highest ground
    /// left (checked in evenly spaced directions, from where the ground was
    /// last seen down to where it is now). Coming down, it gets shorter for
    /// the same reach around the body: the mass it no longer needs goes
    /// back to the swarm, with the energy it makes.
    fn lower_mother(&mut self) {
        let n = self.survey_n().clamp(1024, 16384) as usize;
        let tau = std::f64::consts::TAU;
        let first = self.peaks.len() != n;
        if first {
            // At first, the untouched surface in each direction.
            self.peaks = (0..n)
                .map(|k| {
                    let a = tau * k as f64 / n as f64;
                    self.ground_near(a, self.world.planet.surface_radius(a.cos(), a.sin()))
                })
                .collect();
            self.fine_peaks = vec![f64::NAN; n];
            self.peaks_cursor = 0;
        }
        // A share of the directions each second, the whole way round in a
        // minute (all at once at first), so it never stalls a step.
        let (k0, k1) = if first { (0, n) } else { (self.peaks_cursor, (self.peaks_cursor + n.div_ceil(60)).min(n)) };
        self.peaks_cursor = if k1 >= n { 0 } else { k1 };
        let mut changed = vec![false; k1 - k0 + 1];
        for k in k0..=k1.min(n - 1) {
            let a = tau * k as f64 / n as f64;
            let r = self.ground_down(a, self.peaks[k]);
            changed[k - k0] = r < self.peaks[k];
            self.peaks[k] = r;
        }
        // The highest ground: the samples, and the closer looks between them.
        let mut top = self.peaks.iter().copied().fold(0.0f64, f64::max);
        for &f in &self.fine_peaks {
            if !f.is_nan() {
                top = top.max(f);
            }
        }
        // Between the directions sampled a narrow peak can stand higher:
        // around the highest ones, look closer, and closer again where the
        // ground there could still reach the top (once, and again wherever
        // the ground there has been dug since).
        let r_top = top.max(1.0);
        let spacing = tau * r_top / n as f64;
        if spacing > 12.0 {
            let mut order: Vec<usize> = (k0..k1).collect();
            // Highest first, so the top found rules out more of the rest.
            order.sort_by(|&a, &b| self.peaks[b].max(self.peaks[(b + 1) % n]).total_cmp(&self.peaks[a].max(self.peaks[(a + 1) % n])));
            for k in order {
                let dug = changed[k - k0] || changed.get(k + 1 - k0).copied().unwrap_or(false);
                if self.peaks[k].max(self.peaks[(k + 1) % n]) < top - SLOPE * spacing {
                    // Too low to matter now (and if dug, its old closer look is stale).
                    if dug {
                        self.fine_peaks[k] = f64::NAN;
                    }
                    continue;
                }
                if self.fine_peaks[k].is_nan() || dug {
                    self.fine_peaks[k] = self.refine_peak(k as f64 / n as f64, (k + 1) as f64 / n as f64, self.peaks[k], self.peaks[(k + 1) % n], r_top, top);
                }
                top = top.max(self.fine_peaks[k]);
            }
        }
        // Come down only once each minute's sweep is done (or at first).
        if !first && self.peaks_cursor != 0 {
            return;
        }
        self.peaks_version += 1;
        // The closer looks may be out of date where digging went on between
        // the samples: look again at the highest few until one holds up.
        if spacing > 12.0 {
            for _ in 0..8 {
                let Some(k) = (0..n).filter(|&k| !self.fine_peaks[k].is_nan()).max_by(|&a, &b| self.fine_peaks[a].total_cmp(&self.fine_peaks[b])) else { break };
                let old = self.fine_peaks[k];
                let coarse_top = self.peaks.iter().copied().fold(0.0f64, f64::max);
                if old <= coarse_top {
                    break;
                }
                let now = self.refine_peak(k as f64 / n as f64, (k + 1) as f64 / n as f64, self.peaks[k], self.peaks[(k + 1) % n], r_top, coarse_top);
                self.fine_peaks[k] = now;
                if now >= old {
                    break;
                }
            }
            top = self.peaks.iter().copied().fold(0.0f64, f64::max);
            for &f in &self.fine_peaks {
                if !f.is_nan() {
                    top = top.max(f);
                }
            }
        }
        let want = top + self.eco.hauler.mother_alt_m;
        let old = self.mother.radius;
        if old <= 0.0 {
            self.mother.radius = want;
            return;
        }
        if want >= old - 1.0 || self.eco.seed_swarm.mother_holds {
            return;
        }
        self.mother.radius = want;
        // The same reach, at the new height, needs less of it.
        let ss = &self.eco.seed_swarm;
        let per_m = ss.mother_kg_per_m.max(1e-9);
        let len = (ss.mother_start_m + (self.mother.grown_kg + self.mother.lost_kg) / per_m).min(std::f64::consts::TAU * old);
        let len_new = len * want / old;
        let grown_new = ((len_new - ss.mother_start_m) * per_m - self.mother.lost_kg).max(0.0).min(self.mother.grown_kg);
        let back = self.mother.grown_kg - grown_new;
        if back > 0.0 {
            self.mother.grown_kg = grown_new;
            self.mother.returned_kg += back;
            self.mass += back;
            self.recovered_mass += back;
            // (No energy for it: it was paid for when it was delivered; the
            // accuracy critic, 15 Dec.)
        }
    }

    /// Something blows up at `at`, throwing `cells` cells of drone scrap
    /// about (the drone's own body, seeding the ground near it).
    /// A great blast at `at` (something heavy coming down, say): `size_m`
    /// across. It blows out a crater and throws the ground in it about, and
    /// leaves `scrap` cells of wreckage. For the game to set off.
    pub fn big_boom(&mut self, at: (f64, f64), size_m: f32, scrap: u32) {
        self.explode(at, scrap, size_m);
    }

    /// Blow out a crater of radius `r` at `at`: the ground in it (ragged at
    /// the edge, the hardest rock holding best) thrown out and up, landing
    /// round about as loose matter.
    fn crater(&mut self, at: (f64, f64), r: f64) {
        if r < 1.0 {
            return;
        }
        let c0 = (at.0.floor() as i64, at.1.floor() as i64);
        let ri = r.ceil() as i64 + 1;
        let up = {
            let l = (at.0 * at.0 + at.1 * at.1).sqrt().max(1.0);
            (at.0 / l, at.1 / l)
        };
        let seed = hash(self.tick, c0.0, c0.1, 0xC7A7);
        let mut thrown = 0usize;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = ((dx * dx + dy * dy) as f64).sqrt();
                let c = (c0.0 + dx, c0.1 + dy);
                let m = self.world.material(c.0, c.1);
                if m == VACUUM {
                    continue;
                }
                let mat = self.world.planet.mats.get(m);
                // Ragged edge; hard rock resists.
                let n = crate::noise::unit(hash(seed, dx, dy, 1));
                let reach = r * (0.75 + 0.35 * n) * (1.0 - 0.04 * mat.hardness as f64);
                if d > reach {
                    continue;
                }
                let Some(m) = self.world.lift_cell(c.0, c.1) else { continue };
                self.undope(c, false);
                self.progress.remove(&c);
                self.open_cell(c);
                self.cell_mined(c);
                // Out from the blast and up, faster near its heart.
                let (ox, oy) = if d > 1e-6 { (dx as f64 / d, dy as f64 / d) } else { up };
                let k = 1.0 - d / (r + 1.0);
                let sp = (8.0 + 34.0 * k) * (0.6 + 0.8 * crate::noise::unit(hash(seed, dx, dy, 2)));
                let lift = 0.6 + 0.6 * crate::noise::unit(hash(seed, dx, dy, 3));
                let vel = ((ox + up.0 * lift) * sp, (oy + up.1 * lift) * sp);
                let p = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                thrown += 1;
                if let Some(t) = self.bodies.throw(&mut self.world, p, m, vel) {
                    self.scrap_landed(t);
                }
            }
        }
        let _ = thrown;
    }

    fn explode(&mut self, at: (f64, f64), cells: u32, size_m: f32) {
        self.booms.push(Boom { x: at.0, y: at.1, size_m, buried: false, t: self.time(), shock_mps: 0.0, t_surface: 0.0, t_vent: 0.0, depth_m: 0.0, nuclear: false, charge: crate::charge::Charge::Nuclear, glow_m: 0.0, fireball_m: 0.0, fireball_s: 0.0, air_x: 0.0, air_y: 0.0, air_t: 0.0, air_m: 0.0, air_front: Default::default(), spall_m: 0.0, dome_mps: 0.0, hole_m: [0.0; 2], fissure_m: 0.0, seed: 0, fissure_ground: [0.0; fissure::FISSURE_GROUND_N], impact: [0.0; 4], hole_x: 0.0, cavity_m: 0.0, pull: 0.0 });
        // Blasts dig: a crater a good part of the blast's size, where it
        // reaches the ground.
        let e0 = clock();
        self.crater(at, size_m as f64 * 0.45);
        let e1 = clock();
        self.explosions += 1;
        // Sappers caught in it are destroyed, and go off.
        self.sappers_caught(at, size_m as f64 * 0.5);
        // The blast heats the ground it reaches (what burns may catch).
        let r = (size_m as f64 / 2.0).ceil() as i64;
        let c0 = (at.0.floor() as i64, at.1.floor() as i64);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.sandbox.heat_cell(&self.world, (c0.0 + dx, c0.1 + dy), BLAST_K);
                }
            }
        }
        let e2 = clock();
        self.happen(Happening::Explosion, at);
        let scrap = self.world.planet.mats.id("drone-scrap").unwrap();
        for i in 0..cells.max(1) {
            let r = hash(self.tick, i as i64, self.explosions as i64, 0xB00);
            let a = crate::noise::unit(r) * std::f64::consts::TAU;
            let v = 6.0 + 14.0 * crate::noise::unit(r ^ 0x5555);
            let off = 0.5 + 1.5 * crate::noise::unit(r ^ 0xAAAA);
            let p = (at.0 + a.cos() * off, at.1 + a.sin() * off);
            if let Some(c) = self.bodies.fling(&mut self.world, p, scrap, (a.cos() * v, a.sin() * v)) {
                self.scrap_landed(c);
            }
        }
        EXPLODE_NS[0].fetch_add(((e1 - e0) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        EXPLODE_NS[1].fetch_add(((e2 - e1) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        EXPLODE_NS[2].fetch_add(((clock() - e2) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
    }

    /// Liquid the sandbox blasted out of vents this tick: thrown (in sight
    /// it flies; out of sight it is set where it comes down), keeping its
    /// heat when it lands.
    fn throw_ejecta(&mut self) {
        if self.sandbox.ejecta.is_empty() {
            return;
        }
        let ejecta = std::mem::take(&mut self.sandbox.ejecta);
        if let Some(e) = ejecta.first() {
            self.happen(Happening::Breach, e.at);
        }
        for e in ejecta {
            if self.eject_k.len() <= e.m as usize {
                self.eject_k.resize(e.m as usize + 1, 0.0);
            }
            self.eject_k[e.m as usize] = e.k;
            if let Some(c) = self.bodies.throw(&mut self.world, e.at, e.m, e.vel) {
                self.liquid_landed(c, e.m);
            }
        }
    }

    /// Thrown liquid came down at cell c: it is ground again (or a puddle),
    /// as hot as it left its vent.
    fn liquid_landed(&mut self, c: (i64, i64), m: MatId) {
        self.sandbox.wake_around_filled(&self.world, c);
        self.apply_sandbox(vec![Change { cell: c, from: VACUUM, to: m }]);
        if let Some(&k) = self.eject_k.get(m as usize).filter(|k| **k > 0.0) {
            self.sandbox.heat_cell(&self.world, c, k);
        }
    }

    /// Explosions since the last call (for the screen).
    pub fn take_booms(&mut self) -> Vec<Boom> {
        std::mem::take(&mut self.booms)
    }

    fn happen(&mut self, what: Happening, at: (f64, f64)) {
        if self.happenings.len() < 400 {
            self.happenings.push((what, at.0, at.1));
        }
    }

    /// What happened since the last call, and where (for the camera director).
    pub fn take_happenings(&mut self) -> Vec<(Happening, f64, f64)> {
        std::mem::take(&mut self.happenings)
    }



    // ---- What can be dug ----

    fn is_exterior(&mut self, x: i64, y: i64) -> bool {
        // Outside stays outside: remember the answer (the check is noise work).
        if self.outside.contains(&(x, y)) {
            return true;
        }
        let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
        let r = (fx * fx + fy * fy).sqrt().max(1e-9);
        // (Ground eaten out of sight is open air too, not a cave: levels
        // only ever come down, so the answer stays right.)
        let out = r > self.world.planet.surface_radius(fx / r, fy / r) || self.world.planet.in_crater(fx, fy) || self.world.far.cut(x, y);
        if out {
            self.outside.insert((x, y));
        }
        out
    }

    fn add_frontier(&mut self, c: (i64, i64)) {
        if self.frontier.contains_key(&c) {
            return;
        }
        let m = self.world.material(c.0, c.1);
        // Smelling costs lookups, so it's done only once the swarm can use it.
        let (near, far) = if self.sense_value > 0.0 { scent(&self.world, c, self.scouts > 0) } else { (0.0, 0.0) };
        let face = Face { mat: m, near, far };
        if self.frontier.insert(c, face).is_none() {
            self.buckets.entry((c.0.div_euclid(BUCKET), c.1.div_euclid(BUCKET))).or_default().push((c, face));
            self.work_near(c);
            if self.world.planet.mats.get(m).state == State::Liquid {
                self.liquid_faces += 1;
            }
        }
        // Newly exposed: it may now fall, flow, cool or react.
        self.sandbox.wake(c);
    }

    /// Bring the swarm's picture of the dig face up to date after the sandbox
    /// moved or changed cells.
    fn apply_sandbox(&mut self, changes: Vec<Change>) {
        let mut froze: Vec<(i64, i64)> = Vec::new();
        for ch in changes {
            let c = ch.cell;
            self.bodies.touched(c);
            if ch.to == VACUUM {
                // Emptied (its contents moved away or vented): open space now.
                self.progress.remove(&c);
                self.reserved.remove(&c);
                if self.frontier.contains_key(&c) || self.open.contains(&c) || self.touches_open(c) {
                    self.open_cell_woken(c);
                }
            } else if ch.from == VACUUM {
                // Something flowed or fell into open space.
                let was_open = self.open.remove(&c);
                if was_open || self.touches_open(c) {
                    self.add_frontier(c);
                }
            } else {
                // Changed in place (froze, melted, reacted).
                if self.frontier.contains_key(&c) {
                    self.set_face_mat(c, ch.to);
                    self.progress.remove(&c);
                }
                // Liquid that froze with open space under it (lava falling
                // through the air) is a loose lump, and falls on: left as
                // rock, it hung in the air where it froze (29 Nov).
                let mats = &self.world.planet.mats;
                if mats.get(ch.from).state == crate::materials::State::Liquid && mats.get(ch.to).state == crate::materials::State::Solid {
                    froze.push(c);
                }
            }
        }
        // (Lowest first, and loose too over a cell that is loose or still
        // liquid: only the bottom of a blob of lava that froze in the air
        // was loose, and fell, and the rest hung there and held up the
        // rubble that landed on it, a kinetic rod's crater's spires
        // 150 m tall for minutes; 8 Dec.)
        froze.sort_by_key(|c| c.0 * c.0 + c.1 * c.1);
        for c in froze {
            let (fx, fy) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            let l = fx.hypot(fy).max(1.0);
            let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
            let below = (c.0 - step(fx / l), c.1 - step(fy / l));
            let m = self.world.material(below.0, below.1);
            // (Over liquid only where that liquid is a blob in the air, open
            // space within a few cells under it: over a magma layer, the
            // plug a heat sink froze in it came loose and sank, and the
            // tunnelers found no way through; 9 Dec.)
            let liquid = |m: crate::materials::MatId| m != VACUUM && self.world.planet.mats.get(m).state == crate::materials::State::Liquid;
            let blob = liquid(m) && {
                let d = (below.0 - c.0, below.1 - c.1);
                let mut q = below;
                let mut open = false;
                for _ in 0..FROZEN_BLOB_DEEP {
                    q = (q.0 + d.0, q.1 + d.1);
                    let mq = self.world.material(q.0, q.1);
                    if mq == VACUUM {
                        open = true;
                        break;
                    }
                    if !liquid(mq) {
                        break;
                    }
                }
                open
            };
            let under = m == VACUUM || self.loose.contains(&below) || blob;
            if under && self.loose.insert(c) {
                self.settling.insert(c);
            }
        }
    }


    fn unwork(&mut self, cell: (i64, i64), id: u32) {
        if let Some(v) = self.working.get_mut(&cell) {
            v.retain(|&d| d != id);
            if v.is_empty() {
                self.working.remove(&cell);
            }
        }
    }

    /// A cell lifted out of the ground into a body: it leaves the dig face,
    /// and is no longer loose or cracked. (Left in `loose`, rubble that broke
    /// free was saved as loose, put back to settle on load, and skipped by
    /// later blasts as already broken, once something filled its place.)
    /// A cell lifted out of the ground to pour (see pour.rs): it is in
    /// the air for a moment, not dug, so the rock beside it isn't told it
    /// stands by open space (told so, the walls of every falling column
    /// broke free as bodies: 1,800 left after four 10 Mt blasts, the
    /// simulation slower than real time; 29 Nov); `pour_left` opens what
    /// is still empty once it has come down, as a column moved in the grid
    /// opens its old top.
    pub(crate) fn pour_lifted(&mut self, c: (i64, i64)) {
        self.cell_mined(c);
        self.progress.remove(&c);
        self.reserved.remove(&c);
        if self.frontier.contains_key(&c) {
            self.remove_face(c);
        }
        self.bodies.ground_fell(c);
        self.sandbox.wake_poured(&self.world, c);
    }

    /// The cells poured ground came from (see `pour_lifted`): those still
    /// empty are open space now.
    pub(crate) fn pour_left(&mut self, left: Vec<(i64, i64)>) {
        let mut changes = Vec::new();
        for c in left {
            if self.world.material(c.0, c.1) == VACUUM && !self.pour.holds(c) {
                changes.push(Change { cell: c, from: VACUUM, to: VACUUM });
            }
        }
        if !changes.is_empty() {
            let cells: Vec<(i64, i64)> = changes.iter().map(|ch| ch.cell).collect();
            self.apply_sandbox(changes);
            for c in cells {
                self.unsettle_around(c);
            }
        }
    }

    fn cell_lifted(&mut self, c: (i64, i64)) {
        self.cell_mined(c);
        self.progress.remove(&c);
        self.reserved.remove(&c);
        self.open_cell(c);
    }

    /// A cell taken away (cut, picked up, dug, burned or lifted out): it is
    /// no longer loose or cracked. Left in the sets, they only ever grew in
    /// play, and whatever later filled the hole was taken for rubble or for
    /// cracked rock.
    fn cell_mined(&mut self, c: (i64, i64)) {
        self.loose.remove(&c);
        self.fractured.remove(&c);
    }

    /// Drops the loose and cracked cells that are empty now (for a save
    /// that kept them: an empty cell is never mined again, so nothing else
    /// would take it off).
    fn forget_empty_cells(&mut self) {
        let w = &self.world;
        self.loose.retain(|c| w.material(c.0, c.1) != VACUUM);
        self.fractured.retain(|c| w.material(c.0, c.1) != VACUUM);
    }

    /// The far field has eaten sector k down from `from` to `to`: the cells
    /// it emptied are no longer loose or cracked. (Only cells in the band it
    /// cut are looked at; the far field itself never reads either set.)
    fn far_forget(&mut self, k: usize, from: f64, to: f64) {
        if self.loose.is_empty() && self.fractured.is_empty() {
            return;
        }
        let Some(band) = self.world.far_band(k, from, to) else { return };
        let w = &self.world;
        let gone = |c: (i64, i64)| w.far.cut(c.0, c.1) && w.material(c.0, c.1) == VACUUM;
        self.loose.retain_in(band, |c| !gone(c));
        self.fractured.retain_in(band, |c| !gone(c));
    }

    /// Apply what the loose bodies did this tick: cells that broke free leave
    /// the dig face, cells that landed join it, and fast rock wrecks drones
    /// working where it passes.
    fn body_tick(&mut self) {
        let q0 = clock();
        // (Every step: it works through a steady allowance in small pieces.)
        {
            let pour = &self.pour;
            let lifted = self.bodies.break_free_big_with(&mut self.world, &|c| pour.holds(c));
            for c in lifted {
                self.cell_lifted(c);
            }
        }
        let q1 = clock();
        // (Every step, so the work comes in small pieces.)
        {
            let pour = &self.pour;
            let lifted = self.bodies.break_free_with(&mut self.world, &|c| pour.holds(c));
            for c in lifted {
                self.cell_lifted(c);
            }
        }
        let q2 = clock();
        let (drops0, rising0) = (self.bodies.drops(), self.bodies.rising());
        let ev = self.bodies.step(&mut self.world);
        let q3 = clock();
        if q3 - q2 > 0.2 && std::env::var_os("DFT_SLOW").is_some() {
            eprintln!("slow bodies step {:.0} ms at t {:.1}: {} drops ({} rising with a dome) -> {}, {} cells landed", (q3 - q2) * 1e3, self.time(), drops0, rising0, self.bodies.drops(), ev.landed.len());
        }
        self.prof2[0] += q1 - q0;
        self.prof2[1] += q2 - q1;
        self.prof2[2] += q3 - q2;
        for c in ev.lifted {
            self.cell_lifted(c);
        }
        // (The swarm told of all of it at once: a list each, the millions of
        // cells of a big crater landing were as many lists.)
        let mut landed = Vec::with_capacity(ev.landed.len());
        for (c, m) in ev.landed {
            if self.eject_k.get(m as usize).is_some_and(|k| *k > 0.0) {
                // Blasted out of a vent: it lands as hot as it left.
                self.liquid_landed(c, m);
                continue;
            }
            // Fallen and thrown rock lies loose, and may roll on (queued to
            // only where it could as things stand, and waking only what
            // round it can act: a big crater's millions of landed cells,
            // each queued and waking all round, were much of the slow
            // seconds after a 10 Gt dome burst; 2 Dec).
            self.loose.insert(c);
            self.world.set_look(c.0, c.1, crate::world::Look::RUBBLE);
            if self.could_settle(c) {
                self.settling.insert(c);
            }
            self.sandbox.wake_poured(&self.world, c);
            landed.push(Change { cell: c, from: VACUUM, to: m });
        }
        self.apply_sandbox(landed);
        self.prof2[3] += clock() - q3;
        // The drone hovers on the open side of the cell it cuts: crushed if
        // falling rock passes right beside that cell.
        if !ev.crushing.is_empty() && self.slots_on() {
            let crushing: Vec<(i64, i64)> = ev.crushing.iter().copied().collect();
            self.crush_slots(&crushing);
        }
        if !ev.crushing.is_empty() {
            let mut hit: Vec<(i64, i64)> = Vec::new();
            for c in &ev.crushing {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (c.0 + dx, c.1 + dy);
                    if self.working.contains_key(&n) {
                        hit.push(n);
                    }
                }
            }
            hit.sort();
            hit.dedup();
            let mut doomed = Vec::new();
            for cell in hit {
                for &id in &self.working[&cell] {
                    if let Phase::Outbound { from, .. } = self.drones[id as usize].phase {
                        doomed.push((id, cell, from));
                    }
                }
            }
            for (id, cell, from) in doomed {
                self.unwork(cell, id);
                if let Some(n) = self.reserved.get_mut(&cell) {
                    *n -= 1;
                    if *n == 0 {
                        self.reserved.remove(&cell);
                    }
                }
                self.work_near(cell);
                self.on_trip_count -= 1;
                let (cx, cy) = (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5);
                let (ux, uy) = (from.0 - cx, from.1 - cy);
                let l = (ux * ux + uy * uy).sqrt().max(1e-9);
                self.wreck_drone(id, (cx + ux / l * 1.5, cy + uy / l * 1.5), (0.0, 0.0));
                self.crushed += 1;
                self.happen(Happening::Losses, (cx, cy));
            }
        }
    }

    /// Wake the dig-face cells in sunlight under open sky whose material the
    /// Sun can change (it melts or boils below the Sun's heat).
    fn sun_wake(&mut self) {
        let Some(sun) = self.world.planet.spec.sun.clone() else { return };
        let mats = &self.world.planet.mats;
        let sensitive: Vec<bool> = (0..mats.len())
            .map(|m| mats.phases[m].up.iter().flatten().any(|ch| ch.at_k < sun.day_k))
            .collect();
        let t = self.time();
        let mut wake = Vec::new();
        for (&c, f) in &self.frontier {
            if !sensitive[f.mat as usize] {
                continue;
            }
            let (fx, fy) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            let r = (fx * fx + fy * fy).sqrt().max(1e-9);
            if self.world.planet.sky_k(fx / r, fy / r, t) <= self.world.planet.space_k {
                continue;
            }
            wake.push(c);
        }
        for c in wake {
            self.sandbox.wake(c);
        }
    }

    /// Take a cell off the dig face.
    fn remove_face(&mut self, c: (i64, i64)) -> Option<Face> {
        let f = self.frontier.remove(&c)?;
        let b = (c.0.div_euclid(BUCKET), c.1.div_euclid(BUCKET));
        if let Some(list) = self.buckets.get_mut(&b) {
            if let Some(i) = list.iter().position(|(x, _)| *x == c) {
                list.remove(i);
            }
            if list.is_empty() {
                self.buckets.remove(&b);
            }
        }
        if self.world.planet.mats.get(f.mat).state == State::Liquid {
            self.liquid_faces -= 1;
        }
        Some(f)
    }

    /// A dig-face cell changed material in place.
    fn set_face_mat(&mut self, c: (i64, i64), m: MatId) {
        let liquid = |s: &Self, m: MatId| s.world.planet.mats.get(m).state == State::Liquid;
        let Some(old) = self.frontier.get(&c).map(|f| f.mat) else { return };
        if liquid(self, old) {
            self.liquid_faces -= 1;
        }
        if liquid(self, m) {
            self.liquid_faces += 1;
        }
        self.frontier.get_mut(&c).unwrap().mat = m;
        let b = (c.0.div_euclid(BUCKET), c.1.div_euclid(BUCKET));
        if let Some(e) = self.buckets.get_mut(&b).and_then(|l| l.iter_mut().find(|(x, _)| *x == c)) {
            e.1.mat = m;
        }
        self.work_near(c);
    }

    fn touches_open(&self, c: (i64, i64)) -> bool {
        [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| self.open.contains(&(c.0 + dx, c.1 + dy)))
    }

    /// Seconds to cut one load of material `m`, and whether it is lava.
    fn dig_s(&self, m: MatId) -> f64 {
        let mat = self.world.planet.mats.get(m);
        self.eco.harvester.dig_s_for(mat.hardness) / (self.up("dig speed") * self.perk_dig)
    }

    /// Directions marched in from outside to find the surface: about 1.5 per
    /// metre around the highest ground.
    fn survey_n(&self) -> u32 {
        (2.0 * std::f64::consts::PI * self.world.planet.max_radius * 1.5).ceil() as u32
    }

    /// Whether this body is small enough to survey whole at the start.
    fn surveyed_whole(&self) -> bool {
        2.0 * std::f64::consts::PI * self.world.planet.max_radius <= self.eco.seed_swarm.full_survey_m
    }

    /// The first solid cell met marching inward along (ux, uy), added to the
    /// dig face.
    fn survey_dir(&mut self, ux: f64, uy: f64) {
        // Step down from just above the highest possible ground in 0.5 m
        // steps; skipping straight past the steps that are surely above
        // this direction's surface leaves the same steps, so finds the
        // same cell, without thousands of empty lookups on a big body.
        let top = self.world.planet.max_radius + 1.0;
        let skip = ((top - (self.world.planet.surface_radius(ux, uy) + 3.0)) / 0.5).floor().max(0.0);
        let mut r = top - skip * 0.5;
        while r > 0.0 {
            let (x, y) = ((ux * r).floor() as i64, (uy * r).floor() as i64);
            if self.world.material(x, y) != VACUUM {
                self.add_frontier((x, y));
                break;
            }
            r -= 0.5;
        }
    }

    /// The first solid cell down the direction (ux, uy) from the sky, if
    /// any: only reads the world (its cell is added to the dig face by the
    /// caller). As `survey_dir`, but through deep open ground (a big crater)
    /// in 4 m strides, refined to 0.5 m at the end: slivers thinner than a
    /// stride can be passed over, which only matters for the very first look.
    fn survey_dir_cell(&self, ux: f64, uy: f64, bare: bool) -> Option<(i64, i64)> {
        let top = self.world.planet.max_radius + 1.0;
        // (Over ground eaten out of sight: from just above its level, not
        // the ground as it was, which may be far above now.)
        let hint = self.world.planet.ground_hint(ux, uy).min(self.world.far.top_at(ux, uy));
        let skip = ((top - (hint + 3.0)) / 0.5).floor().max(0.0);
        let mut r = top - skip * 0.5;
        // (bare: the ground itself, plants left out, for ground eaten out of
        // sight, where plants are long gone anyway.)
        let solid = |w: &World, r: f64| {
            let (x, y) = ((ux * r).floor() as i64, (uy * r).floor() as i64);
            (if bare { w.material_bare(x, y) } else { w.material(x, y) }) != VACUUM
        };
        while r > 4.0 && !solid(&self.world, r) && !solid(&self.world, r - 4.0) {
            r -= 4.0;
        }
        while r > 0.0 {
            if solid(&self.world, r) {
                // (Liquid counts too: seas are drunk like anything else.)
                return Some(((ux * r).floor() as i64, (uy * r).floor() as i64));
            }
            r -= 0.5;
        }
        None
    }

    /// A small body: every solid surface cell, found by marching in from
    /// outside along evenly spaced directions. A big one starts with nothing:
    /// each landing zone is surveyed as its landing point is dropped.
    fn seed_frontier(&mut self) {
        if !self.surveyed_whole() {
            return;
        }
        let n = self.survey_n();
        let (c, s) = turn(n);
        let (mut ux, mut uy) = (0.0f64, 1.0f64);
        for _ in 0..n {
            self.survey_dir(ux, uy);
            let (nx, ny) = (ux * c - uy * s, ux * s + uy * c);
            let l = (nx * nx + ny * ny).sqrt();
            ux = nx / l;
            uy = ny / l;
        }
    }

    /// Survey the ground within `zone_m` either side of direction (ux, uy),
    /// at the same spacing as a whole-body survey.
    /// Returns how many solid (diggable) cells it found.
    fn survey_zone(&mut self, ux: f64, uy: f64) -> usize {
        self.survey_arc(ux, uy, self.eco.seed_swarm.zone_m, false)
    }

    /// `survey_zone` over `half_m` either side.
    fn survey_arc(&mut self, ux: f64, uy: f64, half_m: f64, bare: bool) -> usize {
        let n = self.survey_n();
        let (c, s) = turn(n);
        let ground = self.world.planet.surface_radius(ux, uy).max(1.0);
        let half = ((half_m / ground * n as f64 / (2.0 * std::f64::consts::PI)).ceil() as u32).min(n / 2);
        // Back up half the zone, then sweep across it.
        let (mut vx, mut vy) = (ux, uy);
        for _ in 0..half {
            let (nx, ny) = (vx * c + vy * s, -vx * s + vy * c);
            let l = (nx * nx + ny * ny).sqrt();
            vx = nx / l;
            vy = ny / l;
        }
        // The plants round the ground along the arc built first, on all
        // cores (each direction's walk down reads the ground with its
        // plants: one direction after another, a new flock's survey on a
        // big body grew the plants of chunk after chunk, 60 to 140 ms each
        // time the mother swarm grew over a new landing point; 29 Nov).
        if !bare {
            if let Some(f) = self.world.planet.flora.as_ref() {
                let p = &self.world.planet;
                let mut keys = Vec::new();
                let (mut wx, mut wy) = (vx, vy);
                for _ in 0..=2 * half {
                    let hint = p.ground_hint(wx, wy).min(self.world.far.top_at(wx, wy)) + 3.0;
                    for dr in [0.0, -32.0] {
                        let r = hint + dr;
                        keys.push(crate::flora::Flora::chunk_of((wx * r).floor() as i64, (wy * r).floor() as i64));
                    }
                    let (nx, ny) = (wx * c - wy * s, wx * s + wy * c);
                    let l = (nx * nx + ny * ny).sqrt();
                    wx = nx / l;
                    wy = ny / l;
                }
                f.unbuilt(p, &mut keys);
                f.prepare(p, &keys);
            }
        }
        // Each direction's walk down only reads the world: walked side by
        // side, then their cells added to the dig face in order, so the
        // same as one after another on any number of cores. (One after
        // another, a director's round opening thirty zones on the 30 km
        // body was a step of 260 ms; code review, 14 Dec.)
        let mut dirs = Vec::with_capacity(2 * half as usize + 1);
        for _ in 0..=2 * half {
            dirs.push((vx, vy));
            let (nx, ny) = (vx * c - vy * s, vx * s + vy * c);
            let l = (nx * nx + ny * ny).sqrt();
            vx = nx / l;
            vy = ny / l;
        }
        let found: Vec<Option<(i64, i64)>> = {
            use rayon::prelude::*;
            let me = &*self;
            dirs.par_iter().with_min_len(32).map(|&(x, y)| me.survey_dir_cell(x, y, bare)).collect()
        };
        let mut solid = 0;
        for cell in found.into_iter().flatten() {
            self.add_frontier(cell);
            solid += 1;
        }
        solid
    }

    /// After a cell is dug: it is open space now, its solid neighbours become
    /// diggable, and any natural cave it breaks into opens up too.
    fn open_cell(&mut self, c: (i64, i64)) {
        // (Dug or emptied: no gap of caved rock any more, if it was one.)
        self.pour.pores.remove(&c);
        self.sandbox.wake_opened(&self.world, c);
        self.open_cell_woken(c);
        self.unsettle_around(c);
    }

    /// As `open_cell`, for a cell whose neighbourhood the sandbox has already
    /// woken (it emptied the cell itself).
    fn open_cell_woken(&mut self, c: (i64, i64)) {
        self.open.insert(c);
        self.bodies.opened_in(&self.world, c);
        self.remove_face(c);
        let mut queue = vec![c];
        let mut budget = 2_000_000usize;
        let liquid_before = self.liquid_faces;
        let mut reopened = Vec::new();
        while let Some((x, y)) = queue.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (x + dx, y + dy);
                if self.open.contains(&n) || self.frontier.contains_key(&n) {
                    continue;
                }
                if self.world.material(n.0, n.1) == VACUUM {
                    // (Nor ground lifted out to pour, in the air for a
                    // moment, not open space: see `pour_lifted`. Taken for
                    // a natural void, every column a collapse set falling
                    // was flooded as open space as it was lifted, and the
                    // rock beside it made dig face.)
                    if self.is_exterior(n.0, n.1) || self.world.in_empty_region(n.0, n.1) || self.pour.holds(n) {
                        continue;
                    }
                    // A natural void: it joins the open space (a gap in
                    // caved rock too, now open to it: see `Pour::pores`).
                    if budget > 0 {
                        budget -= 1;
                        if self.pour.pores.remove(&n) {
                            reopened.push(n);
                        }
                        self.open.insert(n);
                        queue.push(n);
                    }
                } else {
                    self.add_frontier(n);
                }
            }
        }
        // (Rubble over a caved gap now open may settle into it.)
        for n in reopened {
            self.unsettle_around(n);
        }
        // Broke into a cave (a good few cells of natural void opened at
        // once), or into lava or a sea.
        let opened = 2_000_000 - budget;
        if opened >= 20 || self.liquid_faces > liquid_before {
            self.happen(Happening::Breach, (c.0 as f64 + 0.5, c.1 as f64 + 0.5));
        }
    }

    fn nearest_hub(&self, x: f64, y: f64) -> usize {
        let mut best = (0, f64::MAX);
        for (i, h) in self.hubs.iter().enumerate() {
            let d = (h.x - x) * (h.x - x) + (h.y - y) * (h.y - y);
            if d < best.1 {
                best = (i, d);
            }
        }
        best.0
    }


    /// How dangerous a hauler's spot is: cells of flowing lava (any liquid
    /// hot enough to harm a drone) in the cloud around it (14 m), or lying
    /// open in a pool below it (to 24 m down), where more pouring in would
    /// fill up to it. Hot rock and magma sealed under a crust don't count:
    /// they don't move. 0 is safe. About 60 cells looked at.
    fn site_danger(&self, at: (f64, f64)) -> u32 {
        let hot = self.eco.harvester.damage_k;
        let r = (at.0 * at.0 + at.1 * at.1).sqrt().max(1.0);
        let (ux, uy) = (at.0 / r, at.1 / r);
        let mut n = 0;
        let mut look = |x: f64, y: f64, open: bool| {
            let c = (x.floor() as i64, y.floor() as i64);
            // (Plants are never hot liquid: the bare ground is enough.)
            let m = self.world.material_bare(c.0, c.1);
            if m == VACUUM || self.world.planet.mats.get(m).state != State::Liquid || self.sandbox.temp(&self.world, c, m) <= hot {
                return;
            }
            // Below: only a pool open to the sky over it.
            if open && self.world.material((x + ux * 1.5).floor() as i64, (y + uy * 1.5).floor() as i64) != VACUUM {
                return;
            }
            n += 1;
        };
        let mut dx = -14.0;
        while dx <= 14.0 {
            let mut dy = -14.0;
            while dy <= 14.0 {
                if dx * dx + dy * dy <= 14.0 * 14.0 {
                    look(at.0 + dx, at.1 + dy, false);
                }
                dy += 4.0;
            }
            dx += 4.0;
        }
        // Straight down, and a little to each side.
        let (sx, sy) = (-uy, ux);
        let mut d = 16.0;
        while d <= 24.0 {
            for side in [-8.0, 0.0, 8.0] {
                look(at.0 - ux * d + sx * side, at.1 - uy * d + sy * side, true);
            }
            d += 4.0;
        }
        n
    }

    /// Once a second, every flock checks its landing point: if lava has come
    /// close (around it or rising from below), the flock moves to the nearest
    /// safe open spot, preferring higher ground and the side its work is on.
    fn site_safety(&mut self) {
        for h in 0..self.hubs.len() {
            if self.flock.get(h).is_none_or(|f| f.dead) || self.hubs[h].kind != HubKind::Seed {
                continue;
            }
            let old = self.site_pos(h);
            if self.site_danger(old) == 0 {
                continue;
            }
            let r0 = (old.0 * old.0 + old.1 * old.1).sqrt().max(1.0);
            let f = self.flock[h];
            let work = if f.w > 0.0 { Some((f.sx / f.w, f.sy / f.w)) } else { None };
            let mut best: Option<((f64, f64), f64)> = None;
            for ring in [24.0, 48.0, 96.0, 192.0] {
                for k in 0..16 {
                    let a = k as f64 / 16.0 * std::f64::consts::TAU;
                    let p = (old.0 + a.cos() * ring, old.1 + a.sin() * ring);
                    if self.world.material(p.0.floor() as i64, p.1.floor() as i64) != VACUUM || self.site_danger(p) > 0 {
                        continue;
                    }
                    let up = (p.0 * p.0 + p.1 * p.1).sqrt() - r0;
                    let to_work = work.map_or(0.0, |w| dist2(p, w).sqrt());
                    let score = ring + 0.5 * to_work - 2.0 * up;
                    if best.is_none_or(|(_, b)| score < b) {
                        best = Some((p, score));
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            let Some((p, _)) = best else { continue };
            self.hubs[h].x = p.0;
            self.hubs[h].y = p.1;
            self.hubs_moved = true;
            self.site_moves += 1;
            // (Its drop-off points follow it: the fleet commander places
            // them over its work every few seconds.)
        }
    }

    /// Where a drone on its way somewhere is at this moment (roughly: where
    /// it set off from, for a loss).
    fn site_pos(&self, h: usize) -> (f64, f64) {
        (self.hubs[h].x, self.hubs[h].y)
    }

    /// Bring the hauler and hub indexes up to date (once a step, if needed).
    fn reindex(&mut self) {
        if self.haulers_moved {
            for v in self.hauler_by_site.iter_mut() {
                v.clear();
            }
            for (i, hl) in self.haulers.iter().enumerate() {
                if self.hauler_by_site.len() <= hl.site {
                    self.hauler_by_site.resize(hl.site + 1, Vec::new());
                }
                self.hauler_by_site[hl.site].push(i);
            }
            self.haulers_moved = false;
        }
        if self.hubs_moved || self.hub_grid_n != self.hubs.len() {
            let b = self.eco.harvester.search_m.max(1.0);
            self.hub_grid.clear();
            for (h, hub) in self.hubs.iter().enumerate() {
                self.hub_grid.entry(((hub.x / b).floor() as i64, (hub.y / b).floor() as i64)).or_default().push(h);
            }
            self.hub_grid_n = self.hubs.len();
            self.hubs_moved = false;
        }
    }

    /// The nearest other flock within reach with a hauler taking loads.
    fn nearest_working_site(&self, h: usize) -> Option<usize> {
        let p = self.site_pos(h);
        let reach = 2.0 * self.eco.harvester.search_m;
        let mut best: Option<(usize, f64)> = None;
        for hl in self.haulers.iter().filter(|hl| hl.alive && hl.state == HaulerState::Working && hl.site != h) {
            let d = dist2(p, self.site_pos(hl.site));
            if d <= reach * reach && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((hl.site, d));
            }
        }
        best.map(|b| b.0)
    }

    // ---- Flocks ----

    /// A new flock at (x, y), with a hauler on its way down to it.
    fn new_flock(&mut self, x: f64, y: f64) -> usize {
        self.hubs.push(Hub { x, y, kind: HubKind::Seed, ring: None });
        self.hub_load.push(0);
        self.hub_dry.push(false);
        self.hub_gen += 1;
        self.site_wait.push(Vec::new());
        self.flock.push(FlockStats::default());
        let h = self.hubs.len() - 1;
        // (Its drop-off point calls for a hauler: see units/fleet.rs.)
        self.happen(Happening::NewFlock, (x, y));
        h
    }

    /// Move cutters between flocks, all in one pass over the swarm: for
    /// each (from, to, every), every `every`-th cutter of `from` goes to
    /// `to` (all of them with every = 1); cutters waiting with a full hold
    /// go too. Returns how many each move took.
    fn move_cutters(&mut self, moves: &[(usize, usize, usize)]) -> Vec<u64> {
        let mut moved = vec![0u64; moves.len()];
        if moves.is_empty() {
            return moved;
        }
        let mut seen = vec![0usize; moves.len()];
        // Each flock's moves, so a drone finds its own quickly.
        let mut by_from: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, m) in moves.iter().enumerate() {
            by_from.entry(m.0).or_default().push(i);
        }
        for id in 0..self.drones.len() {
            let d = &self.drones[id];
            if !d.alive {
                continue;
            }
            let Some(list) = by_from.get(&d.home) else { continue };
            let from = d.home;
            let mut to = None;
            for &i in list {
                seen[i] += 1;
                if seen[i] % moves[i].2 == 0 {
                    to = Some((i, moves[i].1));
                    break;
                }
            }
            let Some((i, to)) = to else { continue };
            moved[i] += 1;
            let waiting = self.drones[id].phase == Phase::Waiting;
            self.drones[id].home = to;
            // (Flying a load home: listed under its new flock.)
            if !self.inbound_stale && matches!(self.drones[id].phase, Phase::Inbound { .. }) && self.drones[id].hold > 0.0 {
                let dock = self.drones[id].dock as usize;
                self.inbound_idx.entry((to, dock)).or_default().push(id as u32);
            }
            self.hub_load[from] -= 1;
            self.hub_load[to] += 1;
            if waiting {
                // It takes its load to the new flock's hauler.
                self.drones[id].phase = Phase::Idle;
                self.on_trip_count += 1;
                let here = self.dock_pos(from, self.drones[id].dock as usize);
                self.head_home(id as u32, here);
                self.drones[id].off_dock = true;
                self.leg_changed(id as u32);
            }
        }
        for m in moves {
            let from = m.0;
            let drones = &self.drones;
            self.site_wait[from].retain(|&id| drones[id as usize].home == from);
        }
        // Slots go with them (every `every`-th of those not out on a trip).
        if self.slots_on() {
            for (i, &(from, to, every)) in moves.iter().enumerate() {
                let here = self.slot_flocks.get(from).map_or(0, |f| f.idle.len() + f.waiting.len());
                let k = if every <= 1 { here } else { here / every };
                moved[i] += self.slot_move(from, to, k) as u64;
            }
        }
        moved
    }

    /// The flocks talk among themselves every few seconds:
    /// - each flock's landing point drifts toward where its cutters work
    ///   (its drop-off points follow: units/fleet.rs);
    /// - a flock grown too big splits, the new one going to cover fresh
    ///   ground along the surface, away from the others;
    /// - a flock that has run out of work, or has drifted onto another,
    ///   merges into its nearest neighbour;
    /// - a flock stuck on hard ground calls for help, and easier-going
    ///   neighbours send some of their cutters.
    fn flock_work(&mut self) {
        let dt = self.ticks(5.0) as f64 * self.eco.tick_s;
        let spec = self.eco.flock.clone();
        let n = self.hubs.len();
        let decay = (-dt / spec.memory_s).exp();
        // Follow the work.
        for h in 0..n {
            let f = self.flock[h];
            if f.dead || self.hubs[h].kind != HubKind::Seed {
                continue;
            }
            if f.w > 0.0 {
                let (tx, ty) = (f.sx / f.w, f.sy / f.w);
                // Hover a little out from the face, over open ground.
                let l = (tx * tx + ty * ty).sqrt().max(1.0);
                let (tx, ty) = (tx + tx / l * spec.hover_m, ty + ty / l * spec.hover_m);
                let (x, y) = (self.hubs[h].x, self.hubs[h].y);
                let k = spec.follow;
                let (nx, ny) = (x + (tx - x) * k, y + (ty - y) * k);
                if self.world.material(nx.floor() as i64, ny.floor() as i64) == VACUUM && self.site_danger((nx, ny)) == 0 {
                    self.hubs[h].x = nx;
                    self.hubs[h].y = ny;
                    self.hubs_moved = true;
                }
            }
            let empty = self.active(h) == 0;
            let f = &mut self.flock[h];
            f.empty_s = if empty { f.empty_s + dt } else { 0.0 };
            // No cutters for a while: the flock is gone (its haulers retire).
            if f.empty_s >= spec.calm_s {
                f.dead = true;
                self.hub_gen += 1;
                continue;
            }
            f.calm_s += dt;
            f.sx *= decay;
            f.sy *= decay;
            f.w *= decay;
            f.kg *= decay;
            f.dig_s *= decay;
            f.dry *= decay;
        }
        let live: Vec<usize> = (0..n).filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed).collect();
        // Cutters to move between flocks, all at the end in one pass.
        let mut moves: Vec<(usize, usize, usize)> = Vec::new();
        let mut helps: Vec<usize> = Vec::new();
        // Merge: out of work, or on top of a neighbour.
        for &a in &live {
            if self.flock[a].dead || self.flock[a].calm_s < spec.calm_s {
                continue;
            }
            let pa = self.site_pos(a);
            let near = live.iter().copied().filter(|&b| b != a && !self.flock[b].dead).min_by(|&x, &y| dist2(pa, self.site_pos(x)).total_cmp(&dist2(pa, self.site_pos(y))));
            let Some(b) = near else { continue };
            let d = dist2(pa, self.site_pos(b)).sqrt();
            let out_of_work = self.flock[a].dry >= spec.dry_merge && self.flock[a].kg < 1.0 && d <= spec.comm_m;
            let on_top = d <= spec.merge_m && self.hub_load[a] <= self.hub_load[b];
            if !(out_of_work || on_top) || self.flock[b].dry >= spec.dry_merge {
                continue;
            }
            moves.push((a, b, 1));
            self.flock[a].dead = true;
            self.hub_gen += 1;
            self.flock[b].calm_s = 0.0;
            self.merges += 1;
            let pb = self.site_pos(b);
            self.happen(Happening::Merge, pb);
            // Its haulers go up to unload, free for the fleet commander.
            for k in 0..self.haulers.len() {
                if self.haulers[k].alive && self.haulers[k].site == a && matches!(self.haulers[k].state, HaulerState::Working | HaulerState::Returning) {
                    self.release_hauler(k);
                }
            }
        }
        let live: Vec<usize> = live.into_iter().filter(|&h| !self.flock[h].dead).collect();
        // Split: too many cutters for one face.
        for &h in &live {
            if self.active(h) < spec.split_cutters || self.flock[h].calm_s < spec.calm_s {
                continue;
            }
            let (x, y) = self.site_pos(h);
            let r = (x * x + y * y).sqrt().max(1.0);
            let a = y.atan2(x);
            let step = spec.split_m / r;
            let mut best: Option<((f64, f64), f64)> = None;
            for side in [-1.0, 1.0] {
                let na = a + side * step;
                let (ux, uy) = (na.cos(), na.sin());
                let g = self.ground_radius(ux, uy, r + spec.split_m);
                if g <= 0.0 {
                    continue;
                }
                let p = (ux * (g + spec.hover_m), uy * (g + spec.hover_m));
                let room = live.iter().filter(|&&o| o != h).map(|&o| dist2(p, self.site_pos(o))).fold(f64::INFINITY, f64::min);
                if room > (spec.split_m * 0.5).powi(2) && best.is_none_or(|(_, b)| room > b) && self.site_danger(p) == 0 {
                    best = Some((p, room));
                }
            }
            let Some((p, _)) = best else { continue };
            let new = self.new_flock(p.0, p.1);
            moves.push((h, new, 2));
            self.flock[h].calm_s = 0.0;
            self.splits += 1;
            // The new ground may need opening up (a big body).
            if !self.surveyed_whole() {
                let l = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
                self.survey_zone(p.0 / l, p.1 / l);
            }
        }
        // Help: a flock on hard going (much slower per tonne than a
        // neighbour, but with work in front of it) draws cutters from it.
        let rate = |f: &FlockStats| if f.kg > 100.0 { f.dig_s / f.kg } else { f64::NAN };
        for &h in &live {
            let fh = self.flock[h];
            let hard = rate(&fh);
            if !(hard > 0.0) || fh.dry > 0.5 || fh.calm_s < spec.calm_s {
                continue;
            }
            let ph = self.site_pos(h);
            for &o in &live {
                let fo = self.flock[o];
                let easy = rate(&fo);
                if o == h || !(easy > 0.0) || fo.calm_s < spec.calm_s || self.hub_load[o] < 20 {
                    continue;
                }
                if hard < spec.hard_factor * easy || dist2(ph, self.site_pos(o)) > spec.comm_m * spec.comm_m {
                    continue;
                }
                let every = (1.0 / spec.help_share).round().max(1.0) as usize;
                helps.push(moves.len());
                moves.push((o, h, every));
                self.flock[o].calm_s = 0.0;
                self.flock[h].calm_s = 0.0;
                break;
            }
        }
        let moved = self.move_cutters(&moves);
        for i in helps {
            self.helpers_sent += moved[i];
        }
        self.haulers.retain(|hl| hl.alive);
        self.haulers_moved = true;
    }

    /// Flocks working now.
    pub fn flock_count(&self) -> usize {
        self.flock.iter().zip(&self.hubs).filter(|(f, h)| !f.dead && h.kind == HubKind::Seed).count()
    }


    /// Where the mother swarm is now: high over the ground, circling with the orbit.
    pub fn mother_pos(&self) -> (f64, f64) {
        let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * self.time() / self.eco.seed_swarm.orbit_period_s;
        let r = self.world.planet.max_radius + self.eco.hauler.mother_alt_m;
        (a.cos() * r, a.sin() * r)
    }

    fn mats_add(&mut self, m: crate::materials::MatId, kg: f64) {
        if let Some(v) = self.transit_mats.get_mut(m as usize) {
            *v += kg;
            self.transit_mats_total += kg;
        }
    }

    /// Take `kg` out of what's on its way, its share of every material:
    /// delivered (into what was brought lately) or lost.
    fn mats_take(&mut self, kg: f64, delivered: bool) {
        if self.transit_mats_total <= 1e-9 || kg <= 0.0 {
            return;
        }
        let f = (kg / self.transit_mats_total).min(1.0);
        for ((t, r), c) in self.transit_mats.iter_mut().zip(self.recent_mats.iter_mut()).zip(self.collected_mats.iter_mut()) {
            let d = *t * f;
            *t -= d;
            if delivered {
                *r += d;
                *c += d;
            }
        }
        self.transit_mats_total -= self.transit_mats_total * f;
    }

    /// A loaded machine is lost at `at`: its cargo (`kg`, its share of
    /// everything on its way) falls back into the world as whole cells of
    /// those materials, flung out in clumps at about `vel` (critics, 13 Dec:
    /// cargo was deleted with the machine; matter is never made or lost).
    /// What doesn't make a whole cell stays on its way, so the books keep it.
    fn spill_cargo(&mut self, at: (f64, f64), kg: f64, vel: (f64, f64), salt: u64) {
        self.spill_cargo_as(at, kg, vel, salt, false);
    }

    /// As `spill_cargo`; `falls`: past the first SPILL_THROWN cells, the
    /// rest falls as the mother swarm's own spill does (`let_fall`: each
    /// cell's fall worked out side by side, landing over the next seconds),
    /// for a load too big to throw cell by cell (a hauler's: a big blast's
    /// lost haulers threw 160,000 cells in one step).
    pub(super) fn spill_cargo_as(&mut self, at: (f64, f64), kg: f64, vel: (f64, f64), salt: u64, falls: bool) {
        if self.transit_mats_total <= 1e-9 || kg <= 0.0 {
            return;
        }
        let f = (kg / self.transit_mats_total).min(1.0);
        let mut cells: Vec<crate::materials::MatId> = Vec::new();
        let mut taken = 0.0;
        for m in 0..self.transit_mats.len() {
            let share = self.transit_mats[m] * f;
            let dens = self.world.planet.mats.get(m as crate::materials::MatId).density.max(1.0);
            let n = (share / dens).floor();
            if n < 1.0 {
                continue;
            }
            let kg_m = n * dens;
            self.transit_mats[m] -= kg_m;
            self.transit_mats_total -= kg_m;
            taken += kg_m;
            cells.extend(std::iter::repeat_n(m as crate::materials::MatId, n as usize));
        }
        if cells.is_empty() {
            return;
        }
        self.transit.take(taken, None);
        // Mixed, then thrown in clumps fanning out round `vel`.
        let n = cells.len();
        for i in (1..n).rev() {
            let j = (crate::noise::unit(hash(salt, i as i64, n as i64, 0x5B11)) * (i + 1) as f64) as usize;
            cells.swap(i, j.min(i));
        }
        // (Thrown as swarm matter, booked as deposited when it lands, as
        // scrap is: thrown as rock lifted from the ground, it was booked as
        // landing from the air without ever going up, and the books of what
        // is in the air ran short by its mass: sapper_blast's crater test,
        // 751 t.)
        if falls && cells.len() > SPILL_THROWN {
            let rest = cells.split_off(SPILL_THROWN);
            self.let_fall(rest, &[at], at, salt ^ 0x5B14);
        }
        let n = cells.len();
        let per = 48usize;
        for (k, chunk) in cells.chunks(per).enumerate() {
            let r = hash(salt, k as i64, n as i64, 0x5B12);
            let a = crate::noise::unit(r) * std::f64::consts::TAU;
            let s = 2.0 + 8.0 * crate::noise::unit(r ^ 0x77);
            let v = (vel.0 + a.cos() * s, vel.1 + a.sin() * s);
            for (j, &m) in chunk.iter().enumerate() {
                let rj = hash(salt, k as i64, j as i64, 0x5B13);
                let (ja, jr) = (crate::noise::unit(rj) * std::f64::consts::TAU, 1.5 + 2.0 * crate::noise::unit(rj ^ 0x31));
                let p = (at.0 + a.cos() * 1.5 + ja.cos() * jr, at.1 + a.sin() * 1.5 + ja.sin() * jr);
                if let Some(c) = self.bodies.fling(&mut self.world, p, m, v) {
                    self.scrap_landed(c);
                }
            }
        }
    }

    /// What has been brought up to the mother swarm lately: (material, kg),
    /// most first, at most `n`.
    pub fn recent_mix(&self, n: usize) -> Vec<(crate::materials::MatId, f64)> {
        let mut v: Vec<(crate::materials::MatId, f64)> = self.recent_mats.iter().enumerate().filter(|(_, k)| **k > 1.0).map(|(m, k)| (m as crate::materials::MatId, *k)).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }

    /// Whether a delivery still puts a share into the mother swarm's growth: not once it rings
    /// the body, nor once it is as long as it may grow (`seed_swarm.mother_max_m`).
    pub(crate) fn mother_can_grow(&self) -> bool {
        let ss = &self.eco.seed_swarm;
        if self.mother.half >= std::f64::consts::PI {
            return false;
        }
        ss.mother_max_m <= 0.0 || ss.mother_start_m + self.mother.grown_kg / ss.mother_kg_per_m.max(1e-9) < ss.mother_max_m
    }

    fn can_expand(&self) -> bool {
        // (No haulers on the small start: a first crew of cutters is enough.)
        if !self.eco.seed_swarm.haulers {
            let els = &self.world.planet.mats.elements;
            let r = &self.eco.recipe;
            if r.harvester.parts.is_empty() {
                return self.mass >= POOL_OPEN as f64 * self.eco.harvester.mass_cost;
            }
            let (mut s, mut p) = (self.stock.clone(), self.parts.clone());
            return (0..POOL_OPEN / 4).all(|_| p.build(&mut s, els, r, &r.harvester).is_some());
        }
        // With a factory: while no hauler is left waiting for a bay.
        if self.factory() {
            return self.prod.queued(crate::production::Unit::Hauler) == 0;
        }
        let els = &self.world.planet.mats.elements;
        let r = &self.eco.recipe;
        if r.hauler.parts.is_empty() {
            return self.mass >= self.eco.hauler.mass_cost + POOL_OPEN as f64 * self.eco.harvester.mass_cost;
        }
        // A hauler, then a first crew of cutters, all from what's on hand.
        let (mut s, mut p) = (self.stock.clone(), self.parts.clone());
        if p.build(&mut s, els, r, &r.hauler).is_none() {
            return false;
        }
        (0..POOL_OPEN / 4).all(|_| p.build(&mut s, els, r, &r.harvester).is_some())
    }

    /// Pay for a cutter, as `pay_hauler`; `energy` is what it costs now.
    fn pay_cutter(&mut self, energy: f64) -> bool {
        let m = self.eco.harvester.mass_cost;
        if self.energy - energy <= self.energy_floor() {
            return false;
        }
        if self.eco.recipe.harvester.parts.is_empty() {
            if self.mass < m {
                return false;
            }
            self.mass -= m;
            self.spent_mass += m;
        } else {
            match self.parts.build(&mut self.stock, &self.world.planet.mats.elements, &self.eco.recipe, &self.eco.recipe.harvester) {
                Some(kg) => self.stock_spent += kg,
                None => return false,
            }
        }
        self.spend_energy(Use::Cutters, energy);
        true
    }

    /// Units are built in the factory, over time (the economy on, with a
    /// factory in the economy).
    pub fn factory(&self) -> bool {
        self.prod.on() && self.free_drones.is_none()
    }

    /// The flow field for flock h's searches and flights from `at` (its
    /// hauler's spot), if one was swept from near there.
    fn field_for(&self, h: usize, at: (f64, f64)) -> Option<std::sync::Arc<FlowField>> {
        let f = self.fields.get(h)?.as_ref()?;
        (dist2(f.hub, at) <= FIELD_DRIFT_M * FIELD_DRIFT_M).then(|| f.clone())
    }

    /// Once a second: sweep the fields due (every FIELD_EVERY_S per flock,
    /// spread over the seconds, and at once for a flock new or moved), all
    /// side by side on the simulation's threads. Each sweep only reads the
    /// world, so the result is the same on any number of threads.
    fn flow_work(&mut self) {
        let sec = self.tick / self.ticks(1.0).max(1);
        if self.fields.len() < self.hubs.len() {
            self.fields.resize(self.hubs.len(), None);
        }
        let due: Vec<usize> = (0..self.hubs.len())
            .filter(|&h| {
                if self.flock[h].dead || self.hubs[h].kind == HubKind::Refiner {
                    return false;
                }
                match &self.fields[h] {
                    None => true,
                    Some(f) => {
                        (sec + h as u64) % FIELD_EVERY_S == 0
                            || dist2(f.hub, self.site_pos(h)) > FIELD_DRIFT_M * FIELD_DRIFT_M
                            // (Its drop-off points moved: its streamlines run
                            // from where they were.)
                            || (!f.docks.is_empty() && {
                                let d = self.flow_docks(h);
                                d.len() != f.docks.len() || d.iter().zip(&f.docks).any(|(a, b)| dist2(*a, *b) > 4.0)
                            })
                    }
                }
            })
            .collect();
        for h in 0..self.hubs.len() {
            if self.flock[h].dead {
                self.fields[h] = None;
            }
        }
        if due.is_empty() {
            return;
        }
        let radius = self.eco.harvester.search_m + 16.0;
        let me: &Sim = self;
        let one = |&h: &usize| {
            let f = me.sweep(me.site_pos(h), radius, &me.flow_docks(h));
            let cap = me.free_faces(&f, me.site_pos(h));
            (h, std::sync::Arc::new(f), cap)
        };
        let built: Vec<(usize, std::sync::Arc<FlowField>, u32)> = {
            use rayon::prelude::*;
            due.par_iter().map(one).collect()
        };
        if self.capacity.len() < self.hubs.len() {
            self.capacity.resize(self.hubs.len(), 0);
        }
        for (h, f, cap) in built {
            self.sweeps += 1;
            self.capacity[h] = cap;
            // (A flock's first field: whatever its cutters found without
            // one, they may look again.)
            if self.fields[h].is_none() && self.hub_dry.get(h).copied().unwrap_or(false) {
                self.hub_dry[h] = false;
                self.hub_gen += 1;
            }
            self.fields[h] = Some(f);
        }
        self.fields_version += 1;
    }

    /// One flock's field: out from `at` over the 2 m squares a drone can fly
    /// through (at least two of its four cells open: empty, or liquid it
    /// swims through). Untouched ground well under the surface is solid
    /// (unless a cave there has been broken into), and well above it is air,
    /// so only what has been dug and the surface itself are looked at cell by
    /// cell.
    fn sweep(&self, at: (f64, f64), radius: f64, docks: &[(f64, f64)]) -> FlowField {
        let mut rd = self.world.reader();
        let planet = &self.world.planet;
        let mats = &planet.mats;
        // The ground's height, a metre of arc at a time across the field.
        let r0 = (at.0 * at.0 + at.1 * at.1).sqrt().max(1.0);
        let a0 = at.1.atan2(at.0);
        let span = (radius * 1.5 / r0).min(std::f64::consts::PI);
        let steps = ((2.0 * span * r0).ceil() as usize).clamp(8, 4096);
        let ground: Vec<f64> = (0..=steps)
            .map(|i| {
                let a = a0 - span + 2.0 * span * i as f64 / steps as f64;
                planet.ground_hint(a.cos(), a.sin())
            })
            .collect();
        let ground_at = |x: f64, y: f64| -> f64 {
            let a = y.atan2(x);
            let mut d = a - a0;
            while d > std::f64::consts::PI {
                d -= std::f64::consts::TAU;
            }
            while d < -std::f64::consts::PI {
                d += std::f64::consts::TAU;
            }
            let k = ((d + span) / (2.0 * span) * steps as f64).round();
            if k < 0.0 || k > steps as f64 {
                planet.ground_hint(x / (x * x + y * y).sqrt().max(1e-9), y / (x * x + y * y).sqrt().max(1e-9))
            } else {
                ground[k as usize]
            }
        };
        // A cell: 1 open, 0 rock, 2 the sky over the field's lid.
        let mut cell_kind = |x: i64, y: i64| -> u8 {
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let r = (fx * fx + fy * fy).sqrt();
            if !rd.touched(x, y) {
                // Ground eaten out of sight is open air (flown low over, as
                // the ground anywhere).
                if self.world.far.cut(x, y) {
                    return if r < self.world.far.level_at(fx, fy) + FIELD_SKY_M { 1 } else { 2 };
                }
                let g = ground_at(fx, fy);
                if r > g + 2.0 {
                    // Drones fly low: the open sky well above the ground isn't
                    // swept (the field would mostly be empty air).
                    return if r < g + FIELD_SKY_M { 1 } else { 2 };
                }
                if r < g - 6.0 {
                    return self.open.contains(&(x, y)) as u8;
                }
            }
            let m = rd.get(x, y);
            (m == VACUUM || mats.get(m).state == State::Liquid) as u8
        };
        let full = !docks.is_empty();
        FlowField::build_kinds(at, radius, docks, |sx, sy| {
            let (x, y) = (sx * crate::flow::CELL, sy * crate::flow::CELL);
            let (mut open, mut rock) = (0, 0);
            for (dx, dy) in [(0, 0), (1, 1), (1, 0), (0, 1)] {
                match cell_kind(x + dx, y + dy) {
                    1 => {
                        open += 1;
                        // (Without streamlines to solve, two open cells
                        // settle it, as before.)
                        if open >= 2 && !full {
                            return crate::eikonal::OPEN;
                        }
                    }
                    0 => rock += 1,
                    _ => {}
                }
            }
            if open >= 2 {
                if rock > 0 { crate::eikonal::OPEN_ROCKY } else { crate::eikonal::OPEN }
            } else if rock > 0 {
                crate::eikonal::ROCK
            } else {
                crate::eikonal::SKY
            }
        })
    }

    /// Flock h's drop-off points for its streamlines (cutters as slots
    /// only; none: no streamlines are solved).
    fn flow_docks(&self, h: usize) -> Vec<(f64, f64)> {
        if !self.slots_on() {
            return Vec::new();
        }
        match self.docks.get(h) {
            Some(v) if !v.is_empty() => v.clone(),
            _ => vec![self.site_pos(h)],
        }
    }

    /// A drone with nothing to do joins the pool resting in the mother swarm.
    fn pool_drone(&mut self, id: u32) {
        let d = &mut self.drones[id as usize];
        d.last = None;
        d.phase = Phase::Idle;
        d.fails = d.fails.max(1);
        let home = d.home;
        if self.pooled_at.len() < self.hubs.len() {
            self.pooled_at.resize(self.hubs.len(), 0);
        }
        self.pooled_at[home] += 1;
        self.parked.push(id);
    }

    /// Drones of flock h actually working for it (not resting in the pool).
    fn active(&self, h: usize) -> u32 {
        self.hub_load[h].saturating_sub(self.pooled_at.get(h).copied().unwrap_or(0))
    }

    /// How many more drones the faces flock h can reach (by its field, within
    /// its search reach) have room for: the faces no drone has claimed.
    fn free_faces(&self, f: &FlowField, at: (f64, f64)) -> u32 {
        let reach = self.eco.harvester.search_m;
        let (bx0, bx1) = (((at.0 - reach).floor() as i64).div_euclid(BUCKET), ((at.0 + reach).floor() as i64).div_euclid(BUCKET));
        let (by0, by1) = (((at.1 - reach).floor() as i64).div_euclid(BUCKET), ((at.1 + reach).floor() as i64).div_euclid(BUCKET));
        let mut n = 0u32;
        for by in by0..=by1 {
            for bx in bx0..=bx1 {
                for (c, _) in self.buckets.get(&(bx, by)).into_iter().flatten() {
                    if !self.reserved.contains_key(c) && f.reach_m(*c).is_some_and(|d| d <= reach) {
                        n += 1;
                    }
                }
            }
        }
        (n as f64 * DRONES_PER_FACE) as u32
    }

    /// The director's round with the pool, every POOL_EVERY_S: each flock
    /// gets drones from the pool for the work it has room for (its faces
    /// no drone has claimed, as last counted), most room first; with
    /// many left over and no room anywhere, it opens new flocks on faces no
    /// flock works. Only drones that move cost anything.
    fn allocate(&mut self) {
        // (None once the swarm calls its cutters home: units/exit.rs.)
        if self.exiting() {
            return;
        }
        let at0 = clock();
        // The pool, as it stands (drones may have died in it).
        let drones = &self.drones;
        self.parked.retain(|&id| {
            let d = &drones[id as usize];
            d.alive && d.phase == Phase::Idle
        });
        self.pooled_at = vec![0; self.hubs.len()];
        for &id in &self.parked {
            self.pooled_at[self.drones[id as usize].home] += 1;
        }
        if self.capacity.len() < self.hubs.len() {
            self.capacity.resize(self.hubs.len(), 0);
        }
        let pooled = self.parked.len();
        // Room at each flock.
        let mut room: Vec<(u32, usize)> = (0..self.hubs.len())
            .filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed && self.fields.get(h).is_some_and(|f| f.is_some()))
            // (Not to a flock whose cutters already stand waiting for a hauler:
            // more would only wait too. And a few at a time, so its haulers
            // and the director can keep up.)
            .filter(|&h| self.site_wait[h].len() < self.eco.hauler.wait_trigger as usize)
            .filter_map(|h| {
                let free = self.capacity[h].min(POOL_SEND_MAX);
                (free > 0).then_some((free, h))
            })
            .collect();
        room.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let total_room: u64 = room.iter().map(|r| r.0 as u64).sum();
        let mut sent = 0usize;
        let mut flocks = 0usize;
        for (free, h) in room {
            if self.parked.is_empty() {
                break;
            }
            flocks += 1;
            for i in 0..free as usize {
                let Some(id) = self.parked.pop() else { break };
                let old = self.drones[id as usize].home;
                self.pooled_at[old] = self.pooled_at[old].saturating_sub(1);
                if old != h {
                    self.hub_load[old] -= 1;
                    self.hub_load[h] += 1;
                }
                let d = &mut self.drones[id as usize];
                d.home = h;
                d.fails = 0;
                d.last = None;
                // (Down from the mother swarm over the next few seconds.)
                self.schedule(id, self.tick + (i as u64 % 40));
                self.leg_changed(id);
                sent += 1;
                // (Until its field is swept again, that room is taken.)
                self.capacity[h] = self.capacity[h].saturating_sub(1);
            }
        }
        self.pool_sent += sent as u64;
        if sent > 0 && self.tick >= self.pool_noted {
            self.pool_noted = self.tick + self.ticks(30.0);
            self.director_log_push(format!("pool: sent {sent} of {pooled} resting drones to {flocks} flocks"));
        }
        // Cutters as slots with nothing to cut where they are: the same
        // round for them (see `slot_pool_round`).
        let qa = clock();
        let (slot_left, slot_sent) = if self.slots_on() { self.slot_pool_round() } else { (0, 0) };
        let qb = clock();
        // (Those left over in flocks the camera isn't near: to far sectors
        // with room, as resting flown cutters go.)
        let slot_left = if slot_left > 0 && self.far.any_far { slot_left - self.slot_spare_to_far() } else { slot_left };
        let qc = clock();
        let sent = sent + slot_sent;
        // Drones still out of work: to far sectors with room.
        let at1 = clock();
        let near_full = total_room.saturating_sub(sent as u64) == 0;
        self.far_take_pool(near_full);
        let qd = clock();
        // (DFT_SLOW: the director's slow parts said.)
        if crate::flag!("DFT_SLOW") && qd - qa > 0.05 {
            eprintln!("slow director at t {:.1}: slots to rooms {:.0} ms, spare slots to the far field {:.0} ms, the far field's pool {:.0} ms", self.time(), (qb - qa) * 1e3, (qc - qb) * 1e3, (qd - qc) * 1e3);
        }
        let at2 = clock();
        // Room left after this round's sends: what new cutters may fill.
        // (Less the slots with nothing to cut still waiting at their
        // haulers: they are room already taken. Uncounted, cutters went on
        // being built for flocks out of rock, and stood by the thousand
        // round haulers with nothing to carry; Benjamin, 14 Dec: "why are
        // there thousands of cutters just hanging around haulers while the
        // haulers just sit there and do nothing?")
        self.last_room = total_room.saturating_sub(sent as u64).saturating_sub(slot_left as u64) + self.far_room();
        self.slot_spare = slot_left as u64;
        // Many left with nowhere to go: open new ground.
        let at3 = clock();
        let left = self.parked.len() + slot_left;
        // (With the economy on, few are ever left over, since no more are
        // built than there is room for: the swarm grows onto new ground when
        // the flocks are full and the stockpile can pay for a new flock's
        // hauler and a first crew of cutters.)
        if self.free_drones.is_none() && total_room == 0 && left < POOL_OPEN && self.flock_count() < MAX_FLOCKS && self.can_expand() {
            let opened = self.open_flocks(1);
            if opened > 0 {
                self.flocks_opened += opened as u64;
                self.director_log_push("the flocks are full: opened a new flock on unworked ground".to_string());
            }
        } else if left >= POOL_OPEN && (left as u64) > total_room && self.flock_count() < MAX_FLOCKS {
            // (Benchmarks with a fixed swarm open ground faster, so a big
            // swarm is at work in minutes rather than an hour.)
            let per = if self.free_drones.is_some() { 8 * NEW_FLOCKS_PER_ROUND } else { NEW_FLOCKS_PER_ROUND };
            let opened = self.open_flocks(per);
            if opened > 0 {
                self.flocks_opened += opened as u64;
                self.director_log_push(format!("{left} drones out of work: opened {opened} new flocks on unworked faces"));
            }
        }
        let at4 = clock();
        if at4 - at0 > 0.05 && std::env::var_os("DFT_SLOW").is_some() {
            eprintln!("allocate {:.0} ms: pool and sends {:.0}, far_take_pool {:.0}, far_room {:.0}, open flocks {:.0} (parked {}, left {left})", (at4 - at0) * 1000.0, (at1 - at0) * 1000.0, (at2 - at1) * 1000.0, (at3 - at2) * 1000.0, (at4 - at3) * 1000.0, pooled);
        }
    }

    /// Open up to `n` new flocks on faces no flock works: on the face
    /// buckets furthest from nothing, that is, the nearest that are at least
    /// NEW_FLOCK_GAP_M from every working flock (the swarm spreads outward
    /// from where it already is), safe from lava, with open space to hover
    /// in. Returns how many it opened.
    fn open_flocks(&mut self, n: usize) -> usize {
        let o0 = clock();
        let live: Vec<(f64, f64)> = (0..self.hubs.len()).filter(|&h| !self.flock[h].dead && self.hubs[h].kind == HubKind::Seed).map(|h| self.site_pos(h)).collect();
        let gap2 = NEW_FLOCK_GAP_M * NEW_FLOCK_GAP_M;
        // On a body too big to survey whole, only ground near where the
        // swarm has landed is known: open up the ground just past the edge
        // of the worked ground first, either side of each flock, where no
        // flock is near (the swarm spreads outward from where it is).
        if !self.surveyed_whole() {
            let mut surveyed = 0;
            for &q in &live {
                if surveyed >= n {
                    break;
                }
                let r = (q.0 * q.0 + q.1 * q.1).sqrt().max(1.0);
                let a = q.1.atan2(q.0);
                let step = 1.5 * NEW_FLOCK_GAP_M / r;
                for side in [1.0, -1.0] {
                    let b = a + side * step;
                    let (ux, uy) = (b.cos(), b.sin());
                    let g = self.world.planet.surface_radius(ux, uy);
                    let p = (ux * g, uy * g);
                    if self.zones_opened.contains(&((b * 1000.0).round() as i64)) || live.iter().any(|q| dist2(p, *q) < gap2) {
                        continue;
                    }
                    self.zones_opened.insert((b * 1000.0).round() as i64);
                    self.survey_zone(ux, uy);
                    surveyed += 1;
                    if surveyed >= n {
                        break;
                    }
                }
            }
        }
        let o1 = clock();
        // The live flocks in squares a gap wide: a face's nearest flock is
        // looked for in the squares round it, not among every flock (every
        // face bucket against every flock was up to 170 ms a pool round with
        // a covered planet; 13 Dec). Past two squares, "far" is enough to
        // sort by.
        let gap = NEW_FLOCK_GAP_M;
        let gkey = |p: (f64, f64)| ((p.0 / gap).floor() as i64, (p.1 / gap).floor() as i64);
        let mut lgrid: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
        for &q in &live {
            lgrid.entry(gkey(q)).or_default().push(q);
        }
        let nearest = |p: (f64, f64)| -> f64 {
            let (kx, ky) = gkey(p);
            let mut best = f64::INFINITY;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if let Some(v) = lgrid.get(&(kx + dx, ky + dy)) {
                        for q in v {
                            best = best.min(dist2(p, *q));
                        }
                    }
                }
            }
            if best.is_finite() { best } else { 9.0 * gap2 }
        };
        let mut keys: Vec<(i64, i64)> = self.buckets.iter().filter(|(_, v)| v.len() >= 4).map(|(k, _)| *k).collect();
        keys.sort_unstable();
        // (a face of the bucket open to space, distance squared to the
        // nearest flock)
        let mut cands: Vec<(f64, (i64, i64))> = Vec::new();
        for k in keys {
            let list = &self.buckets[&k];
            let open_face = list.iter().map(|x| x.0).find(|c| [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|d| self.world.material(c.0 + d.0, c.1 + d.1) == VACUUM));
            let Some(c) = open_face else { continue };
            let p = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            // (Not in a far sector: its cutters work there as a count.)
            if !self.far_near_at(p) {
                continue;
            }
            let near = nearest(p);
            if near >= gap2 {
                cands.push((near, c));
            }
        }
        cands.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let o2 = clock();
        let mut opened: Vec<(f64, f64)> = Vec::new();
        let dbg = std::env::var("DFT_DEBUG_OPEN").is_ok();
        let (mut no_open, mut close, mut danger) = (0, 0, 0);
        let ncands = cands.len();
        for (_, c) in cands {
            if opened.len() >= n {
                break;
            }
            // Hover over the open side of the face, a little way out.
            let Some(open) = [(0, 1), (0, -1), (1, 0), (-1, 0)].into_iter().map(|d| (c.0 + d.0, c.1 + d.1)).find(|o| self.world.material(o.0, o.1) == VACUUM) else {
                no_open += 1;
                continue;
            };
            let (dx, dy) = ((open.0 - c.0) as f64, (open.1 - c.1) as f64);
            let mut p = (open.0 as f64 + 0.5, open.1 as f64 + 0.5);
            for _ in 0..(self.eco.flock.hover_m as i64) {
                let q = (p.0 + dx, p.1 + dy);
                if self.world.material(q.0.floor() as i64, q.1.floor() as i64) != VACUUM {
                    break;
                }
                p = q;
            }
            if opened.iter().any(|q| dist2(p, *q) < gap2) {
                close += 1;
                continue;
            }
            if self.site_danger(p) > 0 {
                danger += 1;
                continue;
            }
            // (Its hauler paid for: none before the hauler unlock, the small start.)
            if self.free_drones.is_none() && self.eco.seed_swarm.haulers && !self.pay_hauler() {
                break;
            }
            self.new_flock(p.0, p.1);
            opened.push(p);
        }
        if crate::flag!("DFT_SLOW") && clock() - o0 > 0.05 {
            eprintln!("open_flocks {:.0} ms: surveying {:.0}, looking through {} buckets {:.0}, opening {} {:.0}", (clock() - o0) * 1e3, (o1 - o0) * 1e3, self.buckets.len(), (o2 - o1) * 1e3, opened.len(), (clock() - o2) * 1e3);
        }
        if dbg {
            eprintln!("open_flocks t={:.0}: buckets {} cands {} no_open {} close {} danger {} opened {}", self.time(), self.buckets.len(), ncands, no_open, close, danger, opened.len());
        }
        opened.len()
    }

    /// A call the director didn't act on, noted at most once a minute per flock.
    fn director_note(&mut self, site: usize, what: String) {
        let now = self.tick;
        if self.director_quiet.get(site).is_some_and(|&t| now < t) {
            return;
        }
        if self.director_quiet.len() <= site {
            self.director_quiet.resize(site + 1, 0);
        }
        self.director_quiet[site] = now + self.ticks(60.0);
        self.director_log_push(what);
    }

    fn director_log_push(&mut self, what: String) {
        let t = self.time();
        self.director_log.push_back(format!("{:>2}:{:02} {what}", (t / 60.0) as u64, (t % 60.0) as u64));
        while self.director_log.len() > 8 {
            self.director_log.pop_front();
        }
    }

    /// All the matter the swarm holds, kg: (in the stockpile, on its way
    /// up in holds and haulers, built into cutters, built into haulers,
    /// grown into the mother swarm). Their sum is the round's score.
    pub fn matter(&self) -> [f64; 6] {
        // (Every cutter: flown, packed, far off and the statistical ones; the last two were left out.)
        let cutters = self.harvesters_alive() as f64 * self.eco.harvester.mass_cost;
        let haulers = self.haulers.iter().filter(|h| h.alive).count() as f64 * self.eco.hauler.mass_cost;
        let r = &self.eco.recipe;
        let in_bays: f64 = self.prod.bays.iter().filter_map(|b| b.job).map(|j| r.kg(if j.order.unit() == crate::production::Unit::Cutter { &r.harvester } else { &r.hauler })).sum();
        [self.stock.total(), self.transit.total, self.parts.kg(r) + in_bays, cutters, haulers, self.mother.grown_kg]
    }

    /// Free work may have appeared at cell c (a new face, or a reservation
    /// given up): hubs within reach of it that were dry may search again,
    /// and if any hub can reach it, a couple of waiting drones wake (they go
    /// on to the next hub that isn't dry).
    fn work_near(&mut self, c: (i64, i64)) {
        let (cx, cy) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
        let reach = self.eco.harvester.search_m;
        let wet = |s: &mut Self, h: usize| {
            let (dx, dy) = (s.hubs[h].x - cx, s.hubs[h].y - cy);
            if dx * dx + dy * dy <= reach * reach {
                s.hub_dry[h] = false;
                s.hub_gen += 1;
            }
        };
        if self.hubs_moved || self.hub_grid_n != self.hubs.len() {
            for h in 0..self.hubs.len() {
                wet(self, h);
            }
        } else {
            // Squares are `search_m` wide: every hub in reach is in the 3x3 round the cell.
            let b = reach.max(1.0);
            let (gx, gy) = ((cx / b).floor() as i64, (cy / b).floor() as i64);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let n = self.hub_grid.get(&(gx + dx, gy + dy)).map_or(0, |v| v.len());
                    for k in 0..n {
                        let h = self.hub_grid[&(gx + dx, gy + dy)][k];
                        wet(self, h);
                    }
                }
            }
        }
    }

    /// Every hub may search again and every waiting drone wakes (after
    /// something that changes what drones will take, and now and then in
    /// case some change was missed).
    fn all_hubs_wet(&mut self) {
        for h in 0..self.hubs.len() {
            self.hub_dry[h] = false;
            self.hub_gen += 1;
        }
    }

    fn on_trip(&self) -> u32 {
        self.on_trip_count
    }

    fn brownout(&self) -> bool {
        self.energy <= 0.0
    }

    // ---- Building and buying ----

    fn try_build(&mut self) {
        if let Some(target) = self.free_drones {
            // Grow toward the target by about 1% of it a second (at least 10),
            // spreading the new drones around the orbit like the real swarm.
            let n = target.saturating_sub(self.harvesters_alive()).min((target / 100).max(10));
            // (Those for far sectors, all at once.)
            let far = self.far_absorb_many(n);
            self.harvesters_built += far;
            // With a camera, no more flown one by one than the far field's
            // budget: the rest come once there are far sectors to take them
            // (a big body's swarm would otherwise start as millions of
            // single drones).
            let flown = if self.far.view.is_some() { (n - far).min((self.far.budget.max(1.0) as u64).saturating_sub(self.alive_count as u64 + self.slot_count()).max(1)) } else { n - far };
            // (Slots only where there is work for them: none while some
            // stand spare, and no more than the room the last round left.)
            let flown = if self.slots_on() { if self.slot_spare > 0 { 0 } else { flown.min(self.last_room.max(20)) } } else { flown };
            for _ in 0..flown {
                self.spawn_harvester();
            }
            // Specialists for the benchmarks: one more a second while short.
            // (As many as the director would want, up to n.)
            if self.tick % self.ticks(1.0) == 0 {
                for k in 0..self.free_units.len() {
                    let (u, n) = self.free_units[k];
                    let want = self.specialist_want(u).min(n as usize);
                    if self.units.count(u) < want {
                        self.launch_special(u);
                    }
                }
            }
            // Never short of energy, so nothing browns out.
            self.energy = self.energy.max(1e12);
            return;
        }
        // (Nothing built till the arrival's cargo ship is loaded: units/arrival.rs; nor once the
        // swarm is leaving, units/exit.rs.)
        if self.arrival_holds() || self.exiting() {
            return;
        }
        // With a factory: cutters are ordered, as many as there is work
        // for less those on order, and built in its bays.
        let factory = self.factory();
        if factory {
            self.production_work();
        }
        // Parts made ahead from the stockpile, kept in stock (with no
        // factory: the fabricator makes them, over time).
        if !factory && !self.eco.recipe.part.is_empty() {
            self.stock_spent += self.parts.make_ahead(&mut self.stock, &self.world.planet.mats.elements, &self.eco.recipe);
        }
        let reserve = self.energy_floor();
        // A Refiner when hauls get long.
        if self.refiner_unlocked
            && self.avg_haul > self.eco.refiner.min_haul_m
            && self.energy - self.eco.refiner.energy_cost > reserve
            && self.mass >= self.eco.refiner.mass_cost
        {
            if let Some(c) = self.last_far_cell.take() {
                let (x, y) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                let h = self.nearest_hub(x, y);
                if ((self.hubs[h].x - x) * (self.hubs[h].x - x) + (self.hubs[h].y - y) * (self.hubs[h].y - y)).sqrt() > self.eco.refiner.spacing_m {
                    self.spend_energy(Use::Units, self.eco.refiner.energy_cost);
                    self.mass -= self.eco.refiner.mass_cost;
                    self.spent_mass += self.eco.refiner.mass_cost;
                    self.hubs.push(Hub { x, y, kind: HubKind::Refiner, ring: None });
                    self.hub_load.push(0);
                    self.hub_dry.push(false);
                    self.hub_gen += 1;
                    self.site_wait.push(Vec::new());
                    self.flock.push(FlockStats::default());
                    // Drones whose landing point is far from their work move here.
                    let new = self.hubs.len() - 1;
                    self.legs_all_changed();
                    self.inbound_stale = true;
                    for (i, d) in self.drones.iter_mut().enumerate() {
                        if d.alive && i % 3 == 0 {
                            self.hub_load[d.home] -= 1;
                            self.hub_load[new] += 1;
                            d.home = new;
                        }
                    }
                }
            }
        }
        // Tunnelers: a few big machines, one per so many Harvesters.
        if self.tunneler_unlocked {
            let t = &self.eco.tunneler;
            let want = ((self.harvesters_alive() as f64 / t.per_harvesters) as u32).clamp(1, t.max_count);
            if (self.tunnelers.len() as u32) < want && self.energy - t.energy_cost > reserve && self.mass >= t.mass_cost {
                let (e, m) = (t.energy_cost, t.mass_cost);
                self.spend_energy(Use::Units, e);
                self.mass -= m;
                self.spent_mass += m;
                self.tunnelers.push(Bore { x: 0.0, y: 0.0, hx: 0.0, hy: 0.0, aim: (0.0, 0.0), length: 0.0, progress_s: 0.0, active: false, resume_at: self.tick, prev: (0.0, 0.0), moved_at: self.tick });
            }
        }
        // Scouts, to keep the ratio.
        let harvesters = self.harvesters_alive();
        if self.scout_unlocked && (self.scouts as f64) < harvesters as f64 / self.eco.scout.per_harvesters {
            if self.energy - self.eco.scout.energy_cost > reserve && self.mass >= self.eco.scout.mass_cost {
                self.spend_energy(Use::Units, self.eco.scout.energy_cost);
                self.mass -= self.eco.scout.mass_cost;
                self.spent_mass += self.eco.scout.mass_cost;
                self.scouts += 1;
                if self.scouts == 1 {
                    self.update_sense();
                }
            }
        }
        // Cutters: only as many as the flocks have work for (no more than
        // their room, less those already resting in the pool), as fast as
        // the stockpile and energy allow. The swarm has no cap.
        let mut alive = self.harvesters_alive();
        let resting = self.parked.len() as u64;
        if factory {
            use crate::production::{Order, Unit};
            let on_order = (self.prod.queued(Unit::Cutter) + self.prod.building(Unit::Cutter)) as u64;
            let want = self.last_room.saturating_sub(resting + on_order);
            let room = (self.eco.production.cutter_orders_per_bay as usize * self.prod.bays_of(Unit::Cutter)).saturating_sub(self.prod.queued(Unit::Cutter)) as u64;
            for _ in 0..want.min(room) {
                self.prod.orders.push_back(Order::Cutter);
                self.last_room -= 1;
            }
            // The guaranteed minimum, as below.
            if self.tick >= self.next_free_build && (want > 0 || alive < 10) {
                self.spawn_harvester();
                self.next_free_build = self.tick + self.ticks(self.eco.seed_swarm.free_build_every_s);
            }
            // Specialists, from the Universal Drone Replicator's bays.
            self.order_specialists();
            return;
        }
        // (Less the cutters standing with loads at drop-off points: until haulers take them, more
        // cutters would only stand there too. Uncounted, a swarm short of haulers built cutters by
        // the ten thousand to wait; the economy sweep, 23 Dec: 41,000 built, 66% of their time
        // waiting, with haulers held to 8.)
        let waiting = if self.slots_on() { self.slots_waiting() } else { 0 };
        let mut want = self.last_room.saturating_sub(resting + waiting);
        // (The director's orders: cutters for only a share of the room, and no more than so many.)
        let fl = &self.eco.fleet;
        if fl.room_share < 1.0 {
            want = (want as f64 * fl.room_share.max(0.0)).floor() as u64;
        }
        if fl.max_cutters > 0 {
            want = want.min(fl.max_cutters.saturating_sub(alive));
        }
        // (Saving for a hauler called for: no cutters till it is paid, but for the free one below.)
        if self.hauler_owed && self.haulers.iter().any(|h| h.alive) {
            want = 0;
        }
        while want > 0 {
            let cost = self.eco.harvester.energy_cost * self.perk_energy / self.up("fabrication") * crate::noise::powi(self.eco.harvester.energy_cost_growth, alive.min(i32::MAX as u64) as i32);
            if !self.pay_cutter(cost) {
                break;
            }
            self.spawn_harvester();
            alive += 1;
            want -= 1;
            self.last_room -= 1;
            self.cutters_built_for_room += 1;
        }
        let _ = reserve;
        // The guaranteed minimum: a free Harvester every so often, while
        // there is work for one (or almost no swarm left).
        if self.tick >= self.next_free_build && (want > 0 || alive < 10) {
            self.spawn_harvester();
            self.next_free_build = self.tick + self.ticks(self.eco.seed_swarm.free_build_every_s);
        }
    }

    /// One second of production: the fabricator makes parts, the factory's
    /// bays finish units and start on the next orders.
    fn production_work(&mut self) {
        let dt = self.ticks(1.0) as f64 * self.eco.tick_s;
        // The fuser tops up what nothing else can make (uranium), from
        // energy above the reserve.
        let available = self.energy - self.energy_floor();
        let e = self.fuser.work(&self.eco.fuser, &self.world.planet.mats.elements, &mut self.stock, dt, available);
        self.spend_energy(Use::Fuser, e);
        if self.instant_build {
            self.build_now();
            return;
        }
        self.fabricate(dt);
        // Orders for flocks gone since are dropped.
        let flock = &self.flock;
        self.prod.orders.retain(|o| match o {
            crate::production::Order::Hauler(s) => !flock.get(*s).is_some_and(|f| f.dead),
            _ => true,
        });
        // Each bay works through the second: a quick unit done, it starts
        // the next, as long as there are orders and parts. A build draws its
        // energy over its build time, as in Total Annihilation (Benjamin, 15
        // Dec; the accuracy critic: so a stall saves energy): each bay asks
        // for its job's rate and works only the share of the time the
        // reserve pays for. (Hauler bays draw first: cutters are no use
        // without a hauler to fill.)
        let mut bays: Vec<usize> = (0..self.prod.bays.len()).collect();
        bays.sort_by_key(|&b| self.prod.bays[b].unit != crate::production::Unit::Hauler);
        for b in bays {
            let build_s = self.prod.bays[b].build_s.max(1e-6);
            let mut left = dt;
            for _ in 0..100_000 {
                if left <= 1e-12 {
                    break;
                }
                if self.prod.bays[b].job.is_none() && !self.start_unit(b) {
                    break;
                }
                let Some(mut j) = self.prod.bays[b].job else { break };
                let unit = j.order.unit();
                let rate = self.unit_energy(unit) / build_s;
                let want = j.left_s.min(left);
                let ask = rate * want;
                let avail = (self.energy - self.energy_keep()).max(0.0);
                let work = if ask > 0.0 { want * (avail / ask).min(1.0) } else { want };
                let paid = rate * work;
                self.energy -= paid;
                self.grid.draw(crate::energy::use_for_unit(unit), ask, paid);
                if work < j.left_s - 1e-12 {
                    j.left_s -= work;
                    self.prod.bays[b].job = Some(j);
                    break;
                }
                left -= work;
                self.prod.bays[b].job = None;
                self.finish_unit(j.order);
            }
        }
    }

    /// The fabricator: parts from refined elements, one kind at a time.
    /// First the parts the next hauler waiting still lacks (if a hauler bay
    /// is free for it), then the next cutter's (the same), then those for
    /// every order waiting and the stock kept ahead. That decides which kind
    /// it makes; once on a kind it makes a whole run of it (all that every
    /// order waiting and the stock ahead lack) before switching, since
    /// every switch costs time; then it takes the kind furthest short (by
    /// mass) in the most urgent need.
    fn fabricate(&mut self, dt: f64) {
        // Through the whole second: a run finished, it switches and goes on.
        // (It draws energy as it works, `fab_e_per_kg` for every kg it could
        // make: Benjamin, 15 Dec, parts creation is a consumer. What the
        // reserve can't cover is demand unmet, debt, and it works only that
        // share of the time.)
        let ask = self.eco.production.fab_kg_per_s * dt * self.eco.energy.fab_e_per_kg;
        let share = if ask > 0.0 && !self.prod.fab.idle && !self.prod.fab.stalled { ((self.energy - self.energy_keep()).max(0.0) / ask).min(1.0) } else { 1.0 };
        let mut budget = dt * share;
        let mut worked = 0.0;
        for _ in 0..64 {
            if budget <= 1e-9 {
                break;
            }
            let used = self.fab_step(budget);
            if used <= 0.0 || self.prod.fab.idle || self.prod.fab.stalled {
                break;
            }
            worked += used;
            budget -= used;
        }
        if ask > 0.0 && worked > 0.0 || share < 1.0 {
            let paid = ask * worked / dt;
            self.energy -= paid;
            self.grid.draw(Use::Parts, if share < 1.0 { ask } else { paid }, paid);
        }
    }

    /// One stretch of the fabricator's work, up to `budget` seconds: a
    /// switch, or making parts until the run is done or the time is up.
    /// Returns the seconds it used.
    fn fab_step(&mut self, budget: f64) -> f64 {
        use crate::production::Unit;
        let r = &self.eco.recipe;
        let n = r.part.len();
        if n == 0 {
            return 0.0;
        }
        let (hc, uc) = (r.counts(&r.harvester), r.counts(&r.hauler));
        let (qc, qh) = (self.prod.queued(Unit::Cutter) as u64, self.prod.queued(Unit::Hauler) as u64);
        let have = &self.parts.n;
        let free = |u: Unit| (self.prod.building(u) < self.prod.bays_of(u)) as u64;
        // The specialists' parts: for one waiting per free bay, and for all waiting.
        let (mut sp_free, mut sp_all) = (vec![0u64; n], vec![0u64; n]);
        for u in Unit::SPECIALISTS {
            let q = self.prod.queued(u) as u64;
            if q == 0 {
                continue;
            }
            let c = r.counts(&self.recipe_now(u));
            for i in 0..n {
                sp_free[i] += q.min(free(u)) * c[i];
                sp_all[i] += q * c[i];
            }
        }
        let tier = |c: u64, h: u64, s: &Vec<u64>| -> Vec<u64> { (0..n).map(|i| (c * hc[i] + h * uc[i] + s[i]).saturating_sub(have[i])).collect() };
        let none = vec![0u64; n];
        let (nh, nc) = (qh.min(free(Unit::Hauler)), qc.min(free(Unit::Cutter)));
        let tiers = [tier(0, nh, &none), tier(nc, nh, &none), tier(nc, nh, &sp_free), tier(r.ahead.harvester as u64 + qc, r.ahead.hauler as u64 + qh, &sp_all)];
        let short = tiers[3].clone();
        let kg: Vec<f64> = r.part.iter().map(|p| p.kg()).collect();
        let fab = &self.prod.fab;
        if fab.part.is_none_or(|p| short[p] == 0) {
            // The most urgent need the stockpile can make (a part it can't,
            // such as a sapper's charge with no uranium left, waits).
            let els = &self.world.planet.mats.elements;
            let makeable = |i: usize| self.stock.plan_refined(els, &r.part[i].make.iter().map(|c| (c, c.kg)).collect::<Vec<_>>()).is_some();
            let mut wanted = false;
            let mut best = None;
            for t in &tiers {
                if !t.iter().any(|&k| k > 0) {
                    continue;
                }
                wanted = true;
                best = (0..n).filter(|&i| t[i] > 0 && makeable(i)).max_by(|&a, &b| (t[a] as f64 * kg[a]).total_cmp(&(t[b] as f64 * kg[b])).then(b.cmp(&a)));
                if best.is_some() {
                    break;
                }
            }
            let spec = &self.eco.production;
            let fab = &mut self.prod.fab;
            match best {
                None => {
                    fab.part = None;
                    fab.progress_kg = 0.0;
                    fab.stalled = wanted;
                    fab.idle = !wanted;
                    return 0.0;
                }
                Some(p) => {
                    if fab.part.is_some() {
                        fab.switch_left_s = spec.fab_switch_s;
                    }
                    fab.part = Some(p);
                    fab.progress_kg = 0.0;
                }
            }
        }
        let spec = &self.eco.production;
        let fab = &mut self.prod.fab;
        fab.idle = false;
        if fab.switch_left_s > 0.0 {
            let used = fab.switch_left_s.min(budget);
            fab.switch_left_s -= used;
            return used;
        }
        let Some(p) = fab.part else { return 0.0 };
        let rate = spec.fab_kg_per_s.max(1e-9);
        let work = fab.progress_kg + rate * budget;
        let mut k = ((work / kg[p]).floor() as u64).min(short[p]);
        if k == 0 {
            // A big part, not done this stretch.
            fab.progress_kg = work;
            return budget;
        }
        loop {
            let comps: Vec<(&crate::recipes::Component, f64)> = r.part[p].make.iter().map(|c| (c, c.kg * k as f64)).collect();
            if let Some(take) = self.stock.plan_refined(&self.world.planet.mats.elements, &comps) {
                self.stock_spent += self.stock.take(&take);
                self.parts.n[p] += k;
                self.parts.made[p] += k;
                fab.stalled = false;
                let left = work - k as f64 * kg[p];
                if k == short[p] {
                    // The run is done: the time left goes on.
                    fab.progress_kg = 0.0;
                    return (budget - left / rate).clamp(1e-6, budget);
                }
                // (Work isn't banked beyond the part in hand.)
                fab.progress_kg = left.min(kg[p]);
                return budget;
            }
            if k == 1 {
                // It can't be made now: next time, another part.
                fab.stalled = true;
                fab.part = None;
                fab.progress_kg = 0.0;
                return budget;
            }
            k /= 2;
        }
    }

    /// Every order built now, in turn, while the stockpile and energy last:
    /// the elements its parts are made of taken straight from the stockpile
    /// (refined first, then raw, as if refined on the spot), its energy
    /// paid, and the unit out at once (see `instant_build`). An order that
    /// can't be paid for waits; the rest go on.
    fn build_now(&mut self) {
        use crate::production::Unit;
        let mut k = 0;
        while k < self.prod.orders.len() {
            let order = self.prod.orders[k];
            let unit = order.unit();
            let energy = self.unit_energy(unit);
            // (A hauler waiting goes first: cutters are no use without one.)
            let held = if unit != Unit::Hauler && self.prod.orders.iter().any(|o| o.unit() == Unit::Hauler) { self.eco.hauler.energy_cost } else { 0.0 };
            if self.energy - energy - held <= self.energy_floor() {
                k += 1;
                continue;
            }
            let r = &self.eco.recipe;
            let counts = r.counts(&self.recipe_now(unit));
            let need: Vec<(&crate::recipes::Component, f64)> = (0..r.part.len()).filter(|&i| counts[i] > 0).flat_map(|i| { let n = counts[i] as f64; r.part[i].make.iter().map(move |c| (c, c.kg * n)) }).collect();
            let Some(take) = self.stock.plan(&self.world.planet.mats.elements, &need) else {
                k += 1;
                continue;
            };
            if unit == Unit::Sapper && !self.cast_charge() {
                k += 1;
                continue;
            }
            self.stock_spent += self.stock.take(&take);
            self.spend_energy(crate::energy::use_for_unit(unit), energy);
            self.prod.orders.remove(k);
            self.finish_unit(order);
        }
    }

    /// The energy to build one `unit`.
    fn unit_energy(&self, unit: crate::production::Unit) -> f64 {
        use crate::production::Unit;
        let us = &self.eco.units;
        match unit {
            Unit::Cutter => self.eco.harvester.energy_cost * self.perk_energy / self.up("fabrication") * crate::noise::powi(self.eco.harvester.energy_cost_growth, self.harvesters_alive().min(i32::MAX as u64) as i32),
            Unit::Hauler => self.eco.hauler.energy_cost,
            Unit::Sapper => us.sapper.energy_cost,
            Unit::Tunneler => us.tunneler.energy_cost,
            Unit::HeatSink => us.heatsink.energy_cost,
            Unit::Forester => us.forester.energy_cost,
            Unit::Abductor => us.abductor.energy_cost,
        }
    }

    /// Bay b starts on the first order for its kind of unit, if its parts
    /// are in stock and there is the energy to build it. Returns whether it did.
    fn start_unit(&mut self, b: usize) -> bool {
        use crate::production::{Job, Unit};
        let unit = self.prod.bays[b].unit;
        let Some(k) = self.prod.orders.iter().position(|o| o.unit() == unit) else { return false };
        let energy = self.unit_energy(unit);
        // (Specialists wait while a hauler waits on a free bay: a flock
        // without one can't work at all.)
        let swarm_waiting = !matches!(unit, Unit::Cutter | Unit::Hauler) && self.prod.queued(Unit::Hauler) > 0 && self.prod.building(Unit::Hauler) < self.prod.bays_of(Unit::Hauler);
        if swarm_waiting {
            return false;
        }
        // (Its energy is drawn over its build time, in the bay loop.)
        let _ = energy;
        let rec = self.recipe_now(unit);
        if !self.parts.can_claim(&self.eco.recipe, &rec) {
            return false;
        }
        // A sapper's charge: conventional ones are cast now, from the stockpile.
        if unit == Unit::Sapper && !self.cast_charge() {
            return false;
        }
        self.parts.claim(&self.eco.recipe, &rec);
        let order = self.prod.orders.remove(k).expect("found above");
        self.prod.bays[b].job = Some(Job { order, left_s: self.prod.bays[b].build_s });
        true
    }

    /// A unit leaves the factory: a cutter drops to the flock that needs
    /// one most, a hauler goes to the flock it was built for (or, if that
    /// flock is gone, the one with the most cutters waiting).
    fn finish_unit(&mut self, order: crate::production::Order) {
        use crate::production::Order;
        match order {
            Order::Cutter => {
                self.spawn_harvester();
                self.cutters_built_for_room += 1;
                self.prod.built[0] += 1;
            }
            Order::Hauler(site) => {
                let live = |i: usize| self.flock.get(i).is_some_and(|f| !f.dead) && self.hubs[i].kind == HubKind::Seed;
                let to = if live(site) { Some(site) } else { (0..self.hubs.len()).filter(|&i| live(i)).max_by_key(|&i| (self.site_wait[i].len(), std::cmp::Reverse(i))) };
                if let Some(s) = to {
                    self.launch_hauler(s);
                    self.director_log_push(format!("flock {s}: a hauler leaves the factory"));
                }
                self.haulers_built += 1;
                self.prod.built[1] += 1;
            }
            Order::Special(u) => {
                self.launch_special(u);
                self.prod.built[u.index()] += 1;
            }
        }
    }

    /// What production is doing, for the F1 panel.
    pub fn production_lines(&self) -> Vec<String> {
        use crate::production::{Order, Unit};
        if !self.factory() {
            return vec!["no factory: units are built at once".into()];
        }
        if self.instant_build {
            let b = &self.prod.built;
            return vec![
                "no fabricator or bays yet: each unit is built the moment it is ordered, from the stockpile (refined or raw) and energy".into(),
                format!("built   {} cutters, {} haulers · waiting on stock or energy: {}", b[0], b[1], self.prod.orders.len()),
            ];
        }
        let mut v = Vec::new();
        let r = &self.eco.recipe;
        let f = &self.prod.fab;
        v.push(match f.part {
            _ if f.idle => "fabricator idle: every part wanted is in stock".into(),
            None if f.stalled => "fabricator waiting: nothing wanted can be made from the stockpile".into(),
            None => "fabricator idle".into(),
            Some(p) if f.switch_left_s > 0.0 => format!("fabricator switching to {} ({:.0} s)", r.part[p].name.to_lowercase(), f.switch_left_s),
            Some(p) if f.stalled => format!("fabricator stalled on {}: the stockpile can't make it", r.part[p].name.to_lowercase()),
            Some(p) => format!("fabricator making {} ({} in stock)", r.part[p].name.to_lowercase(), self.parts.n[p]),
        });
        for u in Unit::ALL {
            if self.prod.bays_of(u) > 0 {
                v.push(format!("{} bays  {} of {} busy · {} waiting", u.name(), self.prod.building(u), self.prod.bays_of(u), self.prod.queued(u)));
            }
        }
        for (i, b) in self.prod.bays.iter().enumerate() {
            if let Some(j) = b.job {
                let what = match j.order {
                    Order::Cutter => "a cutter".to_string(),
                    Order::Hauler(s) => format!("a hauler for flock {s}"),
                    Order::Special(u) => format!("a {}", u.name()),
                };
                v.push(format!("  bay {}: {what}, {:.0} s left", i + 1, j.left_s.max(0.0)));
            }
        }
        v.push(format!("built   {} cutters, {} haulers", self.prod.built[0], self.prod.built[1]));
        v.extend(self.specialist_lines());
        if let Some(l) = &self.life {
            v.extend(l.lines());
        }
        v
    }

    /// One second of packet work. Packets mine whole 64 m blocks at the frontier
    /// at the rate measured from individual drones, so where the camera isn't
    /// looking the swarm still digs at the same pace on average.
    fn packet_work(&mut self) {
        let individuals = self.individuals().max(1) as f64;
        // Calibrate from the last stretch of individual deliveries.
        let measured = self.window_delivered / individuals;
        self.window_delivered = 0.0;
        self.rate_per_drone = if self.rate_per_drone == 0.0 { measured } else { self.rate_per_drone * 0.98 + measured * 0.02 };
        if self.packet == 0 || self.brownout() {
            return;
        }
        self.packet_budget += self.packet as f64 * self.rate_per_drone;
        // Wear: packet drones retire at the same average rate as individuals.
        self.packet_deaths += self.packet as f64 / (self.eco.harvester.life_s * self.up("drone lifespan"));
        while self.packet_deaths >= 1.0 && self.packet > 0 {
            self.packet_deaths -= 1.0;
            self.packet -= 1;
            self.deaths += 1;
            self.mass += self.eco.harvester.mass_cost;
            self.recovered_mass += self.eco.harvester.mass_cost;
        }
        let mut guard = 0;
        while self.packet_budget > 0.0 && guard < 64 {
            guard += 1;
            // Each block is cut from the next landing point on the surface in
            // turn, so the digging spreads around the body. Packets never work
            // from a shaft: a whole block cut deep inside would leave a square
            // cavern.
            for _ in 0..self.hubs.len() {
                self.packet_hub = (self.packet_hub + 1) % self.hubs.len();
                if self.hubs[self.packet_hub].kind != HubKind::Shaft {
                    break;
                }
            }
            let origin = (self.hubs[self.packet_hub].x, self.hubs[self.packet_hub].y);
            let Some(cell) = self.pick_target(origin.0, origin.1, self.eco.harvester.search_m, true, true, true, None) else {
                self.packet_last = None;
                break;
            };
            if let Some(n) = self.reserved.get_mut(&cell) {
                *n -= 1;
                if *n == 0 {
                    self.reserved.remove(&cell);
                }
            }
            self.packet_last = Some(cell);
            let leaf = self.world.node_at(0, cell.0, cell.1).unwrap();
            let paid = self.world.mine_node(leaf);
            let (mut kg, mut credited) = (0.0, 0.0);
            for (m, k) in paid.iter().enumerate() {
                if *k > 0.0 {
                    self.stock.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(m as crate::materials::MatId).composition, *k);
                }
                kg += k;
                credited += k * self.world.planet.mats.get(m as crate::materials::MatId).multiplier;
            }
            self.packet_budget -= kg;
            self.packet_leaves += 1;
            self.window_mined += kg;
            self.mass += credited;
            self.delivered_credited += credited;
            let e = kg / 1000.0 * self.eco.seed_swarm.processing_energy_per_tonne * self.up("processing yield");
            let _ = e; // (Processing makes no energy since the Accumulator: Benjamin, 15 Dec, "the swarm only consumes energy".)
            // The block's cells are gone from the frontier; its surroundings
            // become diggable.
            let (x0, x1, y0, y1) = self.world.tree.bounds(leaf);
            for y in y0..y1 {
                for x in x0..x1 {
                    if self.remove_face((x, y)).is_some() {
                        self.reserved.remove(&(x, y));
                        // A part-cut cell inside the block: its earlier loads were
                        // already paid, so the block payout slightly overpays them.
                        self.progress.remove(&(x, y));
                    }
                    self.cell_mined((x, y));
                }
            }
            for x in x0 - 1..=x1 {
                for y in [y0 - 1, y1] {
                    if self.world.material(x, y) != VACUUM {
                        self.add_frontier((x, y));
                    }
                }
            }
            for y in y0..y1 {
                for x in [x0 - 1, x1] {
                    if self.world.material(x, y) != VACUUM {
                        self.add_frontier((x, y));
                    }
                }
            }
        }
    }

    /// Energy made by `src` (into the reserve, booked on the grid).
    pub(crate) fn make_energy(&mut self, src: Source, e: f64) {
        self.energy += e;
        self.grid.make(src, e);
    }

    /// Energy spent on `u` (out of the reserve, booked on the grid).
    pub(crate) fn spend_energy(&mut self, u: Use, e: f64) {
        self.energy -= e;
        self.grid.spend(u, e);
    }

    /// The reserve kept back from lump purchases: five seconds of upkeep,
    /// but never more than half the reserve's size, so a big swarm's upkeep
    /// can't lock buying out for good (the accuracy critic, 15 Dec).
    pub(crate) fn energy_floor(&self) -> f64 {
        (5.0 * self.upkeep()).min(0.5 * self.grid.cap)
    }

    /// What builders leave in the reserve: a second of upkeep, and never
    /// all of it (a reserve at 0 is a brownout, which halts working cutters:
    /// builders drawing it to 0 with nothing owed must not).
    fn energy_keep(&self) -> f64 {
        self.upkeep() + 1.0
    }

    fn upkeep(&self) -> f64 {
        // (Far cutters power themselves too: see units/far.rs.)
        // (Cutters out working power themselves from their cargo; the packet,
        // simulated as a whole, is paid for here.)
        self.packet as f64 * self.eco.harvester.upkeep
            + self.scouts as f64 * self.eco.scout.upkeep
            + self.hubs.iter().filter(|h| h.kind == HubKind::Refiner).count() as f64 * self.eco.refiner.upkeep
            + self.tunnelers.iter().filter(|b| b.active).count() as f64 * self.eco.tunneler.upkeep
            + self.units.bores.iter().filter(|b| b.active).count() as f64 * self.eco.units.tunneler.upkeep
            + self.units.openers.iter().filter(|o| o.state == OpenState::Bore).count() as f64 * self.eco.units.tunneler.upkeep
            + if self.eco.hauler.upkeep > 0.0 { self.haulers.iter().filter(|h| h.alive).count() as f64 * self.eco.hauler.upkeep * self.rmult("hauler.upkeep") } else { 0.0 }
    }

    /// The scripted idle player: at each check-in, buy the cheapest affordable
    /// thing, up to a few purchases.
    fn bot_buy(&mut self) {
        for _ in 0..self.eco.player.buys_per_check_in {
            let mut options: Vec<(f64, usize)> = Vec::new();
            for (i, u) in self.eco.upgrade.iter().enumerate() {
                // (An upgrade raising a lever already at its most is not for
                // sale: the game-flow critic, 15 Dec, found the buyer paying
                // for levels no refit could fit.)
                if let Some((unit, key)) = u.lever.as_deref().and_then(|l| l.split_once('.')) {
                    let known = self.eco.lever(unit, key).is_some();
                    if known && self.levels[i] >= self.eco.lever_max(unit, key) as u32 {
                        continue;
                    }
                }
                if u.max_level.is_some_and(|m| self.levels[i] >= m) {
                    continue;
                }
                if u.after.as_deref().is_some_and(|a| self.level_of(a) == 0) {
                    continue;
                }
                options.push((u.base_cost * crate::noise::powi(u.cost_growth, self.levels[i] as i32), i));
            }
            if LEGACY_UNITS && !self.scout_unlocked {
                options.push((self.eco.scout.unlock_cost, 1000));
            }
            if LEGACY_UNITS && !self.refiner_unlocked {
                options.push((self.eco.refiner.unlock_cost, 1001));
            }
            if LEGACY_UNITS && !self.tunneler_unlocked {
                options.push((self.eco.tunneler.unlock_cost, 1002));
            }
            options.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let Some(&(cost, which)) = options.first() else { return };
            if self.mass < cost {
                return;
            }
            self.mass -= cost;
            self.spent_mass += cost;
            let name = match which {
                1000 => {
                    self.scout_unlocked = true;
                    "unlock Scouts".to_string()
                }
                1001 => {
                    self.refiner_unlocked = true;
                    "unlock Refiners".to_string()
                }
                1002 => {
                    self.tunneler_unlocked = true;
                    "unlock Tunnelers".to_string()
                }
                i => {
                    self.levels[i] += 1;
                    format!("{} level {}", self.eco.upgrade[i].name, self.levels[i])
                }
            };
            self.purchases.push((self.time(), name));
            self.up_cached_cargo = self.up("cargo pods") * self.perk_cargo;
            self.update_hauler_tiers();
            self.update_sense();
        }
    }

    // ---- The tick ----

    /// Drop dead drones from the list, once they far outnumber the living
    /// (a world that melts drones fast keeps hundreds of thousands): every
    /// living drone gets a new, lower number, in the same order, and every
    /// list that names drones is renumbered. Their pending events are kept
    /// (a dead drone's are dropped). Numbers seed small timing offsets, so
    /// the run differs from one never cleared, but it is still the same on
    /// every machine and thread count.
    fn compact_drones(&mut self) {
        let dead = self.drones.len() - self.alive_count as usize;
        if dead < self.compact_min || dead < self.alive_count as usize {
            return;
        }
        // (Not while a blast goes off: its air blast keeps the cutters it
        // will reach by their numbers. The next pass compacts instead.)
        if !self.blast_jobs.is_empty() {
            return;
        }
        let mut map: Vec<u32> = vec![u32::MAX; self.drones.len()];
        let mut kept = Vec::with_capacity(self.alive_count as usize);
        for (i, d) in std::mem::take(&mut self.drones).into_iter().enumerate() {
            if d.alive {
                map[i] = kept.len() as u32;
                kept.push(d);
            }
        }
        self.drones = kept;
        let re = |id: u32| -> Option<u32> { map.get(id as usize).copied().filter(|&n| n != u32::MAX) };
        let pending = self.events.drain_all();
        for (t, id) in pending {
            if let Some(n) = re(id) {
                self.events.push(Reverse((t, n)));
            }
        }
        self.parked = self.parked.iter().filter_map(|&id| re(id)).collect();
        for w in self.site_wait.iter_mut() {
            *w = w.iter().filter_map(|&id| re(id)).collect();
        }
        for v in self.working.values_mut() {
            *v = v.iter().filter_map(|&id| re(id)).collect();
        }
        self.working.retain(|_, v| !v.is_empty());
        // Everyone's number changed: the screen gets every drone afresh.
        self.legs_all_changed();
        self.inbound_stale = true;
        self.compactions += 1;
    }

    pub fn consumed_share(&self) -> f64 {
        let initial: f64 = self.world.ledger.initial.iter().sum();
        self.world.ledger.mined_kg() / initial
    }

    /// The cutters' levers in force: the run's (`eco.cutter_levers`) times
    /// the live ones (data/tune.toml `cutter_*`).
    pub fn cutter_levers(&self) -> crate::economy::CutterLevers {
        let mut l = self.eco.cutter_levers.live(|k, d| self.world.tune.get(k, d));
        // (Times the run tree's: units/research.rs.)
        if !self.research.mult.is_empty() {
            l.speed *= self.rmult("cutter.speed");
            l.cut_speed *= self.rmult("cutter.cut_speed");
            l.cargo *= self.rmult("cutter.cargo");
            l.health *= self.rmult("cutter.health");
            l.lifespan *= self.rmult("cutter.lifespan");
            l.reach *= self.rmult("cutter.reach");
            l.thrift *= self.rmult("cutter.thrift");
            l.cost *= self.rmult("cutter.cost");
        }
        l
    }

    /// One energy ship segment's store at the lightest cell (E), with the run tree's factor.
    pub fn seg_e(&self) -> f64 {
        self.eco.energy.seg_e * self.rmult("energy.seg_e")
    }

    /// Sets the run's levers (an upgrade bought, a run's start): in force
    /// from the next step.
    pub fn set_cutter_levers(&mut self, l: crate::economy::CutterLevers) {
        self.eco.cutter_levers = l;
    }

    /// Puts the levers in force into this simulation's own copy of the
    /// cutter (`eco.harvester`), from the cutter as loaded, whenever they
    /// change: every place that reads the cutter's numbers, for flown
    /// cutters, slots and the far field alike, then has them.
    fn apply_cutter_levers(&mut self) {
        let l = self.cutter_levers();
        if l == self.cutter_applied {
            return;
        }
        l.apply(&self.cutter_base, &mut self.eco.harvester);
        // (The hubs' grid is in squares of the cutters' reach.)
        if l.reach != self.cutter_applied.reach {
            self.hubs_moved = true;
        }
        self.cutter_applied = l;
    }

    pub fn step(&mut self) {
        let t0 = clock();
        self.apply_cutter_levers();
        self.reindex();
        // Drone events due this tick, in (tick, id) order: those due as the
        // tick begins (their searches for work made side by side first, see
        // `prefetch_searches`), then any the first set for this same tick.
        let batch: Vec<u32> = std::iter::from_fn(|| self.events.pop_due(self.tick)).collect();
        self.prefetch_searches(&batch);
        for id in batch {
            self.counts[0] += 1;
            self.on_event(id);
            self.leg_changed(id);
        }
        self.prefetched.clear();
        while let Some(id) = self.events.pop_due(self.tick) {
            self.counts[0] += 1;
            self.on_event(id);
            self.leg_changed(id);
        }
        if self.slots_on() {
            self.slot_tick();
        }
        let t1 = clock();
        self.unit_prof[U_CUTTER] += t1 - t0;
        // Sunlight: every few seconds, wake the bare ground the Sun is on
        // that it could thaw or boil (it then warms in the sandbox).
        self.sandbox.time_s = self.time();
        if self.world.planet.spec.sun.is_some() && self.tick % self.ticks(5.0) == 0 {
            self.sun_wake();
        }
        // The sandbox: falling sand, heat and reactions.
        let q0 = clock();
        self.sandbox.pour_on = sapper::POUR_ON && self.pour.room(100_000);
        let changes = self.sandbox.step(&mut self.world);
        let q1 = clock();
        if !changes.is_empty() {
            self.apply_sandbox(changes);
        }
        // Sand and liquid falling straight down into open space pour (see
        // pour.rs), as rubble does.
        if !self.sandbox.to_pour.is_empty() {
            for (cells, dn) in std::mem::take(&mut self.sandbox.to_pour) {
                self.pour_lift_run(&cells, dn);
            }
        }
        let q2 = clock();
        self.throw_ejecta();
        let qb = clock();
        self.blast_tick();
        let q3 = clock();
        self.unit_prof[U_SAPPER] += q3 - qb;
        self.prof2[4] += q1 - q0;
        self.prof2[5] += q2 - q1;
        self.prof2[6] += q3 - q2;
        let t2 = clock();
        self.body_tick();
        let t3 = clock();
        self.prof[0] += t1 - t0;
        self.prof[1] += t2 - t1;
        self.prof[2] += t3 - t2;
        let dt = self.eco.tick_s;
        // (Complex material is simplified at a set rate that grows with time:
        // Benjamin, 15 Dec, "assume complex material is simplified at a
        // static rate, increasing over time"; no energy cost yet. The refiner
        // machines come later.)
        let hours = self.tick as f64 * self.eco.tick_s / 3600.0;
        let rate = self.eco.refiner.swarm_kg_per_s * (1.0 + self.eco.refiner.refine_growth_per_h * hours);
        self.stock.refine(rate * dt);
        // The grid (src/energy.rs): the mother swarm's trickle in, the
        // running costs out; what upkeep finds missing is debt (short), and
        // what is made over a full reserve is wasted. Each second the grid
        // publishes its rates, its delta and its stall.
        self.make_energy(Source::Mother, self.eco.seed_swarm.base_power * dt);
        // (Delivered mass digested into energy over about `digest_s`: income
        // as a flow, not a lump at each unloading; the game-flow critic.)
        let digested = self.grid.digesting * (dt / self.eco.energy.digest_s.max(dt)).min(1.0);
        self.grid.digesting -= digested;
        self.make_energy(Source::Processing, digested);
        let need = self.upkeep() * dt;
        let pay = need.min(self.energy.max(0.0));
        self.energy -= pay;
        self.grid.draw(Use::Upkeep, need, pay);
        if pay < need {
            self.energy = self.energy.max(0.0);
            self.brownout_ticks += 1;
            self.window_brownout += 1;
        }
        if self.free_drones.is_none() && self.energy > self.grid.cap {
            self.grid.waste(self.energy - self.grid.cap);
            self.energy = self.grid.cap;
        }
        // (What the reserve is made of: new energy packed as the best cell, spending skimming
        // the lightest; the cap the tanks' room at the best cell. src/cells.rs.)
        if self.free_drones.is_none() && self.eco.accumulator.enabled {
            // (Over the swarm's own store, with an arrival: the ships' tanks hold what is above it.)
            let (seg_e, mult, level) = (self.seg_e(), self.cell_mult(), self.cell_level());
            let cache = self.swarm_cache();
            let lost = self.store.settle(self.energy - cache, seg_e, mult, level);
            if lost > 0.0 {
                self.grid.waste(lost);
                self.energy -= lost;
            }
            self.grid.cap = cache + self.store.cap(seg_e, mult, level);
        }
        if self.tick % self.ticks(1.0) == 0 {
            self.grid.close_second(1.0);
        }
        if self.tick % self.ticks(self.eco.player.check_in_every_s) == 0 && self.tick > 0 {
            self.check_ins += 1;
            if self.free_drones.is_none() {
                self.all_hubs_wet();
                self.bot_buy();
                // (A purchase can change flight speed.)
                self.legs_all_changed();
            }
            // The player launches at the first check-in after it's allowed (with
            // `launch.at_core`, once the core is harvested: units/prize.rs).
            if self.ready_at.is_some() && self.launched_at.is_none() && self.free_drones.is_none() && !self.eco.launch.at_core {
                self.launched_at = Some(self.time());
                self.seed_mass = self.eco.launch.seed_mass_k * (self.delivered_credited / 1000.0).sqrt();
            }
        }
        // The rigs, each on its own tick of the second (units/rigs.rs: a phase wheel, not all on
        // the second's batch; the performance critic, 28 Dec).
        self.rigs_work();
        if self.tick % self.ticks(1.0) == 0 {
            if self.slots_on() {
                let q = clock();
                self.slot_second();
                self.unit_prof[U_CUTTER] += clock() - q;
            }
            let t4 = clock();
            self.packet_work();
            self.far_work();
            let qt = clock();
            self.prof3[0] += qt - t4;
            self.tunnel_work();
            let qs = clock();
            self.unit_prof[U_TUNNELER] += qs - qt;
            self.specialists_work();
            self.prof2[11] += clock() - qs;
            if let Some(l) = &mut self.life {
                // Drones still cutting in or round a square (cells reserved
                // for them within a square's width of it).
                let reserved = &self.reserved;
                let busy = |sx: i64, sy: i64| {
                    let s = crate::life::SQUARE;
                    if reserved.is_empty() {
                        return false;
                    }
                    ((sy - 1) * s..(sy + 2) * s).any(|y| ((sx - 1) * s..(sx + 2) * s).any(|x| reserved.contains_key(&(x, y))))
                };
                let q = clock();
                l.work(&mut self.world, &mut self.sandbox, self.tick, self.eco.tick_s, &busy);
                self.prof2[10] += clock() - q;
            }
            // Animals (part of the step's other work; timed on their own).
            let q = clock();
            self.fauna_work();
            self.fauna_prof += clock() - q;
            let qh = clock();
            self.hauler_work();
            let qh2 = clock();
            self.unit_prof[U_HAULER] += qh2 - qh;
            self.site_safety();
            let qh3 = clock();
            self.waiting_heat();
            let tf = clock();
            self.flow_work();
            let tf2 = clock();
            self.flow_s += tf2 - tf;
            if self.tick % self.ticks(POOL_EVERY_S) == 0 {
                self.allocate();
            }
            let ta = clock();
            self.prof3[1] += qh3 - qh2;
            self.prof3[2] += tf - qh3;
            self.prof3[3] += tf2 - tf;
            self.prof3[4] += ta - tf2;
            let t5 = clock();
            self.try_build();
            let t6 = clock();
            self.mother_work();
            self.land_falling();
            if self.tick % self.ticks(5.0) == 0 {
                self.flock_work();
            }
            if self.tick % self.ticks(60.0) == 0 {
                self.all_hubs_wet();
                self.inbound_tidy();
                self.compact_drones();
            }
            let t7 = clock();
            self.prof[3] += t7 - t4;
            self.prof[5] += t6 - t5;
            self.prof[6] += t5 - t4;
            self.prof[7] += t7 - t6;
            self.counts[5] = (self.drones.len() - self.alive_count as usize) as u64;
        }
        if self.tick % self.ticks(10.0) == 0 {
            let refiners = self.hubs.iter().filter(|h| h.kind == HubKind::Refiner).count() as u32;
            let window = self.ticks(10.0);
            self.samples.push(Sample {
                t: self.time(),
                harvesters: self.alive_count,
                packet: self.packet,
                scouts: self.scouts,
                refiners,
                on_trips: self.on_trip(),
                energy: self.energy,
                mass_available: self.mass,
                credited_total: self.delivered_credited,
                consumed: self.consumed_share(),
                mass_rate: self.window_mined / 10.0,
                avg_haul_m: self.avg_haul,
                hubs: self.hubs.len() as u32,
                brownout_share: self.window_brownout as f64 / window as f64,
            });
            self.window_mined = 0.0;
            self.window_brownout = 0;
        }
        if self.ready_at.is_none() && self.consumed_share() >= self.eco.launch.threshold {
            self.ready_at = Some(self.time());
        }
        self.far.busy_s += clock() - t0;
        self.tick += 1;
        self.record_tick();
    }

    /// Run until launch or the time limit (seconds of game time).
    pub fn run(&mut self, limit_s: f64) {
        let end = self.ticks(limit_s);
        while self.tick < end && self.launched_at.is_none() {
            self.step();
        }
    }

    /// The world's hash plus the swarm's state.
    /// Peel score: how evenly the body has been eaten from the outside in.
    /// A perfect peel leaves everything inside one circle (the smallest that could
    /// hold what's left); this is the share of what's left lying outside it.
    /// 0 = perfectly round peel; near 1 = eaten from one side. Samples every `step` m.
    pub fn peel_score(&self, step: i64) -> f64 {
        let rmax = self.world.planet.max_radius as i64;
        let (mut orig, mut left) = (Vec::new(), Vec::new());
        let mut y = -rmax;
        while y <= rmax {
            let mut x = -rmax;
            while x <= rmax {
                if self.world.planet.material(x, y) != VACUUM {
                    let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                    let r = (fx * fx + fy * fy).sqrt();
                    orig.push(r);
                    if self.world.material(x, y) != VACUUM {
                        left.push(r);
                    }
                }
                x += step;
            }
            y += step;
        }
        if left.is_empty() {
            return 0.0;
        }
        orig.sort_by(|a, b| a.total_cmp(b));
        let r_star = orig[left.len().min(orig.len() - 1)];
        left.iter().filter(|&&r| r > r_star).count() as f64 / left.len() as f64
    }

    /// The state hash in parts, for finding where two runs part (see
    /// src/replay.rs): the ground, the rock in the air, the units, the
    /// animals, the settling and loose ground, and the rest.
    pub fn state_parts(&self) -> [u64; 6] {
        let part = |f: &dyn Fn(&mut dyn FnMut(u64))| {
            let mut h = 0x9E37u64;
            f(&mut |v| h = hash(h, v as i64, 0, 0x5B));
            h
        };
        let settle = part(&|mix| {
            mix(self.loose.len() as u64);
            mix(self.settling.len() as u64);
            mix(self.settle_wait.len() as u64);
            mix(self.pour.len() as u64);
            mix(self.sandbox.awake() as u64);
        });
        [
            self.world.state_hash(),
            hash(self.bodies.hash(), self.bodies.stats.cells_landed as i64, 0, 0),
            part(&|mix| self.units_hash(|v| mix(v))),
            part(&|mix| self.fauna_hash(|v| mix(v))),
            settle,
            part(&|mix| {
                mix(self.tick);
                mix(self.energy.to_bits());
                mix(self.mass.to_bits());
                for d in &self.drones {
                    mix(d.alive as u64);
                    mix(d.life_left.to_bits());
                }
            }),
        ]
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = self.world.state_hash();
        let mut mix = |v: u64| h = hash(h, v as i64, 0, 0x5A);
        mix(self.tick);
        mix(self.energy.to_bits());
        for v in self.grid.hash_parts() {
            mix(v);
        }
        self.accumulators_hash(&mut mix);
        self.arrival_hash(&mut mix);
        self.research_hash(&mut mix);
        mix(self.furnace.burnt_kg.to_bits());
        mix(self.cargo_ships.len() as u64);
        mix(self.prize.as_ref().map_or(0, |p| p.left as u64));
        mix(self.exit.phase as u64 ^ self.exit.since << 3);
        mix(self.mass.to_bits());
        mix(self.harvesters_built);
        mix(self.packet);
        mix(self.packet_budget.to_bits());
        mix(self.deaths);
        mix(self.scouts as u64);
        mix(self.hubs.len() as u64);
        mix(self.tunnel_m);
        for h in &self.haulers {
            mix(h.load.to_bits());
            mix(h.t1);
            mix(h.tiers.iter().fold(0u64, |a, &t| a << 8 | t as u64));
            mix(h.refit.map_or(0, |r| r.end));
        }
        mix(self.starved);
        mix(self.bodies.hash());
        mix(self.bodies.stats.cells_landed);
        for b in &self.tunnelers {
            mix(b.x.to_bits());
            mix(b.y.to_bits());
        }
        self.units_hash(&mut mix);
        self.fauna_hash(&mut mix);
        for l in &self.levels {
            mix(*l as u64);
        }
        for d in &self.drones {
            mix(d.alive as u64);
            mix(d.life_left.to_bits());
        }
        h
    }

    /// Every cell the swarm could dig right now.
    /// How many dig-face cells of each material (for tools).
    pub fn frontier_mats(&self) -> std::collections::BTreeMap<MatId, usize> {
        let mut m = std::collections::BTreeMap::new();
        for f in self.frontier.values() {
            *m.entry(f.mat).or_insert(0) += 1;
        }
        m
    }

    pub fn frontier_len(&self) -> usize {
        self.frontier.len()
    }

    pub fn material(&self, x: i64, y: i64) -> MatId {
        self.world.material(x, y)
    }

    /// Where every individual drone is right now, for drawing: (x, y, state)
    /// with state 0 idle at its landing point, 1 flying out or cutting, 2
    /// flying home loaded. Positions are worked out from each leg's start and
    /// speed; nothing here changes the simulation.
    pub fn drone_points(&self, out: &mut Vec<f32>) {
        out.clear();
        let speed = self.eco.harvester.speed * self.up("flight speed") * self.perk_speed;
        let now = self.tick;
        for d in &self.drones {
            if !d.alive {
                continue;
            }
            let t = (now - d.leg_start.min(now)) as f64 * self.eco.tick_s;
            let lerp = |a: (f64, f64), b: (f64, f64)| {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let dist = (dx * dx + dy * dy).sqrt().max(1e-9);
                let k = (t * speed / dist).min(1.0);
                (a.0 + dx * k, a.1 + dy * k)
            };
            let (p, s) = match d.phase {
                Phase::Idle | Phase::Waiting => {
                    let h = &self.hubs[d.home.min(self.hubs.len() - 1)];
                    ((h.x, h.y), 0.0)
                }
                Phase::Outbound { cell, from, .. } => (lerp(from, (cell.0 as f64 + 0.5, cell.1 as f64 + 0.5)), 1.0),
                Phase::Inbound { hub, from } => (lerp(from, (self.hubs[hub].x, self.hubs[hub].y)), 2.0),
            };
            out.extend_from_slice(&[p.0 as f32, p.1 as f32, s]);
        }
    }

    /// Every individual drone's current flight leg, for a renderer that moves
    /// them smoothly between simulation steps: a drone is at `from` at time
    /// `t0` (game seconds) and flies toward `to` at `speed` m/s, stopping
    /// there. Nothing here changes the simulation.
    /// Where drone `id` is now, if it is alive (for the tests).
    pub fn drone_at(&self, id: u32) -> Option<(f64, f64)> {
        let d = self.drones.get(id as usize).filter(|d| d.alive)?;
        Some(self.leg_of(d, self.leg_speed()).at(self.time()))
    }

    pub fn drone_legs(&self, out: &mut Vec<Leg>) {
        out.clear();
        let speed = self.leg_speed();
        out.extend(self.drones.iter().filter(|d| d.alive).map(|d| self.leg_of(d, speed)));
    }

    fn leg_speed(&self) -> f64 {
        self.eco.harvester.speed * self.up("flight speed") * self.perk_speed
    }

    fn leg_of(&self, d: &Drone, speed: f64) -> Leg {
        if !d.alive {
            return Leg { from: (0.0, 0.0), to: (0.0, 0.0), t0: 0.0, speed: 0.0, state: Leg::GONE, cloud: 0, flock: Leg::NO_FLOCK };
        }
        let t0 = d.leg_start as f64 * self.eco.tick_s;
        let centre = |c: (i64, i64)| (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
        match d.phase {
            // Out of work (it searched and found none): resting in the
            // mother swarm, not drawn as one of a cloud round its hauler.
            Phase::Idle if d.fails >= 1 => {
                let h = &self.hubs[d.home.min(self.hubs.len() - 1)];
                Leg { from: (h.x, h.y), to: (h.x, h.y), t0, speed, state: Leg::RESTING, cloud: 0, flock: Leg::NO_FLOCK }
            }
            Phase::Idle | Phase::Waiting => {
                let p = self.dock_pos(d.home.min(self.hubs.len() - 1), d.dock as usize);
                Leg { from: p, to: p, t0, speed, state: 0, cloud: 0, flock: Leg::NO_FLOCK }
            }
            Phase::Outbound { cell, from, .. } => {
                // Setting off from its drop-off point it was timed by its way
                // round through open space (`go_cut`), drawn along that way:
                // a speed that makes the straight line take that long, so it
                // flies its way at flight speed and arrives when timed (it
                // was drawn arriving at the straight line's time, faster
                // along a longer way: Benjamin, 13 Dec, "cutters zipping
                // around at very fast speeds").
                let to = centre(cell);
                let straight = dist2(from, to).sqrt();
                let speed = if d.off_dock && straight > 1e-6 {
                    let way = self.field_for(d.home, from).and_then(|f| f.reach_m(cell)).map_or(straight, |w| w.max(straight));
                    speed * straight / way
                } else {
                    speed
                };
                Leg { from, to, t0, speed, state: 1, cloud: d.off_dock as u8, flock: d.home as u32 }
            }
            Phase::Inbound { hub, from } => {
                let to = self.dock_pos(hub, d.dock as usize);
                // Dropping from the mother swarm: as fast as it takes.
                let way = dist2(from, to).sqrt();
                let speed = if d.trip_start == d.leg_start && d.hold <= 0.0 {
                    speed.max(way / DROP_S)
                } else {
                    // Timed to arrive when it does (its way home round
                    // through open space is longer than the straight line).
                    // (No lower limit: a long way round drawn in the time it
                    // was timed, at flight speed along it; with one, a winding
                    // way home was drawn arriving early, too fast along it.)
                    let fly_s = d.due.saturating_sub(d.leg_start) as f64 * self.eco.tick_s;
                    if fly_s > 0.0 { (way / fly_s).min(speed) } else { speed }
                };
                Leg { from, to, t0, speed, state: 2, cloud: 2 | d.off_dock as u8, flock: hub as u32 }
            }
        }
    }

    fn leg_changed(&mut self, id: u32) {
        if let Some(t) = &mut self.leg_track {
            if !t.all {
                t.changed.push(id);
            }
        }
    }

    fn legs_all_changed(&mut self) {
        if let Some(t) = &mut self.leg_track {
            t.all = true;
            t.changed.clear();
        }
    }

    /// What changed since the last call, for a renderer keeping its own copy
    /// (switch it on with `leg_track = Some(LegTrack::default())`, which
    /// starts with everything to send). Every drone slot ever used has an
    /// index; a slot whose drone is gone holds a leg with state `Leg::GONE`.
    /// Either `Full(all legs)` or `Some(index, leg)` pairs, possibly repeated.
    pub fn take_leg_changes(&mut self) -> LegChanges {
        let Some(mut t) = self.leg_track.take() else { return LegChanges::Some(Vec::new()) };
        let speed = self.leg_speed();
        let out = if t.all {
            LegChanges::Full(self.drones.iter().map(|d| self.leg_of(d, speed)).collect())
        } else {
            t.changed.sort_unstable();
            t.changed.dedup();
            LegChanges::Some(t.changed.iter().map(|&i| (i, self.leg_of(&self.drones[i as usize], speed))).collect())
        };
        t.all = false;
        t.changed.clear();
        self.leg_track = Some(t);
        out
    }

    /// Where loose matter moves and rock is cut free (see sandbox::Attention):
    /// the game sets it to what's on screen. None, everywhere, is the default.
    /// (Profiling) loose cells (rubble, melt, debris) and cells still settling.
    pub fn loose_count(&self) -> (usize, usize) {
        (self.loose.len(), self.settling.len())
    }

    /// (Profiling) whether cell `c` is loose (rubble, melt, thrown rock).
    pub fn in_loose(&self, c: (i64, i64)) -> bool {
        self.loose.contains(&c)
    }

    /// (Profiling) whether loose cell `c` is queued to settle, waiting out
    /// of sight, or held for a fissure charge's slump.
    pub fn settle_state(&self, c: (i64, i64)) -> (bool, bool, bool) {
        (self.settling.contains(&c), self.settle_wait.contains(&c), self.fissure_held.contains(&c))
    }

    /// (Profiling) what the loose and cracked sets cost: the memory they
    /// hold (bytes), and the bytes they take in a save, raw and deflated on
    /// their own.
    pub fn cell_sets_cost(&self) -> (usize, usize, usize) {
        let mut o = crate::save::W::default();
        for set in [&self.fractured, &self.loose] {
            put_bits(&mut o, set);
        }
        let packed = crate::save::pack(b"CELL", 0, &o.0).len() - 16;
        (self.loose.held_bytes() + self.fractured.held_bytes(), o.0.len(), packed)
    }

    /// (Profiling) the sandbox's running totals and its queues (see
    /// `Sandbox::load`).
    pub fn sand_load(&self) -> (crate::sandbox::Stats, [usize; 5]) {
        (self.sandbox.stats.clone(), self.sandbox.load())
    }

    /// Where cutters work cell by cell, flight by flight (the game: about
    /// twice the screen; Some(None) when zoomed out too far to see one).
    pub fn set_focus(&mut self, f: crate::sandbox::Attention) {
        self.focus = f;
    }

    pub fn set_attention(&mut self, a: crate::sandbox::Attention) {
        self.sandbox.set_attention(a);
        self.bodies.set_attention(a);
        // Rubble that waited out of sight settles once it is in view.
        if !self.settle_wait.is_empty() && a != Some(None) {
            for c in self.settle_wait.take_seen(a) {
                self.settling.insert(c);
            }
        }
    }

    /// How big its main stores are (for tracking down memory): name, count.
    pub fn sizes(&self) -> Vec<(&'static str, usize)> {
        vec![
            ("drones", self.drones.len()),
            ("drones cap", self.drones.capacity()),
            ("haulers", self.haulers.len()),
            ("hubs", self.hubs.len()),
            ("fields", self.fields.iter().flatten().count()),
            ("frontier", self.frontier.len()),
            ("buckets", self.buckets.len()),
            ("reserved", self.reserved.len()),
            ("open tiles", self.open.tiles.len()),
            ("outside tiles", self.outside.tiles.len()),
            ("progress", self.progress.len()),
            ("world nodes", self.world.nodes.len()),
            ("legs changed", self.leg_track.as_ref().map_or(0, |t| t.changed.len())),
            ("track blocks", self.world.track.as_ref().map_or(0, |t| t.blocks.len())),
            ("track rects", self.world.track.as_ref().map_or(0, |t| t.rects.len())),
            ("sandbox dormant", self.sandbox.dormant()),
            ("parked", self.parked.len()),
            ("flock stats", self.flock.len()),
        ]
    }

    /// Cutters waiting at their flock for a hauler.
    /// Living drones by what they are doing: (idle at a hub with no work in
    /// hand, waiting to unload, flying out or cutting, flying home).
    pub fn phase_counts(&self) -> (usize, usize, usize, usize) {
        let mut c = (0, 0, 0, 0);
        for d in self.drones.iter().filter(|d| d.alive) {
            match d.phase {
                Phase::Idle => c.0 += 1,
                Phase::Waiting => c.1 += 1,
                Phase::Outbound { .. } => c.2 += 1,
                Phase::Inbound { .. } => c.3 += 1,
            }
        }
        c
    }

    /// (Debugging) the flocks with most cutters waiting: (flock, waiting,
    /// haulers there working / lifting / unloading / coming, its active load).
    pub fn waiting_report(&self, n: usize) -> Vec<(usize, usize, [u32; 4], u32)> {
        let mut v: Vec<(usize, usize, [u32; 4], u32)> = (0..self.hubs.len())
            .map(|h| {
                let mut st = [0u32; 4];
                for hl in self.haulers.iter().filter(|x| x.alive && x.site == h) {
                    st[match hl.state { HaulerState::Working => 0, HaulerState::Lifting => 1, HaulerState::Unloading => 2, HaulerState::Returning | HaulerState::Idle => 3 }] += 1;
                }
                (h, self.site_wait[h].len(), st, self.active(h))
            })
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(n);
        v
    }

    /// Drones out of work, resting in the mother swarm.
    pub fn resting_count(&self) -> usize {
        self.drones.iter().filter(|d| d.alive && d.phase == Phase::Idle && d.fails >= 1).count()
    }

    pub fn parked_count(&self) -> usize {
        self.parked.len()
    }

    pub fn waiting_count(&self) -> usize {
        self.site_wait.iter().map(|v| v.len()).sum()
    }

    /// How many drones call each hub home (same order as `hubs`).
    pub fn hub_loads(&self) -> &[u32] {
        &self.hub_load
    }

    /// Individual drones alive (the packet is counted separately).
    pub fn drone_count(&self) -> usize {
        self.alive_count as usize
    }

    /// Landing points and other hubs: (x, y, kind) with kind 0 landing point,
    /// 1 refiner, 2 shaft.
    pub fn hub_points(&self, out: &mut Vec<f32>) {
        out.clear();
        for h in &self.hubs {
            let k = match h.kind {
                HubKind::Refiner => 1.0,
                HubKind::Shaft => 2.0,
                _ => 0.0,
            };
            out.extend_from_slice(&[h.x as f32, h.y as f32, k]);
        }
    }
}

/// One drone's flight leg (see `Sim::drone_legs`). `state`: 0 idle at its
/// landing point, 1 flying out or cutting, 2 flying home loaded.
#[derive(Debug, Clone, Copy)]
pub struct Leg {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub t0: f64,
    pub speed: f64,
    pub state: u8,
    /// Drawn joining the cloud waiting at a drop-off point: 1, it sets off
    /// from its place in one; 2, it ends in one.
    pub cloud: u8,
    /// The flock whose flow field it flies along (its hub's index, the
    /// index into `Sim::fields`), or NO_FLOCK: straight.
    pub flock: u32,
}

/// Drones whose flight leg changed (see `Sim::take_leg_changes`).
#[derive(Debug)]
pub struct LegTrack {
    pub changed: Vec<u32>,
    pub all: bool,
}

impl Default for LegTrack {
    fn default() -> Self {
        LegTrack { changed: Vec::new(), all: true }
    }
}

pub enum LegChanges {
    Full(Vec<Leg>),
    Some(Vec<(u32, Leg)>),
}

impl Leg {
    /// No flock's field to fly along.
    pub const NO_FLOCK: u32 = u32::MAX;
    /// The state of a slot whose drone is gone.
    pub const GONE: u8 = 255;
    /// Out of work, resting in the mother swarm (not drawn).
    pub const RESTING: u8 = 3;

    /// Where the drone is at game time `t`.
    pub fn at(&self, t: f64) -> (f64, f64) {
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 1e-9 {
            return self.to;
        }
        let k = ((t - self.t0).max(0.0) * self.speed / dist).min(1.0);
        (self.from.0 + dx * k, self.from.1 + dy * k)
    }

    /// Where the drone is at game time `t` as it is drawn (and charts the
    /// fog): never straight through rock where there is a better way
    /// (Benjamin, 26 Nov: cutters were seen flying through the planet).
    /// - Flying out from its flock's drop-off point, home to one, or from
    ///   one cut to the next: through its flock's flow field (`fields`, by
    ///   flock; see `leg_way`).
    /// - Dropping from the mother swarm (it starts above `sky_r`, the
    ///   highest ground): up and round at the mother swarm's height, then
    ///   straight down onto the drop-off point, as a hauler flies, in the
    ///   time the straight drop would take.
    /// - Anything else (no field, or no way through it): straight.
    /// It arrives when the straight flight would (the simulation times
    /// each flight), faster along a longer way.
    pub fn drawn_at(&self, t: f64, fields: &[Option<std::sync::Arc<FlowField>>], sky_r: f64) -> (f64, f64) {
        self.drawn_at_plan(t, fields, sky_r, &self.plan(fields, sky_r))
    }

    /// What `drawn_at` works out once for the whole leg: which way it goes
    /// (through its flock's field, over the top, or straight) and the parts
    /// of that way that don't change as it flies (the ways into the field and
    /// their lengths; which fields its ends are in and the cruise). A
    /// renderer keeps one per drone, worked out when its leg changes, and
    /// places it each frame with `drawn_at_plan` (performance critic, 13 Dec:
    /// no global caches, no locks, a known cost a drone).
    pub fn plan(&self, fields: &[Option<std::sync::Arc<FlowField>>], sky_r: f64) -> LegPlan {
        if self.state != 1 && self.state != 2 {
            return LegPlan::Plain;
        }
        let straight = len2((self.to.0 - self.from.0, self.to.1 - self.from.1)).sqrt();
        if straight < 1e-9 || self.is_drop(sky_r) {
            return LegPlan::Plain;
        }
        let own = fields.get(self.flock as usize).and_then(|f| f.as_deref());
        // (Which ends are drop-off points, hanging in the air over the
        // field: only those may drop into it from above.)
        let docks = (self.state == 1 && self.cloud & 1 == 1, self.state == 2);
        if let Some(f) = own {
            if let Some((ea, eb, da, db, dj)) = leg_ends(f, self.from, self.to, docks) {
                return LegPlan::Way { field: f.id, ea, eb, da, db, dj };
            }
        }
        // An end its field can't take (a flock far off, work past the
        // field's edge): out of the ground the way its field (or any field
        // round it) goes, up, round and down as a hauler flies, and in.
        if straight > LEG_SKY_MIN_M {
            return LegPlan::Over(over_plan(fields, own, self.from, self.to, sky_r));
        }
        LegPlan::Plain
    }

    /// Where the drone is at game time `t` as it is drawn, its leg's way
    /// worked out beforehand (`plan`); a plan made over fields since rebuilt
    /// is worked out again here.
    pub fn drawn_at_plan(&self, t: f64, fields: &[Option<std::sync::Arc<FlowField>>], sky_r: f64, plan: &LegPlan) -> (f64, f64) {
        if self.state != 1 && self.state != 2 {
            return self.at(t);
        }
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let straight = (dx * dx + dy * dy).sqrt();
        if straight < 1e-9 {
            return self.to;
        }
        let gone = (t - self.t0).max(0.0) * self.speed;
        if self.is_drop(sky_r) {
            let r0 = len2(self.from).sqrt();
            let r1 = len2(self.to).sqrt();
            let cruise = r0.max(r1).max(sky_r + HAULER_CLEAR_M);
            return route_at(self.from, self.to, cruise, gone / straight);
        }
        let k = (gone / straight).min(1.0);
        let own = fields.get(self.flock as usize).and_then(|f| f.as_deref());
        match plan {
            LegPlan::Plain => self.at(t),
            LegPlan::Way { field, ea, eb, da, db, dj } => match own.filter(|f| f.id == *field) {
                // A hop from one cut to the next (timed by the straight line,
                // under chain_m) whose way through the field winds far round:
                // straight across the open face, not at many times its speed.
                Some(_) if self.state == 1 && self.cloud & 1 == 0 && way_len(self.from, self.to, (*ea, *eb, *da, *db, *dj)) > 1.6 * straight => self.at(t),
                Some(f) => way_at(f, self.from, self.to, (*ea, *eb, *da, *db, *dj), k).unwrap_or_else(|| self.at(t)),
                None => self.drawn_at_plan(t, fields, sky_r, &self.plan(fields, sky_r)),
            },
            LegPlan::Over(o) => match over_at(fields, own, self.from, self.to, o, k) {
                Some(p) => p,
                None => self.drawn_at_plan(t, fields, sky_r, &LegPlan::Over(over_plan(fields, own, self.from, self.to, sky_r))),
            },
        }
    }

    /// As `drawn_at_coarse`, its leg's way worked out beforehand.
    pub fn drawn_at_coarse_plan(&self, t: f64, fields: &[Option<std::sync::Arc<FlowField>>], sky_r: f64, plan: &LegPlan) -> (f64, f64) {
        if self.is_drop(sky_r) || len2((self.to.0 - self.from.0, self.to.1 - self.from.1)) > LEG_COARSE_M * LEG_COARSE_M {
            return self.drawn_at_plan(t, fields, sky_r, plan);
        }
        self.at(t)
    }
}

impl LegPlan {
    /// Whether it still holds for `leg` over these fields (none of the fields
    /// it goes through rebuilt since): checked without walking anything.
    pub fn holds(&self, leg: &Leg, fields: &[Option<std::sync::Arc<FlowField>>]) -> bool {
        let own = fields.get(leg.flock as usize).and_then(|f| f.as_deref());
        match self {
            LegPlan::Plain => true,
            LegPlan::Way { field, .. } => own.is_some_and(|f| f.id == *field),
            LegPlan::Over(o) => field_ref(fields, own, o.fa).is_some() && field_ref(fields, own, o.fb).is_some(),
        }
    }
}

/// A leg's way worked out once (see `Leg::plan`).
#[derive(Clone, Copy, Debug)]
pub enum LegPlan {
    /// Nothing to work out: straight, a drop from the mother swarm, or
    /// not flying.
    Plain,
    /// Through its flock's field (by its id): where it goes into the field
    /// from each end, and the field's distances from there and where the two
    /// ways meet.
    Way { field: u64, ea: (f64, f64), eb: (f64, f64), da: f64, db: f64, dj: f64 },
    /// Over the top.
    Over(OverLeg),
}

impl Leg {
    /// Whether it is dropping from the mother swarm (it starts above
    /// `sky_r`, the highest ground).
    fn is_drop(&self, sky_r: f64) -> bool {
        self.state == 2 && self.from.0 * self.from.0 + self.from.1 * self.from.1 > sky_r * sky_r
    }

    /// As `drawn_at`, for every drone at once zoomed out: a drop over the
    /// top, a long flight (over COARSE_M) its whole way, a short one
    /// straight (tens of metres are a pixel or two there).
    pub fn drawn_at_coarse(&self, t: f64, fields: &[Option<std::sync::Arc<FlowField>>], sky_r: f64) -> (f64, f64) {
        if self.is_drop(sky_r) || len2((self.to.0 - self.from.0, self.to.1 - self.from.1)) > LEG_COARSE_M * LEG_COARSE_M {
            return self.drawn_at(t, fields, sky_r);
        }
        self.at(t)
    }

    /// Where it charts the fog when nobody is looking closely: a drop
    /// along its way over the top, anything else at the end of its flight
    /// it is nearer (both ends are open ground or the rock it cuts; the
    /// way between may not be).
    pub fn charted_at(&self, t: f64, sky_r: f64) -> (f64, f64) {
        if self.state != 1 && self.state != 2 {
            return self.at(t);
        }
        if self.is_drop(sky_r) {
            return self.drawn_at(t, &[], sky_r);
        }
        let d = len2((self.to.0 - self.from.0, self.to.1 - self.from.1)).sqrt();
        if d < 1e-9 || (t - self.t0).max(0.0) * self.speed >= 0.5 * d { self.to } else { self.from }
    }
}

/// Zoomed out, flights shorter than this are drawn straight (m).
const LEG_COARSE_M: f64 = 300.0;

/// The field to climb out of the ground from `p` by: its own flock's if
/// `p` is in it, else any whose ground it is in. None: `p` is in open air
/// over the fields (or no field has it).

/// A share `k` of the way from `a` to `b` over the top: from `a` along
/// the field it is in to that field's hub (if it is in one), up to
/// cruising height and round, down to the hub of the field `b` is in, and
/// along it to `b`.
/// Which field an end of a long flight is in: its index in `fields` (OWN:
/// the leg's own field; NONE: none) and that field's id, to tell when the
/// fields have changed under it.
const LEG_OWN: usize = usize::MAX - 1;
const LEG_NONE: usize = usize::MAX;

/// A flight over the top, as worked out once (see `Leg::plan`).
#[derive(Clone, Copy, Debug)]
pub struct OverLeg {
    fa: (usize, u64),
    fb: (usize, u64),
    wa: f64,
    wb: f64,
    sa: (f64, f64),
    sb: (f64, f64),
    cruise: f64,
    sky: f64,
}

fn field_ref<'a>(fields: &'a [Option<std::sync::Arc<FlowField>>], own: Option<&'a FlowField>, at: (usize, u64)) -> Option<Option<&'a FlowField>> {
    match at.0 {
        LEG_NONE => Some(None),
        LEG_OWN => own.filter(|f| f.id == at.1).map(Some),
        i => fields.get(i).and_then(|f| f.as_deref()).filter(|f| f.id == at.1).map(Some),
    }
}

/// From `a` along the field it is in to that field's hub (if it is in one),
/// up to cruising height and round, down to the hub of the field `b` is in,
/// and along it to `b`: the parts that don't change along the way.
fn over_plan(fields: &[Option<std::sync::Arc<FlowField>>], own: Option<&FlowField>, a: (f64, f64), b: (f64, f64), sky_r: f64) -> OverLeg {
    let locate = |p: (f64, f64)| -> ((usize, u64), Option<&FlowField>) {
        if let Some(f) = own.filter(|f| f.way_m(p).is_some()) {
            return ((LEG_OWN, f.id), Some(f));
        }
        for (i, f) in fields.iter().enumerate() {
            if let Some(f) = f.as_deref() {
                if f.covers(p) && f.way_m(p).is_some() {
                    return ((i, f.id), Some(f));
                }
            }
        }
        ((LEG_NONE, 0), None)
    };
    let ((ia, fa), (ib, fb)) = (locate(a), locate(b));
    let (sa, sb) = (fa.map_or(a, |f| f.hub), fb.map_or(b, |f| f.hub));
    let (wa, wb) = (fa.and_then(|f| f.way_m(a)).unwrap_or(0.0), fb.and_then(|f| f.way_m(b)).unwrap_or(0.0));
    let (ra, rb) = (len2(sa).sqrt(), len2(sb).sqrt());
    let arc = ang_dist(sa.1.atan2(sa.0), sb.1.atan2(sb.0)) * ra.max(rb);
    // (Far round: over the highest ground anywhere; near: just over both.)
    let cruise = if arc > LEG_FAR_ARC_M { ra.max(rb).max(sky_r + HAULER_CLEAR_M) } else { ra.max(rb) + LEG_CRUISE_M };
    let sky = route_len(sa, sb, cruise);
    OverLeg { fa: ia, fb: ib, wa, wb, sa, sb, cruise, sky }
}

/// A share `k` of the way over the top, as planned; None if its fields have
/// been rebuilt since.
fn over_at(fields: &[Option<std::sync::Arc<FlowField>>], own: Option<&FlowField>, a: (f64, f64), b: (f64, f64), o: &OverLeg, k: f64) -> Option<(f64, f64)> {
    let fa = field_ref(fields, own, o.fa)?;
    let fb = field_ref(fields, own, o.fb)?;
    let OverLeg { wa, wb, sa, sb, cruise, sky, .. } = *o;
    let total = wa + sky + wb;
    if total < 1e-9 {
        return Some(b);
    }
    let s = k * total;
    if s <= wa {
        return Some(fa.and_then(|f| f.along(a, wa - s)).unwrap_or(sa));
    }
    if s <= wa + sky {
        return Some(route_at(sa, sb, cruise, if sky > 0.0 { (s - wa) / sky } else { 1.0 }));
    }
    Some(fb.and_then(|f| f.along(b, s - wa - sky)).unwrap_or(b))
}

fn len2(p: (f64, f64)) -> f64 {
    p.0 * p.0 + p.1 * p.1
}

/// Shorter flights with no way through a field are flown straight (m).
const LEG_SKY_MIN_M: f64 = 30.0;
/// Over the top: this high over the higher end, or over the highest
/// ground on the body once the ends are this far apart round it (m).
const LEG_CRUISE_M: f64 = 30.0;
const LEG_FAR_ARC_M: f64 = 400.0;

/// A share `k` (0 to 1) of the way from `a` to `b` through field `f`: from
/// each end into the field (an end that is a drop-off point, `docks`,
/// hangs over it, see `FlowField::way_in`), down from one to where the two ways meet, and up
/// to the other. None: no way through it.
/// A leg's ways into field `f` from each end and the field's distances
/// there and where the two ways meet (see `Leg::plan`); None: no way
/// through it.
fn leg_ends(f: &FlowField, a: (f64, f64), b: (f64, f64), docks: (bool, bool)) -> Option<((f64, f64), (f64, f64), f64, f64, f64)> {
    let drop = |dock: bool| if dock { LEG_DROP_IN_M } else { 0.0 };
    let (ea, eb) = (f.way_in(a, drop(docks.0))?, f.way_in(b, drop(docks.1))?);
    Some((ea, eb, f.way_m(ea)?, f.way_m(eb)?, f.meet_m(ea, eb)?))
}

/// How long the way from `a` to `b` through a field is, its ends worked out.
fn way_len(a: (f64, f64), b: (f64, f64), ends: ((f64, f64), (f64, f64), f64, f64, f64)) -> f64 {
    let (ea, eb, da, db, dj) = ends;
    dist2(a, ea).sqrt() + (da - dj).max(0.0) + (db - dj).max(0.0) + dist2(b, eb).sqrt()
}

/// A share `k` (0 to 1) of the way from `a` to `b` through field `f`, its
/// ends worked out (`leg_ends`): from each end into the field, down from one
/// to where the two ways meet, and up to the other.
fn way_at(f: &FlowField, a: (f64, f64), b: (f64, f64), ends: ((f64, f64), (f64, f64), f64, f64, f64), k: f64) -> Option<(f64, f64)> {
    let (ea, eb, da, db, dj) = ends;
    let (xa, xb) = (dist2(a, ea).sqrt(), dist2(b, eb).sqrt());
    let (la, lb) = ((da - dj).max(0.0), (db - dj).max(0.0));
    let total = xa + la + lb + xb;
    if total < 1e-9 {
        return Some(b);
    }
    let s = k * total;
    let lerp = |p: (f64, f64), q: (f64, f64), u: f64| (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
    if s <= xa {
        return Some(lerp(a, ea, if xa > 0.0 { s / xa } else { 1.0 }));
    }
    if s <= xa + la {
        return f.along(ea, da - (s - xa));
    }
    if s <= xa + la + lb {
        return f.along(eb, dj + (s - xa - la));
    }
    Some(lerp(eb, b, if xb > 0.0 { (s - xa - la - lb) / xb } else { 1.0 }))
}

/// How far below a drop-off point its way into the flock's field may be
/// (m): it hangs up to dock_stack_max_m over the ground.
const LEG_DROP_IN_M: f64 = 400.0;

/// What each `Sim::prof` entry measures.
pub const PROF_NAMES: [&str; 8] = ["drone events", "sand and heat", "rock bodies", "per-second work", "events: work search", "per-second: building", "per-second: packet", "per-second: orbit and landing"];
/// What each `Sim::counts` entry counts.
/// The unit files, in the order of `Sim::unit_prof`. (Cutters: their
/// events, hauler hand-overs included. Sappers: their work and blasts.
/// Abductors stride on the foresters' code (timed there); their hunts are
/// timed on their own.)
pub const UNIT_NAMES: [&str; 7] = ["cutters", "haulers", "sappers", "tunnelers", "heat-sink bots", "foresters", "abductors"];
pub const U_CUTTER: usize = 0;
pub const U_HAULER: usize = 1;
pub const U_SAPPER: usize = 2;
pub const U_TUNNELER: usize = 3;
pub const U_HEATSINK: usize = 4;
pub const U_FORESTER: usize = 5;
pub const U_ABDUCTOR: usize = 6;

pub const COUNT_NAMES: [&str; 6] = ["drone events", "work searches", "searches finding nothing", "cells weighed", "drones built", "dead drones kept"];

// ---- Saving and loading ----

/// Version of the swarm's part of a save (after the world's part).
const SIM_VERSION: u32 = 31; // 31: the energy store's ships and cell kinds (20 Dec); 30: the black hole's jets (18 Dec); 29: each Accumulator's eaten mass (18 Dec); 28: fusion's lash (18 Dec); 27: the Accumulator's delivery (17 Dec); 26: the black hole's eaten mass (17 Dec); 25: accumulators and energy storage ships (15 Dec); 24: the energy grid (15 Dec); 23: haulers' six levers (15 Dec); 22: haulers' lever tiers and refits (15 Dec); 21: strikes' falls still to work out (15 Dec); 20: swarm matter falling (13 Dec); 19: cutters as slots (13 Dec); 18: the loose and cracked cells as bit tiles (27 Nov); 17: drops in flight (a blast's crater; 27 Nov); 16: ground units v2 (25 Nov); 15: the far field; 14: placeholder animals; 13: the fuser, conventional charges, uranium in rubble; 12: the life cycle and the ledger's grown column; 6: life.toml added materials; 7: the element stockpile; 8: 75 elements, raw and refined; 9: the parts stock; 10: production; 11: specialists

fn put_cell(o: &mut crate::save::W, c: (i64, i64)) {
    o.i64(c.0);
    o.i64(c.1);
}

fn get_cell(r: &mut crate::save::R) -> Result<(i64, i64), String> {
    Ok((r.i64()?, r.i64()?))
}

fn put_opt_cell(o: &mut crate::save::W, c: Option<(i64, i64)>) {
    o.u8(c.is_some() as u8);
    put_cell(o, c.unwrap_or((0, 0)));
}

fn get_opt_cell(r: &mut crate::save::R) -> Result<Option<(i64, i64)>, String> {
    let some = r.u8()? != 0;
    let c = get_cell(r)?;
    Ok(some.then_some(c))
}

/// A set of cells as its tiles (version 18 on): how many, then each tile's
/// corner cell, which of its 64 rows hold anything (a bit each), and those
/// rows. A big blast's rubble and cracks are a few hundred tiles, where a
/// list of cells was 16 bytes a cell.
fn put_bits(o: &mut crate::save::W, set: &CellBits) {
    let tiles: Vec<_> = set.tiles().collect();
    o.u32(tiles.len() as u32);
    for (corner, rows) in tiles {
        put_cell(o, corner);
        let used = rows.iter().enumerate().fold(0u64, |m, (y, &r)| if r != 0 { m | 1 << y } else { m });
        o.u64(used);
        for &r in rows.iter().filter(|&&r| r != 0) {
            o.u64(r);
        }
    }
}

fn get_bits(r: &mut crate::save::R, set: &mut CellBits) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let corner = get_cell(r)?;
        if corner.0.rem_euclid(64) != 0 || corner.1.rem_euclid(64) != 0 {
            return Err("corrupt save: a tile of cells off the grid".into());
        }
        let used = r.u64()?;
        let mut rows = [0u64; 64];
        for (y, row) in rows.iter_mut().enumerate() {
            if used & 1 << y != 0 {
                *row = r.u64()?;
            }
        }
        set.insert_tile(corner, &rows);
    }
    Ok(())
}

/// A set of cells as a list (how saves before version 18 kept them; the
/// count is a u64 for the cracked cells, a u32 for the loose ones).
fn put_cell_list(o: &mut crate::save::W, set: &CellBits, wide: bool) {
    if wide { o.u64(set.len() as u64) } else { o.u32(set.len() as u32) }
    let mut cells: Vec<(i64, i64)> = set.iter().collect();
    cells.sort_unstable();
    for c in cells {
        put_cell(o, c);
    }
}

fn get_cell_list(r: &mut crate::save::R, set: &mut CellBits, wide: bool) -> Result<(), String> {
    let n = if wide { r.u64()? } else { r.u32()? as u64 };
    for _ in 0..n {
        set.insert(get_cell(r)?);
    }
    Ok(())
}

/// Cells in a stable order (hash maps iterate in no particular one).
fn sorted<'a>(it: impl Iterator<Item = &'a (i64, i64)>) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = it.copied().collect();
    v.sort_unstable();
    v
}

impl Sim {
    /// Write the whole game state, world included, uncompressed (see
    /// `save::pack`). Not everything is kept exactly, which nobody would
    /// notice in a game about scale:
    /// - drones mid-trip are home again, idle, and what they carried is lost;
    /// - rock in the air is lost (counted as vented), except the drops in
    ///   flight (a blast's thrown ground), which are kept;
    /// - the sandbox's cells are all woken on loading, and heat banked
    ///   toward a phase change is kept, as are temperatures;
    /// - histories (samples) and profiling start over.
    /// Blasts going off are not kept: call `finish_blasts` first, so none is
    /// saved half done.
    pub fn write_save(&self, o: &mut crate::save::W) {
        self.write_save_as(o, SIM_VERSION);
    }

    /// As `write_save`, in this version's layout or the one before it (for
    /// the test that older saves still load).
    #[doc(hidden)]
    pub fn write_save_as(&self, o: &mut crate::save::W, version: u32) {
        // (Four back too: the version-18 test of how 17's cell lists load.)
        assert!((SIM_VERSION - 4..=SIM_VERSION).contains(&version), "can only write this save version or the four before");
        debug_assert!(self.blast_jobs.is_empty() && self.fissure_jobs.is_empty(), "finish_blasts before write_save");
        crate::save::write_world(o, &self.world);
        o.u32(version);
        o.u64(self.tick);
        o.f64(self.energy);
        if version >= 24 {
            let g = self.grid.numbers();
            o.u32(g.len() as u32);
            for v in g {
                o.f64(v);
            }
        }
        if version >= 25 {
            self.save_accumulators(o, version);
        }
        o.f64(self.mass);
        o.u32(self.stock.kg.len() as u32);
        for (a, b) in self.stock.kg.iter().zip(&self.transit.kg) {
            o.f64(*a);
            o.f64(*b);
        }
        o.f64(self.transit.total);
        for r in &self.stock.refined {
            o.f64(*r);
        }
        o.u32(self.parts.n.len() as u32);
        for (n, m) in self.parts.n.iter().zip(&self.parts.made) {
            o.u64(*n);
            o.u64(*m);
        }
        self.prod.write(o);
        o.f64(self.delivered_credited);
        o.f64(self.spent_mass);
        o.f64(self.recovered_mass);
        o.u32(self.levels.len() as u32);
        for l in &self.levels {
            o.u32(*l);
        }
        o.u8(self.scout_unlocked as u8);
        o.u8(self.refiner_unlocked as u8);
        o.u8(self.tunneler_unlocked as u8);
        o.u32(self.scouts);
        // Landing points and the orbit ring.
        o.u32(self.hubs.len() as u32);
        for h in &self.hubs {
            o.f64(h.x);
            o.f64(h.y);
            o.u8(match h.kind { HubKind::Seed => 0, HubKind::Refiner => 1, HubKind::Shaft => 2 });
            o.u64(h.ring.map_or(u64::MAX, |k| k as u64));
        }
        for h in 0..self.hubs.len() {
            o.u8(self.flock.get(h).is_some_and(|f| f.dead) as u8);
        }
        o.u32(self.ring.len() as u32);
        for i in 0..self.ring.len() {
            o.f64(self.ring[i].0);
            o.f64(self.ring[i].1);
            o.f64(self.ring_dir[i].0);
            o.f64(self.ring_dir[i].1);
            o.u64(self.ring_hub[i].map_or(u64::MAX, |k| k as u64));
        }
        o.u64(self.orbit_hub as u64);
        o.u32(self.wet_hubs.len() as u32);
        for h in &self.wet_hubs {
            o.u64(*h as u64);
        }
        // Living drones only (they are numbered afresh on loading).
        o.u64(self.alive_count as u64);
        for d in self.drones.iter().filter(|d| d.alive) {
            o.u32(d.home as u32);
            o.f64(d.life_left);
            put_opt_cell(o, d.last);
            o.f64(d.hold);
            o.f64(d.hold_cr);
            o.f64(d.tank);
            o.f64(d.heat_k);
        }
        o.u32(self.haulers.len() as u32);
        for h in &self.haulers {
            o.u64(h.site as u64);
            o.u8(match h.state { HaulerState::Working => 0, HaulerState::Lifting => 1, HaulerState::Unloading => 2, HaulerState::Returning => 3, HaulerState::Idle => 4 } + 8 * h.dock.min(31) as u8);
            for v in [h.load, h.credited, h.from.0, h.from.1, h.to.0, h.to.1, h.life_left] {
                o.f64(v);
            }
            o.u64(h.t0);
            o.u64(h.t1);
            if version >= 22 {
                for t in h.tiers {
                    o.u8(t);
                }
                match h.refit {
                    Some(rf) => {
                        o.u8(1);
                        for t in rf.to {
                            o.u8(t);
                        }
                        o.u64(rf.start);
                        o.u64(rf.work);
                        o.u64(rf.end);
                    }
                    None => o.u8(0),
                }
                o.f64(h.ramp as f64);
            }
        }
        o.u64(self.starved);
        o.u64(self.haulers_lost);
        o.f64(self.fuel_kg);
        o.f64(self.mother.centre);
        o.f64(self.mother.half);
        o.f64(self.mother.grown_kg);
        o.f64(self.mother.radius);
        o.f64(self.mother.returned_kg);
        o.u64(self.explosions);
        // The economy's books.
        o.u64(self.next_free_build);
        self.arrival_save(o);
        self.furnace_save(o);
        self.cargo_save(o);
        self.research_save(o);
        self.prize_save(o);
        self.exit_save(o);
        o.f64(self.avg_haul);
        put_opt_cell(o, self.last_far_cell);
        o.u64(self.brownout_ticks);
        o.f64(self.window_mined);
        o.u64(self.window_brownout);
        o.f64(self.window_delivered);
        o.opt_f64(self.launched_at);
        o.f64(self.seed_mass);
        o.u64(self.harvesters_built);
        o.u64(self.deaths);
        o.u32(self.purchases.len() as u32);
        for (t, what) in &self.purchases {
            o.f64(*t);
            o.text(what);
        }
        o.u64(self.packet);
        o.f64(self.packet_budget);
        o.f64(self.packet_deaths);
        o.u64(self.packet_hub as u64);
        o.f64(self.rate_per_drone);
        o.u64(self.packet_leaves);
        put_opt_cell(o, self.packet_last);
        o.u32(self.perks.len() as u32);
        for p in &self.perks {
            o.text(p);
        }
        o.opt_f64(self.ready_at);
        o.u32(self.check_ins);
        o.u64(self.burned);
        o.u64(self.crushed);
        o.u64(self.lava_swallowed);
        // Tunnelers.
        o.u32(self.tunnelers.len() as u32);
        for b in &self.tunnelers {
            for v in [b.x, b.y, b.hx, b.hy, b.aim.0, b.aim.1, b.length, b.progress_s] {
                o.f64(v);
            }
            o.u8(b.active as u8);
            o.u64(b.resume_at);
        }
        o.u64(self.next_tunnel_k as u64);
        o.u64(self.tunnel_m);
        o.u64(self.tunnels_done);
        o.f64(self.tunnel_kg);
        // Where the ground has been opened, and the dig face.
        let mut tiles: Vec<(&(i64, i64), &Box<[u64; 64]>)> = self.open.tiles.iter().collect();
        tiles.sort_unstable_by_key(|(k, _)| **k);
        o.u64(tiles.len() as u64);
        for (k, rows) in tiles {
            put_cell(o, *k);
            for r in rows.iter() {
                o.u64(*r);
            }
        }
        let face = sorted(self.frontier.keys());
        o.u64(face.len() as u64);
        let mut prev = (0i64, 0i64);
        for c in face {
            // Neighbours in order differ by little: store the step.
            o.i64(c.0 - prev.0);
            o.i64(c.1 - prev.1);
            prev = c;
            let f = &self.frontier[&c];
            o.f32(f.near);
            o.f32(f.far);
        }
        let prog = sorted(self.progress.keys());
        o.u64(prog.len() as u64);
        for c in prog {
            put_cell(o, c);
            o.f64(self.progress[&c]);
        }
        if version >= 18 {
            put_bits(o, &self.fractured);
        } else {
            put_cell_list(o, &self.fractured, true);
        }
        // The sandbox: temperatures, banked heat, and cells waiting to move.
        o.u64(self.sandbox.tick);
        for map in [&self.sandbox.temps, &self.sandbox.latent] {
            let keys = sorted(map.keys());
            o.u64(keys.len() as u64);
            for c in keys {
                put_cell(o, c);
                o.f64(map[&c]);
            }
        }
        let mut pending = self.sandbox.pending();
        pending.sort_unstable();
        pending.dedup();
        o.u64(pending.len() as u64);
        for c in pending {
            put_cell(o, c);
        }
        // Rock in the air: lost on loading (only its materials are kept, for
        // the books). Not the drops in flight (saved whole, at the end), nor
        // wrecked drones' scrap (not booked until it lands).
        let mut air = self.bodies.rock_aloft();
        air.extend(self.plume_out.iter().map(|p| p.2));
        o.u64(air.len() as u64);
        for m in air {
            o.u16(m);
        }
        self.write_units(o);
        self.write_units_12(o, version >= 18);
        o.f64s(&self.world.ledger.grown);
        o.u8(self.life.is_some() as u8);
        if let Some(l) = &self.life {
            l.write(o);
        }
        self.write_charges(o);
        self.write_fauna(o);
        self.write_far(o);
        self.write_units_16(o);
        self.bodies.write_drops(o);
        if version >= 19 {
            self.write_slots(o);
        }
        if version >= 20 {
            self.write_falling(o);
        }
        if version >= 21 {
            self.write_fall_jobs(o);
        }
    }

    /// The materials of every cell booked as in the air: rock bodies, drops
    /// in flight, and broken rock waiting to pour out of a plume (for the
    /// tests that check the books).
    pub fn aloft_mats(&self) -> Vec<MatId> {
        let mut air = self.bodies.rock_aloft();
        air.extend(self.bodies.drop_mats());
        air.extend(self.plume_out.iter().map(|p| p.2));
        air.extend(self.pour.mats());
        air
    }

    /// Rebuild a game from what `write_save` wrote, on the same body, with
    /// the economy as it is now.
    pub fn read_save(r: &mut crate::save::R, planet: std::sync::Arc<crate::planet::Planet>, eco: Economy) -> Result<Sim, String> {
        let world = crate::save::read_world(r, planet)?;
        // (Version 8 saves have no parts stock, 8 and 9 no production: they
        // start empty.)
        let version = r.u32()?;
        if !(8..=SIM_VERSION).contains(&version) {
            return Err("this save's swarm is from another version".into());
        }
        let mut s = Sim::blank(world, eco);
        s.tick = r.u64()?;
        s.events = EventQueue::starting_at(s.tick);
        s.energy = r.f64()?;
        if version >= 24 {
            let n = r.u32()? as usize;
            let g: Vec<f64> = (0..n).map(|_| r.f64()).collect::<Result<_, _>>()?;
            s.grid = crate::energy::Grid::from_numbers(&g).ok_or_else(|| "corrupt save: the energy grid".to_string())?;
        }
        if version >= 25 {
            s.load_accumulators(r, version)?;
        }
        s.mass = r.f64()?;
        let n = r.u32()? as usize;
        for i in 0..n {
            let (a, b) = (r.f64()?, r.f64()?);
            if i < s.stock.kg.len() {
                s.stock.kg[i] = a;
                s.transit.kg[i] = b;
            }
        }
        s.transit.total = r.f64()?;
        for i in 0..n {
            let v = r.f64()?;
            if i < s.stock.refined.len() {
                s.stock.refined[i] = v.min(s.stock.kg[i]);
            }
        }
        if version >= 9 {
            let n = r.u32()? as usize;
            for i in 0..n {
                let (k, m) = (r.u64()?, r.u64()?);
                if i < s.parts.n.len() {
                    s.parts.n[i] = k;
                    s.parts.made[i] = m;
                }
            }
        }
        if version >= 10 {
            let p = crate::production::Production::read(r, version >= 11)?;
            // (Only if it is the same factory as the economy's.)
            if p.bays.len() == s.prod.bays.len() {
                s.prod = p;
            }
        }
        s.delivered_credited = r.f64()?;
        s.spent_mass = r.f64()?;
        s.recovered_mass = r.f64()?;
        let n = r.u32()? as usize;
        let levels: Vec<u32> = (0..n).map(|_| r.u32()).collect::<Result<_, _>>()?;
        for (i, l) in levels.into_iter().enumerate() {
            if i < s.levels.len() {
                s.levels[i] = l;
            }
        }
        // (The reserve's cap is the energy storage ships' tanks', at the cell the swarm packs
        // now; with no accumulator, as it was.)
        if s.eco.accumulator.enabled {
            let (seg_e, mult, level) = (s.seg_e(), s.cell_mult(), s.cell_level());
            let cache = s.swarm_cache();
            s.store.settle(s.energy - cache, seg_e, mult, level);
            s.grid.cap = cache + s.store.cap(seg_e, mult, level);
        }
        s.scout_unlocked = r.u8()? != 0;
        s.refiner_unlocked = r.u8()? != 0;
        s.tunneler_unlocked = r.u8()? != 0;
        s.scouts = r.u32()?;
        let opt = |v: u64| (v != u64::MAX).then_some(v as usize);
        for _ in 0..r.u32()? {
            let (x, y) = (r.f64()?, r.f64()?);
            let kind = match r.u8()? { 0 => HubKind::Seed, 1 => HubKind::Refiner, _ => HubKind::Shaft };
            let ring = opt(r.u64()?);
            s.hubs.push(Hub { x, y, kind, ring });
        }
        let nh = s.hubs.len();
        let dead: Vec<bool> = (0..nh).map(|_| r.u8().map(|v| v != 0)).collect::<Result<_, _>>()?;
        let bad = |what: &str| format!("corrupt save: {what}");
        for _ in 0..r.u32()? {
            s.ring.push((r.f64()?, r.f64()?));
            s.ring_dir.push((r.f64()?, r.f64()?));
            let h = opt(r.u64()?);
            if h.is_some_and(|h| h >= nh) {
                return Err(bad("orbit ring"));
            }
            s.ring_hub.push(h);
        }
        s.orbit_hub = r.u64()? as usize;
        for _ in 0..r.u32()? {
            s.wet_hubs.insert(r.u64()? as usize);
        }
        if s.orbit_hub >= nh.max(1) || s.wet_hubs.iter().any(|h| *h >= nh) {
            return Err(bad("landing points"));
        }
        s.hub_load = vec![0; nh];
        s.hub_dry = vec![false; nh];
        s.flock = dead.iter().map(|&dead| FlockStats { dead, ..Default::default() }).collect();
        let nd = r.u64()?;
        for _ in 0..nd {
            let home = r.u32()? as usize;
            let life_left = r.f64()?;
            let last = get_opt_cell(r)?;
            let (hold, hold_cr, tank, heat_k) = (r.f64()?, r.f64()?, r.f64()?, r.f64()?);
            if home >= nh {
                return Err(bad("a drone's home"));
            }
            let id = s.drones.len() as u32;
            s.hub_load[home] += 1;
            s.drones.push(Drone { alive: true, home, phase: Phase::Idle, life_left, trip_start: s.tick, leg_start: s.tick, last, fails: 0, hold, hold_cr, tank, heat_k, dock: 0, due: 0, promised: 0.0, promised_to: (0, 0), off_dock: false });
            s.alive_count += 1;
            // Back to work over the first second, not all on one tick.
            s.schedule(id, s.tick + (id as u64 % 10));
        }
        s.site_wait = vec![Vec::new(); nh];
        for _ in 0..r.u32()? {
            let site = r.u64()? as usize;
            let b = r.u8()?;
            let dock = (b / 8) as usize;
            let state = match b % 8 { 0 => HaulerState::Working, 1 => HaulerState::Lifting, 2 => HaulerState::Unloading, 4 => HaulerState::Idle, _ => HaulerState::Returning };
            let v: Vec<f64> = (0..7).map(|_| r.f64()).collect::<Result<_, _>>()?;
            let (t0, t1) = (r.u64()?, r.u64()?);
            let (mut tiers, mut refit, mut ramp) = ([0u8; HAULER_LEVER_N], None, 0.0f32);
            if version >= 22 {
                for t in tiers.iter_mut() {
                    *t = r.u8()?;
                }
                if r.u8()? == 1 {
                    let mut to = [0u8; HAULER_LEVER_N];
                    for t in to.iter_mut() {
                        *t = r.u8()?;
                    }
                    refit = Some(hauler::Refit { to, start: r.u64()?, work: r.u64()?, end: r.u64()? });
                }
                ramp = r.f64()? as f32;
            }
            if site >= nh {
                return Err(bad("a hauler's flock"));
            }
            s.haulers_moved = true;
            let id = s.next_hauler_id;
            s.next_hauler_id += 1;
            s.haulers.push(Hauler { id, site, dock, state, load: v[0], credited: v[1], from: (v[2], v[3]), to: (v[4], v[5]), t0, t1, life_left: v[6], alive: true, lift_at: 0, since: t1, mix: Default::default(), tiers, cap: 0.0, vmul: 1.0, hmul: 1.0, refit, ramp });
        }
        s.starved = r.u64()?;
        s.haulers_lost = r.u64()?;
        s.fuel_kg = r.f64()?;
        s.mother = Mother { centre: r.f64()?, half: r.f64()?, grown_kg: r.f64()?, radius: r.f64()?, returned_kg: r.f64()?, lost_kg: 0.0 };
        s.explosions = r.u64()?;
        s.next_free_build = r.u64()?;
        s.arrival_load(r)?;
        s.furnace_load(r)?;
        s.cargo_load(r)?;
        s.research_load(r)?;
        s.prize_load(r)?;
        s.exit_load(r)?;
        s.avg_haul = r.f64()?;
        s.last_far_cell = get_opt_cell(r)?;
        s.brownout_ticks = r.u64()?;
        s.window_mined = r.f64()?;
        s.window_brownout = r.u64()?;
        s.window_delivered = r.f64()?;
        s.launched_at = r.opt_f64()?;
        s.seed_mass = r.f64()?;
        s.harvesters_built = r.u64()?;
        s.deaths = r.u64()?;
        for _ in 0..r.u32()? {
            let t = r.f64()?;
            s.purchases.push((t, r.text()?));
        }
        s.packet = r.u64()?;
        s.packet_budget = r.f64()?;
        s.packet_deaths = r.f64()?;
        s.packet_hub = (r.u64()? as usize).min(nh.saturating_sub(1));
        s.rate_per_drone = r.f64()?;
        s.packet_leaves = r.u64()?;
        s.packet_last = get_opt_cell(r)?;
        for _ in 0..r.u32()? {
            s.perks.push(r.text()?);
        }
        s.apply_perks();
        s.ready_at = r.opt_f64()?;
        s.check_ins = r.u32()?;
        s.burned = r.u64()?;
        s.crushed = r.u64()?;
        s.lava_swallowed = r.u64()?;
        for _ in 0..r.u32()? {
            let v: Vec<f64> = (0..8).map(|_| r.f64()).collect::<Result<_, _>>()?;
            let active = r.u8()? != 0;
            let resume_at = r.u64()?;
            s.tunnelers.push(Bore { x: v[0], y: v[1], hx: v[2], hy: v[3], aim: (v[4], v[5]), length: v[6], progress_s: v[7], active, resume_at, prev: (v[0], v[1]), moved_at: 0 });
        }
        s.next_tunnel_k = r.u64()? as usize;
        s.tunnel_m = r.u64()?;
        s.tunnels_done = r.u64()?;
        s.tunnel_kg = r.f64()?;
        for _ in 0..r.u64()? {
            let k = get_cell(r)?;
            let mut rows = [0u64; 64];
            for row in rows.iter_mut() {
                *row = r.u64()?;
            }
            // (Through `insert_tile`, so the set counts its cells; older
            // saves kept tiles emptied since, which it lets go.)
            s.open.insert_tile((k.0 * 64, k.1 * 64), &rows);
        }
        s.up_cached_cargo = s.up("cargo pods") * s.perk_cargo;
        s.update_hauler_tiers();
        for k in 0..s.haulers.len() {
            let (cap, vmul, hmul) = s.hauler_stats(s.haulers[k].tiers);
            let hl = &mut s.haulers[k];
            hl.cap = cap;
            hl.vmul = vmul;
            hl.hmul = hmul;
        }
        s.update_sense();
        let mut prev = (0i64, 0i64);
        for _ in 0..r.u64()? {
            let c = (prev.0 + r.i64()?, prev.1 + r.i64()?);
            prev = c;
            let (near, far) = (r.f32()?, r.f32()?);
            let m = s.world.material(c.0, c.1);
            if m == VACUUM {
                continue;
            }
            let face = Face { mat: m, near, far };
            if s.frontier.insert(c, face).is_none() {
                s.buckets.entry((c.0.div_euclid(BUCKET), c.1.div_euclid(BUCKET))).or_default().push((c, face));
                if s.world.planet.mats.get(m).state == State::Liquid {
                    s.liquid_faces += 1;
                }
            }
        }
        for _ in 0..r.u64()? {
            let c = get_cell(r)?;
            s.progress.insert(c, r.f64()?);
        }
        if version >= 18 {
            get_bits(r, &mut s.fractured)?;
        } else {
            get_cell_list(r, &mut s.fractured, true)?;
        }
        s.sandbox.tick = r.u64()?;
        for k in 0..2 {
            for _ in 0..r.u64()? {
                let c = get_cell(r)?;
                let v = r.f64()?;
                if k == 0 { s.sandbox.temps.insert(c, v) } else { s.sandbox.latent.insert(c, v) };
            }
        }
        for _ in 0..r.u64()? {
            s.sandbox.wake(get_cell(r)?);
        }
        for c in sorted(s.sandbox.temps.keys().chain(s.sandbox.latent.keys())) {
            s.sandbox.wake(c);
        }
        for _ in 0..r.u64()? {
            let m = r.u16()?;
            if (m as usize) < s.world.planet.mats.len() {
                s.world.lose_aloft(m);
            }
        }
        if version >= 11 {
            s.read_units(r)?;
        }
        if version >= 12 {
            s.read_units_12(r, version >= 18)?;
            s.resettle();
            s.world.ledger.grown = r.f64s()?;
            let had = r.u8()? != 0;
            if had {
                match &mut s.life {
                    Some(l) => l.read(r)?,
                    None => return Err("this save has a life cycle but the body has no life".into()),
                }
            }
        }
        if version >= 13 {
            s.read_charges(r)?;
        } else {
            let f = s.fissile_per_charge();
            for sp in s.units.sappers.iter_mut() {
                sp.fissile = f;
            }
        }
        if version >= 14 {
            s.read_fauna(r)?;
        }
        if version >= 15 {
            s.read_far(r)?;
        }
        if version >= 16 {
            s.read_units_16(r)?;
        }
        // (Saves keep no sapper's own yield: each loads with the economy's.)
        let kt = s.eco.units.sapper.yield_kt;
        for sp in s.units.sappers.iter_mut() {
            sp.kt = kt;
        }
        // (Older saves left the drops in flight out, and their mass stayed
        // booked as in the air.)
        if version >= 17 {
            let mats = s.world.planet.mats.len();
            s.bodies.read_drops(r, mats)?;
        }
        if version >= 19 {
            s.read_slots(r)?;
        }
        if version >= 20 {
            s.read_falling(r)?;
        }
        if version >= 21 {
            s.read_fall_jobs(r)?;
        }
        // Older saves kept every cell ever loosened or cracked, dug away
        // or not. Dropped here, with the whole world read (the far field's
        // cuts too), and the settling queue made again without them.
        if version < 18 {
            s.forget_empty_cells();
            if version >= 12 {
                s.resettle();
            }
        }
        s.sandbox.time_s = s.time();
        s.legs_all_changed();
        Ok(s)
    }
}

/// Drones' events by the tick they are due: a ring of one list per tick
/// for the next WHEEL ticks, and further ones kept aside until they come
/// near. Popped in (tick, drone) order, like a heap but without its cost
/// with half a million drones waiting (a heap of that size was a seventh of
/// the simulation's time).
struct EventQueue {
    /// The tick being worked through, and its events still to do (by drone).
    now: u64,
    cur: BinaryHeap<Reverse<u32>>,
    /// Events due in (now, now + WHEEL): slot t % WHEEL.
    wheel: Vec<Vec<u32>>,
    wheel_len: usize,
    /// Events due later than that.
    far: std::collections::BTreeMap<u64, Vec<u32>>,
}

const WHEEL: u64 = 8192;

impl Default for EventQueue {
    fn default() -> Self {
        EventQueue::starting_at(0)
    }
}

impl EventQueue {
    fn starting_at(tick: u64) -> Self {
        EventQueue { now: tick, cur: BinaryHeap::new(), wheel: vec![Vec::new(); WHEEL as usize], wheel_len: 0, far: Default::default() }
    }

    fn push(&mut self, Reverse((t, id)): Reverse<(u64, u32)>) {
        if t <= self.now {
            self.cur.push(Reverse(id));
        } else if t < self.now + WHEEL {
            self.wheel[(t % WHEEL) as usize].push(id);
            self.wheel_len += 1;
        } else {
            self.far.entry(t).or_default().push(id);
        }
    }

    /// The next drone whose event is due by `tick` (lowest number first).
    fn pop_due(&mut self, tick: u64) -> Option<u32> {
        self.advance(tick);
        self.cur.pop().map(|Reverse(id)| id)
    }

    fn advance(&mut self, tick: u64) {
        while self.now < tick && self.cur.is_empty() {
            if self.wheel_len == 0 {
                // Nothing close: skip ahead to the next far event (or to tick).
                let next = self.far.keys().next().copied().unwrap_or(u64::MAX);
                let to = tick.min(next);
                if to > self.now + 1 {
                    self.now = to - 1;
                }
            }
            self.now += 1;
            let slot = std::mem::take(&mut self.wheel[(self.now % WHEEL) as usize]);
            self.wheel_len -= slot.len();
            self.cur.extend(slot.into_iter().map(Reverse));
            while let Some((&k, _)) = self.far.first_key_value() {
                if k >= self.now + WHEEL {
                    break;
                }
                let v = self.far.pop_first().unwrap().1;
                if k <= self.now {
                    self.cur.extend(v.into_iter().map(Reverse));
                } else {
                    self.wheel[(k % WHEEL) as usize].extend_from_slice(&v);
                    self.wheel_len += v.len();
                }
            }
        }
    }

    /// Every pending event (tick, drone), emptying the queue.
    fn drain_all(&mut self) -> Vec<(u64, u32)> {
        let mut out: Vec<(u64, u32)> = self.cur.drain().map(|Reverse(id)| (self.now, id)).collect();
        for d in 1..WHEEL {
            let t = self.now + d;
            for id in std::mem::take(&mut self.wheel[(t % WHEEL) as usize]) {
                out.push((t, id));
            }
        }
        self.wheel_len = 0;
        for (t, v) in std::mem::take(&mut self.far) {
            out.extend(v.into_iter().map(|id| (t, id)));
        }
        out
    }
}

/// The simulation can be read from several threads at once (the drones'
/// searches run side by side).
#[allow(dead_code)]
fn assert_sync() {
    fn is_sync<T: Sync>() {}
    is_sync::<Sim>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_bits_count_walk_in_order_and_let_empty_tiles_go() {
        let cells = [(5, -70), (-1, -1), (63, 0), (0, 0), (64, 0), (-64, 3), (0, 1)];
        let mut b = CellBits::default();
        for &c in &cells {
            assert!(b.insert(c));
        }
        assert!(!b.insert((0, 0)));
        assert_eq!(b.len(), cells.len());
        // Tile by tile, then row by row, then left to right, whatever order
        // they went in.
        let walked: Vec<(i64, i64)> = b.iter().collect();
        assert_eq!(walked, vec![(-1, -1), (-64, 3), (5, -70), (0, 0), (63, 0), (0, 1), (64, 0)]);
        // Saved as tiles and read back: the same cells.
        let mut again = CellBits::default();
        for (corner, rows) in b.tiles() {
            again.insert_tile(corner, rows);
        }
        assert_eq!(again.iter().collect::<Vec<_>>(), walked);
        assert_eq!(again.len(), b.len());
        // Thinned in a box: only the cells in it are asked about, and a
        // tile left empty is let go.
        let mut asked = Vec::new();
        again.retain_in((0, 0, 63, 1), |q| {
            asked.push(q);
            q != (63, 0)
        });
        asked.sort_unstable();
        assert_eq!(asked, vec![(0, 0), (0, 1), (63, 0)]);
        assert_eq!(again.len(), cells.len() - 1);
        again.retain(|q| q.0 < 64);
        assert_eq!(again.len(), cells.len() - 2);
        assert_eq!(again.tiles().count(), 4);
        // Emptied, a tile is let go.
        assert!(b.remove(&(64, 0)));
        assert!(!b.remove(&(64, 0)));
        assert_eq!(b.tiles().count(), 4);
        for &c in &cells {
            b.remove(&c);
        }
        assert!(b.is_empty());
        assert_eq!(b.tiles().count(), 0);
    }
}
