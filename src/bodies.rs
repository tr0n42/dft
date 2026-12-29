//! Loose rigid bodies: chunks of rock cut free by digging, and wrecked drones.
//!
//! Solid rock that digging has cut off from everything else (an island of at
//! most `physics.island_max_cells` cells) is lifted out of the grid into a
//! rigid body made of 1 m voxels. It falls toward the centre, tumbles and
//! stacks against the ground (the Rapier physics library, in its
//! cross-platform deterministic mode), and once it has been still for
//! `physics.settle_s` it sets down into the grid again, cell by cell, as close
//! to where it came to rest as there is room.
//!
//! While a body is in the air its cells are booked as aloft in the ledger, so
//! the books balance at every moment. Wrecked drones become one-cell bodies of
//! drone scrap, booked as deposited (their matter came from the swarm).
//!
//! The ground a body collides with is built from the grid as voxel colliders,
//! one per 64 m leaf near a moving body, rebuilt every few ticks.
//!
//! The physics works in 32-bit floats, which are only fine-grained near their
//! origin (at Earth's radius one step is half a metre). So the body is split
//! into square frames `FRAME` metres wide, each with its own physics world
//! centred on it: a body is simulated in the frame it broke free in, never
//! more than a few kilometres from that frame's centre. Bodies smaller than
//! half a frame wide fit in the single frame at the centre (origin 0).

use crate::materials::{MatId, State, VACUUM};
use crate::swarm::{CellMap, CellSet};
use crate::totals::LEAF;
use crate::world::World;
use rapier2d::prelude::*;

pub type Cell = (i64, i64);

/// A big chunk cut free (more than `island_max_cells`): it moves as one
/// rigid piece, without tumbling, under the pull it feels where it is, until
/// it meets the ground (and sets down there) or drifts off for good.
/// A cell of rock (or scrap) in the air, for drawing: its middle in world
/// metres, its body's turn (radians), the cell it was cut from, its material,
/// and how fast its middle moves (m/s) and its body turns (radians a
/// second). The game moves it on by these between the simulation's ticks,
/// so flying rock is drawn at the screen's frame rate rather than jumping
/// ten times a second.
#[derive(Clone, Copy, Debug)]
pub struct AirCell {
    pub x: f64,
    pub y: f64,
    pub angle: f32,
    pub home: Cell,
    pub m: MatId,
    pub vx: f32,
    pub vy: f32,
    pub spin: f32,
    /// Moved on the screen only between where it was at the last tick and
    /// where it is now (pouring ground: its speed is that step's), never
    /// past: run on past, falling ground showed where it would have gone,
    /// under the ground it had landed on.
    pub between: bool,
    /// Its side (cells): 1, or zoomed out a whole clump of a big crater's
    /// ground drawn as one square (see `Bodies::drawn`).
    pub size: u8,
}

struct Slab {
    /// Each cell: offset from `origin`, and material.
    cells: Vec<((i32, i32), MatId)>,
    /// The cells on its outline (only these can meet anything).
    edge: Vec<(i32, i32)>,
    /// Where it was cut from, and its middle (offset from there).
    origin: Cell,
    middle: (f64, f64),
    /// How far it has moved since (metres), its velocity, and the whole
    /// cells it is displaced by now.
    pos: (f64, f64),
    vel: (f64, f64),
    at: (i64, i64),
    /// Its mean hardness, and whether that's soft enough to crumble.
    hardness: f64,
    soft: bool,
    /// Pieces owed to crumbling, building up as it moves.
    shed_acc: f64,
    /// Ground cells it may still knock loose in its life.
    gouge_left: usize,
    /// At rest, its cells being set into the ground a share a tick (see
    /// SET_DOWN_TRIES).
    resting: bool,
}

/// At most this many places a tick are tried for slab cells coming to rest
/// (each cell takes the nearest free place, ring by ring out from where it
/// lies): a slab of 4,000 cells settling into crowded ground tried millions
/// and held a step for half a second (29 Nov); what's left waits, at rest
/// where it lies, for the next tick.
const SET_DOWN_TRIES: u64 = 400_000;

impl Slab {
    fn rebuild_edge(&mut self) {
        // (With the swarm's fast hash: a big slab sheds pieces every tick,
        // and the default hash over all its cells each time was slow.)
        let set: crate::swarm::CellSet = self.cells.iter().map(|c| (c.0 .0 as i64, c.0 .1 as i64)).collect();
        self.edge = self.cells.iter().map(|c| c.0).filter(|&(i, j)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| !set.contains(&((i + d.0) as i64, (j + d.1) as i64)))).collect();
        let n = self.cells.len().max(1) as f64;
        let (mx, my) = self.cells.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0 .0 as f64 + 0.5, a.1 + c.0 .1 as f64 + 0.5));
        self.middle = (mx / n, my / n);
    }
}

/// Rock this soft or softer (mean hardness) crumbles as it moves and
/// shatters on hard knocks.
const SOFT: f64 = 4.0;
/// A knock at this speed or more (m/s) counts as a hard one.
const SMASH_M_S: f64 = 1.2;
/// How many cells one point of hardness holds up by a strip one cell wide
/// (beyond it, the strip is all but sure to snap).
const NECK_CELLS_PER_HARDNESS: f64 = 60.0;
/// A knock this hard or harder (m/s) can knock softer ground loose.
const GOUGE_M_S: f64 = 3.0;
/// Most small bodies in the air at once (pieces beyond it are set down).
const MAX_LOOSE: usize = 400;
/// The pull back down (m/s2) on a single piece of rock knocked into the air
/// (see `Bodies::piece`), at least: as on the ground a blast kicks up.
const PIECE_FALL: f64 = 9.8;
/// Cells out of sight checked for having been cut free each step.
const FAR_STARTS: usize = 300;

/// Most cells waiting for the big-chunk search looked at in one step.
const BIG_SCAN: usize = 4096;

/// Moving rock crushes drones in its way when heavy enough for its speed:
/// a single cell must go fast, a big slab hardly at all.
/// Whether cell c is in the body's core (src/cores.rs): the core anchors the body, so nothing
/// joined to it is cut free (the tutorial's core, cut round, broke away whole and drifted out of
/// its disc: "harvested" undug).
fn anchored(w: &World, c: Cell) -> bool {
    w.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1))
}

fn crushes(speed: f64, cells: usize, crush_speed: f64) -> bool {
    speed > 0.25 && speed * (cells as f64).sqrt() > 2.0 * crush_speed
}

/// Mean hardness of some cells.
fn mean_hardness(w: &World, mats: impl Iterator<Item = MatId>) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for m in mats {
        s += w.planet.mats.get(m).hardness as f64;
        n += 1.0;
    }
    if n > 0.0 { s / n } else { 0.0 }
}

/// The pull of the body at (x, y), m/s², toward its centre: the real
/// gravity there (inside the body, from its make-up; outside, falling off
/// with the square of the distance). Big planets pull hard; small asteroids
/// hardly at all, so chunks there drift.
pub fn pull(p: &crate::planet::Planet, x: f64, y: f64) -> (f64, f64) {
    let r = (x * x + y * y).sqrt().max(1.0);
    let g = if r <= p.radius { p.real_gravity_at(x.floor() as i64, y.floor() as i64) } else { p.real_surface_gravity() * (p.radius / r).powi(2) };
    (-x / r * g, -y / r * g)
}

/// A drop in flight (liquid blasted out of a vent, or rock thrown by a
/// blast): where, how fast, where it was thrown from (it keeps that place's
/// colour), and what it carries: one cell, or a clump of up to CLUMP_MAX
/// cells of a big crater's ground, each keeping its own material, so the
/// books balance cell by cell when it lands.
#[derive(Clone)]
struct Drop {
    p: (f64, f64),
    v: (f64, f64),
    from: Cell,
    mats: std::sync::Arc<[MatId]>,
    /// Its commonest material (a big clump zoomed out is drawn as one
    /// square of it; counted once, not every tick).
    top: MatId,
    /// How it flies besides (see `Flight`): a pull of its own back down,
    /// and the dome it rises with and the speed it takes when that bursts.
    fall: f32,
    vent: u32,
    then: (f32, f32),
}

/// How a piece thrown by a blast flies, besides the body's pull.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flight {
    /// A pull of its own back towards the body's centre (m/s2), on top of
    /// the body's: ground a blast kicks up from under it falls back near
    /// where it was, as it would on a bigger world (on these small bodies
    /// the real pull is so weak that a jump of a few metres a second would
    /// carry it off for minutes, or off the body).
    pub fall: f64,
    /// The blast whose dome of ground it rises with (0: none), and the
    /// velocity it takes when that dome bursts and the gas throws it out
    /// (see `Bodies::vent`).
    pub vent: u32,
    pub then: (f64, f64),
}

impl Flight {
    /// A piece kicked up that falls back near where it was.
    pub fn hop(fall: f64) -> Flight {
        Flight { fall, ..Flight::default() }
    }

    /// A piece rising with the dome of blast `vent`, to be thrown at `then`.
    pub fn dome(vent: u32, then: (f64, f64)) -> Flight {
        Flight { vent, then, ..Flight::default() }
    }
}

impl Drop {
    fn mats(&self) -> &[MatId] {
        &self.mats
    }
}

/// The commonest of a clump's materials (of the first few kinds met).
fn commonest(mats: &[MatId]) -> MatId {
    let mut tally: [(MatId, u16); 4] = [(VACUUM, 0); 4];
    for &m in mats {
        if let Some(t) = tally.iter_mut().find(|t| t.0 == m || t.1 == 0) {
            t.0 = m;
            t.1 += 1;
        }
    }
    tally.iter().max_by_key(|t| t.1).map_or(mats.first().copied().unwrap_or(VACUUM), |t| t.0)
}

/// Sectors round the body, and how far over its ground as generated, for
/// `Bodies::ceiling`.
const CEIL_N: usize = 16_384;
const CEIL_OVER_M: f64 = 256.0;

/// Most drops in flight at once (more are set straight down where they land).
const MAX_DROPS: usize = 50_000;

/// Most cells one drop carries: a big crater throws its ground in clumps,
/// so that it throws far more ground without more pieces in the air (up to
/// 16 x 16: the level of detail of ground in the air, Benjamin, 1 Dec;
/// 24 until then, so a crater threw at most 250,000 cells; 32 x 32 zoomed
/// out to 32 m a pixel).
pub const CLUMP_MAX: usize = 1024;
/// A save keeps a drop's cells in pieces of at most this many (as saves
/// always have: a bigger clump is saved as several side by side).
const CLUMP_SAVED: usize = 24;

/// Most drops out of sight set down a tick (at about 0.1 to 0.25 ms each).
const LAND_UNSEEN: usize = 120;
/// The most cells of clumps that hit the ground set down a tick (see
/// `step_drops`).
const LAND_CELLS_MAX: usize = 300_000;

/// Where a cell thrown from `at` at `vel` comes down, worked out at once
/// (out of sight): on its path round the body under the body's pull (an
/// ellipse round its centre), back at the height it was thrown from. Set
/// down there (a clump as a small pile, see `pile`); what was set down goes
/// into `out`. What would never come back, or would go higher than a drop
/// in sight is followed (three times the body's radius), is lost to space.
fn land_thrown(w: &mut World, at: (f64, f64), mats: &[MatId], vel: (f64, f64), out: &mut Vec<(Cell, MatId)>) {
    match thrown_to(w, at, vel) {
        Some(land) => {
            let c = ground_below(w, land.0, land.1);
            // (Back at the height it left at, it goes along as fast as it
            // did then: see `pile_spread`.)
            pile_spread(w, c, mats, vel, out);
        }
        None => {
            for &m in mats {
                w.lose_aloft(m);
            }
        }
    }
}

/// Where a piece thrown from `at` at `vel` comes down (see `land_thrown`),
/// over the ground there; None if it is lost to space.
fn thrown_to(w: &World, at: (f64, f64), vel: (f64, f64)) -> Option<(f64, f64)> {
    let r0 = (at.0 * at.0 + at.1 * at.1).sqrt().max(1.0);
    let (ux, uy) = (at.0 / r0, at.1 / r0);
    let (tx, ty) = (-uy, ux);
    let g = {
        let p = pull(&w.planet, at.0, at.1);
        (p.0 * p.0 + p.1 * p.1).sqrt().max(1e-6)
    };
    let gm = g * r0 * r0;
    let vr = vel.0 * ux + vel.1 * uy;
    let vt = vel.0 * tx + vel.1 * ty;
    // Going up faster than the body's escape speed, it never comes back (as
    // in sight, where it flies off for good). (Until 27 Nov it came down
    // half a radian away, so all of a big crater's fast ground made two
    // heaps there.)
    if vr > 0.0 && vel.0 * vel.0 + vel.1 * vel.1 >= 2.0 * gm / r0 {
        return None;
    }
    // On its way up, how far round the body it gets before it is back at
    // this height: the ellipse's angle from its low point at the throw is
    // th0, and it comes back at the same angle the other side of its high
    // point, so it goes 2 (pi - th0) round. (A small throw is the old flat
    // throw, 2 vr vt / g along the ground; a throw nearly fast enough to
    // escape goes far round, and was cut off half a radian along before 27
    // Nov, heaping everything there.) Already on its way down, it lands
    // right below.
    let mut a = 0.0;
    if vr > 0.0 {
        let h = r0 * vt.abs();
        let p = h * h / gm;
        let (ec, es) = (p / r0 - 1.0, vr * h / gm);
        let e = (ec * ec + es * es).sqrt();
        if e < 1.0 && p / (1.0 - e) > w.planet.max_radius * 3.0 {
            return None;
        }
        a = vt.signum() * 2.0 * (std::f64::consts::PI - es.atan2(ec));
    }
    let (ca, sa) = (a.cos(), a.sin());
    Some(((ux * ca - uy * sa) * r0, (ux * sa + uy * ca) * r0))
}


/// `land_thrown` for a piece flying as `how` says: kicked-up ground comes
/// down right under where it is, and ground rising with a dome where its
/// burst would throw it.
fn land_flown(w: &mut World, at: (f64, f64), mats: &[MatId], vel: (f64, f64), how: Flight, out: &mut Vec<(Cell, MatId)>) {
    if how.fall > 0.0 {
        let c = ground_below(w, at.0, at.1);
        pile(w, c, mats, out);
    } else if how.vent != 0 {
        land_thrown(w, at, mats, how.then, out);
    } else {
        land_thrown(w, at, mats, vel, out);
    }
}

/// Cells that came down together at open cell `c`, set down: one cell in
/// the open cell nearest it (`settle_near`); a clump as a small pile in the
/// lowest open cells that join up with `c` through open cells (loose
/// settling takes it on from there). Only joined-up cells: a ring round the
/// hit took the open cells of a tunnel or cave under a thin roof first, and
/// rubble turned up inside closed tunnels. What there is no room for there
/// goes to the open cell nearest, and failing that is heaped again on top,
/// straight up from the hit where the ground opens (`open_above`): matter is
/// kept, moved a little (Benjamin, 1 Dec: only mass must be kept, with light
/// cheating; until then a 1 Gt crater's big clumps lost some 3% of their
/// cells to space, booked as vented, landing in narrow places). Only past
/// that (four tries) is it lost. What was set down goes into `out`.
/// The farthest a clump landing fast slides along the ground (m).
const SPREAD_MAX: f64 = 24.0;

/// A clump landing at `c` going at `vel`: it doesn't stop dead in a pile,
/// it slides on the way it was going and strews itself along the ground,
/// further the faster it went along (a fifth of a second's worth of its
/// speed along the ground, up to SPREAD_MAX), in small piles a metre and a
/// half apart. Landing as one pile each, a crater's clumps stood round its
/// rim as a row of cones that settling only blunted: a rim in teeth (the
/// second skeptical pass, 8 Dec). Slow or small, it piles as before.
fn pile_spread(w: &mut World, c: Cell, mats: &[MatId], vel: (f64, f64), out: &mut Vec<(Cell, MatId)>) {
    let p = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
    let r = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
    let (ux, uy) = (p.0 / r, p.1 / r);
    let (tx, ty) = (-uy, ux);
    let vt = vel.0 * tx + vel.1 * ty;
    // (Tunable live: data/tune.toml, `landing_slide_s` and
    // `landing_slide_max_m`; SPREAD_MAX stays the most made ready for.)
    let run = (vt.abs() * w.tune.get("landing_slide_s", 0.2)).min(w.tune.get("landing_slide_max_m", SPREAD_MAX).min(SPREAD_MAX));
    if mats.len() < 3 || run < 3.0 {
        pile(w, c, mats, out);
        return;
    }
    let k = ((run / 1.5).ceil() as usize).min(mats.len());
    let each = mats.len().div_ceil(k);
    let s = vt.signum();
    for (j, part) in mats.chunks(each).enumerate() {
        if j == 0 {
            pile(w, c, part, out);
            continue;
        }
        // Along the ground from the hit, looked down on from over it (the
        // ground there may stand higher or lower than at the hit).
        let along = run * j as f64 / k as f64;
        let a = s * along / r;
        let (ca, sa) = (a.cos(), a.sin());
        let (qx, qy) = (ux * ca - uy * sa, ux * sa + uy * ca);
        let q = ground_below(w, qx * (r + 12.0), qy * (r + 12.0));
        pile(w, q, part, out);
    }
}

fn pile(w: &mut World, c: Cell, mats: &[MatId], out: &mut Vec<(Cell, MatId)>) {
    pile_at(w, c, mats, out, 0);
}

fn pile_at(w: &mut World, c: Cell, mats: &[MatId], out: &mut Vec<(Cell, MatId)>, tries: u32) {
    let open = |w: &World, q: Cell| w.in_bounds(q.0, q.1) && w.material(q.0, q.1) == VACUUM;
    // (The hit filled already, by a clump of the same stream landing there
    // this tick: from the first open cell over it, so the stream heaps up
    // as a cone down the heap's sides. Searched from nowhere, each clump
    // went cell by cell to the nearest open cell, over the last, and a
    // stream of them stood up as a spire; 1 Dec.)
    let c = if mats.len() > 1 && !open(w, c) {
        let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
        let (ux, uy) = (c.0 as f64 / r, c.1 as f64 / r);
        (1..64).map(|k| ((c.0 as f64 + 0.5 + ux * k as f64).floor() as i64, (c.1 as f64 + 0.5 + uy * k as f64).floor() as i64)).find(|&q| open(w, q)).unwrap_or(c)
    } else {
        c
    };
    let mut room: Vec<Cell> = Vec::new();
    if mats.len() > 1 && open(w, c) {
        // A small search out from the hit (breadth first, so the same
        // every run), a few times the clump's cells and at most 16 m out,
        // or three times a big clump's side (a 16 x 16 clump's 256 cells
        // filled the 31 x 31 square round a narrow hit, and the rest each
        // looked ring by ring for a cell nearby: a 1 Gt crater's burst was
        // 2.7 s of work in a second, 1 Dec). Marked seen in a flat square,
        // not a hash set.
        let most = 4 * mats.len() + 8;
        // (Four times as far the second time: see below.)
        let reach = 16i64.max(3 * (mats.len() as f64).sqrt().ceil() as i64) * if tries == 1 { 4 } else { 1 };
        let side = (2 * reach + 1) as usize;
        let mut seen = vec![false; side * side];
        let at = |q: Cell| ((q.1 - c.1 + reach) as usize) * side + (q.0 - c.0 + reach) as usize;
        let mut queue = std::collections::VecDeque::from([c]);
        seen[at(c)] = true;
        while let Some(q) = queue.pop_front() {
            room.push(q);
            if room.len() >= most {
                break;
            }
            for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let n = (q.0 + d.0, q.1 + d.1);
                if (n.0 - c.0).abs() < reach && (n.1 - c.1).abs() < reach && !seen[at(n)] {
                    seen[at(n)] = true;
                    if open(w, n) {
                        queue.push_back(n);
                    }
                }
            }
        }
        // The lowest first (nearest the body's centre).
        room.sort_by_key(|q| (q.0 * q.0 + q.1 * q.1, q.0, q.1));
    }
    let mut room = room.into_iter();
    // (Once no cell near is open, none will be for the rest: not looked
    // for again, ring by ring, for each.)
    let mut near = true;
    let mut rest = Vec::new();
    for &m in mats {
        let t = room.find(|q| w.land_cell(q.0, q.1, m)).or_else(|| {
            if !near {
                return None;
            }
            let t = settle_near(w, c, m);
            near = t.is_some();
            t
        });
        match t {
            Some(t) => out.push((t, m)),
            None => rest.push(m),
        }
    }
    if rest.is_empty() {
        return;
    }
    // No room within reach: looked for again four times as far round (the
    // lowest open cells first, so it spreads out along the ground), then
    // on top of the ground over the hit, if there is ground over it.
    // (Heaped 32 m up in open air with none over it, as first tried, the
    // heap fell as columns and stacked into spires standing in a crater.)
    if tries == 0 {
        pile_at(w, c, &rest, out, 1);
        return;
    }
    if tries < 4 {
        if let Some(q) = open_above(w, c) {
            pile_at(w, q, &rest, out, tries + 1);
            return;
        }
    }
    for m in rest {
        w.lose_aloft(m);
    }
}

/// The first open cell straight up from `c` past the ground over it, at
/// most 4 km up; None with no ground over it.
fn open_above(w: &World, c: Cell) -> Option<Cell> {
    let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
    let (ux, uy) = (c.0 as f64 / r, c.1 as f64 / r);
    let at = |k: i64| ((c.0 as f64 + 0.5 + ux * k as f64).floor() as i64, (c.1 as f64 + 0.5 + uy * k as f64).floor() as i64);
    let mut solid = false;
    for k in 1..4096 {
        let q = at(k);
        if !w.in_bounds(q.0, q.1) {
            return None;
        }
        let open = w.material(q.0, q.1) == VACUUM;
        if open && solid {
            return Some(q);
        }
        solid |= !open;
    }
    None
}

/// Failing room near c, a cell in the air set down in the first open cell
/// straight up from c (on top of what is there): matter is kept, moved a
/// little rather than lost (Benjamin, 1 Dec: only mass must be kept, with
/// light cheating, what has nowhere to go put somewhere near). Until then it
/// was booked as lost to space.
fn settle_above(w: &mut World, c: Cell, m: MatId) -> Option<Cell> {
    let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
    let (ux, uy) = (c.0 as f64 / r, c.1 as f64 / r);
    for k in 1..4096 {
        let q = ((c.0 as f64 + 0.5 + ux * k as f64).floor() as i64, (c.1 as f64 + 0.5 + uy * k as f64).floor() as i64);
        if !w.in_bounds(q.0, q.1) {
            return None;
        }
        if w.land_cell(q.0, q.1, m) {
            return Some(q);
        }
    }
    None
}

/// Set a cell that is in the air down into the open cell nearest c.
fn settle_near(w: &mut World, c: Cell, m: MatId) -> Option<Cell> {
    for ring in 0..16i64 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if (dx.abs() == ring || dy.abs() == ring) && w.land_cell(c.0 + dx, c.1 + dy, m) {
                    return Some((c.0 + dx, c.1 + dy));
                }
            }
        }
    }
    None
}

/// A kick of up to `speed` m/s in a direction mostly away from the centre.
fn kick(c: Cell, speed: f64) -> (f64, f64) {
    let h = crate::noise::hash(0x5A1B, c.0, c.1, 1);
    let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
    let up = (c.0 as f64 / r, c.1 as f64 / r);
    let turn = (crate::noise::unit(h) - 0.5) * 2.0;
    let (s, co) = turn.sin_cos();
    let v = speed * (0.5 + 0.5 * crate::noise::unit(crate::noise::hash(h, 2, 0, 0)));
    ((up.0 * co - up.1 * s) * v, (up.0 * s + up.1 * co) * v)
}

/// The shove a chunk gets the moment it's cut free: half are thrown out
/// toward space, half pushed sideways and set spinning so they roll. Returns
/// velocity (m/s) and spin (radians a second).
fn orphan_push(c: Cell, speed: f64, cells: usize) -> ((f64, f64), f64) {
    let h = crate::noise::hash(0x0FA5, c.0, c.1, 2);
    let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
    let up = (c.0 as f64 / r, c.1 as f64 / r);
    let size = (cells as f64).sqrt().max(1.0);
    if crate::noise::unit(h) < 0.5 {
        // Thrown out: up to 2.5 times the usual kick, nearly straight up.
        let v = speed * (1.0 + 1.5 * crate::noise::unit(crate::noise::hash(h, 1, 0, 0)));
        let turn = (crate::noise::unit(crate::noise::hash(h, 2, 0, 0)) - 0.5) * 0.8;
        let (s, co) = turn.sin_cos();
        (((up.0 * co - up.1 * s) * v, (up.0 * s + up.1 * co) * v), 0.0)
    } else {
        // Rolling: along the ground either way, a little lifted.
        let side = if crate::noise::unit(crate::noise::hash(h, 3, 0, 0)) < 0.5 { 1.0 } else { -1.0 };
        let v = speed * (0.8 + 0.8 * crate::noise::unit(crate::noise::hash(h, 4, 0, 0)));
        let (tx, ty) = (-up.1 * side, up.0 * side);
        ((tx * v + up.0 * v * 0.2, ty * v + up.1 * v * 0.2), -side * v / (0.5 * size))
    }
}

/// A loose body and the cells it is made of.
struct Loose {
    /// Its name (for a drone sent to grab it).
    id: u64,
    /// The frame it moves in.
    frame: Cell,
    /// The cell its local (0, 0) was cut from (each cell keeps the texture
    /// of the place it came from while it flies).
    origin: Cell,
    handle: RigidBodyHandle,
    /// Local voxel offset and material of each cell.
    cells: Vec<((i32, i32), MatId)>,
    /// Seconds it has been nearly still.
    still_s: f64,
    /// Wrecked drone (not rock).
    wreck: bool,
    /// Soft enough to shatter on a hard knock.
    soft: bool,
    /// Its speed last tick (a sudden drop is a knock).
    last_speed: f64,
    /// Ground cells it may still knock loose in its life.
    gouge_left: usize,
    /// Ticks since it was launched (its first moments aren't knocks).
    age: u32,
    /// The blast whose dome it rises with (0: none), and the velocity and
    /// turn it takes when that bursts (see `Bodies::vent`).
    vent: u32,
    then: (f32, f32, f32),
}

/// A body in the air a drone could pick up: its name, middle, velocity
/// (m/s) and mass (kg).
#[derive(Clone, Copy, Debug)]
pub struct Adrift {
    pub id: u64,
    pub at: (f64, f64),
    pub vel: (f64, f64),
    pub kg: f64,
}

/// What happened to bodies during a tick.
#[derive(Debug, Default)]
pub struct Events {
    /// Cells a body was set down into (the grid gained matter there).
    pub landed: Vec<(Cell, MatId)>,
    /// Cells occupied by fast-moving rock this tick: a drone working there is crushed.
    pub crushing: CellSet,
    /// Ground cells knocked loose by rock slamming into them (they left the grid).
    pub lifted: Vec<Cell>,
}

#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub broken_free: u64,
    pub cells_lifted: u64,
    pub settled: u64,
    pub cells_landed: u64,
    pub wrecks: u64,
    /// How far settling cells had to look for room (sum and largest ring).
    pub settle_rings: u64,
    pub settle_ring_max: u64,
    /// Soft chunks smashed into pieces.
    pub shattered: u64,
    /// (Profiling) bodies set down by how long they were loose: under 1 s,
    /// 1 to 3, 3 to 10, 10 to 30, longer (game s).
    pub settled_after: [u64; 5],
}

/// Width of a physics frame, metres.
const FRAME: i64 = 16_384;

/// One physics world, centred on its frame.
struct Frame {
    phys: PhysicsWorld,
    origin: (f64, f64),
    /// Ground colliders by leaf origin, and the tick each was built.
    ground: CellMap<(ColliderHandle, RigidBodyHandle, u64)>,
    /// When each ground leaf was last near a body (unused ground is dropped later).
    ground_used: CellMap<u64>,
}

/// The frame a cell belongs to (frame (0, 0) is centred on the body's centre).
fn frame_of(c: Cell) -> Cell {
    ((c.0 + FRAME / 2).div_euclid(FRAME), (c.1 + FRAME / 2).div_euclid(FRAME))
}

pub struct Bodies {
    /// The next body's name.
    next_id: u64,
    frames: std::collections::BTreeMap<Cell, Frame>,
    dt: Real,
    loose: Vec<Loose>,
    /// Drops of liquid in flight (blasted out of vents): plain throws, not
    /// physics bodies, so there can be thousands.
    drops: Vec<Drop>,
    /// Leaves whose ground changed a little (digging nearby): rebuilt within
    /// a second. Leaves a body just left or landed in are rebuilt at once.
    soft_stale: CellSet,
    /// Solid cells next to fresh open space, to check for having been cut free.
    dirty: crate::swarm::MinCells<()>,
    /// Dirty cells that were in sight when marked: checked first.
    dirty_seen: crate::swarm::MinCells<()>,
    /// Where the last step's look through `big_dirty` stopped.
    big_cursor: Option<Cell>,
    /// Ground colliders' cells for leaves still as generated (they never change).
    untouched_vox: CellMap<Vec<IVector>>,
    slabs: Vec<Slab>,
    /// Cells to check, now and then, for big chunks cut free.
    big_dirty: std::collections::BTreeSet<Cell>,
    /// Ground a slump is about to bring down whole (a fissure charge's,
    /// see `set_holds`): where, and how far round; nothing there is looked
    /// at for chunks cut free until it is done (the cells that would have
    /// been wait in `held`).
    holds: Vec<((f64, f64), f64)>,
    held: Vec<Cell>,
    /// Cells the big search may look at now (see `break_free_big`), in
    /// sight and out of it.
    big_tokens: f64,
    far_tokens: f64,
    pub tick: u64,
    pub stats: Stats,
    /// (Profiling) seconds in: slabs, drops, ground colliders, the physics
    /// engine's step, (spare).
    pub prof: [f64; 5],
    /// Rock is only cut free where someone could see it fall (see
    /// sandbox::Attention); elsewhere the cells to check wait.
    attention: crate::sandbox::Attention,
    /// What is on screen at any zoom: thrown ground there flies.
    shown: crate::sandbox::Shown,
    /// How high anything may stand round the body, by sector (see
    /// `ceiling`; NaN until first asked).
    ceil: Vec<f32>,
    waiting: crate::sandbox::Waiting,
}

/// The open cell resting on the ground straight below (x, y), toward the
/// body's centre: where something falling from there comes to rest.
/// DFT_SLOW: what throwing cells costs (ns in all): finding the ground below, landing on it; and how many thrown.
pub static FLING_NS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
struct FlingTimer(f64);
impl std::ops::Drop for FlingTimer {
    fn drop(&mut self) {
        FLING_NS[1].fetch_add(((crate::swarm::clock() - self.0) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn ground_below(w: &World, x: f64, y: f64) -> Cell {
    let l = (x * x + y * y).sqrt().max(1.0);
    let (ux, uy) = (x / l, y / l);
    // High above the body: skip straight down to just over its surface
    // (nothing stands higher than a few metres above it).
    let top = w.planet.surface_radius(ux, uy) + 32.0;
    let (x, y, l) = if l > top { (ux * top, uy * top, top) } else { (x, y, l) };
    let mut c = (x.floor() as i64, y.floor() as i64);
    let mut r = l;
    // (Through a reader keeping the 64 x 64 leaf it last read: the cells
    // straight down nearly all share one. Looked up whole each, 937,000
    // pieces of a burnt mother swarm let fall took 190 ms of a blast's
    // setting off; the code review of 14 Dec 2026.)
    let mut rd = w.reader();
    while r > 1.0 {
        let nr = r - 0.5;
        let n = ((ux * nr).floor() as i64, (uy * nr).floor() as i64);
        if n != c {
            if rd.get(n.0, n.1) != VACUUM {
                break;
            }
            c = n;
        }
        r = nr;
    }
    c
}

/// As `ground_below`, but from inside something solid (a pile taller than
/// the room `ground_below` leaves over the surface) up to its top first:
/// from inside, `ground_below` gives the solid cell itself, and every cell
/// set down on a tall pile then searched up to a thousand places round it
/// for room (a 1 Mt blast's lost haulers, their cargo let fall: 0.8 s in
/// one step; code review, 14 Dec). Only for cells let fall (see
/// `set_down_below`): the other callers keep `ground_below`'s answer.
pub fn ground_below_open(w: &World, x: f64, y: f64) -> Cell {
    let c = ground_below(w, x, y);
    if w.material(c.0, c.1) == VACUUM {
        return c;
    }
    let l = ((c.0 as f64 + 0.5).powi(2) + (c.1 as f64 + 0.5).powi(2)).sqrt().max(1.0);
    let (ux, uy) = ((c.0 as f64 + 0.5) / l, (c.1 as f64 + 0.5) / l);
    let mut r = l;
    let mut last = c;
    let mut rd = w.reader();
    while r < l + 4096.0 {
        r += 0.5;
        let n = ((ux * r).floor() as i64, (uy * r).floor() as i64);
        if n != last {
            if rd.get(n.0, n.1) == VACUUM {
                return n;
            }
            last = n;
        }
    }
    c
}

/// Solid enough to stand on and to be cut free: solid rock (powders, liquids
/// and gases are the sandbox's business).
fn is_rock(w: &World, m: MatId) -> bool {
    m != VACUUM && w.planet.mats.get(m).state == State::Solid
}

impl Bodies {
    pub fn new(world: &World) -> Self {
        let dt = 1.0 / world.planet.mats.physics.ticks_per_s as Real;
        Bodies { next_id: 0, frames: Default::default(), dt, loose: Vec::new(), drops: Vec::new(), soft_stale: CellSet::default(), dirty: Default::default(), dirty_seen: Default::default(), big_cursor: None, untouched_vox: CellMap::default(), slabs: Vec::new(), big_dirty: Default::default(), holds: Vec::new(), held: Vec::new(), big_tokens: 0.0, far_tokens: 0.0, tick: 0, stats: Stats::default(), prof: [0.0; 5], attention: None, shown: None, ceil: Vec::new(), waiting: Default::default() }
    }

    /// The frame with key k, made on first use.
    fn frame(&mut self, k: Cell) -> &mut Frame {
        let dt = self.dt;
        self.frames.entry(k).or_insert_with(|| {
            let mut phys = PhysicsWorld::default();
            phys.gravity = Vector::ZERO;
            phys.integration_parameters.dt = dt;
            Frame { phys, origin: ((k.0 * FRAME) as f64, (k.1 * FRAME) as f64), ground: CellMap::default(), ground_used: CellMap::default() }
        })
    }

    /// Where the point `local` of a body lies, in world metres.
    fn world_point(&self, l: &Loose, local: Vector) -> (f64, f64) {
        let f = &self.frames[&l.frame];
        let p = f.phys.bodies[l.handle].position() * local;
        (p.x as f64 + f.origin.0, p.y as f64 + f.origin.1)
    }

    /// The highest anything may stand over the body's middle towards `p`:
    /// the ground as generated in its sector (of CEIL_N round the body) and
    /// CEIL_OVER_M over that for what has heaped up since, never over the
    /// highest ground anywhere. A drop well over it has nothing to hit and
    /// isn't looked along cell by cell. (Over the highest ground anywhere,
    /// as until 1 Dec, a big crater's pieces were looked along through
    /// kilometres of sky, each look working out ground as generated: 2 s of
    /// a 10 Gt blast's work.)
    fn ceiling(&mut self, w: &World, p: (f64, f64)) -> f64 {
        if self.ceil.is_empty() {
            self.ceil = vec![f32::NAN; CEIL_N];
        }
        let tau = std::f64::consts::TAU;
        let i = (((p.1.atan2(p.0) / tau).rem_euclid(1.0) * CEIL_N as f64) as usize).min(CEIL_N - 1);
        let c = self.ceil[i];
        if !c.is_nan() {
            return c as f64;
        }
        let mut hi = 0.0f64;
        for k in 0..=2 {
            let a = (i as f64 + 0.5 * k as f64) / CEIL_N as f64 * tau;
            hi = hi.max(w.planet.surface_radius(a.cos(), a.sin()));
        }
        let v = (hi + CEIL_OVER_M).min(w.planet.max_radius + 32.0);
        self.ceil[i] = v as f32;
        v
    }

    /// What is on screen at any zoom (see `sandbox::Shown`): thrown ground
    /// there flies, not only in the attention area.
    pub fn set_shown(&mut self, s: crate::sandbox::Shown) {
        self.shown = s;
    }

    /// Whether rock thrown from `c` now flies in sight (else it is set down at once).
    pub fn shown(&self, c: Cell) -> bool {
        self.shows(c)
    }

    fn shows(&self, c: Cell) -> bool {
        crate::sandbox::in_attention(self.attention, c) || crate::sandbox::in_shown(self.shown, c)
    }

    /// Where rock is cut free (None, everywhere, is the default). Checks
    /// waiting where the new area covers are done next.
    pub fn set_attention(&mut self, a: crate::sandbox::Attention) {
        if self.attention == a {
            return;
        }
        self.attention = a;
        for c in self.waiting.take_seen(a) {
            self.dirty_seen.insert(c, ());
        }
    }

    /// (Profiling) loose bodies (not wrecks), wrecks, slabs, and of the
    /// loose bodies those still now and the single cells older than 10 s.
    pub fn kinds(&self) -> (usize, usize, usize, usize, usize) {
        let w = self.loose.iter().filter(|l| l.wreck).count();
        let still = self.loose.iter().filter(|l| l.still_s > 0.0).count();
        let old = self.loose.iter().filter(|l| l.age > 100 && l.cells.len() == 1).count();
        (self.loose.len() - w, w, self.slabs.len(), still, old)
    }

    /// Bodies in the air right now.
    pub fn count(&self) -> usize {
        self.loose.len() + self.slabs.len()
    }

    /// Every body in the air that a drone could pick up (see `grab`).
    pub fn adrift(&self, w: &World) -> Vec<Adrift> {
        let mut out = Vec::with_capacity(self.loose.len());
        for l in &self.loose {
            let n = l.cells.len().max(1) as Real;
            let (mx, my) = l.cells.iter().fold((0.0, 0.0), |a, ((i, j), _)| (a.0 + *i as Real + 0.5, a.1 + *j as Real + 0.5));
            let at = self.world_point(l, Vector::new(mx / n, my / n));
            let v = self.frames[&l.frame].phys.bodies[l.handle].linvel();
            let kg = l.cells.iter().map(|c| w.planet.mats.get(c.1).density).sum();
            out.push(Adrift { id: l.id, at, vel: (v.x as f64, v.y as f64), kg });
        }
        out
    }

    /// The bodies in the air whose place is within `r` of any of `near`
    /// (judged first by where each body is, before its cells are weighed:
    /// the performance critic, 17 Dec, the whole planet's rubble walked
    /// every second for the two nearest).
    pub fn adrift_near(&self, w: &World, near: &[(f64, f64)], r: f64) -> Vec<Adrift> {
        let mut out = Vec::new();
        for l in &self.loose {
            let f = &self.frames[&l.frame];
            let t = f.phys.bodies[l.handle].translation();
            let p = (t.x as f64 + f.origin.0, t.y as f64 + f.origin.1);
            // (A body's origin lies within its own extent of its cells.)
            let slack = l.cells.len() as f64;
            if !near.iter().any(|q| (p.0 - q.0).hypot(p.1 - q.1) <= r + slack) {
                continue;
            }
            let n = l.cells.len().max(1) as Real;
            let (mx, my) = l.cells.iter().fold((0.0, 0.0), |a, ((i, j), _)| (a.0 + *i as Real + 0.5, a.1 + *j as Real + 0.5));
            let at = self.world_point(l, Vector::new(mx / n, my / n));
            let v = f.phys.bodies[l.handle].linvel();
            let kg = l.cells.iter().map(|c| w.planet.mats.get(c.1).density).sum();
            out.push(Adrift { id: l.id, at, vel: (v.x as f64, v.y as f64), kg });
        }
        out
    }

    /// A drone takes body `id` out of the air, whole: its cells' materials
    /// (booked as mined), or none if it's gone (landed, or drifted off).
    pub fn grab(&mut self, w: &mut World, id: u64) -> Vec<MatId> {
        let Some(i) = self.loose.iter().position(|l| l.id == id) else { return Vec::new() };
        let l = self.loose.remove(i);
        self.frames.get_mut(&l.frame).unwrap().phys.remove_body(l.handle);
        for &(_, m) in &l.cells {
            // (Swarm matter in flight is booked as deposited only when it
            // lands: taken out of the air first, it was never the body's.
            // Booked as mined, a wreck grabbed in flight put the books out
            // by its mass.)
            if !l.wreck {
                w.mine_aloft(m);
            }
        }
        l.cells.into_iter().map(|c| c.1).collect()
    }

    /// A drone takes up to `max_kg` of body `id` out of the air: the whole of it if it weighs no
    /// more, else its outermost cells (those with the fewest neighbours) up to that, at least one,
    /// the rest flying on as the same body (same name, place, turn and speed). Their materials
    /// (booked as mined, as `grab` books them). (Benjamin, 29 Dec: "the flock seems to be ignoring
    /// floating material even when cutters are idle": a body bigger than a cutter could take
    /// whole was never taken at all.)
    pub fn grab_part(&mut self, w: &mut World, id: u64, max_kg: f64) -> Vec<MatId> {
        let Some(i) = self.loose.iter().position(|l| l.id == id) else { return Vec::new() };
        let total: f64 = self.loose[i].cells.iter().map(|c| w.planet.mats.get(c.1).density).sum();
        if total <= max_kg || self.loose[i].cells.len() <= 1 {
            return self.grab(w, id);
        }
        let l = &self.loose[i];
        let here: std::collections::HashSet<(i32, i32)> = l.cells.iter().map(|c| c.0).collect();
        let mut order: Vec<usize> = (0..l.cells.len()).collect();
        let near = |k: usize| {
            let (x, y) = l.cells[k].0;
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|d| here.contains(&(x + d.0, y + d.1))).count()
        };
        order.sort_by_key(|&k| (near(k), l.cells[k].0));
        let (mut kg, mut take) = (0.0, Vec::new());
        for k in order {
            let d = w.planet.mats.get(l.cells[k].1).density;
            if !take.is_empty() && kg + d > max_kg {
                break;
            }
            kg += d;
            take.push(k);
        }
        take.sort_unstable();
        let l = &mut self.loose[i];
        let mut out = Vec::with_capacity(take.len());
        for &k in take.iter().rev() {
            let (_, m) = l.cells.swap_remove(k);
            if !l.wreck {
                w.mine_aloft(m);
            }
            out.push(m);
        }
        // The rest, one body still: rebuilt where it is, as it moves.
        let f = self.frames.get_mut(&l.frame).unwrap();
        let (pos, vel, spin, density) = {
            let b = &f.phys.bodies[l.handle];
            let mass: f64 = l.cells.iter().map(|c| w.planet.mats.get(c.1).density).sum();
            (*b.position(), b.linvel(), b.angvel(), (mass / l.cells.len().max(1) as f64) as Real)
        };
        f.phys.remove_body(l.handle);
        let voxels: Vec<IVector> = l.cells.iter().map(|c| IVector::new(c.0 .0, c.0 .1)).collect();
        let (handle, _) = f.phys.insert(
            RigidBodyBuilder::dynamic().pose(pos).linvel(vel).angvel(spin).ccd_enabled(true),
            ColliderBuilder::voxels(Vector::new(1.0, 1.0), &voxels).density(density).friction(0.7).restitution(0.05),
        );
        l.handle = handle;
        out
    }

    /// Body `id` taken out of the air whole and turned to energy (an
    /// accumulator's black hole): its cells booked as leaving the body
    /// (vented), as `grab` books them mined. Its mass (kg), 0 if it's gone.
    pub fn swallow(&mut self, w: &mut World, id: u64) -> f64 {
        let Some(i) = self.loose.iter().position(|l| l.id == id) else { return 0.0 };
        let l = self.loose.remove(i);
        self.frames.get_mut(&l.frame).unwrap().phys.remove_body(l.handle);
        let mut kg = 0.0;
        for &(_, m) in &l.cells {
            kg += w.planet.mats.get(m).density;
            // (A wreck in flight was never the body's: see `grab`.)
            if !l.wreck {
                w.lose_aloft(m);
            }
        }
        kg
    }

    /// Drops in flight right now.
    pub fn drops(&self) -> usize {
        self.drops.len()
    }

    /// The most cells in any one clump in the air (for the tests).
    pub fn biggest_drop(&self) -> usize {
        self.drops.iter().map(|d| d.mats.len()).max().unwrap_or(0)
    }

    /// The cells the drops in flight are in.
    pub fn drop_cells(&self) -> Vec<Cell> {
        self.drops.iter().map(|d| (d.p.0.floor() as i64, d.p.1.floor() as i64)).collect()
    }

    /// The materials of every cell the drops in flight carry (each of a
    /// clump's): their mass is booked as in the air.
    pub fn drop_mats(&self) -> Vec<MatId> {
        self.drops.iter().flat_map(|d| d.mats().iter().copied()).collect()
    }

    /// The materials of the cells of the rock bodies in the air (not drops),
    /// booked as in the air. Wrecked drones' scrap is left out: it is booked
    /// only when it lands (as deposited), so a save that counted it as lost
    /// from the air booked scrap as lost that the body never had.
    pub fn rock_aloft(&self) -> Vec<MatId> {
        let rock = self.loose.iter().filter(|l| !l.wreck).flat_map(|l| l.cells.iter().map(|c| c.1));
        rock.chain(self.slabs.iter().flat_map(|sl| sl.cells.iter().map(|c| c.1))).collect()
    }

    /// The drops in flight, for a save: where, how fast, where from, and
    /// each cell's material. (A big crater's slow ground can be up for
    /// minutes on a small body; left out of a save, it was lost from it.)
    pub fn write_drops(&self, o: &mut crate::save::W) {
        o.u64(self.drops.iter().map(|d| d.mats.len().div_ceil(CLUMP_SAVED)).sum::<usize>() as u64);
        for d in &self.drops {
            // (A save is written with every blast finished, its dome burst
            // and its kicked-up ground down: see `vent_all`, `land_hops`.
            // Should one still be waiting, it is saved as thrown out.)
            let v = if d.vent != 0 { (d.then.0 as f64, d.then.1 as f64) } else { d.v };
            for part in d.mats().chunks(CLUMP_SAVED) {
                for v in [d.p.0, d.p.1, v.0, v.1] {
                    o.f64(v);
                }
                o.i64(d.from.0);
                o.i64(d.from.1);
                o.u8(part.len() as u8);
                for &m in part {
                    o.u16(m);
                }
            }
        }
    }

    /// The drops a save had in flight, back in the air (their mass is
    /// already booked as in the air by the saved books). `mats` is how many
    /// materials the body has.
    pub fn read_drops(&mut self, r: &mut crate::save::R, mats: usize) -> Result<(), String> {
        for _ in 0..r.u64()? {
            let p = (r.f64()?, r.f64()?);
            let v = (r.f64()?, r.f64()?);
            let from = (r.i64()?, r.i64()?);
            let n = r.u8()?;
            if n == 0 || n as usize > CLUMP_MAX {
                return Err("a piece in the air in this save is broken".into());
            }
            let mut ms = Vec::with_capacity(n as usize);
            for _ in 0..n as usize {
                let m = r.u16()?;
                if m as usize >= mats {
                    return Err("a piece in the air in this save is broken".into());
                }
                ms.push(m);
            }
            // (The pieces of one clump, saved side by side, joined again:
            // apart, a 32 x 32 clump came back as 43, and a big crater's
            // ground in the air as over a million pieces.)
            if let Some(last) = self.drops.last_mut().filter(|d| d.p == p && d.v == v && d.from == from && d.mats.len() + ms.len() <= CLUMP_MAX) {
                let mut all: Vec<MatId> = last.mats.to_vec();
                all.extend_from_slice(&ms);
                last.top = commonest(&all);
                last.mats = all.into();
                continue;
            }
            self.drops.push(Drop { p, v, from, top: commonest(&ms), mats: ms.into(), fall: 0.0, vent: 0, then: (0.0, 0.0) });
        }
        Ok(())
    }

    /// A cell next to `c` just opened: check its solid neighbours for being cut free.
    pub fn opened(&mut self, c: Cell) {
        self.opened_where(c, |_| true);
    }

    /// As `opened`, looking only round `c` at rock: only rock can have been
    /// cut free (the search starting from anything else gives up at once).
    /// Every cell emptied passes through here, water running off a cell
    /// at a time among them: its neighbours, nearly all water, were queued
    /// in their millions only to be thrown out.
    pub fn opened_in(&mut self, w: &World, c: Cell) {
        let mut rd = w.reader();
        self.opened_where(c, |n| is_rock(w, rd.get(n.0, n.1)));
    }

    fn opened_where(&mut self, c: Cell, mut rock: impl FnMut(Cell) -> bool) {
        self.soft_stale.insert((c.0.div_euclid(LEAF) * LEAF, c.1.div_euclid(LEAF) * LEAF));
        let seen = crate::sandbox::in_attention(self.attention, c);
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (c.0 + d.0, c.1 + d.1);
            if !rock(n) {
                continue;
            }
            if seen {
                self.dirty_seen.insert(n, ());
            } else {
                self.dirty.insert(n, ());
            }
        }
    }

    /// The cells of every body in the air, with their materials (for drawing).
    /// Every cell in the air as it should be drawn: smoothly placed and
    /// turned with its body, with the cell it was cut from.
    pub fn drawn(&self) -> Vec<AirCell> {
        let mut out = Vec::new();
        for l in &self.loose {
            let o = self.world_point(l, Vector::new(0.0, 0.0));
            let e = self.world_point(l, Vector::new(1.0, 0.0));
            let angle = (e.1 - o.1).atan2(e.0 - o.0) as f32;
            // (Each cell moves as its point of the body does: the body's
            // own speed plus its turn about its middle.)
            let f = &self.frames[&l.frame];
            let b = &f.phys.bodies[l.handle];
            let (v, w, c) = (b.linvel(), b.angvel(), b.center_of_mass());
            let (cx, cy) = (c.x as f64 + f.origin.0, c.y as f64 + f.origin.1);
            for ((i, j), m) in &l.cells {
                let p = self.world_point(l, Vector::new(*i as Real + 0.5, *j as Real + 0.5));
                let (rx, ry) = ((p.0 - cx) as f32, (p.1 - cy) as f32);
                out.push(AirCell { x: p.0, y: p.1, angle, home: (l.origin.0 + *i as i64, l.origin.1 + *j as i64), m: *m, vx: v.x as f32 - w as f32 * ry, vy: v.y as f32 + w as f32 * rx, spin: w as f32, between: false, size: 1 });
            }
        }
        // A clump is drawn as its cells heaped in a square round where it
        // is, each in its own material (one big square of the first one's
        // colour read as a single magnified cell). Zoomed out so far that
        // the clump is a pixel or two, it is one square of its side, in its
        // commonest material: the level of detail of ground in the air (a
        // 1 Gt crater's few million cells drawn one by one, Benjamin, 1 Dec).
        // (Only those on screen, with its margin, when there is a screen: a
        // big crater's ground flies far off it. Listing the squares is the
        // simulation thread's biggest cost after a 1 Gt blast close in, about
        // 15 ms a tick for its rising dome's 380,000, outside its steps; on
        // all cores it was hardly faster, being mostly the memory.)
        let shown = self.shown;
        let on_screen = |p: (f64, f64), r: f64| match shown {
            Some(([x0, x1, y0, y1], _)) => p.0 + r >= x0 as f64 && p.0 - r < x1 as f64 && p.1 + r >= y0 as f64 && p.1 - r < y1 as f64,
            None => true,
        };
        for d in &self.drops {
            let n = d.mats.len();
            let side = (n as f64).sqrt().ceil().max(1.0) as usize;
            if !on_screen(d.p, side as f64) {
                continue;
            }
            let half = (side as f64 - 1.0) * 0.5;
            // The screen's block where it is (about a pixel; 1 close in, or
            // out of sight): squares that size, each one of its cells'
            // material, as many as cover the clump. (Every cell of a 1 Gt
            // crater's clumps drawn on its own at 2 m a pixel was 1.9 million
            // squares listed a tick, a 106 ms frame, 1 Dec.)
            let c = (d.p.0.floor() as i64, d.p.1.floor() as i64);
            let b = if crate::sandbox::in_shown(shown, c) { shown.map_or(1, |s| s.1) } else { 1 };
            let mut q = 1usize;
            while 2 * q <= (b.max(1) as usize).min(side) {
                q *= 2;
            }
            if q > 1 {
                if q >= side {
                    out.push(AirCell { x: d.p.0, y: d.p.1, angle: 0.0, home: d.from, m: d.top, vx: d.v.0 as f32, vy: d.v.1 as f32, spin: 0.0, between: false, size: side as u8 });
                    continue;
                }
                let per = side.div_ceil(q);
                for sy in 0..per {
                    for sx in 0..per {
                        let k = sy * q * side + sx * q;
                        let Some(&m) = d.mats.get(k) else { continue };
                        let (gx, gy) = ((sx * q) as f64 + 0.5 * (q as f64 - 1.0) - half, (sy * q) as f64 + 0.5 * (q as f64 - 1.0) - half);
                        let home = (d.from.0 + (sx * q) as i64, d.from.1 + (sy * q) as i64);
                        out.push(AirCell { x: d.p.0 + gx, y: d.p.1 + gy, angle: 0.0, home, m, vx: d.v.0 as f32, vy: d.v.1 as f32, spin: 0.0, between: false, size: q as u8 });
                    }
                }
                continue;
            }
            for (k, &m) in d.mats().iter().enumerate() {
                let (gx, gy) = ((k % side) as f64 - half, (k / side) as f64 - half);
                let home = (d.from.0 + (k % side) as i64, d.from.1 + (k / side) as i64);
                out.push(AirCell { x: d.p.0 + gx, y: d.p.1 + gy, angle: 0.0, home, m, vx: d.v.0 as f32, vy: d.v.1 as f32, spin: 0.0, between: false, size: 1 });
            }
        }
        for sl in &self.slabs {
            for ((i, j), m) in &sl.cells {
                let home = (sl.origin.0 + *i as i64, sl.origin.1 + *j as i64);
                out.push(AirCell { x: home.0 as f64 + 0.5 + sl.pos.0, y: home.1 as f64 + 0.5 + sl.pos.1, angle: 0.0, home, m: *m, vx: sl.vel.0 as f32, vy: sl.vel.1 as f32, spin: 0.0, between: false, size: 1 });
            }
        }
        out
    }

    pub fn cells(&self) -> Vec<(Cell, MatId)> {
        let mut out = Vec::new();
        for l in &self.loose {
            for ((i, j), m) in &l.cells {
                let p = self.world_point(l, Vector::new(*i as Real + 0.5, *j as Real + 0.5));
                out.push(((p.0.floor() as i64, p.1.floor() as i64), *m));
            }
        }
        for sl in &self.slabs {
            for ((i, j), m) in &sl.cells {
                out.push(((sl.origin.0 + *i as i64 + sl.at.0, sl.origin.1 + *j as i64 + sl.at.1), *m));
            }
        }
        out
    }

    /// Find the island of solid rock containing `start`, if it is small enough
    /// to have been cut free. `attached` collects cells known to hold fast.
    fn island(w: &World, start: Cell, limit: usize, attached: &mut CellSet, flying: &dyn Fn(Cell) -> bool) -> Option<Vec<Cell>> {
        let mut rd = w.reader();
        if attached.contains(&start) || !is_rock(w, rd.get(start.0, start.1)) || anchored(w, start) {
            return None;
        }
        let mut seen = CellSet::default();
        let mut stack = vec![start];
        seen.insert(start);
        while let Some(c) = stack.pop() {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + d.0, c.1 + d.1);
                if seen.contains(&n) {
                    continue;
                }
                // Reaching ground nothing has touched yet (still as the
                // generator made it) means reaching the bulk of the body.
                if attached.contains(&n) || !w.in_bounds(n.0, n.1) || !rd.touched(n.0, n.1) || flying(n) || anchored(w, n) {
                    attached.extend(seen);
                    return None;
                }
                if !is_rock(w, rd.get(n.0, n.1)) {
                    continue;
                }
                seen.insert(n);
                if seen.len() > limit {
                    attached.extend(seen);
                    return None;
                }
                stack.push(n);
            }
        }
        let mut cells: Vec<Cell> = seen.into_iter().collect();
        cells.sort();
        Some(cells)
    }

    /// Lift these grid cells into a new body. Returns the cells lifted.
    fn launch_spinning(&mut self, w: &mut World, cells: &[Cell], wreck: Option<MatId>, vel: Vector, spin: Real) -> Vec<Cell> {
        let mut out = Vec::new();
        for &c in cells {
            let m = match wreck {
                Some(m) => m,
                None => match w.lift_cell(c.0, c.1) {
                    Some(m) => m,
                    None => continue,
                },
            };
            self.stale(c);
            out.push((c, m));
        }
        self.launch_lifted(w, &out, wreck.is_some(), vel, spin);
        cells.to_vec()
    }

    /// Make a tumbling body of cells already out of the grid.
    fn launch_lifted(&mut self, w: &World, cells: &[(Cell, MatId)], wreck: bool, vel: Vector, spin: Real) {
        if cells.is_empty() {
            return;
        }
        let (mut sx, mut sy) = (0i64, 0i64);
        for (c, _) in cells {
            sx += c.0;
            sy += c.1;
        }
        let n = cells.len() as i64;
        let origin = (sx.div_euclid(n), sy.div_euclid(n));
        let mut local = Vec::new();
        let mut voxels = Vec::new();
        let mut mass = 0.0;
        for &(c, m) in cells {
            let off = ((c.0 - origin.0) as i32, (c.1 - origin.1) as i32);
            local.push((off, m));
            voxels.push(IVector::new(off.0, off.1));
            mass += w.planet.mats.get(m).density;
        }
        let density = (mass / local.len() as f64) as Real;
        let soft = !wreck && mean_hardness(w, local.iter().map(|c| c.1)) <= SOFT;
        let fk = frame_of(origin);
        let f = self.frame(fk);
        let at = ((origin.0 as f64 - f.origin.0) as Real, (origin.1 as f64 - f.origin.1) as Real);
        let (handle, _) = f.phys.insert(
            RigidBodyBuilder::dynamic().translation(Vector::new(at.0, at.1)).linvel(vel).angvel(spin).ccd_enabled(true),
            ColliderBuilder::voxels(Vector::new(1.0, 1.0), &voxels).density(density).friction(0.7).restitution(0.05),
        );
        let speed = (vel.x * vel.x + vel.y * vel.y).sqrt() as f64;
        let gouge_left = local.len() / 3;
        let id = self.next_id;
        self.next_id += 1;
        self.loose.push(Loose { id, frame: fk, origin, handle, cells: local, still_s: 0.0, wreck, soft, last_speed: speed, gouge_left, age: 0, vent: 0, then: (0.0, 0.0, 0.0) });
    }

    /// The ground covering cell c changed a little: rebuild it within a second.
    pub fn touched(&mut self, c: Cell) {
        self.soft_stale.insert((c.0.div_euclid(LEAF) * LEAF, c.1.div_euclid(LEAF) * LEAF));
    }

    /// Ground fell away from under cell c in bulk (a slump, a falling
    /// column): its collider is rebuilt at once, not when next due as for
    /// ground dug a little at a time (`touched`), so what rests on it falls
    /// with it. (Heaved ground that had come down on ground then slumping
    /// rested on the old ground's collider, in the air, for seconds; 29 Nov.)
    pub fn ground_fell(&mut self, c: Cell) {
        if !self.frames.is_empty() {
            self.stale(c);
        }
    }

    /// The ground collider covering cell c no longer matches the grid: rebuild it now.
    fn stale(&mut self, c: Cell) {
        let k = (c.0.div_euclid(LEAF) * LEAF, c.1.div_euclid(LEAF) * LEAF);
        for f in self.frames.values_mut() {
            if let Some(g) = f.ground.get_mut(&k) {
                g.2 = 0;
            }
        }
    }

    /// A wrecked drone at (x, y) becomes a cell of drone scrap in the nearest
    /// open cell (matter from the swarm, booked as deposited). Scrap is loose,
    /// so the sandbox lets it fall and pile up. Returns where it went.
    pub fn wreck(&mut self, w: &mut World, x: f64, y: f64) -> Option<Cell> {
        let scrap = w.planet.mats.id("drone-scrap").unwrap();
        // It falls: set down on the ground below, not left hanging in the air.
        let c = ground_below(w, x, y);
        self.stats.wrecks += 1;
        for ring in 0..16i64 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if (dx.abs() == ring || dy.abs() == ring) && w.deposit_cell(c.0 + dx, c.1 + dy, scrap) {
                        return Some((c.0 + dx, c.1 + dy));
                    }
                }
            }
        }
        None
    }

    /// Debris thrown out by an explosion: one cell of `m`, not yet in the
    /// grid, at `at` flying at `vel`. In sight (and with room) it tumbles as
    /// a body and lands where it falls; otherwise it is set straight into the
    /// nearest open cell (and falls from there if it is powder). Returns the
    /// cell it was set into, if it was.
    pub fn fling(&mut self, w: &mut World, at: (f64, f64), m: MatId, vel: (f64, f64)) -> Option<Cell> {
        FLING_NS[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let c = (at.0.floor() as i64, at.1.floor() as i64);
        if self.loose.len() < MAX_LOOSE && self.shows(c) && w.material(c.0, c.1) == VACUUM && w.in_bounds(c.0, c.1) {
            let spin = ((c.0 * 31 + c.1 * 17).rem_euclid(13) as Real - 6.0) * 0.8;
            self.launch_lifted(w, &[(c, m)], true, Vector::new(vel.0 as Real, vel.1 as Real), spin);
            return None;
        }
        // Out of sight (or too much in the air): it lands on the ground below.
        let q0 = crate::swarm::clock();
        let c = ground_below(w, at.0, at.1);
        FLING_NS[0].fetch_add(((crate::swarm::clock() - q0) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
        let q1 = crate::swarm::clock();
        let _q = FlingTimer(q1);
        for ring in 0..16i64 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if (dx.abs() == ring || dy.abs() == ring) && w.deposit_cell(c.0 + dx, c.1 + dy, m) {
                        return Some((c.0 + dx, c.1 + dy));
                    }
                }
            }
        }
        None
    }

    /// One cell of `m`, not yet in the grid, set down on the ground below
    /// `at` (the nearest open cell to it), as `fling` does out of sight.
    pub fn set_down_below(&mut self, w: &mut World, at: (f64, f64), m: MatId) -> Option<Cell> {
        let c = ground_below_open(w, at.0, at.1);
        for ring in 0..16i64 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if (dx.abs() == ring || dy.abs() == ring) && w.deposit_cell(c.0 + dx, c.1 + dy, m) {
                        return Some((c.0 + dx, c.1 + dy));
                    }
                }
            }
        }
        None
    }

    /// A piece of rock still in the ground (`cells`, joined up) thrown out
    /// whole by a blast, as one tumbling body flying at `vel` (m/s) and
    /// turning at `spin` (radians a second): lifted out of the grid as a
    /// chunk that breaks free is (booked as in the air until it lands), but
    /// only in sight and while there is room for another body. (The blast
    /// throws none bigger than `island_max_cells`, as a chunk bigger than
    /// that breaking free moves as a slab, and a slab sheds a piece every
    /// so often as it moves: a fast one drifting off a small body for
    /// minutes shed hundreds of them.) Returns the cells lifted (none if it
    /// wasn't).
    /// `then`: rising with the dome of blast `then.0` (see `Flight`), it is
    /// thrown at `then.1`, turning at `then.2`, when that bursts.
    pub fn throw_chunk(&mut self, w: &mut World, cells: &[Cell], vel: (f64, f64), spin: f64, then: Option<(u32, (f64, f64), f64)>) -> Vec<Cell> {
        let Some(&first) = cells.first() else { return Vec::new() };
        if self.loose.len() >= MAX_LOOSE || !self.shows(first) {
            return Vec::new();
        }
        let mut lifted = Vec::with_capacity(cells.len());
        for &c in cells {
            if !is_rock(w, w.material(c.0, c.1)) {
                continue;
            }
            let Some(m) = w.lift_cell(c.0, c.1) else { continue };
            self.stale(c);
            lifted.push((c, m));
        }
        let n = self.loose.len();
        self.launch_lifted(w, &lifted, false, Vector::new(vel.0 as Real, vel.1 as Real), spin as Real);
        if let (Some((key, v, s)), Some(l)) = (then, self.loose.get_mut(n)) {
            l.vent = key;
            l.then = (v.0 as f32, v.1 as f32, s as f32);
        }
        self.stats.broken_free += 1;
        self.stats.cells_lifted += lifted.len() as u64;
        lifted.into_iter().map(|c| c.0).collect()
    }

    /// A cell already lifted out of the ground (booked as in the air) thrown
    /// from `at` at `vel`: liquid blasted out of a pressurised hole. In sight
    /// it flies as a drop and lands where it falls; otherwise (or with too
    /// many in the air) it is set straight down where it would come down.
    /// Returns the cell it was set into, if it was.
    pub fn throw(&mut self, w: &mut World, at: (f64, f64), m: MatId, vel: (f64, f64)) -> Option<Cell> {
        let mut out = Vec::new();
        self.throw_clump(w, at, &[m], vel, &mut out);
        out.first().map(|t| t.0)
    }

    /// As `throw`, for a clump of up to CLUMP_MAX cells already lifted out of
    /// the ground, flying as one piece; set straight down, it lands as a
    /// small pile. The cells set down are added to `out`.
    pub fn throw_clump(&mut self, w: &mut World, at: (f64, f64), mats: &[MatId], vel: (f64, f64), out: &mut Vec<(Cell, MatId)>) {
        self.throw_flight(w, at, mats, vel, Flight::default(), out);
    }

    /// As `throw_clump`, flying as `how` says (see `Flight`). Set straight
    /// down, a piece kicked up lands right under where it is, and one
    /// rising with a dome where its burst would throw it.
    pub fn throw_flight(&mut self, w: &mut World, at: (f64, f64), mats: &[MatId], vel: (f64, f64), how: Flight, out: &mut Vec<(Cell, MatId)>) {
        debug_assert!(!mats.is_empty() && mats.len() <= CLUMP_MAX);
        let c = (at.0.floor() as i64, at.1.floor() as i64);
        if self.drops.len() < MAX_DROPS && self.shows(c) && w.material(c.0, c.1) == VACUUM {
            self.drops.push(Drop { p: at, v: vel, from: c, top: commonest(mats), mats: mats.into(), fall: how.fall as f32, vent: how.vent, then: (how.then.0 as f32, how.then.1 as f32) });
            return;
        }
        land_flown(w, at, mats, vel, how, out);
    }

    /// The dome of blast `key` bursts: every piece rising with it takes the
    /// velocity its burst throws it at (drops, and rock bodies with their
    /// turn). Returns how many there were.
    pub fn vent(&mut self, key: u32) -> usize {
        let mut n = 0;
        for d in self.drops.iter_mut().filter(|d| d.vent != 0 && d.vent == key) {
            d.v = (d.then.0 as f64, d.then.1 as f64);
            d.vent = 0;
            n += 1;
        }
        for l in self.loose.iter_mut().filter(|l| l.vent != 0 && l.vent == key) {
            let b = &mut self.frames.get_mut(&l.frame).unwrap().phys.bodies[l.handle];
            b.set_linvel(Vector::new(l.then.0, l.then.1), true);
            b.set_angvel(l.then.2, true);
            l.vent = 0;
            n += 1;
        }
        n
    }

    /// Every dome still rising bursts now (a save keeps none waiting).
    pub fn vent_all(&mut self) {
        let mut keys: Vec<u32> = self.drops.iter().map(|d| d.vent).chain(self.loose.iter().map(|l| l.vent)).filter(|&k| k != 0).collect();
        keys.sort_unstable();
        keys.dedup();
        for k in keys {
            self.vent(k);
        }
    }

    /// Ground kicked up by a blast and still in the air comes down at once,
    /// right under where it is (a save keeps no pull of its own: see
    /// `Flight::fall`). What was set down goes into `out`.
    pub fn land_hops(&mut self, w: &mut World, out: &mut Vec<(Cell, MatId)>) {
        let mut i = 0;
        while i < self.drops.len() {
            if self.drops[i].fall > 0.0 {
                let d = self.drops.swap_remove(i);
                pile(w, ground_below(w, d.p.0, d.p.1), d.mats(), out);
            } else {
                i += 1;
            }
        }
    }

    /// Pieces in the air that a blast's dome still carries (see `vent`).
    pub fn rising(&self) -> usize {
        self.drops.iter().filter(|d| d.vent != 0).count() + self.loose.iter().filter(|l| l.vent != 0).count()
    }

    /// Pieces of kicked-up ground in the air (see `Flight::fall`).
    /// The drops thrown by a blast (not kicked-up ground, nor still rising
    /// with a dome) in the air now: their places, velocities and how many
    /// cells each is (for the tests).
    pub fn flying(&self) -> Vec<((f64, f64), (f64, f64), usize)> {
        self.drops.iter().filter(|d| d.fall <= 0.0 && d.vent == 0).map(|d| (d.p, d.v, d.mats.len())).collect()
    }

    pub fn hopping(&self) -> usize {
        self.drops.iter().filter(|d| d.fall > 0.0).count()
    }

    /// The fastest of the drops in the air (m/s): of all, of those still
    /// rising with a dome, and of the kicked-up ground (for the tests).
    pub fn fastest(&self) -> (f64, f64, f64) {
        let sp = |d: &Drop| d.v.0.hypot(d.v.1);
        let all = self.drops.iter().map(sp).fold(0.0, f64::max);
        let dome = self.drops.iter().filter(|d| d.vent != 0).map(sp).fold(0.0, f64::max);
        let hop = self.drops.iter().filter(|d| d.fall > 0.0).map(sp).fold(0.0, f64::max);
        (all, dome, hop)
    }

    /// Move the drops in flight one tick; set down those that hit something.
    fn step_drops(&mut self, w: &mut World, ev: &mut Events, dt: f64) {
        let far = w.planet.max_radius * 3.0;
        // (Rubble can heap a little over the highest ground the body was
        // made with.)
        let clear2 = (w.planet.max_radius + 32.0).powi(2);
        let mut set_down = 0;
        let mut i = 0;
        // Clumps that hit something this tick, set down after all have
        // moved (see below).
        let mut hits: Vec<(Cell, Drop)> = Vec::new();
        while i < self.drops.len() {
            let d = self.drops[i].clone();
            let c0 = (d.p.0.floor() as i64, d.p.1.floor() as i64);
            // Out of sight (the view moved away, or zoomed out): down at once
            // where it would land, up to LAND_UNSEEN a tick (each is a look
            // down to the ground somewhere else, often ground not made yet:
            // a screen's worth of a big crater all at once was a 200 to 400
            // ms tick). The rest wait where they are, out of sight, for a
            // later tick.
            if !self.shows(c0) {
                if set_down < LAND_UNSEEN {
                    set_down += 1;
                    self.drops.swap_remove(i);
                    let how = Flight { fall: d.fall as f64, vent: d.vent, then: (d.then.0 as f64, d.then.1 as f64) };
                    land_flown(w, d.p, d.mats(), d.v, how, &mut ev.landed);
                } else {
                    i += 1;
                }
                continue;
            }
            let mut a = pull(&w.planet, d.p.0, d.p.1);
            if d.fall > 0.0 {
                let r = (d.p.0 * d.p.0 + d.p.1 * d.p.1).sqrt().max(1.0);
                let f = d.fall as f64 / r;
                a = (a.0 - d.p.0 * f, a.1 - d.p.1 * f);
            }
            let v = (d.v.0 + a.0 * dt, d.v.1 + a.1 * dt);
            let to = (d.p.0 + v.0 * dt, d.p.1 + v.1 * dt);
            // Well over the ground and going up faster than the body's
            // escape speed there, it never comes back: lost now, not once
            // it has drifted out to three radii minutes later (until then it
            // took up room among the drops in flight). (Not a piece rising
            // with a dome: its speed is not its own until the dome bursts,
            // and a big dome over high ground rose past where this looks.)
            let r2 = to.0 * to.0 + to.1 * to.1;
            if d.vent == 0 && r2 > clear2 && to.0 * v.0 + to.1 * v.1 > 0.0 && v.0 * v.0 + v.1 * v.1 >= 2.0 * (a.0 * a.0 + a.1 * a.1).sqrt() * (d.p.0 * d.p.0 + d.p.1 * d.p.1).sqrt() {
                self.drops.swap_remove(i);
                for &m in d.mats() {
                    w.lose_aloft(m);
                }
                continue;
            }
            if r2.sqrt() > far {
                self.drops.swap_remove(i);
                for &m in d.mats() {
                    w.lose_aloft(m);
                }
                continue;
            }
            // Along the way a metre at a time: the last open cell before
            // anything in the way is where it lands. Well over the highest
            // ground there is nothing to hit, and it isn't looked along (a
            // big crater's fast pieces spend most of their flight up there).
            // Past the edge of the world's grid there is nothing either: it
            // flies on (until 27 Nov it stopped there, and a big crater's
            // ground was left heaped at the edge of the grid, in space).
            let mut last = c0;
            let mut hit = false;
            let top = self.ceiling(w, d.p).max(self.ceiling(w, to)).powi(2);
            if d.p.0 * d.p.0 + d.p.1 * d.p.1 < top || to.0 * to.0 + to.1 * to.1 < top {
                let len = ((to.0 - d.p.0).powi(2) + (to.1 - d.p.1).powi(2)).sqrt();
                let n = (len.ceil() as usize).max(1);
                for k in 1..=n {
                    let t = k as f64 / n as f64;
                    let p = ((d.p.0 + (to.0 - d.p.0) * t).floor() as i64, (d.p.1 + (to.1 - d.p.1) * t).floor() as i64);
                    if p == last {
                        continue;
                    }
                    if w.in_bounds(p.0, p.1) && w.material(p.0, p.1) != VACUUM {
                        hit = true;
                        break;
                    }
                    last = p;
                }
            }
            // A piece of a dome that meets anything while it rises stops
            // there and waits for the dome to burst (the dome is pushed up
            // as one by its gas; set down, it piled up in the air against a
            // steep slope beside a big crater, and the dome under it piled
            // up against that, roofing the crater over).
            if hit && d.vent != 0 {
                self.drops[i].v = (0.0, 0.0);
                i += 1;
                continue;
            }
            if hit {
                self.drops.swap_remove(i);
                if d.mats.len() > 1 {
                    hits.push((last, d));
                } else {
                    pile(w, last, d.mats(), &mut ev.landed);
                }
                continue;
            }
            self.drops[i].p = to;
            self.drops[i].v = v;
            i += 1;
        }
        // (At most LAND_CELLS_MAX cells set down a tick: the rest wait a tick
        // where they were, and hit again: a safety net. A 10 Gt dome thrown
        // into its own rim, by a bug, set 7.7 million cells down in four
        // ticks, steps of 1 to 3.4 s; capped, steps of 0.5 to 0.8 s.)
        let mut cells = 0usize;
        let mut k = 0;
        while k < hits.len() && cells < LAND_CELLS_MAX {
            cells += hits[k].1.mats.len();
            k += 1;
        }
        for (_, d) in hits.drain(k..) {
            self.drops.push(d);
        }
        if !hits.is_empty() {
            let mut probe = Vec::with_capacity(hits.len() * 4);
            for (c, d) in &hits {
                // (Out to where it may slide to: see `pile_spread`.)
                let r = 16i64.max(3 * (d.mats.len() as f64).sqrt().ceil() as i64) + SPREAD_MAX as i64;
                for (dx, dy) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
                    probe.push((c.0 + dx, c.1 + dy));
                }
            }
            probe.sort_unstable();
            probe.dedup();
            w.prepare_leaves(&probe);
            for (c, d) in hits {
                let v = (d.v.0 as f64, d.v.1 as f64);
                pile_spread(w, c, d.mats(), v, &mut ev.landed);
            }
        }
    }

    /// Ground about to slump whole (a fissure charge's: where and how far
    /// round). Bits of rock on soil there were taken for chunks cut free as
    /// the ground under them was worked on, lifted, and left resting in the
    /// air as the ground sank from under them (29 Nov); the slump brings
    /// them down with it. Once none are left, what waited is looked at.
    pub fn set_holds(&mut self, holds: Vec<((f64, f64), f64)>) {
        if holds.is_empty() && !self.held.is_empty() {
            self.big_dirty.extend(self.held.drain(..));
        }
        self.holds = holds;
    }

    fn in_hold(&self, c: Cell) -> bool {
        let (x, y) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
        self.holds.iter().any(|&((hx, hy), r)| (x - hx).hypot(y - hy) < r)
    }

    /// Check the dirty cells for islands cut free and lift them. Returns the
    /// cells that left the grid.
    pub fn break_free(&mut self, w: &mut World) -> Vec<Cell> {
        self.break_free_with(w, &|_| false)
    }

    /// As `break_free`, with `flying` the cells of ground falling through
    /// the air in bulk (see pour.rs): rock touching them is taken as still
    /// held up (as by a column falling in the grid, still there while it
    /// moves), and is looked at again once it has come down (its old cells
    /// opened then). Taken as gone, rock lying on rubble pouring away was
    /// cut free while it fell, again and again over a few blasts in one
    /// place (29 Nov).
    pub fn break_free_with(&mut self, w: &mut World, flying: &dyn Fn(Cell) -> bool) -> Vec<Cell> {
        if self.dirty.is_empty() && self.dirty_seen.is_empty() {
            return Vec::new();
        }
        let limit = w.planet.mats.physics.island_max_cells;
        // A few hundred a step at most, lowest first (after the view moves,
        // or with a huge swarm cutting, many wait): the rest wait for the
        // next steps. (Kept in order, so taking them costs nothing extra
        // however many wait.)
        const MAX_STARTS: usize = 500;
        // Those in sight first: with a huge swarm digging everywhere, cells
        // out of sight could otherwise hold up what's on screen for a minute.
        // (Out of sight they only go to wait, which is cheap: many a step.)
        let mut starts: Vec<Cell> = Vec::with_capacity(MAX_STARTS.min(self.dirty.len()));
        while starts.len() < MAX_STARTS {
            let Some(((), c)) = self.dirty_seen.pop_first() else { break };
            self.dirty.remove(&c);
            starts.push(c);
        }
        // Out of sight, as many again are checked the same way (what comes
        // loose there is set straight down on the ground below it, see
        // `step`, so nothing hangs in the air until someone looks); beyond
        // that they wait to be seen.
        let mut aside = 0;
        let mut far = 0;
        while starts.len() < 2 * MAX_STARTS && aside < 20 * MAX_STARTS {
            let Some(((), c)) = self.dirty.pop_first() else { break };
            if !crate::sandbox::in_attention(self.attention, c) {
                if far < FAR_STARTS {
                    far += 1;
                    starts.push(c);
                    continue;
                }
                self.waiting.add(c);
                self.big_dirty.insert(c);
                aside += 1;
                continue;
            }
            starts.push(c);
        }
        starts.sort();
        let mut attached = CellSet::default();
        let mut lifted = Vec::new();
        for s in starts {
            if !self.holds.is_empty() && self.in_hold(s) {
                self.held.push(s);
                continue;
            }
            if !attached.contains(&s) {
                // (It may be part of a chunk too big for this quick search.)
                self.big_dirty.insert(s);
            }
            if let Some(cells) = Self::island(w, s, limit, &mut attached, flying) {
                // Specks too small to matter cling where they are.
                if cells.len() < w.planet.mats.physics.island_min_cells {
                    attached.extend(cells);
                    continue;
                }
                let (v, spin) = orphan_push(cells[0], w.planet.mats.physics.chunk_kick_m_s, cells.len());
                let out = self.launch_spinning(w, &cells, None, Vector::new(v.0 as Real, v.1 as Real), spin as Real);
                self.stats.broken_free += 1;
                self.stats.cells_lifted += out.len() as u64;
                lifted.extend(out);
            }
        }
        lifted
    }

    /// The slower search for big chunks cut free (up to `slab_max_cells`),
    /// over the cells set aside by `break_free`, within a budget of cells
    /// looked at. Returns the cells that left the grid.
    pub fn break_free_big(&mut self, w: &mut World) -> Vec<Cell> {
        self.break_free_big_with(w, &|_| false)
    }

    /// As `break_free_big`, with `flying` as for `break_free_with`.
    pub fn break_free_big_with(&mut self, w: &mut World, flying: &dyn Fn(Cell) -> bool) -> Vec<Cell> {
        if self.big_dirty.is_empty() {
            return Vec::new();
        }
        let phys = w.planet.mats.physics.clone();
        // A steady allowance of cells to look at (150,000 every slab_check_s
        // in sight; out of sight a tenth, and no search for rock hanging by
        // a thread, the costly part: what comes loose there still falls,
        // only less of it, and later). It is spent as soon as there is
        // enough for one whole search, so the work comes in small pieces
        // every few steps rather than one long pause.
        let per_tick = 1.0 / (phys.slab_check_s * phys.ticks_per_s).max(1.0);
        self.big_tokens = (self.big_tokens + 150_000.0 * per_tick).min(60_000.0);
        self.far_tokens = (self.far_tokens + 15_000.0 * per_tick).min(30_000.0);
        let need = phys.slab_max_cells as f64;
        if self.big_tokens < need && self.far_tokens < need {
            return Vec::new();
        }
        let mut attached = CellSet::default();
        let mut lifted = Vec::new();
        let mut budget: usize = if self.big_tokens >= need { self.big_tokens as usize } else { 0 };
        let mut far_budget: usize = if self.far_tokens >= need { self.far_tokens as usize } else { 0 };
        let (b0, f0) = (budget, far_budget);
        // Through the waiting cells in order, a few at a time (copying the
        // whole set every step was costly with a big swarm digging).
        // (It carries on each step from where the last stopped, and looks at
        // no more than BIG_SCAN waiting cells a step: with a huge swarm
        // digging there can be twenty thousand.)
        let mut cursor: Option<Cell> = self.big_cursor;
        let mut scanned = 0usize;
        let mut wrapped = false;
        'all: loop {
            if scanned >= BIG_SCAN {
                break;
            }
            let chunk: Vec<Cell> = match cursor {
                None => self.big_dirty.iter().take(64).copied().collect(),
                Some(c) => self.big_dirty.range((std::ops::Bound::Excluded(c), std::ops::Bound::Unbounded)).take(64).copied().collect(),
            };
            let Some(&last) = chunk.last() else {
                if wrapped || cursor.is_none() {
                    cursor = None;
                    break;
                }
                wrapped = true;
                cursor = None;
                continue;
            };
            scanned += chunk.len();
            cursor = Some(last);
            for s in chunk {
                let seen = crate::sandbox::in_attention(self.attention, s);
                // Only start a search there is enough left to finish.
                let enough = need as usize;
                if (seen && budget < enough) || (!seen && far_budget < enough) {
                    if budget < enough && far_budget < enough {
                        break 'all;
                    }
                    continue;
                }
                self.big_dirty.remove(&s);
                if !self.holds.is_empty() && self.in_hold(s) {
                    self.held.push(s);
                    continue;
                }
                let b = if seen { &mut budget } else { &mut far_budget };
                // (No chunk bigger than a 64th of the body: on the 100 m tutorial asteroid, smaller
                // in all than `slab_max_cells`, the whole body was one "chunk cut free" and slid
                // away, crushing every cutter on it; with a quarter, its thinned shell broke into
                // slabs that crushed nine cutters in ten at a drift (a slab crushes once speed
                // times the root of its cells passes 12). Bodies over 640 m are as before.)
                let most = phys.slab_max_cells.min((std::f64::consts::PI * w.planet.radius * w.planet.radius / 64.0) as usize).max(phys.island_max_cells);
                // Hanging by a thread: rock held on only through strips one cell
                // wide may snap, the likelier the heavier it is for its hardness.
                let found = match Self::island_whole(w, s, most, &mut attached, b, flying) {
                    Some(c) => Some(c),
                    None if !seen => None,
                    None => Self::island_necked(w, s, most, b).filter(|c| {
                        let h = mean_hardness(w, c.iter().map(|x| w.material(x.0, x.1))).max(1.0);
                        let p = (c.len() as f64 / (NECK_CELLS_PER_HARDNESS * h)).clamp(0.05, 1.0);
                        crate::noise::unit(crate::noise::hash(0x9EC4, s.0, s.1, self.tick)) < p
                    }),
                };
                if let Some(cells) = found {
                    if cells.len() < phys.island_min_cells {
                        attached.extend(cells);
                        continue;
                    }
                    self.stats.broken_free += 1;
                    self.stats.cells_lifted += cells.len() as u64;
                    let (v, spin) = orphan_push(cells[0], phys.chunk_kick_m_s, cells.len());
                    let out = if cells.len() <= phys.island_max_cells { self.launch_spinning(w, &cells, None, Vector::new(v.0 as Real, v.1 as Real), spin as Real) } else { self.launch_slab(w, &cells, v) };
                    lifted.extend(out);
                }
            }
        }
        self.big_cursor = cursor;
        self.big_tokens -= (b0 - budget) as f64;
        self.far_tokens -= (f0 - far_budget) as f64;
        // Too many waiting: start over from the newest (the rest are mostly
        // bulk ground anyway).
        if self.big_dirty.len() > 20_000 {
            self.big_dirty.clear();
        }
        lifted
    }

    /// Like `island`, but through ground nothing has touched too (big chunks
    /// can hold plenty of it), up to `limit` cells; `budget` counts down the
    /// cells looked at.
    fn island_whole(w: &World, start: Cell, limit: usize, attached: &mut CellSet, budget: &mut usize, flying: &dyn Fn(Cell) -> bool) -> Option<Vec<Cell>> {
        let mut rd = w.reader();
        if attached.contains(&start) || !is_rock(w, rd.get(start.0, start.1)) || anchored(w, start) {
            return None;
        }
        let mut seen = CellSet::default();
        let mut stack = vec![start];
        seen.insert(start);
        // Ground whose 64 m leaf and all eight around it are untouched is
        // the bulk of the body: a chunk under the size limit can't hold a
        // 192 m square of it. (Answered once per leaf.)
        let mut bulk: CellMap<bool> = CellMap::default();
        while let Some(c) = stack.pop() {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + d.0, c.1 + d.1);
                if seen.contains(&n) {
                    continue;
                }
                if attached.contains(&n) || !w.in_bounds(n.0, n.1) || flying(n) || anchored(w, n) {
                    attached.extend(seen);
                    return None;
                }
                let leaf = (n.0.div_euclid(LEAF), n.1.div_euclid(LEAF));
                let deep = *bulk.entry(leaf).or_insert_with(|| {
                    (-1..=1).all(|j| (-1..=1).all(|i| !rd.touched((leaf.0 + i) * LEAF, (leaf.1 + j) * LEAF)))
                });
                if deep {
                    attached.extend(seen);
                    return None;
                }
                *budget = budget.saturating_sub(1);
                if !is_rock(w, rd.get(n.0, n.1)) {
                    continue;
                }
                seen.insert(n);
                if seen.len() > limit || *budget == 0 {
                    attached.extend(seen);
                    return None;
                }
                stack.push(n);
            }
        }
        let mut cells: Vec<Cell> = seen.into_iter().collect();
        cells.sort();
        Some(cells)
    }

    /// The rock around `start` that holds on to the rest only through thin
    /// strips: like `island_whole`, but only through cells with at least
    /// five solid cells in their 3 x 3 (so a strip one cell wide, or a
    /// corner-to-corner touch, doesn't count as holding).
    fn island_necked(w: &World, start: Cell, limit: usize, budget: &mut usize) -> Option<Vec<Cell>> {
        let mut rd = w.reader();
        let mut thick: CellMap<bool> = CellMap::default();
        let mut is_thick = |c: Cell, rd: &mut crate::world::Reader, budget: &mut usize| -> bool {
            *thick.entry(c).or_insert_with(|| {
                *budget = budget.saturating_sub(9);
                let mut n = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if is_rock(w, rd.get(c.0 + dx, c.1 + dy)) {
                            n += 1;
                        }
                    }
                }
                n >= 5
            })
        };
        if !is_rock(w, rd.get(start.0, start.1)) || !is_thick(start, &mut rd, budget) {
            return None;
        }
        let mut seen = CellSet::default();
        let mut stack = vec![start];
        seen.insert(start);
        let mut bulk: CellMap<bool> = CellMap::default();
        while let Some(c) = stack.pop() {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + d.0, c.1 + d.1);
                if seen.contains(&n) {
                    continue;
                }
                if !w.in_bounds(n.0, n.1) || *budget == 0 || anchored(w, n) {
                    return None;
                }
                let leaf = (n.0.div_euclid(LEAF), n.1.div_euclid(LEAF));
                if *bulk.entry(leaf).or_insert_with(|| (-1..=1).all(|j| (-1..=1).all(|i| !rd.touched((leaf.0 + i) * LEAF, (leaf.1 + j) * LEAF)))) {
                    return None;
                }
                if !is_rock(w, rd.get(n.0, n.1)) || !is_thick(n, &mut rd, budget) {
                    continue;
                }
                seen.insert(n);
                if seen.len() > limit {
                    return None;
                }
                stack.push(n);
            }
        }
        let mut cells: Vec<Cell> = seen.into_iter().collect();
        cells.sort();
        Some(cells)
    }

    /// Lift these grid cells into a slab. Returns the cells lifted.
    fn launch_slab(&mut self, w: &mut World, cells: &[Cell], vel: (f64, f64)) -> Vec<Cell> {
        let origin = cells[0];
        let mut local = Vec::with_capacity(cells.len());
        let set: CellSet = cells.iter().copied().collect();
        let mut edge = Vec::new();
        let (mut mx, mut my) = (0.0, 0.0);
        for &c in cells {
            let Some(m) = w.lift_cell(c.0, c.1) else { continue };
            self.stale(c);
            let off = ((c.0 - origin.0) as i32, (c.1 - origin.1) as i32);
            local.push((off, m));
            mx += off.0 as f64 + 0.5;
            my += off.1 as f64 + 0.5;
            if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| !set.contains(&(c.0 + d.0, c.1 + d.1))) {
                edge.push(off);
            }
        }
        if local.is_empty() {
            return Vec::new();
        }
        let n = local.len() as f64;
        let hardness = mean_hardness(w, local.iter().map(|c| c.1));
        self.slabs.push(Slab { cells: local, edge, origin, middle: (mx / n, my / n), pos: (0.0, 0.0), vel, at: (0, 0), hardness, soft: hardness <= SOFT, shed_acc: 0.0, gouge_left: n as usize / 3, resting: false });
        cells.to_vec()
    }

    /// Move the slabs one tick: pull, move cell by cell (sliding along the
    /// ground when blocked, so a slab on a slope slides and grinds down it),
    /// shed pieces as it goes, smash on hard impacts, and set down once it
    /// has come to rest against the ground (or lose it if it drifts far off).
    fn step_slabs(&mut self, w: &mut World, ev: &mut Events, dt: f64, mut tries: u64) {
        let phys = w.planet.mats.physics.clone();
        let far = w.planet.max_radius * 3.0;
        let mut i = 0;
        let slow = crate::flag!("DFT_SLOW");
        while i < self.slabs.len() {
            let t_slab = std::time::Instant::now();
            let n_slab = self.slabs[i].cells.len();
            if self.slabs[i].resting {
                if self.set_down_some(w, ev, i, &mut tries) {
                    self.slabs.swap_remove(i);
                    self.stats.settled += 1;
                } else {
                    i += 1;
                }
                continue;
            }
            let (cx, cy) = {
                let sl = &self.slabs[i];
                (sl.origin.0 as f64 + sl.middle.0 + sl.pos.0, sl.origin.1 as f64 + sl.middle.1 + sl.pos.1)
            };
            if (cx * cx + cy * cy).sqrt() > far {
                // Gone for good.
                let sl = self.slabs.swap_remove(i);
                for (_, m) in sl.cells {
                    w.lose_aloft(m);
                }
                continue;
            }
            let a = pull(&w.planet, cx, cy);
            let sl = &mut self.slabs[i];
            sl.vel.0 += a.0 * dt;
            sl.vel.1 += a.1 * dt;
            sl.pos.0 += sl.vel.0 * dt;
            sl.pos.1 += sl.vel.1 * dt;
            // Step toward where it would be, a cell at a time, checking its
            // outline against the grid. Blocked along one axis, it stops dead
            // that way and slides on along the other, losing some speed.
            let mut contact = false;
            let mut impact = 0.0f64;
            let mut struck: Vec<Cell> = Vec::new();
            for _ in 0..64 {
                let target = (sl.pos.0.round() as i64, sl.pos.1.round() as i64);
                if sl.at == target {
                    break;
                }
                let (dx, dy) = (target.0 - sl.at.0, target.1 - sl.at.1);
                let along_x = dx.abs() >= dy.abs();
                let step = if along_x { (dx.signum(), 0) } else { (0, dy.signum()) };
                let next = (sl.at.0 + step.0, sl.at.1 + step.1);
                let mut blocked = false;
                for &(ci, cj) in &sl.edge {
                    let c = (sl.origin.0 + ci as i64 + next.0, sl.origin.1 + cj as i64 + next.1);
                    if w.in_bounds(c.0, c.1) && w.material(c.0, c.1) != VACUUM {
                        blocked = true;
                        if struck.len() < 64 {
                            struck.push(c);
                        }
                    }
                }
                if blocked {
                    contact = true;
                    if along_x {
                        impact = impact.max(sl.vel.0.abs());
                        sl.vel.0 = 0.0;
                        sl.pos.0 = sl.at.0 as f64;
                        sl.vel.1 *= 0.85;
                    } else {
                        impact = impact.max(sl.vel.1.abs());
                        sl.vel.1 = 0.0;
                        sl.pos.1 = sl.at.1 as f64;
                        sl.vel.0 *= 0.85;
                    }
                    continue;
                }
                sl.at = next;
            }
            let speed = (sl.vel.0 * sl.vel.0 + sl.vel.1 * sl.vel.1).sqrt();
            let n = sl.cells.len();
            // Heavy and moving: it crushes drones working in its way.
            if crushes(speed, n, phys.crush_speed_m_s) {
                for &(ci, cj) in sl.edge.iter().take(4096) {
                    ev.crushing.insert((sl.origin.0 + ci as i64 + sl.at.0, sl.origin.1 + cj as i64 + sl.at.1));
                }
            }
            let soft = sl.soft;
            let hardness = sl.hardness;
            // A hard knock: soft rock shatters into pieces; hard rock knocks
            // loose softer ground it hits, and chips.
            if impact > SMASH_M_S {
                if soft {
                    let sl = self.slabs.swap_remove(i);
                    self.shatter(w, ev, sl);
                    if slow && t_slab.elapsed().as_secs_f64() > 0.03 {
                        eprintln!("slab of {n_slab} cells shattered: {:.0} ms", t_slab.elapsed().as_secs_f64() * 1000.0);
                    }
                    continue;
                }
                let left = self.slabs[i].gouge_left;
                let n = self.gouge(w, ev, &struck, hardness, impact, left);
                self.slabs[i].gouge_left -= n;
                let chips = 1 + (impact / SMASH_M_S) as usize;
                self.shed(w, ev, i, chips);
            }
            // Pieces break off as it moves: soft rock crumbles, hard rock
            // now and then loses a piece.
            let sl = &mut self.slabs[i];
            let rate = if soft { 0.02 } else { 0.002 };
            sl.shed_acc += sl.edge.len() as f64 * rate * speed * dt;
            let k = sl.shed_acc.floor() as usize;
            if k > 0 {
                self.slabs[i].shed_acc -= k as f64;
                self.shed(w, ev, i, k.min(32));
            }
            if slow && t_slab.elapsed().as_secs_f64() > 0.03 {
                eprintln!("slab of {n_slab} cells moved and shed: {:.0} ms", t_slab.elapsed().as_secs_f64() * 1000.0);
            }
            let sl = &self.slabs[i];
            if sl.cells.len() < 2 || (contact && speed < 0.15) {
                // At rest against the ground: set every cell into the grid
                // where it lies (or as near as there is room).
                self.slabs[i].resting = true;
                self.slabs[i].vel = (0.0, 0.0);
                self.slabs[i].pos = (self.slabs[i].at.0 as f64, self.slabs[i].at.1 as f64);
                let done = self.set_down_some(w, ev, i, &mut tries);
                if slow && t_slab.elapsed().as_secs_f64() > 0.03 {
                    eprintln!("slab of {n_slab} cells set down{}: {:.0} ms", if done { "" } else { " (part)" }, t_slab.elapsed().as_secs_f64() * 1000.0);
                }
                if done {
                    self.slabs.swap_remove(i);
                    self.stats.settled += 1;
                } else {
                    i += 1;
                }
                continue;
            }
            i += 1;
        }
    }

    /// Slab i's cells set down in order while `tries` lasts; true once all
    /// are down.
    fn set_down_some(&mut self, w: &mut World, ev: &mut Events, i: usize, tries: &mut u64) -> bool {
        let (origin, at) = (self.slabs[i].origin, self.slabs[i].at);
        let mut k = 0;
        while k < self.slabs[i].cells.len() && *tries > 0 {
            let ((ci, cj), m) = self.slabs[i].cells[k];
            let c = (origin.0 + ci as i64 + at.0, origin.1 + cj as i64 + at.1);
            let used = self.set_down(w, ev, c, m);
            *tries = tries.saturating_sub(used);
            k += 1;
        }
        let sl = &mut self.slabs[i];
        sl.cells.drain(..k);
        sl.cells.is_empty()
    }

    /// Set an airborne cell into the grid at c, or the nearest open cell.
    /// Returns how many places it tried.
    fn set_down(&mut self, w: &mut World, ev: &mut Events, c: Cell, m: MatId) -> u64 {
        let mut tried = 0u64;
        // Ring by ring outward, each ring's cells row by row (its top row,
        // then the two ends of each row between, then its bottom row): only
        // the ring itself is gone through. (Each ring was the whole square
        // inside it, its middle skipped: a slab of 4,000 cells settling into
        // crowded ground took half a second; 29 Nov.)
        for ring in 0..64i64 {
            for dy in -ring..=ring {
                let edge_row = dy.abs() == ring;
                let mut dx = -ring;
                while dx <= ring {
                    tried += 1;
                    if w.land_cell(c.0 + dx, c.1 + dy, m) {
                        let t = (c.0 + dx, c.1 + dy);
                        self.stale(t);
                        ev.landed.push((t, m));
                        self.stats.cells_landed += 1;
                        return tried;
                    }
                    dx = if edge_row || dx == ring { dx + 1 } else { ring };
                }
            }
        }
        // (Buried in rock: on top, straight up; see `settle_above`.)
        if let Some(t) = settle_above(w, c, m) {
            self.stale(t);
            ev.landed.push((t, m));
            self.stats.cells_landed += 1;
            return tried;
        }
        w.lose_aloft(m);
        tried
    }

    /// Break `k` cells off slab i's outline as pieces flying off with it
    /// (or, with too much in the air already, dropped where they are).
    fn shed(&mut self, w: &mut World, ev: &mut Events, i: usize, k: usize) {
        let sl = &mut self.slabs[i];
        if sl.cells.len() <= k + 1 {
            return;
        }
        let mut gone: Vec<((i32, i32), MatId)> = Vec::new();
        // Where each cell is in the list (kept up to date as cells are
        // swapped out), rather than a search through the list for each.
        let mut index: crate::swarm::CellMap<usize> = sl.cells.iter().enumerate().map(|(p, c)| ((c.0 .0 as i64, c.0 .1 as i64), p)).collect();
        for q in 0..k {
            if sl.edge.is_empty() {
                break;
            }
            let pick = (crate::noise::hash(0x5E7D, sl.at.0 + q as i64, sl.at.1, self.tick) % sl.edge.len() as u64) as usize;
            let off = sl.edge.swap_remove(pick);
            if let Some(p) = index.remove(&(off.0 as i64, off.1 as i64)) {
                gone.push(sl.cells.swap_remove(p));
                if let Some(moved) = sl.cells.get(p) {
                    index.insert((moved.0 .0 as i64, moved.0 .1 as i64), p);
                }
            }
        }
        sl.rebuild_edge();
        let (origin, at, vel) = (sl.origin, sl.at, sl.vel);
        for (q, ((ci, cj), m)) in gone.into_iter().enumerate() {
            let c = (origin.0 + ci as i64 + at.0, origin.1 + cj as i64 + at.1);
            let j = kick(c, 0.6 + 0.2 * q as f64);
            self.piece(w, ev, &[(c, m)], (vel.0 + j.0, vel.1 + j.1), (j.0 - j.1) * 2.0);
        }
    }

    /// A soft slab smashes: into pieces of about 3 x 3 cells, scattering.
    fn shatter(&mut self, w: &mut World, ev: &mut Events, sl: Slab) {
        let mut groups: std::collections::BTreeMap<(i32, i32), Vec<(Cell, MatId)>> = Default::default();
        for ((ci, cj), m) in &sl.cells {
            let c = (sl.origin.0 + *ci as i64 + sl.at.0, sl.origin.1 + *cj as i64 + sl.at.1);
            groups.entry((ci.div_euclid(3), cj.div_euclid(3))).or_default().push((c, *m));
        }
        for (k, (_, cells)) in groups.into_iter().enumerate() {
            let j = kick(cells[0].0, 1.0 + 0.1 * (k % 7) as f64);
            self.piece(w, ev, &cells, (sl.vel.0 * 0.4 + j.0, sl.vel.1 * 0.4 + j.1), j.0 * 3.0);
        }
        self.stats.shattered += 1;
    }

    /// Hard rock slamming into softer ground knocks some of it loose.
    /// Returns how many it knocked loose.
    fn gouge(&mut self, w: &mut World, ev: &mut Events, struck: &[Cell], hardness: f64, impact: f64, limit: usize) -> usize {
        if impact < GOUGE_M_S {
            return 0;
        }
        let k = ((impact / GOUGE_M_S) as usize * 2).clamp(1, 12).min(limit);
        let mut n = 0;
        for &c in struck {
            if n >= k {
                break;
            }
            let m = w.material(c.0, c.1);
            // Only ground clearly softer than the rock hitting it gives way.
            if !is_rock(w, m) || (w.planet.mats.get(m).hardness as f64) > hardness - 2.0 {
                continue;
            }
            if let Some(m) = w.lift_cell(c.0, c.1) {
                self.stale(c);
                ev.lifted.push(c);
                let j = kick(c, (impact * 0.25).min(3.0));
                self.piece(w, ev, &[(c, m)], j, j.0 * 4.0);
                n += 1;
            }
        }
        n
    }

    /// Launch airborne cells: a single cell (a shattered chunk's piece,
    /// ground knocked loose) flies as a drop, pulled back down as a blast's
    /// kicked-up ground is (PIECE_FALL), and lands where it comes down;
    /// more, as a small tumbling body, unless too many are in the air
    /// already: then they're simply set down where they are. (Single cells
    /// were tumbling bodies under the body's own pull, which on a small
    /// world barely pulls: after a big blast some 300 of them drifted for a
    /// minute or more, the costliest thing in the physics, before settling.)
    fn piece(&mut self, w: &mut World, ev: &mut Events, cells: &[(Cell, MatId)], vel: (f64, f64), spin: f64) {
        if let &[(c, m)] = cells {
            let mut out = Vec::new();
            // (Topped up to PIECE_FALL: a big body's own pull is enough.)
            let fall = (PIECE_FALL - w.planet.real_surface_gravity()).max(0.01);
            self.throw_flight(w, (c.0 as f64 + 0.5, c.1 as f64 + 0.5), &[m], vel, Flight::hop(fall), &mut out);
            for (t, m) in out {
                self.stale(t);
                self.stats.cells_landed += 1;
                ev.landed.push((t, m));
            }
            return;
        }
        if self.loose.len() >= MAX_LOOSE {
            for &(c, m) in cells {
                self.set_down(w, ev, c, m);
            }
            return;
        }
        self.launch_lifted(w, cells, false, Vector::new(vel.0 as Real, vel.1 as Real), spin as Real);
    }

    /// Make sure the ground near every body in frame `fk` has a fresh collider.
    fn refresh_ground(&mut self, w: &World, fk: Cell) {
        let mut want = CellSet::default();
        for l in self.loose.iter().filter(|l| l.frame == fk) {
            let f = &self.frames[&fk];
            let t = f.phys.bodies[l.handle].translation();
            let p = (t.x as f64 + f.origin.0, t.y as f64 + f.origin.1);
            let reach = (l.cells.len() as f64).sqrt() + 8.0;
            let (x0, x1) = ((p.0 - reach).floor() as i64, (p.0 + reach).ceil() as i64);
            let (y0, y1) = ((p.1 - reach).floor() as i64, (p.1 + reach).ceil() as i64);
            let mut lx = x0.div_euclid(LEAF) * LEAF;
            while lx <= x1 {
                let mut ly = y0.div_euclid(LEAF) * LEAF;
                while ly <= y1 {
                    want.insert((lx, ly));
                    ly += LEAF;
                }
                lx += LEAF;
            }
        }
        let tick = self.tick;
        let soft_stale = &mut self.soft_stale;
        let f = self.frames.get_mut(&fk).unwrap();
        // Drop ground no body is near; rebuild stale ground every few ticks.
        let mut keys: Vec<Cell> = f.ground.keys().copied().collect();
        keys.sort();
        for k in keys {
            let (ch, bh, built) = f.ground[&k];
            if want.contains(&k) {
                f.ground_used.insert(k, tick);
            }
            let unused = tick > f.ground_used.get(&k).copied().unwrap_or(0) + 300;
            let soft = want.contains(&k) && soft_stale.contains(&k) && tick >= built + 50;
            if unused || built == 0 || soft {
                soft_stale.remove(&k);
                let _ = ch;
                f.phys.remove_body(bh);
                f.ground.remove(&k);
                if unused {
                    f.ground_used.remove(&k);
                }
            }
        }
        let mut want: Vec<Cell> = want.into_iter().collect();
        want.sort();
        for (lx, ly) in want {
            if f.ground.contains_key(&(lx, ly)) {
                continue;
            }
            // Rock rests on liquid too (magma, water): it would sink only
            // slowly, and settling inside a deep pool would leave it nowhere
            // to go but far up and out.
            let solid = |m: MatId| m != VACUUM && matches!(w.planet.mats.get(m).state, State::Solid | State::Powder | State::Liquid);
            // (Ground leaves line up with the world's leaves whenever the
            // world's origin is on the 64 m grid, as it is for any body
            // bigger than a few dozen metres.)
            let aligned = (lx - w.tree.origin).rem_euclid(LEAF) == 0;
            let vox: Vec<IVector> = match w.dense_leaf(lx, ly).filter(|_| aligned) {
                // Generated cell by cell: read the cells directly.
                Some(cells) => {
                    let mut v = Vec::new();
                    for y in 0..LEAF {
                        for x in 0..LEAF {
                            if solid(cells[(y * LEAF + x) as usize]) {
                                v.push(IVector::new(x as i32, y as i32));
                            }
                        }
                    }
                    v
                }
                // Untouched: as the generator made it, which never changes,
                // so it is worked out once and kept.
                None if !aligned => {
                    let mut v = Vec::new();
                    let mut rd = w.reader();
                    for y in 0..LEAF {
                        for x in 0..LEAF {
                            if solid(rd.get(lx + x, ly + y)) {
                                v.push(IVector::new(x as i32, y as i32));
                            }
                        }
                    }
                    v
                }
                // Mined out whole since, or never anything there (air over
                // the ground): nothing to stand on.
                None if w.in_empty_region(lx, ly) || w.planet.square_above_ground(lx, ly, LEAF) => Vec::new(),
                None => {
                    if self.untouched_vox.len() > 512 {
                        self.untouched_vox.clear();
                    }
                    self.untouched_vox
                        .entry((lx, ly))
                        .or_insert_with(|| {
                            let mut v = Vec::new();
                            let mut rd = w.reader();
                            for y in 0..LEAF {
                                for x in 0..LEAF {
                                    if solid(rd.get(lx + x, ly + y)) {
                                        v.push(IVector::new(x as i32, y as i32));
                                    }
                                }
                            }
                            v
                        })
                        .clone()
                }
            };
            if vox.is_empty() {
                continue;
            }
            let at = Vector::new((lx as f64 - f.origin.0) as Real, (ly as f64 - f.origin.1) as Real);
            let (bh, ch) = f.phys.insert(RigidBodyBuilder::fixed().translation(at), ColliderBuilder::voxels(Vector::new(1.0, 1.0), &vox).friction(0.7));
            f.ground.insert((lx, ly), (ch, bh, tick));
        }
    }

    /// Set a body's cells down into the grid where it lies, each in the
    /// nearest open cell (searching outward, then upward if crowded).
    fn settle(&mut self, w: &mut World, i: usize, ev: &mut Events) {
        self.settle_at(w, i, ev, false);
    }

    /// Set body i down: where it is, or (`drop`) on the ground straight
    /// below it, as if it had fallen there.
    fn settle_at(&mut self, w: &mut World, i: usize, ev: &mut Events, drop: bool) {
        let l = self.loose.remove(i);
        let k = match l.age {
            0..10 => 0,
            10..30 => 1,
            30..100 => 2,
            100..300 => 3,
            _ => 4,
        };
        self.stats.settled_after[k] += 1;
        let f = self.frames.get_mut(&l.frame).unwrap();
        let pose = *f.phys.bodies[l.handle].position();
        let origin = f.origin;
        f.phys.remove_body(l.handle);
        for ((ci, cj), m) in l.cells {
            let p = pose * Vector::new(ci as Real + 0.5, cj as Real + 0.5);
            let c = ((p.x as f64 + origin.0).floor() as i64, (p.y as f64 + origin.1).floor() as i64);
            let c = if drop { ground_below(w, c.0 as f64 + 0.5, c.1 as f64 + 0.5) } else { c };
            // Outward from the centre is "up".
            let r = ((c.0 * c.0 + c.1 * c.1) as f64).sqrt().max(1.0);
            let up = ((c.0 as f64 / r).round() as i64, (c.1 as f64 / r).round() as i64);
            // Nearest open cell, ring by ring; among equals, the one furthest up.
            let mut placed = false;
            'search: for ring in 0..12i64 {
                let mut ring_cells = Vec::new();
                for dy in -ring..=ring {
                    for dx in -ring..=ring {
                        if dx.abs() == ring || dy.abs() == ring {
                            ring_cells.push((c.0 + dx, c.1 + dy));
                        }
                    }
                }
                ring_cells.sort_by_key(|t| (-((t.0 - c.0) * up.0 + (t.1 - c.1) * up.1), t.0, t.1));
                for t in ring_cells {
                    if !w.in_bounds(t.0, t.1) || w.material(t.0, t.1) != VACUUM {
                        continue;
                    }
                    let ok = if l.wreck { w.deposit_cell(t.0, t.1, m) } else { w.land_cell(t.0, t.1, m) };
                    if ok {
                        self.stats.settle_rings += ring as u64;
                        self.stats.settle_ring_max = self.stats.settle_ring_max.max(ring as u64);
                        ev.landed.push((t, m));
                        self.stale(t);
                        placed = true;
                        break 'search;
                    }
                }
            }
            if !placed {
                // Buried in rock: set it down straight above, where the
                // ground opens.
                let (ux, uy) = (c.0 as f64 / r, c.1 as f64 / r);
                for k in 1..100_000i64 {
                    let t = ((c.0 as f64 + 0.5 + ux * k as f64).floor() as i64, (c.1 as f64 + 0.5 + uy * k as f64).floor() as i64);
                    if w.in_bounds(t.0, t.1) && w.material(t.0, t.1) == VACUUM {
                        let ok = if l.wreck { w.deposit_cell(t.0, t.1, m) } else { w.land_cell(t.0, t.1, m) };
                        if ok {
                            ev.landed.push((t, m));
                            self.stale(t);
                            placed = true;
                            break;
                        }
                    }
                }
            }
            // (Nowhere to set it: lost. Swarm matter was never the body's,
            // and leaves its books alone, as drifting off.)
            if !placed && !l.wreck {
                w.lose_aloft(m);
            }
            self.stats.cells_landed += 1;
        }
        self.stats.settled += 1;
    }

    /// One physics tick: pull, collide, settle what has come to rest.
    pub fn step(&mut self, w: &mut World) -> Events {
        self.tick += 1;
        let mut ev = Events::default();
        let phys = w.planet.mats.physics.clone();
        let q0 = crate::swarm::clock();
        if !self.slabs.is_empty() {
            self.step_slabs(w, &mut ev, 1.0 / phys.ticks_per_s, SET_DOWN_TRIES);
        }
        let q1 = crate::swarm::clock();
        if !self.drops.is_empty() {
            self.step_drops(w, &mut ev, 1.0 / phys.ticks_per_s);
        }
        let q2 = crate::swarm::clock();
        self.prof[0] += q1 - q0;
        self.prof[1] += q2 - q1;
        if self.loose.is_empty() {
            return ev;
        }
        // Out of sight, a body isn't tumbled through the air step by step:
        // it is set down at once on the ground below it. (Zoomed out too,
        // with nowhere looked at closely: too small to see tumble.)
        let mut i = 0;
        while i < self.loose.len() {
            let l = &self.loose[i];
            let f = &self.frames[&l.frame];
            let t = f.phys.bodies[l.handle].translation();
            let c = ((t.x as f64 + f.origin.0).floor() as i64, (t.y as f64 + f.origin.1).floor() as i64);
            if crate::sandbox::in_attention(self.attention, c) {
                i += 1;
            } else {
                self.settle_at(w, i, &mut ev, true);
                self.stats.settled += 1;
            }
        }
        if self.loose.is_empty() {
            return ev;
        }
        // Only frames with bodies in the air do any work.
        let mut active: Vec<Cell> = self.loose.iter().map(|l| l.frame).collect();
        active.sort();
        active.dedup();
        let q3 = crate::swarm::clock();
        for &fk in &active {
            self.refresh_ground(w, fk);
        }
        let q4 = crate::swarm::clock();
        self.prof[2] += q4 - q3;
        for l in &self.loose {
            let f = self.frames.get_mut(&l.frame).unwrap();
            let b = &mut f.phys.bodies[l.handle];
            // Pull toward the body's centre. In the central frame the frame's
            // own coordinates are world metres; elsewhere they're worked out
            // in 64-bit.
            // The pull it feels where it is (worked out in 64-bit).
            let c = b.center_of_mass();
            let (cx, cy) = (c.x as f64 + f.origin.0, c.y as f64 + f.origin.1);
            let (ax, ay) = pull(&w.planet, cx, cy);
            let m = b.mass() as f64;
            let force = Vector::new((ax * m) as Real, (ay * m) as Real);
            b.reset_forces(false);
            b.add_force(force, true);
        }
        let q5 = crate::swarm::clock();
        for &fk in &active {
            self.frames.get_mut(&fk).unwrap().phys.step();
        }
        self.prof[3] += crate::swarm::clock() - q5;
        let dt = 1.0 / phys.ticks_per_s;
        let mut i = 0;
        while i < self.loose.len() {
            let l = &self.loose[i];
            let f = &self.frames[&l.frame];
            let b = &f.phys.bodies[l.handle];
            let speed = b.linvel().length() as f64;
            if !l.wreck && crushes(speed, l.cells.len(), phys.crush_speed_m_s) {
                for ((ci, cj), _) in &l.cells {
                    let p = self.world_point(l, Vector::new(*ci as Real + 0.5, *cj as Real + 0.5));
                    ev.crushing.insert((p.0.floor() as i64, p.1.floor() as i64));
                }
            }
            // A hard knock (a sudden loss of speed): soft rock shatters into
            // single pieces; hard rock knocks loose softer ground it hits.
            let knock = l.last_speed - speed;
            if !l.wreck && l.age > 3 && l.cells.len() > 1 && knock > SMASH_M_S.min(0.5 * l.last_speed).max(0.3) && l.last_speed > 0.6 {
                if l.soft {
                    let l = self.loose.remove(i);
                    self.burst(w, &mut ev, l, knock);
                    continue;
                }
                let cells: Vec<Cell> = l
                    .cells
                    .iter()
                    .map(|((ci, cj), _)| {
                        let p = self.world_point(l, Vector::new(*ci as Real + 0.5, *cj as Real + 0.5));
                        (p.0.floor() as i64, p.1.floor() as i64)
                    })
                    .collect();
                let h = mean_hardness(w, l.cells.iter().map(|c| c.1));
                let mut struck = Vec::new();
                for c in &cells {
                    for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let n = (c.0 + d.0, c.1 + d.1);
                        if !cells.contains(&n) && w.material(n.0, n.1) != VACUUM {
                            struck.push(n);
                        }
                    }
                }
                struck.sort();
                struck.dedup();
                let left = self.loose[i].gouge_left;
                let n = self.gouge(w, &mut ev, &struck, h, knock * 2.0, left);
                self.loose[i].gouge_left -= n;
            }
            self.loose[i].last_speed = speed;
            self.loose[i].age = self.loose[i].age.saturating_add(1);
            let (l, f) = (&self.loose[i], &self.frames[&self.loose[i].frame]);
            let b = &f.phys.bodies[l.handle];
            let still = speed < 0.1 && (b.angvel() as f64).abs() < 0.1;
            let sleeping = b.is_sleeping();
            let t = b.translation();
            let (wx, wy) = (t.x as f64 + f.origin.0, t.y as f64 + f.origin.1);
            self.loose[i].still_s = if still { self.loose[i].still_s + dt } else { 0.0 };
            let far = (wx * wx + wy * wy).sqrt() > w.planet.max_radius * 3.0;
            if far {
                // Drifted off for good.
                let l = self.loose.remove(i);
                self.frames.get_mut(&l.frame).unwrap().phys.remove_body(l.handle);
                for (_, m) in l.cells {
                    // (Swarm matter in flight is booked as deposited only
                    // when it lands: drifting off, it was never the body's,
                    // and leaves its books alone. Booked as lost, a wreck
                    // flung off a small body put them out by its mass.)
                    if !l.wreck {
                        w.lose_aloft(m);
                    }
                }
                continue;
            }
            if self.loose[i].still_s >= phys.settle_s || sleeping {
                self.settle(w, i, &mut ev);
            } else {
                i += 1;
            }
        }
        ev
    }

    /// A soft body bursts into single pieces, scattering.
    fn burst(&mut self, w: &mut World, ev: &mut Events, l: Loose, knock: f64) {
        let f = self.frames.get_mut(&l.frame).unwrap();
        let pose = *f.phys.bodies[l.handle].position();
        let v = f.phys.bodies[l.handle].linvel();
        let origin = f.origin;
        f.phys.remove_body(l.handle);
        for (k, ((ci, cj), m)) in l.cells.into_iter().enumerate() {
            let p = pose * Vector::new(ci as Real + 0.5, cj as Real + 0.5);
            let c = ((p.x as f64 + origin.0).floor() as i64, (p.y as f64 + origin.1).floor() as i64);
            let j = kick(c, (knock * (0.15 + 0.05 * (k % 5) as f64)).min(3.0));
            self.piece(w, ev, &[(c, m)], (v.x as f64 * 0.3 + j.0, v.y as f64 * 0.3 + j.1), j.0 * 3.0);
        }
        self.stats.shattered += 1;
    }

    /// Set every body down now (before saving, or at the end of a run).
    pub fn settle_all(&mut self, w: &mut World) -> Events {
        let mut ev = Events::default();
        while !self.loose.is_empty() {
            self.settle(w, 0, &mut ev);
        }
        // Slabs drop straight down where they are (a long fall in one go).
        while !self.slabs.is_empty() {
            let n = self.slabs.len();
            for sl in &mut self.slabs {
                let (cx, cy) = (sl.origin.0 as f64 + sl.middle.0, sl.origin.1 as f64 + sl.middle.1);
                let r = (cx * cx + cy * cy).sqrt().max(1.0);
                sl.vel = (-cx / r * 50.0, -cy / r * 50.0);
            }
            for _ in 0..100_000 {
                if self.slabs.len() < n {
                    break;
                }
                self.step_slabs(w, &mut ev, 0.1, u64::MAX);
            }
            if self.slabs.len() >= n {
                // Stuck somehow: lose it rather than loop.
                let sl = self.slabs.pop().unwrap();
                for (_, m) in sl.cells {
                    w.lose_aloft(m);
                }
            }
        }
        ev
    }

    /// A number that changes if any body moves.
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        for sl in &self.slabs {
            h = crate::noise::hash(h, sl.at.0, sl.at.1, 0x51AB);
        }
        for l in &self.loose {
            let b = &self.frames[&l.frame].phys.bodies[l.handle];
            h = crate::noise::hash(h, b.translation().x.to_bits() as i64, b.translation().y.to_bits() as i64, 0xB0D1);
        }
        h
    }
}
