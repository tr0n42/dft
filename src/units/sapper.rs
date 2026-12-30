//! Sappers: carry a charge (10 kt) to where the going is hardest, hover
//! along to a way down (cracks and caves) or bore one, until deep enough,
//! and go off. The blast (a shock front running out from the charge over
//! the ticks: rays, cracks, held chunks (a few thrown out whole), a molten
//! heart, rubble, thrown rock, the loosened column, the ground over it
//! jumping (the crater's rising as a dome until it bursts, the ground round
//! it kicked up and falling back, with its plants and animals), a plume, and
//! on a body with air its air blast and base surge; in the open, its
//! fireball and its flash of heat and radiation),
//! rubble settling, chain blasts, and the charges themselves (nuclear, fused
//! uranium, or conventional; uranium left in rubble).
//!
//! Unit file: the sapper's own behaviour; the platform calls `sappers_work`
//! once a game second and `blast_tick` every tick.

use super::*;
use crate::production::Unit;
use crate::world::Look;
pub use crate::charge::Charge;

/// What a sapper is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SapState {
    /// Dropping from the mother swarm to the ground.
    Fly,
    /// Along the ground and down cracks and caves to its spot, hovering
    /// HOVER_M up while it moves (Benjamin, 26 Nov).
    Crawl,
    /// Boring straight down where there was no way deep enough, a shaft
    /// as wide as its hull.
    Drill,
    /// Armed: its light blinking faster.
    Arm,
}

#[derive(Debug, Clone)]
pub struct Sapper {
    pub(super) id: u32,
    pub(super) state: SapState,
    pub(super) pos: (f64, f64),
    pub(super) prev: (f64, f64),
    pub(super) moved_at: u64,
    /// Where it lands.
    pub(super) goal: (f64, f64),
    /// Its way down through open cells, and how far along it is (cells).
    pub(super) path: Vec<(i64, i64)>,
    pub(super) along: f64,
    /// Metres drilled, seconds armed.
    pub(super) drilled: f64,
    pub(super) armed_s: f64,
    /// Depth it wants to go off at (m under the ground at its landing spot),
    /// and that ground's height (distance from the centre).
    pub(super) want: f64,
    pub(super) ground_r: f64,
    /// Kilograms of uranium in its charge (0: a conventional charge).
    pub(super) fissile: f64,
    /// Drilling sideways (a unit vector) to keep its blast clear of a
    /// tunneler; (0, 0) when drilling down.
    pub(super) side: (f64, f64),
    /// Metres drilled sideways so far.
    pub(super) sideways: f64,
    /// Its charge's yield (kt): the economy's `yield_kt`, or what the test
    /// panel asked for (`send_sapper`).
    pub(super) kt: f64,
}

/// How many times slower each point of hardness makes the ground for the hull's stall rule
/// (`flock_hard`): economy.toml's own hardness step, which `stall_ratio` (3: granite and
/// harder) was set by, whatever step an economy cuts at.
const HARD_STEP: f64 = 1.6;

/// Farthest a sapper drills sideways to keep clear of tunnelers (m).
pub(super) const SIDEWAYS_MAX_M: f64 = 200.0;

/// At most this many cells of a blast on screen are thrown as flying
/// pieces, and at most this many blown out of its plume; the rest lies as
/// rubble. (Flying thousands of pieces stalled the sim for a blast on view;
/// 200 each until 26 Nov, raised with the 10 kt yield so more goes flying.)
pub(super) const THROW_MAX: usize = 500;

pub(super) const PLUME_MAX: usize = 500;
/// At most this many of a blast's held pieces (hard rock held together in
/// big chunks) are thrown out whole as tumbling rock bodies, on screen only:
/// those in its crater's ground first, as the crater goes, then those left
/// lying open to the crater, the cavity or the sky, highest first. The
/// crater's others fly with its ground, as before, and the rest stay where
/// they are, cracked. (Each is a physics body; the game keeps at most 400
/// small bodies in the air at once.)
const CHUNKS_MAX: usize = 24;

impl Sim {
    /// Times today's value for a part of a blast, by the spectacle lever
    /// (src/spectacle.rs) as the world's tuning sets it.
    pub(crate) fn spectacle(&self, part: crate::spectacle::Part) -> f64 {
        self.world.tune.spectacle(part)
    }

    /// The crater a buried charge throws out, half-width and depth at its
    /// middle (m), `depth` m down: today's (`CRATER_W` of its loosened
    /// column's top, `CRATER_D` of that deep), and on the spectacle lever's
    /// `crater` the cratering shots' (SHOT_CRATER) at its real end, and 1.3
    /// times the bigger at its movie end. (Today's is the loosened column's,
    /// for the cutters: at 10 kt 41 m by 16 m, and 7 m once its fallback
    /// was in, where the shots make 88 m by 55 m; the accuracy pass, 8 Dec.)
    pub(super) fn buried_crater(&self, r: f64, lt: f64, yield_kt: f64, depth: f64, nuclear: bool) -> (f64, f64) {
        let wt = r * lt * CRATER_W;
        let today = (wt, wt * CRATER_D);
        let w = yield_kt.max(1e-3).powf(0.294);
        let l = depth.max(0.0) / w / if nuclear { 1.0 } else { CONVENTIONAL_DEEPER };
        let i = SHOT_CRATER.iter().rposition(|t| t.0 <= l).unwrap_or(0);
        let (a, b) = (SHOT_CRATER[i], SHOT_CRATER[(i + 1).min(SHOT_CRATER.len() - 1)]);
        let f = if b.0 > a.0 { ((l - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
        let real = ((a.1 + (b.1 - a.1) * f) * w, (a.2 + (b.2 - a.2) * f) * w);
        let s = self.world.tune.spectacle_position(crate::spectacle::Part::Crater);
        let pick = |r: f64, t: f64| crate::spectacle::blend(r, t, 1.3 * r.max(t), s);
        (pick(real.0, today.0), pick(real.1, today.1))
    }

    /// The most big pieces a blast throws out whole (CHUNKS_MAX, by the
    /// spectacle lever).
    /// The air blast's scouring (see SCOUR_KPA) as the spectacle lever's
    /// `scour` (k) has it: from 1/k times the strength, k times as deep (the
    /// depth goes as the log of the strength). Today's (1) is a game rule,
    /// the top metres of a blast's ground going; real blast winds strip
    /// centimetres (k 0.05: the top metre only, from 500 kPa, near the
    /// crater). (8 Dec, the accuracy pass: at 10 kt it took 10 to 16 m of
    /// ground off 70 m round, 7 m at 200 m.)
    fn scour_rule(&self) -> (f64, f64) {
        let k = self.spectacle(crate::spectacle::Part::Scour).max(1e-3);
        (SCOUR_KPA / k, SCOUR_DOWN.powf(1.0 / k))
    }

    fn chunks_max(&self) -> usize {
        (CHUNKS_MAX as f64 * self.spectacle(crate::spectacle::Part::BigPieces)).round().max(0.0) as usize
    }
}
/// A thrown piece flies at this share of the speed the blast throws its
/// crater's ground at the middle (35 m/s x its power): heavy, so a good deal
/// slower than even the crater's rim (EJECTA_RIM_SHARE of it), and slower
/// still the bigger it is.
const CHUNK_SHARE: f64 = 0.2;
/// A piece left in the ground is thrown only where it can move this far (m)
/// its way without running into anything (a cell thrown out beside it
/// leaves a hole too small to throw it into)...
const CHUNK_CLEAR: i64 = 4;
/// ...and as far as it flies in this long (s), and at least its own size.
const CHUNK_LOOK_S: f64 = 0.3;
/// The crater thrown out over a blast: this share of the loosened column's
/// top half-width each side...
pub(super) const CRATER_W: f64 = 0.85;
/// ...and this share of that deep at its middle.
pub(super) const CRATER_D: f64 = 0.4;
/// Most cells thrown out of a crater (the top layers first; the rest stays
/// as rubble). Raised from 3000 on 26 Nov (Benjamin: the throw looked
/// uneven) to what the screen can fly at once (20,000), and on 27 Nov, with
/// the ground thrown in clumps, well past the whole bowl of a 10,000 kt
/// blast (about 50,000 cells; at 20,000, craters past about 1000 kt came
/// out shallower than their size).
/// 4 million from 1 Dec, with clumps up to 16 x 16 (Benjamin: any force on
/// any amount of ground; a 1 Gt crater's bowl is about a million cells).
pub(super) const CRATER_MAX: usize = 4_000_000;
/// A crater's ground flies as single cells while it is at most this many;
/// past that, in clumps of neighbouring cells (2 x 2 up to 4 x 4, see
/// `bodies::CLUMP_MAX`), so a big crater throws all its ground with at most
/// about CRATER_MAX / 16 pieces in the air (flying 20,000 single cells was
/// most of the dearest tick of a big blast).
pub(super) const CRATER_PIECES: usize = 4_000;
/// The side of the biggest clump (cells): 4 until 1 Dec; past 4 x 4 a clump
/// is ground at a coarser level of detail, drawn as one square zoomed out.
const CLUMP_SIDE: usize = 16;
/// ...and zoomed out by the screen's block alone (about a pixel), up to
/// this: at 32 m a pixel a 16 m clump is half a pixel, and a 100 Gt
/// crater's 178,000 such pieces didn't fit in the air (MAX_DROPS), the rest
/// set down at once where they would land while its dome still rose.
const CLUMP_SIDE_FAR: usize = 32;
/// A crater whose clumps are this many cells a side or more is worked out
/// a block (a clump) at a time, not cell by cell (see `crater_blocks`).
const CRATER_BLOCK_SIDE: usize = 4;
/// At most about this many of a crater's cells are lifted out a game second
/// (each one lifted opens the ground under it, at a few microseconds): a big
/// crater is thrown out over a few seconds, not all in the 0.6 s a small
/// one takes.
const CRATER_LIFT_PER_S: f64 = 40_000.0;
/// How fast a crater throws its ground: fastest in the middle (the blast's
/// own speed), falling off towards the rim to EJECTA_RIM_SHARE of that
/// (as Housen and Holsapple's scaling has it, if more gently), and never
/// slower than gets it past the rim over the ground as it lies.
/// (Tried 27 Nov: the rim as slow as the body's pull brings it down just
/// past the rim, the physics of a real asteroid. On these small bodies the
/// pull is so weak that the ground then hung over the crater in two thin
/// streams for minutes, like smoke; the fast fan Benjamin had approved was
/// put back, gentler at the rim, until he picks.)
const EJECTA_RIM_SHARE: f64 = 0.45;
/// A sapper hovers this high over the ground while it moves along it
/// looking for its way down (less under a low roof) (Benjamin, 26 Nov).
pub(super) const HOVER_M: f64 = 5.0;
/// How high a sapper flies over the ground until it drops onto where it goes
/// under (m; Benjamin, 7 Dec: 40 to 50 m).
pub(super) const FLY_HIGH_M: f64 = 45.0;
/// Half the width of the shaft a sapper bores (m either side of its middle):
/// as wide as its hull (it was 3 m wide; Benjamin, 26 Nov: wider).
pub(super) const SHAFT_HALF: i64 = 3;
/// How far past the broken rock the shock cracks it all through into
/// blocks, in blast radii.
pub(super) const CRACK_REACH: f64 = 1.2;
/// How much further again (blast radii) it cracks the rock thinly: only
/// some of the bigger blocks out there crack, fewer the further out, and
/// only some of their edges, the cracks themselves, are cracked and drawn
/// (the rock between them holds). Underground tests crack rock out to 80 to
/// 120 m/kt^1/3 (docs/explosions-research.md); with this the cracks reach
/// 70 to 90 m/kt^1/3 at the farthest, where the full blocks alone reached 45
/// to 50.
pub(super) const CRACK_FAR: f64 = 3.2;
/// The far zone starts this far into the near one (as a share of
/// CRACK_REACH), and comes in gradually up to the near one's end, so that
/// the two together thin out steadily. (Starting where the near one ended,
/// it was thicker than the near one's faded end: a thin ring with a denser
/// ring of cracks outside it.)
const FAR_FROM: f64 = 0.4;
/// How wide the far zone is in all (blast radii), and how far into it (as
/// a share of that) it has come in fully.
const FAR_W: f64 = CRACK_REACH * (1.0 - FAR_FROM) + CRACK_FAR;
const FAR_IN: f64 = CRACK_REACH * (1.0 - FAR_FROM) / FAR_W;
/// The share of the far zone's blocks that crack once it has come in, in
/// the hardest rock at 10 kt (more for a bigger blast, as its blocks are
/// bigger, so that its cracks lie about as thickly; fewer in softer rock,
/// and none at its outer edge)...
const FAR_SHARE: f64 = 0.2;
/// ...and the share of a cracked block's edges that are cracks there (less
/// at its outer edge).
const FAR_EDGE: f64 = 0.7;
/// The far zone's blocks (m across) in its inner, middle and outer thirds,
/// at 10 kt; bigger for bigger blasts, as the square root of the radius, so
/// that a big blast's far cracks grow with the length of their edges rather
/// than with the area they cover.
const FAR_SIZES: [f64; 3] = [10.0, 14.0, 20.0];

/// After a buried blast the roof of its cavity falls in, leaving a chimney
/// of rubble over it (docs/explosions-research.md). Where a blast has no
/// loosened column (a tunneler's end), the rock over it up to this many melt
/// radii (the molten heart's radius) over the charge is left loose. Real
/// chimneys rise 4 to 6 cavity radii; ours is the top of that, as our melt
/// radius (about 4 m/kt^1/3) is at the small end of real cavities (4 to 12).
const CHIMNEY_TALL: f64 = 6.0;
/// In soft rock the rays break the ground out to nearly 2 blast radii, past
/// 6 melt radii, so the chimney always rises at least this many melt radii
/// over where the rays going straight up stopped (real chimneys reach
/// about as far as the crushed rock round the cavity, or a little past it).
const CHIMNEY_OVER: f64 = 2.0;
/// The rays this close to straight up (radians) tell where the broken
/// ground ends over the charge.
const CHIMNEY_RAYS: f64 = 0.26;
/// The chimney's half-width at the charge and at its top, in melt radii: a
/// little wider than the cavity at the bottom, narrowing upwards, and
/// rounded off over its last fifth.
const CHIMNEY_BASE: f64 = 2.5;
const CHIMNEY_TOP: f64 = 1.5;
/// The roof starts to fall in this long after the blast (game s), so that
/// it reads as a collapse after the shock and not as part of it...
const CHIMNEY_DELAY_S: f64 = 1.0;
/// ...and the collapse climbs from the top of the broken ground to the
/// chimney's top over this long (s), as a real one works its way up.
const CHIMNEY_CLIMB_S: f64 = 1.0;

/// Whether loose rubble in sight pours (see pour.rs) rather than moving a
/// cell at a time; the most cells of a column lifted to pour at once; how
/// fast rubble going down a slope sets off (m/s).
pub(super) const POUR_ON: bool = true;
/// Plants deeper than this under the ground (m: roots, cave plants) are
/// torn up with ground a blast or a collapse loosens round them.
const BURIED_PLANT_M: f64 = 3.0;
const RUN_POUR: usize = 4096;
const POUR_SLIDE_V: f64 = 1.5;
/// Cells settling at once from which ground going down slopes pours.
const POUR_BULK: usize = 5_000;

/// Most cells a piece of loose rubble falls in one tick through open space
/// (as `sandbox::FALL_MAX`). (16 tried on 7 Dec, to settle sooner: a tapped
/// magma vent then flared up again once rubble slid into it.)
const RUBBLE_FALL: usize = 8;
/// Loose ground over open space falls with the columns this many either
/// side (see `shared_fall`), looking this far down for the gaps.
const FALL_SHARE_W: i64 = 4;
/// How often broken rock at the top of a step two across goes two over and
/// one down (see `settle`): always, for slopes of about 27 degrees. (Half
/// the time, by where it lay, a peak whose top was one that didn't stood
/// on at 45.)
const REPOSE_FAR: f64 = 1.0;

/// How many columns ahead a cell sliding down a heap zoomed out looks for
/// the ground to go on dropping (see `settle`).
const SLIDE_LOOK: i64 = 8;
/// A drop beside loose ground at least this deep (cells): with only grains
/// in its way, it pours out over it (see `settle`).
const SLIDE_TALL: usize = 6;

/// Leaves of ground made at once ahead of a blast (see `ground_prep`).
const PREP_BATCH: usize = 16;

/// Whether a look is broken rock's for settling: rubble, or rubble charred
/// by a blast's flash (`blast_scar`). (Until 8 Dec charred rubble settled
/// as other loose ground, no sliding, no gentle slope: a crater's rim
/// charred while still settling stood in teeth.)
pub(super) fn rubbly(look: u8) -> bool {
    look == Look::RUBBLE || look == Look::SCORCHED
}

/// Whether broken rock at `c` is a piece that goes two over and one down
/// (see `settle`): decided by where it is, so the same each time it is
/// looked at.
fn repose_far(c: (i64, i64)) -> bool {
    REPOSE_FAR >= 1.0 || crate::noise::unit(hash(0x2E90, c.0, c.1, 0)) < REPOSE_FAR
}
const FALL_LOOK_MAX: usize = 512;
/// Zoomed out, where the screen's blocks are this many cells or more, a
/// slope's loose rubble slumps a block over at once (see `slump_shown`):
/// a column over at a time, the slopes of a 1 Gt fissure charge's
/// loosened ground took tens of thousands of small slumps a tick for
/// seconds to settle (2 Dec), each a few cells.
const SLUMP_WIDE_FROM: i64 = 4;
/// Rubble cells moved per tick, at most (a safety net, not a ration: a
/// column falling counts each of its cells; 20,000 until 29 Nov, when a
/// collapse of 700,000 cells was still trickling in after a minute with the
/// machine four-fifths idle)...
pub(super) const SETTLE_PER_TICK: usize = 1_500_000;
/// ...and looked at, at most (the nearest the centre first). Every cell
/// waiting was once gone through each tick, so a big blast's few hundred
/// thousand cells of rubble cost tens of milliseconds a tick for a minute.
const SETTLE_LOOK: usize = 200_000;

/// Loose cells that may settle, kept nearest the centre first (as `settle`
/// goes through them), so a tick takes the nearest few without sorting or
/// going through all the rest.
#[derive(Default)]
pub(super) struct Settling(crate::swarm::MinCells<i64>);

impl Settling {
    pub(super) fn of(cells: &CellBits) -> Settling {
        let mut s = Settling::default();
        for c in cells.iter() {
            s.insert(c);
        }
        s
    }

    pub(super) fn insert(&mut self, c: (i64, i64)) {
        self.0.insert(c, c.0 * c.0 + c.1 * c.1);
    }

    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    pub(super) fn contains(&self, c: &(i64, i64)) -> bool {
        self.0.contains(c)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The nearest `n` (at most) taken out, nearest first.
    fn take_nearest(&mut self, n: usize) -> Vec<(i64, i64)> {
        self.0.take_first(n)
    }
}

/// The heart of a sapper's blast is heated to this (K): it melts, and cools
/// to glass after about this long (s; it was 25, and Benjamin, 26 Nov: the
/// blast's glow lingered far too long).
pub(super) const MELT_K: f64 = 2000.0;

pub(super) const MELT_COOL_S: f64 = 6.0;

/// Ground this hot next to a sapper (a blast's heat) destroys it, and so sets it off.
pub(super) const SAPPER_COOK_K: f64 = 800.0;

/// The blocks a blast's shock cracks rock into, of one size: a Voronoi
/// pattern, each block round a site jittered in its square of the grid.
/// Each site (and its block's roll of the dice) is worked out once, not
/// nine times for every cell looked at, and kept in tiles of 32 x 32 sites
/// over the box `x0..x1`, `y0..y1`, each made when first needed (made all
/// at once, a big blast's box took milliseconds to fill).
struct Blocks {
    size: f64,
    blast: u64,
    /// The first tile's first site, and how many tiles across and down.
    i0: i64,
    j0: i64,
    ni: i64,
    nj: i64,
    /// Each site's place and its block's roll.
    tiles: Vec<Option<Box<[[f64; 3]]>>>,
}

/// Sites along a side of a tile of blocks.
const TILE: i64 = 32;

impl Blocks {
    fn new(size: f64, blast: u64, x0: i64, y0: i64, x1: i64, y1: i64) -> Blocks {
        let (i0, j0) = ((x0 as f64 / size).floor() as i64 - 2, (y0 as f64 / size).floor() as i64 - 2);
        let (ni, nj) = (((x1 as f64 / size).floor() as i64 + 3 - i0 + TILE - 1) / TILE, ((y1 as f64 / size).floor() as i64 + 3 - j0 + TILE - 1) / TILE);
        Blocks { size, blast, i0, j0, ni, nj, tiles: (0..ni * nj).map(|_| None).collect() }
    }

    fn work_out(&self, i: i64, j: i64) -> [f64; 3] {
        let (size, k) = (self.size, self.size as u64);
        let px = (i as f64 + crate::noise::unit(hash(47, i, j, k))) * size;
        let py = (j as f64 + crate::noise::unit(hash(53, j, i, k))) * size;
        let id = hash(0xF2AC, i, j, k);
        [px, py, crate::noise::unit(hash(id, self.blast as i64, 0, 71))]
    }

    fn site(&mut self, i: i64, j: i64) -> [f64; 3] {
        let (a, b) = (i - self.i0, j - self.j0);
        let (ta, tb) = (a.div_euclid(TILE), b.div_euclid(TILE));
        if ta < 0 || tb < 0 || ta >= self.ni || tb >= self.nj {
            return self.work_out(i, j);
        }
        let k = (tb * self.ni + ta) as usize;
        if self.tiles[k].is_none() {
            let (fi, fj) = (self.i0 + ta * TILE, self.j0 + tb * TILE);
            self.tiles[k] = Some((0..TILE * TILE).map(|n| self.work_out(fi + n % TILE, fj + n / TILE)).collect());
        }
        let tile = self.tiles[k].as_ref().unwrap();
        tile[((b - tb * TILE) * TILE + (a - ta * TILE)) as usize]
    }

    /// The tiles round each of `cells` (and the sites round them) worked
    /// out, so `of_made` finds them. (Over the box round them all, a 10 Gt
    /// blast's shells' box was its whole disc: hundreds of megabytes of
    /// tiles, a second to free when it was done; 2 Dec.)
    fn make_for(&mut self, cells: &[(i64, i64)]) {
        let size = self.size;
        let mut tiles: Vec<(i64, i64)> = Vec::new();
        let mut last = (i64::MIN, i64::MIN);
        // (Every 16th cell: a tile is 32 sites, over a hundred cells, across,
        // and the tiles beside each are made too.)
        for &(x, y) in cells.iter().step_by(16) {
            let (i, j) = ((x as f64 / size).floor() as i64, (y as f64 / size).floor() as i64);
            let t = ((i - self.i0).div_euclid(TILE), (j - self.j0).div_euclid(TILE));
            if t != last {
                last = t;
                tiles.push(t);
            }
        }
        tiles.sort_unstable();
        tiles.dedup();
        for (ta, tb) in tiles {
            // (And the tiles beside: a cell's nine sites may lie over its
            // tile's edge.)
            for db in -1..=1 {
                for da in -1..=1 {
                    let (a, b) = (ta + da, tb + db);
                    if a >= 0 && b >= 0 && a < self.ni && b < self.nj && self.tiles[(b * self.ni + a) as usize].is_none() {
                        self.site(self.i0 + a * TILE, self.j0 + b * TILE);
                    }
                }
            }
        }
    }

    /// The tiles wholly within `r` of `at` let go (the front has passed
    /// them: kept, a 10 Gt blast's were some 30,000 tiles, 700 MB, two
    /// seconds to free when it was done; 2 Dec).
    fn free_within(&mut self, at: (f64, f64), r: f64) {
        let (size, span) = (self.size, (TILE as f64) * self.size);
        for k in 0..self.tiles.len() {
            if self.tiles[k].is_none() {
                continue;
            }
            let (ta, tb) = ((k as i64) % self.ni, (k as i64) / self.ni);
            let (x0, y0) = ((self.i0 + ta * TILE) as f64 * size, (self.j0 + tb * TILE) as f64 * size);
            let fx = (x0 - at.0).abs().max((x0 + span - at.0).abs()) + size;
            let fy = (y0 - at.1).abs().max((y0 + span - at.1).abs()) + size;
            if fx * fx + fy * fy < r * r {
                self.tiles[k] = None;
            }
        }
    }

    /// As `of`, without keeping what it works out (for many threads at
    /// once: see `make_for`).
    fn of_made(&self, x: i64, y: i64) -> ((i64, i64), f64) {
        let size = self.size;
        let (i0, j0) = ((x as f64 / size).floor() as i64, (y as f64 / size).floor() as i64);
        let (mut best, mut id, mut roll) = (f64::INFINITY, (0, 0), 0.0);
        for i in i0 - 1..=i0 + 1 {
            for j in j0 - 1..=j0 + 1 {
                let (a, b) = (i - self.i0, j - self.j0);
                let (ta, tb) = (a.div_euclid(TILE), b.div_euclid(TILE));
                let site = if ta < 0 || tb < 0 || ta >= self.ni || tb >= self.nj {
                    self.work_out(i, j)
                } else {
                    match &self.tiles[(tb * self.ni + ta) as usize] {
                        Some(tile) => tile[((b - tb * TILE) * TILE + (a - ta * TILE)) as usize],
                        None => self.work_out(i, j),
                    }
                };
                let [px, py, u] = site;
                let d = (px - x as f64).powi(2) + (py - y as f64).powi(2);
                if d < best {
                    best = d;
                    id = (i, j);
                    roll = u;
                }
            }
        }
        (id, roll)
    }

}

/// How fast a blast's shock runs through the ground (m a game second), as
/// real P-waves do (Benjamin, 27 Nov: the shock runs at the rock's real
/// speed). Through loose ground (rubble, sand, regolith) about 1 km/s; through
/// solid rock from that up to SHOCK_HARD_MPS, by its hardness: hardness 6
/// (granite) about 5.5 km/s, as granite's own. (It ran at 200 m/s until 27
/// Nov, to be seen racing out; at the real speed it reaches the ground over a
/// 10 kt charge in about a fiftieth of a second, and the dome and its bursting
/// carry the show.)
const SHOCK_LOOSE_MPS: f64 = 1_000.0;
const SHOCK_MPS_PER_HARDNESS: f64 = 900.0;
const SHOCK_HARD_MPS: f64 = 6_000.0;
/// ...through water, brine or magma.
const SHOCK_LIQUID_MPS: f64 = 1_500.0;
/// The shock of a burst in the air reaches the ground at about the speed of
/// sound (on a body with air; with none, its flash reaches it at once).
const SHOCK_AIR_MPS: f64 = 340.0;
/// The dome of ground over a buried charge bursts and its gas vents this
/// many seconds per kt^1/3 after it goes off (Sedan, 104 kt at 194 m: just
/// under 4 s)...
const VENT_S_NUCLEAR: f64 = 0.85;
/// ...and about half as soon for a conventional charge, whose hot gas does
/// more of the work.
const VENT_S_CONVENTIONAL: f64 = 0.45;
/// Buried shallower than this (m/kt^1/3; a sapper's charge is at about 37),
/// a dome has less ground to lift and bursts sooner, in proportion, down to
/// at once at the surface. A conventional charge's is CONVENTIONAL_DEEPER
/// times as deep.
const VENT_FULL_DEPTH: f64 = 30.0;
/// The hole a blast leaves, by its scaled depth, depth / W^0.294 (the
/// cratering shots' fit, docs/explosion-sequence.md): a crater thrown out
/// up to CRATER_TO (the most thrown out at about 45), a subsidence crater up
/// to SUBSIDE_TO, a low mound (a retarc) up to MOUND_TO, and deeper nothing
/// at the surface (contained: about 92 to 122 m/kt^1/3).
const CRATER_TO: f64 = 65.0;
/// The cratering shots' fit itself (the same table): by λ', the crater's
/// radius and depth at its middle, each over W^0.294 (m). A conventional
/// charge's λ' is over CONVENTIONAL_DEEPER first.
const SHOT_CRATER: [(f64, f64, f64); 6] = [(0.0, 13.0, 6.0), (5.0, 37.0, 15.0), (20.0, 43.0, 30.0), (45.0, 47.0, 25.0), (70.0, 25.0, 10.0), (90.0, 0.0, 0.0)];
const SUBSIDE_TO: f64 = 90.0;
const MOUND_TO: f64 = 120.0;
/// A conventional charge makes the same shapes of hole about this many times
/// as deep.
const CONVENTIONAL_DEEPER: f64 = 1.3;
/// A charge less deep than this (m) is on the surface, for the screen (the
/// ground beside it may lie a little higher than right over it).
const OPEN_DEPTH_M: f64 = 3.0;

/// When a buried blast's shock reaches the surface, the ground over it jumps
/// up (spall; docs/explosion-sequence.md): right over the charge at
/// SPALL_V_K / λ^SPALL_V_POW m/s, λ its depth in m/kt^1/3 (a fit through the
/// cratering shots: Sedan, λ 41, jumped at 32 m/s), at most SPALL_V_MAX for
/// a shallow charge...
const SPALL_V_K: f64 = 4.0e4;
const SPALL_V_POW: f64 = 1.9;
const SPALL_V_MAX: f64 = 100.0;
/// ...falling off away from over it as (depth / distance from the charge)
/// to this power...
pub const SPALL_FALLOFF: f64 = 2.9;
/// ...out to where it jumps at least this fast (m/s), and at most
/// SPALL_REACH times the depth either side (real spall reaches 1.5 to 3).
const SPALL_MIN_MPS: f64 = 3.0;
const SPALL_REACH: f64 = 3.0;
/// The ground is thrown away from the charge, its upward part counted this
/// many times over (the shock bouncing off the surface throws the ground up
/// far more than out), so it goes up nearly straight over the charge and at
/// about 50 degrees at the zone's edge.
const SPALL_UP: f64 = 3.0;
/// Machines on ground that jumps at least this fast (m/s) are wrecked by it
/// (Benjamin, 27 Nov: the ground thrown under them wrecks them, from the
/// real spall zone), and animals on it killed: all the ground that is kicked
/// up. (It was 5 m/s until 27 Nov, and a cutter on ground kicked up at 3 to
/// 5 m/s, 140 to 182 m out at 10 kt, was left where it was.)
const SPALL_WRECK_MPS: f64 = SPALL_MIN_MPS;
/// Outside the crater, the ground's top SPALL_DEEP_M (where it jumps at
/// least SPALL_DEEP_FROM m/s; SPALL_THIN_M further out) is kicked up with
/// the plants on it...
const SPALL_DEEP_M: f64 = 2.0;
const SPALL_THIN_M: f64 = 1.0;
const SPALL_DEEP_FROM: f64 = 10.0;
/// ...and falls back near where it was within about SPALL_HOP_S, pulled
/// back down at least as hard as on Earth (on these small bodies the real
/// pull is a few thousandths of that: kicked up a few metres a second, the
/// ground would hang there for minutes or leave the body; see
/// `bodies::Flight::fall`).
const SPALL_FALL: f64 = 9.8;
const SPALL_HOP_S: f64 = 2.5;

/// How high a fissure charge's heave lifts its ground, at most: a share of
/// how deep the heaved ground goes.
const HEAVE_SWELL: f64 = 0.35;

/// How fast ground kicked up (pulled back as SPALL_FALL and SPALL_HOP_S
/// have it) jumps to rise `h` m.
fn hop_v(h: f64) -> f64 {
    // Pulled back at 2 v / SPALL_HOP_S it rises v SPALL_HOP_S / 4; at
    // SPALL_FALL, v^2 / (2 SPALL_FALL).
    let v = 4.0 * h / SPALL_HOP_S;
    if 2.0 * v / SPALL_HOP_S >= SPALL_FALL {
        v
    } else {
        (2.0 * SPALL_FALL * h).sqrt()
    }
}
/// At most about this many cells of kicked-up ground are lifted a game
/// second (as CRATER_LIFT_PER_S, besides it).
const SPALL_LIFT_PER_S: f64 = 20_000.0;
/// The work of looking up the ground at a place along the kicked-up ground
/// (counted as for the crater's three looks, 40, it took about two and a
/// half times as long a unit of work as the rest in ground nothing had
/// touched yet: 12 ms for half a tick's budget at 10 kt).
const SPALL_GROUND_WORK: u64 = 150;
/// Kicked-up ground flies as single cells while it is at most this many
/// cells; past that in clumps of 2 x 2.
const SPALL_PIECES: usize = 3_000;
/// Ground a blast throws whose plan (worked out on the budget) is ready only
/// after its time has come goes from as far along its way as it would have
/// got by now, but at most this far (s): further, a 1000 kt blast's ground
/// popped tens of metres into the air in a frame. Past that the whole of it
/// goes that much later, nearest the charge first as it would have (when
/// all that was overdue went at once, the jump no longer spread out from
/// over the charge), and so do the machines and animals it throws.
const SPALL_CATCH_S: f64 = 0.2;

/// Whether to say on the console when each blast's crater and kicked-up
/// ground go, and how late (DFT_BLAST_LOG set; for measuring).
/// Whether working ahead of blasts is turned off (DFT_NO_PRIME set; for
/// measuring what it gains).
pub(super) fn prime_off() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::flag!("DFT_NO_PRIME"))
}

pub(super) fn blast_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::flag!("DFT_BLAST_LOG"))
}
/// The crater's ground rises as a dome from when the shock reaches it until
/// it bursts, at this share of the jump's speed: Sedan's rose 90 m in its
/// 3.7 s, about 24 m/s on average against its 32 m/s jump (the Earth's pull
/// slowing it as its gas pushed; ours rises steadily, the body's pull being
/// so weak).
const DOME_SHARE: f64 = 0.75;
/// The most a dome's middle rises before it bursts, as a share of its
/// crater's half width: Sedan's rose 90 m over a crater 185 m in radius
/// (half); ours are narrower for their yield. At most a hemisphere, and
/// only for a dome rising DOME_CAP_FROM_S or longer (a big charge's, rising
/// for a minute or more; a small one's rise is left as it was).
const DOME_RISE_MAX: f64 = 1.0;
const DOME_CAP_FROM_S: f64 = 10.0;
/// How much the dome's ground swells as it rises, by the time it bursts (a
/// share of how deep each piece lies: broken rock takes about a third more
/// room than whole): the deeper, the slower it rises, by that much. It
/// opens up between its pieces but holds together as a dome. (Until 30 Nov the bottom stood still and every layer rose at
/// its own speed, so the layers pulled apart into thin stripes of single
/// cells with sky between them, wider apart the higher it rose.)
const DOME_SWELL: f64 = 0.3;
/// The plants over thrown ground are looked for up to this high (m; the
/// tallest trees are about 110 m), each column only as far as this past
/// the highest plant cell found in it so far (a crown over a gap is
/// found joined up to what was thrown: see `blast_hang`).
const PLANT_TOP_M: f64 = 120.0;
const PLANT_GAP_M: f64 = 2.5;
/// Plants left hanging once the ground under them is thrown (a branch of a
/// tree whose trunk went) are looked for joined up to the plants thrown; a
/// joined-up stand bigger than this many cells is taken as holding itself
/// up on a trunk of its own.
const HANG_MAX: usize = 4_000;

/// The air blast, on a body with air (docs/explosion-sequence.md, step 7):
/// the air's pressure at the ground (kPa; the bodies give none of their own
/// yet, so every body with air is taken to have the Earth's) and the speed
/// of sound in it (m/s): the speed its front runs out at once it is weak.
/// Close in it runs faster, by its strength (see `AirFront`).
const AIR_KPA: f64 = 101.325;
const SOUND_MPS: f64 = 340.0;

/// How far out past a crater's rim its thrown ground comes down, at most
/// (crater half widths), and how it thins outwards: out = BLANKET_REACH
/// u^BLANKET_POW, u even in 0 to 1. This is a slice of the world, so all of a
/// crater's ground lands on its two sides, where a real one's spreads round
/// a ring that widens outwards: to keep its rim as low as a real one's,
/// about a tenth of its depth, it has to go further, thinner. (Out to 3
/// half widths at u^3, the rims stood as high as the craters were deep, 400
/// to 500 m round a 50 Mt one, and slid back in to fill them; 9 Dec.)
const BLANKET_REACH: f64 = 8.0;
const BLANKET_POW: f64 = 1.5;

/// How many distances an air blast's front's times are kept for (see
/// `AirFront`): from FRONT_FIRST_M out, each FRONT_STEP times the last
/// (out to about 100 km).
pub const FRONT_N: usize = 32;
const FRONT_FIRST_M: f64 = 1.0;
const FRONT_STEP: f64 = 1.4495;

/// How long an air blast's front takes to get out to each of FRONT_N
/// distances (s after it leaves; see FRONT_STEP): its speed there, by
/// Rankine-Hugoniot from its strength there, U = c0 sqrt(1 + 6 dP / 7 P0),
/// added up along the way. A strong front runs well over the speed of
/// sound: 10 kt of TNT on the ground gets some 400 m out in 0.3 s, where
/// at 340 m/s it got 100 m (until 9 Dec; the accuracy critics, 8 Dec, two
/// of them separately). The screen draws its ring by the same table (it is
/// carried on `Boom`), so the wave drawn is where trees are blown down.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AirFront(pub [f32; FRONT_N]);

impl AirFront {
    /// How long its front takes to get `d` m out (s after it leaves).
    pub fn secs(&self, d: f64) -> f64 {
        let t = &self.0;
        if d <= FRONT_FIRST_M {
            return t[0] as f64 * d.max(0.0) / FRONT_FIRST_M;
        }
        let k = (d / FRONT_FIRST_M).ln() / FRONT_STEP.ln();
        let i = k.floor() as usize;
        if i + 1 >= FRONT_N {
            let last = FRONT_FIRST_M * FRONT_STEP.powi(FRONT_N as i32 - 1);
            return t[FRONT_N - 1] as f64 + (d - last) / SOUND_MPS;
        }
        let (d0, d1) = (FRONT_FIRST_M * FRONT_STEP.powi(i as i32), FRONT_FIRST_M * FRONT_STEP.powi(i as i32 + 1));
        t[i] as f64 + (t[i + 1] - t[i]) as f64 * (d - d0) / (d1 - d0)
    }

    /// How far out its front is `s` s after it leaves (m).
    pub fn reach(&self, s: f64) -> f64 {
        let t = &self.0;
        if s <= 0.0 {
            return 0.0;
        }
        if s <= t[0] as f64 {
            return FRONT_FIRST_M * s / (t[0] as f64).max(1e-9);
        }
        if s >= t[FRONT_N - 1] as f64 {
            return FRONT_FIRST_M * FRONT_STEP.powi(FRONT_N as i32 - 1) + (s - t[FRONT_N - 1] as f64) * SOUND_MPS;
        }
        let i = t.partition_point(|&x| (x as f64) <= s) - 1;
        let (d0, d1) = (FRONT_FIRST_M * FRONT_STEP.powi(i as i32), FRONT_FIRST_M * FRONT_STEP.powi(i as i32 + 1));
        d0 + (d1 - d0) * (s - t[i] as f64) / (t[i + 1] - t[i]).max(1e-9) as f64
    }

    /// The front of a blast whose strength `d` m out is `kpa(d)`.
    fn new(kpa: impl Fn(f64) -> f64) -> AirFront {
        let speed = |r: f64| SOUND_MPS * (1.0 + 6.0 * kpa(r) / (7.0 * AIR_KPA)).sqrt();
        let mut t = [0.0f32; FRONT_N];
        let (mut acc, mut from) = (0.0f64, 0.0f64);
        for (k, slot) in t.iter_mut().enumerate() {
            let to = FRONT_FIRST_M * FRONT_STEP.powi(k as i32);
            // (Eight steps between each pair, each at its middle.)
            for j in 0..8 {
                let (a, b) = (from + (to - from) * j as f64 / 8.0, from + (to - from) * (j + 1) as f64 / 8.0);
                acc += (b - a) / speed(0.5 * (a + b));
            }
            *slot = acc as f32;
            from = to;
        }
        AirFront(t)
    }
}
/// Its strength by the Kinney-Graham fit for TNT in the open, taking a
/// nuclear charge's blast as half its yield's worth of TNT (the rest leaves
/// as heat and radiation; a conventional charge's yield is already counted
/// in TNT), and the ground doubling back what reaches it as 1.8 times as much
/// (a burst on the surface; one over it reflects as strongly near the ground).
const NUCLEAR_BLAST_SHARE: f64 = 0.5;
const GROUND_REFLECT: f64 = 1.8;
/// A buried charge lets out only this share of the air blast it would make on
/// the surface, by its scaled depth (depth / W^0.294 m, a conventional
/// charge's taken 1.3 times shallower, as for the hole it leaves; see
/// `BlastTimeline`): about 0.3 at a quarter of the cratering optimum (45),
/// 0.05 to 0.1 at the optimum, under 0.02 once it is contained (120), and in
/// between along a smooth curve (the fit's points joined in the logarithm).
const TRANSMIT: [(f64, f64); 4] = [(0.0, 1.0), (11.25, 0.3), (45.0, 0.075), (120.0, 0.015)];
/// The ground over a buried charge jumping pushes the air like a piston:
/// about 0.41 kPa a m/s of its jump (Sedan's 32 m/s made about 13 kPa over
/// it), falling off as 1 over the distance past the charge's depth. The
/// stronger of this and the fit is taken: a deep (contained) shot's ground
/// still jumps when the gas it lets out is next to nothing.
const PISTON_KPA_PER_MPS: f64 = 0.41;
/// Machines are blown away from as little as this (kPa: a wind of about 5
/// m/s behind the front), as far as the wind behind the front carries them
/// in PUSH_S, at most PUSH_MAX_MPS (Benjamin, 27 Nov: the pressure wave
/// blasts them away, with minor damage that grows with its strength).
const PUSH_KPA: f64 = 2.0;
const PUSH_S: f64 = 0.3;
const PUSH_MAX_MPS: f64 = 150.0;
/// The damage: a cutter has a small chance of being wrecked from
/// CUTTER_WRECK_KPA, rising to CUTTER_WRECK_MAX at CUTTER_WRECK_FULL; a
/// hauler loses its whole working life at HAULER_LIFE_KPA, in proportion
/// below; a walker loses WALKER_HP_PER_KPA of its health a kPa (a forester
/// has 2,000, an abductor 100,000).
const CUTTER_WRECK_KPA: f64 = 100.0;
/// Overpressure (kPa) that tears the mother swarm's storage drones apart
/// (units/immolate.rs): twice what wrecks a cutter, for machines hundreds of
/// times its size.
const STORAGE_WRECK_KPA: f64 = 200.0;
const CUTTER_WRECK_FULL: f64 = 400.0;
const CUTTER_WRECK_MAX: f64 = 0.25;
const HAULER_LIFE_KPA: f64 = 400.0;
const WALKER_HP_PER_KPA: f64 = 2.0;
/// How fast a hauler flies back to where it was once thrown (m/s).
const HAULER_BACK_MPS: f64 = 15.0;
/// Plants: ground cover and plants lower than SMALL_PLANT_M are stripped
/// from STRIP_KPA (torn off and thrown); taller ones are blown down with a
/// chance (forest damage after Glasstone: 30% down at 20 to 28 kPa, 90% at 35
/// to 40), the taller the more easily (the wind's push on one TREE_REF_M high
/// counted as the pressure, on others by their height to the TREE_POW, from
/// TREE_SIZE times as much to its inverse).
const STRIP_KPA: f64 = 12.0;
const SMALL_PLANT_M: f64 = 3.0;
const BLOWN_DOWN: [(f64, f64); 2] = [(24.0, 0.3), (37.5, 0.9)];
const TREE_REF_M: f64 = 15.0;
const TREE_POW: f64 = 0.3;
const TREE_SIZE: f64 = 1.3;
/// A plant torn off is thrown downwind at this share of the wind behind the
/// front (wood, and the lighter rest), at most PLANT_FLY_MAX m/s, a little
/// up, and falls back within about PLANT_HOP_S, flying in clumps of up to
/// PLANT_CLUMP x PLANT_CLUMP cells.
const PLANT_FLY_WOOD: f64 = 0.12;
const PLANT_FLY_LEAF: f64 = 0.35;
const PLANT_FLY_MAX: f64 = 40.0;
const PLANT_HOP_S: f64 = 1.5;
/// An air blast's walk for plants keeps at most this far ahead of its front
/// (s; see `air_plants`).
const AIR_AHEAD_S: f64 = 1.0;
const PLANT_CLUMP: i64 = 3;
/// The ground scoured by an air blast (Benjamin, 3 Dec: a big air burst
/// "displacing just a tiny amount of matter", "a visual flair having little
/// effect on the planet"; until then its blast moved machines, animals and
/// plants and left the ground as it was): where its overpressure is at
/// least SCOUR_KPA times (loose ground: 1; rock: 1 and SCOUR_HARD of its
/// hardness, so basalt takes three times as much), SCOUR_DOWN times more
/// for each metre down, up to SCOUR_DEEP metres of the top of the ground are torn up and thrown
/// downwind at SCOUR_FLY of the wind behind the front (at most
/// SCOUR_FLY_MAX m/s), lifted by its reflection off the ground
/// (SCOUR_RISE of that, and SCOUR_LIFT m/s), each column with its own roll
/// of the dice. (A scaled game rule: real blast winds strip centimetres of
/// soil and raise it as dust; in metre cells, what shows is the top metres
/// going, as the crater's ejecta does.)
// (More of it, and flatter, out to the sides: "make more actual matter
// blast to the sides", Benjamin, 3 Dec. Was 40 kPa, 1.6 a metre, 6 m,
// 0.15 of the wind at most 120 m/s, 0.35 of it up.)
const SCOUR_KPA: f64 = 25.0;
const SCOUR_HARD: f64 = 0.5;
const SCOUR_DOWN: f64 = 1.4;
// (Up to 48 m: the strength decides, SCOUR_DOWN times more a metre down
// (at most 8 until 4 Dec, so a 10 Mt burst tore up no more than a small one:
// "a disconnect between the explosion size and the amount of terrain
// deformed", Benjamin.)
const SCOUR_DEEP: usize = 48;
const SCOUR_FLY: f64 = 0.25;
const SCOUR_FLY_MAX: f64 = 160.0;
const SCOUR_RISE: f64 = 0.15;
const SCOUR_LIFT: f64 = 4.0;
/// How far along the ground the scour's depth wanders (m; see `roll` in
/// the air blast's walk).
const SCOUR_ROLL_M: f64 = 14.0;
/// Animals: thrown from FLING_KPA (they get up and run); from KILL_KPA some
/// are killed by what flies with them (ANIMAL_KILL_LOW of them there, all at
/// KILL_ALL_KPA, where the blast itself kills: half of large animals die at
/// 280 to 400 kPa, thrown debris kills well before).
const FLING_KPA: f64 = 10.0;
const KILL_KPA: f64 = 35.0;
const KILL_ALL_KPA: f64 = 200.0;
const ANIMAL_KILL_LOW: f64 = 0.1;
/// The base surge: a low cloud of dust rolling out along the ground from a
/// crater, to SURGE_RADII crater radii either side, at SURGE_MPS at first and
/// slowing, seen for at least SURGE_LIFE_S. (Until 4 Dec 3 radii at 30 m/s:
/// "move too slowly", Benjamin. Sedan's and Baker's rolled out at some 50
/// m/s at first, for kilometres.)
pub const SURGE_RADII: f64 = 4.0;
pub const SURGE_MPS: f64 = 60.0;
pub const SURGE_LIFE_S: f64 = 60.0;
/// Most machines a blast's air blast throws on screen that the screen is
/// told of at once (it takes them every frame; a test never does).
const PUSHES_MAX: usize = 100_000;

/// A nuclear blast in the open, on a body with air (docs/explosion-sequence.md,
/// "A blast in the open"), makes a fireball: on the ground up to
/// FIREBALL_SURFACE_M W^FIREBALL_POW m across each way (0.088 W^0.4 km: 221 m
/// at 10 kt), clear of the ground a little smaller (FIREBALL_AIR_M: the ground
/// no longer doubles it back), full size about FIREBALL_FULL_S (W/20)^0.4 s
/// after it goes off (0.76 s at 10 kt), growing as the time to the 0.4 on the
/// way. Plants and animals in it are vaporised and the ground under it glazed
/// (Benjamin, 27 Nov: not the swarm's machines, which heat does not harm).
const FIREBALL_SURFACE_M: f64 = 88.0;
const FIREBALL_AIR_M: f64 = 67.0;
const FIREBALL_POW: f64 = 0.4;
const FIREBALL_FULL_S: f64 = 1.0;
/// A conventional charge's fireball is only its own hot gas: about five charge
/// radii (TNT's charge of 10 kt is about 11 m round), CONV_FIREBALL_M a kt^1/3,
/// and gone in a few hundredths of a second (CONV_FIREBALL_S a kt^1/3): a small,
/// short flash that lights nothing.
const CONV_FIREBALL_M: f64 = 26.0;
const CONV_FIREBALL_S: f64 = 0.03;
/// An antimatter charge (docs/explosion-sequence.md, "Antimatter"): its
/// yield is taken as what it leaves in its surroundings (about a third of
/// an annihilation's energy leaves as neutrinos and is gone). It comes out
/// as fast particles and gamma rays, not heat. In air they run hundreds of
/// metres (ANTI_LAMBDA_M, about a radiation length of air) before they stop,
/// so it lights up a sphere of air ANTI_GLOW_M + ANTI_LAMBDA_M ln(W/10) m
/// round (900 m at 10 kt), glowing violet as nitrogen does when ionised. Only
/// close in, where the deposit is densest (it falls as 1/r2), is the air
/// heated white-hot: a small core ANTI_CORE_M (W/10)^1/2 m round (41 m at
/// 10 kt, where a nuclear fireball is 221), set by the energy in each metre
/// out over the air's heat at 5,000 K. So its fireball is tight, its air
/// blast weak (ANTI_BLAST_SHARE of its yield as TNT, against a nuclear
/// one's half) and its heat flash weak (ANTI_THERMAL of a nuclear one's),
/// while its prompt radiation kills out to ANTI_RAD_M + ANTI_LAMBDA_M ln(W/10)
/// m (2.1 km at 10 kt, where a nuclear one's is 1.2: 5 Gy from the gamma
/// fluence over 4 pi r2, falling by e^-r/lambda). On the ground, half of it
/// goes into the top metres of rock: its bowl is ANTI_BOWL times a nuclear
/// one's (the cratering of a charge coupled ten times as well, 10^0.294).
/// Buried, the rock takes it all, as a nuclear one's; it leaves no uranium.
const ANTI_LAMBDA_M: f64 = 400.0;
const ANTI_GLOW_M: f64 = 900.0;
const ANTI_CORE_M: f64 = 41.0;
const ANTI_BLAST_SHARE: f64 = 0.15;
const ANTI_THERMAL: f64 = 0.3;
const ANTI_RAD_M: f64 = 2_100.0;
const ANTI_BOWL: f64 = 1.97;
/// A nuclear blast in the open sends out a pulse of heat, at its strongest
/// THERMAL_PEAK_S W^THERMAL_PEAK_POW s after it goes off (0.12 s at 10 kt),
/// worth Q cal/cm2 at D km: THERMAL_SURFACE W / D^2 for a burst on the ground
/// (Glasstone), THERMAL_AIR W / D^2 for one clear of it (a third of the yield
/// as heat, over a whole sphere), in between by how high it is for its
/// fireball. With no air there is no fireball and most of the yield leaves as
/// X-rays in straight lines (THERMAL_BARE: three quarters of it), scorching
/// what is in sight.
const THERMAL_PEAK_S: f64 = 0.042;
const THERMAL_PEAK_POW: f64 = 0.44;
const THERMAL_SURFACE: f64 = 0.86;
const THERMAL_AIR: f64 = 2.79;
const THERMAL_BARE: f64 = 6.0;
/// Leaves and grass in sight catch fire from IGNITE_CAL W^IGNITE_POW cal/cm2
/// (3.9 at 10 kt: the longer pulse of a bigger blast needs more); animals in
/// sight are killed by their burns from BURN_CAL.
const IGNITE_CAL: f64 = 3.0;
const IGNITE_POW: f64 = 0.11;
const BURN_CAL: f64 = 8.0;
/// Ground is scorched dark out to where the flash is this many times what
/// lights a plant (see `blast_scar`).
const SCORCH_X: f64 = 2.5;
/// Its prompt radiation (the moment it goes off) kills animals in sight
/// within RADIATION_M (W/10)^RADIATION_POW m (500 rem). Buried, the rock
/// stops it all. (Benjamin, 27 Nov: radiation acts only when it happens, and
/// it, the heat and the EMP do not harm the swarm.)
const RADIATION_M: f64 = 1_200.0;
const RADIATION_POW: f64 = 0.14;
/// A blast on the ground leaves a shallow bowl: OPEN_CRATER_R W^0.294 m each
/// way and OPEN_CRATER_D W^0.294 m deep (the table's scaled depth 0: 26 m and
/// 12 m at 10 kt); over the ground, smaller the higher, and none once its
/// fireball no longer reaches the ground.
const OPEN_CRATER_R: f64 = 13.0;
const OPEN_CRATER_D: f64 = 6.0;
/// The ground is walked out from a blast in the open for what its fireball and
/// its flash reach (see `Flash`): every 0.7 m in sight, every FLASH_FAR_STEP m
/// out of it (an out-of-sight fire spreads to the plants between), at most
/// FLASH_REACH_MAX m either side. At most FLASH_LIT_MAX plant cells in sight
/// are set alight by one flash (the fire spreads from them); past that they
/// are killed where they stand. A plant cell is set alight at FLASH_LIGHT_K.
const FLASH_FAR_STEP: f64 = 2.1;
const FLASH_REACH_MAX: f64 = 20_000.0;
const FLASH_LIT_MAX: u64 = 3_000;
const FLASH_LIGHT_K: f64 = 1_100.0;

/// The Kinney-Graham fit: the overpressure of a blast in the open over the
/// air's own (ΔP / P0), at `z` m / kg^1/3 of TNT.
fn kinney_graham(z: f64) -> f64 {
    let z = z.max(1e-3);
    808.0 * (1.0 + (z / 4.5).powi(2)) / ((1.0 + (z / 0.048).powi(2)) * (1.0 + (z / 0.32).powi(2)) * (1.0 + (z / 1.35).powi(2))).sqrt()
}

/// The share of its air blast a charge lets out from `l` (its scaled depth,
/// see TRANSMIT): 1 on or over the ground.
fn transmit(l: f64) -> f64 {
    if l <= 0.0 {
        return 1.0;
    }
    for w in TRANSMIT.windows(2) {
        let ((l0, f0), (l1, f1)) = (w[0], w[1]);
        if l <= l1 {
            return (f0.ln() + (f1.ln() - f0.ln()) * (l - l0) / (l1 - l0)).exp();
        }
    }
    // (Deeper still, falling off fast.)
    let (l1, f1) = TRANSMIT[TRANSMIT.len() - 1];
    f1 * (l1 / l).powi(3)
}

/// The wind behind an air blast's front of `kpa` (m/s; Rankine-Hugoniot).
fn wind_mps(kpa: f64) -> f64 {
    let q = kpa / AIR_KPA;
    5.0 * q / 7.0 * SOUND_MPS / (1.0 + 6.0 * q / 7.0).sqrt()
}

/// The chance a tree is blown down by `kpa` (see BLOWN_DOWN: along the line
/// through its two points).
fn blown_down(kpa: f64) -> f64 {
    let [(p0, c0), (p1, c1)] = BLOWN_DOWN;
    (c0 + (kpa - p0) * (c1 - c0) / (p1 - p0)).clamp(0.0, 1.0)
}

/// How fast the ground jumps right over a charge of `kt` going off `depth`
/// m down when its shock reaches it (m/s; 0 for one on or over the ground).
fn spall_v0(kt: f64, depth: f64) -> f64 {
    if depth <= 0.0 {
        return 0.0;
    }
    let l = depth / kt.max(1e-3).cbrt();
    (SPALL_V_K * l.powf(-SPALL_V_POW)).min(SPALL_V_MAX)
}

/// How fast the ground jumps `x` m along it from over a charge `depth` m
/// down whose ground jumps at `v0` right over it (m/s).
fn spall_v(v0: f64, depth: f64, x: f64) -> f64 {
    v0 * (depth / depth.hypot(x).max(1e-9)).powf(SPALL_FALLOFF)
}

/// How far either side of over the charge its ground jumps (m): out to
/// where it jumps at SPALL_MIN_MPS, at most SPALL_REACH depths.
fn spall_reach(v0: f64, depth: f64) -> f64 {
    if v0 <= SPALL_MIN_MPS || depth <= 0.0 {
        return 0.0;
    }
    let s = (v0 / SPALL_MIN_MPS).powf(1.0 / SPALL_FALLOFF);
    (depth * (s * s - 1.0).max(0.0).sqrt()).min(SPALL_REACH * depth)
}

/// The velocity of the ground jumping at `v` m/s at `p`, `x` m along the
/// ground from over a charge `depth` m down (`x` counted the way the angle
/// round the body grows): away from the charge, mostly up (SPALL_UP).
fn spall_vel(p: (f64, f64), x: f64, depth: f64, v: f64) -> (f64, f64) {
    let u = unit_of(p);
    let t = (-u.1, u.0);
    let (a, b) = (x, SPALL_UP * depth.max(1.0));
    let l = a.hypot(b).max(1e-9);
    let (a, b) = (a / l * v, b / l * v);
    (t.0 * a + u.0 * b, t.1 * a + u.1 * b)
}

/// What a blast leaves at the surface, by how deep it went off for its yield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraterKind {
    /// In the air, too high for its fireball to reach the ground: no hole.
    Air,
    /// A crater thrown out (on the surface, a shallow bowl).
    Crater,
    /// Too deep to throw much out: the ground over it rises and falls back
    /// in, and sinks later (a subsidence crater).
    Subsidence,
    /// Deeper: the ground is lifted and left as a low mound (a retarc).
    Mound,
    /// Too deep to show at the surface at all.
    Contained,
}

/// When a blast's events happen, worked out the moment it goes off from what
/// it is (its kind, yield and depth) and the ground over it, so that what is
/// seen is driven by the clock and not by how far its budgeted work has got
/// (docs/explosion-sequence.md). Times are game seconds after it went off.
#[derive(Debug, Clone, Copy)]
pub struct BlastTimeline {
    /// What kind of charge it is (see crate::charge).
    pub charge: Charge,
    /// Whether it goes off as a nuclear one does (Charge::nuclear).
    pub nuclear: bool,
    pub kt: f64,
    /// How deep it went off: m under the ground over it (0 on the surface,
    /// less than 0 that high in the air over it).
    pub depth_m: f64,
    /// How fast its shock runs through the ground (m/s): on the way up to
    /// the surface, as long as that takes over the rock it passes.
    pub shock_mps: f64,
    /// When its shock reaches the ground over it.
    pub t_surface: f64,
    /// When the ground over it, lifted as a dome since the shock reached it,
    /// bursts and its gas vents: when its crater's ground is thrown out.
    pub t_vent: f64,
    pub kind: CraterKind,
    /// How fast the ground right over it jumps when its shock gets there
    /// (m/s), and how far either side of there the ground jumps (m: out to
    /// where it jumps at SPALL_MIN_MPS); 0 for a burst on or over the ground.
    pub spall_v0: f64,
    pub spall_m: f64,
    /// A blast in the open (on the ground or over it): how far its fireball
    /// reaches (m; 0 buried, or on a body with no air) and when it is full
    /// size (s); for a nuclear one, when its heat is at its strongest (s) and
    /// how strong (cal/cm2 at a km for each kt; 0 for none: buried, or
    /// conventional).
    pub fireball_m: f64,
    pub fireball_s: f64,
    pub thermal_s: f64,
    pub thermal_q: f64,
    /// How far its bowl reaches either side and how deep it is (m), for a
    /// blast in the open whose fireball reaches the ground (0 otherwise).
    pub bowl_m: f64,
    pub bowl_d: f64,
    /// An antimatter charge in the open on a body with air: how far round
    /// the air its gamma rays light up glows (m; 0 otherwise).
    pub glow_m: f64,
    /// A kinetic strike (see units/kinetic.rs): how much it throws downrange
    /// (signed the way along the ground it was going; 0 straight down or
    /// for any other kind), and how fast it hit (m/s; 0 for any other).
    pub lean: f64,
    pub impact_mps: f64,
    /// A kinetic strike's channel's run along the ground, from where it
    /// went in to where it went off (m; signed the way along the ground it
    /// was going; 0 for any other).
    pub run_m: f64,
}

impl BlastTimeline {
    /// A blast's timeline: `nuclear` or conventional, `kt`, `depth_m` (as in
    /// the struct), the shock's speed through the ground over it (or under
    /// it, for a burst on or over the ground), and whether the body has air.
    pub fn new(nuclear: bool, kt: f64, depth_m: f64, shock_mps: f64, air: bool) -> BlastTimeline {
        BlastTimeline::of(if nuclear { Charge::Nuclear } else { Charge::Conventional }, kt, depth_m, shock_mps, air)
    }

    /// The same for any kind of charge.
    pub fn of(charge: Charge, kt: f64, depth_m: f64, shock_mps: f64, air: bool) -> BlastTimeline {
        // A fissure charge (see fissure.rs): its dart's depth, whatever was
        // asked; from when it goes off, its detonation running out along
        // the fissures, the ground heaving over them; no crater, fireball
        // or flash. (Its timeline starts when it goes off, not when its
        // dart is shot.)
        if charge == Charge::Fissure {
            let reach = super::fissure::Fissures::reach_of(kt);
            let z = BlastTimeline::new(false, kt, 0.0, 1.0, false);
            return BlastTimeline {
                charge,
                depth_m: super::fissure::FISSURE_TIP * reach,
                shock_mps: reach / super::fissure::FISSURE_DET_RUN_S,
                t_surface: 0.0,
                t_vent: 0.0,
                kind: CraterKind::Subsidence,
                spall_v0: super::fissure::heave_v0(reach),
                spall_m: reach,
                fireball_m: 0.0,
                fireball_s: 0.0,
                thermal_s: 0.0,
                thermal_q: 0.0,
                bowl_m: 0.0,
                bowl_d: 0.0,
                glow_m: 0.0,
                ..z
            };
        }
        let nuclear = charge.nuclear();
        let w = kt.max(1e-3);
        let cbrt = w.cbrt();
        let deeper = if nuclear { 1.0 } else { CONVENTIONAL_DEEPER };
        let shock_mps = shock_mps.max(1.0);
        let t_surface = if depth_m > 0.0 {
            depth_m / shock_mps
        } else if air {
            -depth_m / SHOCK_AIR_MPS
        } else {
            0.0
        };
        let t_vent = if depth_m > 0.0 {
            let full = (if nuclear { VENT_S_NUCLEAR } else { VENT_S_CONVENTIONAL }) * cbrt;
            (full * (depth_m / cbrt / (VENT_FULL_DEPTH * deeper)).min(1.0)).max(t_surface)
        } else {
            t_surface
        };
        // In the open: how far its fireball would reach, by how high it is for
        // that (a nuclear one's; a conventional one's is its hot gas).
        let open = depth_m <= OPEN_DEPTH_M;
        let anti = charge == Charge::Antimatter;
        let glow = (ANTI_GLOW_M + ANTI_LAMBDA_M * (w / 10.0).ln()).max(ANTI_LAMBDA_M);
        let (ball, high) = if anti {
            let ball = (ANTI_CORE_M * (w / 10.0).sqrt()).min(glow);
            (ball, (-depth_m / ball).clamp(0.0, 1.0))
        } else if nuclear {
            let high = (-depth_m / (FIREBALL_AIR_M * w.powf(FIREBALL_POW))).clamp(0.0, 1.0);
            ((FIREBALL_SURFACE_M + (FIREBALL_AIR_M - FIREBALL_SURFACE_M) * high) * w.powf(FIREBALL_POW), high)
        } else {
            let ball = CONV_FIREBALL_M * cbrt;
            (ball, (-depth_m / ball).clamp(0.0, 1.0))
        };
        let kind = if depth_m < 0.0 {
            // Too high for its fireball to reach the ground: no hole.
            if -depth_m > ball { CraterKind::Air } else { CraterKind::Crater }
        } else {
            let l = depth_m / w.powf(0.294) / deeper;
            if l < CRATER_TO {
                CraterKind::Crater
            } else if l < SUBSIDE_TO {
                CraterKind::Subsidence
            } else if l < MOUND_TO {
                CraterKind::Mound
            } else {
                CraterKind::Contained
            }
        };
        // (A shot too deep to throw a crater still jumps the ground over it,
        // more gently: the contained shots spalled their ground too.)
        // (Not a blast in the open, just under the ground: its fireball and
        // air blast are what it does.)
        let spall_v0 = if open { 0.0 } else { spall_v0(kt, depth_m) };
        let spall_m = spall_reach(spall_v0, depth_m);
        // In the open: its fireball (with air only), its flash of heat
        // (nuclear only), and its shallow bowl, smaller the higher it is.
        let (fireball_m, fireball_s) = match (open && air, nuclear) {
            (false, _) => (0.0, 0.0),
            (true, true) if anti => (ball, 0.5 * FIREBALL_FULL_S * (w / 20.0).powf(FIREBALL_POW)),
            (true, true) => (ball, FIREBALL_FULL_S * (w / 20.0).powf(FIREBALL_POW)),
            (true, false) => (ball, CONV_FIREBALL_S * cbrt),
        };
        let (thermal_s, thermal_q) = if open && nuclear {
            let q = if air { THERMAL_SURFACE + (THERMAL_AIR - THERMAL_SURFACE) * high } else { THERMAL_BARE };
            (THERMAL_PEAK_S * w.powf(THERMAL_PEAK_POW), if anti { q * ANTI_THERMAL } else { q })
        } else {
            (0.0, 0.0)
        };
        let (bowl_m, bowl_d) = if open && kind == CraterKind::Crater {
            let k = w.powf(0.294) * (1.0 - high) * if anti { ANTI_BOWL } else { 1.0 };
            (OPEN_CRATER_R * k, OPEN_CRATER_D * k)
        } else {
            (0.0, 0.0)
        };
        let glow_m = if anti && open && air { glow } else { 0.0 };
        BlastTimeline { charge, nuclear, kt, depth_m, shock_mps, t_surface, t_vent, kind, spall_v0, spall_m, fireball_m, fireball_s, thermal_s, thermal_q, bowl_m, bowl_d, glow_m, lean: 0.0, impact_mps: 0.0, run_m: 0.0 }
    }

    /// Whether it goes off in the open (on the ground, just under it, or over
    /// it), not buried.
    pub fn open(&self) -> bool {
        self.depth_m <= OPEN_DEPTH_M
    }

    /// Whether the ground over it rises as a dome before it bursts (a buried
    /// charge, its dome bursting a tick or more after its shock gets there).
    pub fn domed(&self, tick_s: f64) -> bool {
        self.depth_m > 0.0 && self.spall_v0 > 0.0 && self.t_vent >= self.t_surface + tick_s
    }
}

/// A kinetic strike's crater and throw by how shallow it came in (`k`, the
/// cosine of its angle; units/kinetic.rs): its crater reaches 1 +
/// KINETIC_REACH[0] k^2 times as far downrange and 1 - KINETIC_REACH[1] k^2
/// times up; what it throws leaves KINETIC_TILT k degrees flatter
/// downrange (steeper up), 1 + KINETIC_THROW[0] k times as fast downrange,
/// 1 - KINETIC_THROW[1] k - KINETIC_THROW[2] k^2 times up (at least a
/// tenth). (Oblique impacts: ejecta weighted downrange, a "forbidden zone"
/// uprange from about 45 degrees and shallower; the crater stays round
/// down to about 15 degrees, elongated shallower: Gault and Wedekind
/// 1978, Pierazzo and Melosh 2000.)
const KINETIC_REACH: [f64; 2] = [0.45, 0.3];
const KINETIC_TILT: f64 = 25.0;
const KINETIC_THROW: [f64; 3] = [0.5, 0.5, 0.35];
/// And carried on downrange by KINETIC_CARRY k of its speed (the
/// projectile's own momentum, passed to the rock it throws).
const KINETIC_CARRY: f64 = 0.35;
/// A kinetic strike's crater along its channel: its floor down the line of
/// attack, KINETIC_TROUGH times as deep as its bowl at the end it went off
/// at.
const KINETIC_TROUGH: f64 = 1.6;

/// The ways a loose cell at `p` can fall besides `down` (the way to the
/// body's centre rounded to the grid, where that is a diagonal): the other
/// neighbours within FALL_CONE of the true way down, nearest it first (the
/// cell straight under or beside, whichever the true way leans to). (Rounded alone, away
/// from the body's axes the way down was a diagonal, and a cell over an
/// empty cell straight under it, or beside its diagonal, never fell:
/// holes left standing, the more so the further round the body; Benjamin,
/// 3 Dec.)
pub(super) fn fall_ways(p: (f64, f64), down: (i64, i64)) -> Vec<(i64, i64)> {
    // (Only where the way down rounded is a diagonal. Rounded straight
    // down, a cell blocked under falls on to a diagonal as before, sliding
    // a cell at a time past an open side: as a fall, whole loose columns
    // went down every diagonal, and crater walls and chimneys slumped far
    // too much.)
    if down.0 == 0 || down.1 == 0 {
        return Vec::new();
    }
    let r = len(p).max(1e-9);
    let dn = (-p.0 / r, -p.1 / r);
    let mut out: Vec<((i64, i64), f64)> = Vec::new();
    for d in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        if d == down {
            continue;
        }
        let l = ((d.0 * d.0 + d.1 * d.1) as f64).sqrt();
        let dot = (d.0 as f64 * dn.0 + d.1 as f64 * dn.1) / l;
        if dot >= FALL_CONE.cos() {
            out.push((d, dot));
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.into_iter().map(|e| e.0).collect()
}

/// How far off the true way down a loose cell still falls (radians: just
/// over 45 degrees, so where the true way is a diagonal, the cells straight
/// under and beside are both in; a corner way only past an open side).
const FALL_CONE: f64 = 0.80;

/// The shock front is worked out in shells this thick (m).
const SHELL_M: f64 = 0.5;

/// The most blast work done in a tick, shared by all the blasts going off
/// (see `blasts_advance`): about 8 to 12 ms in a release build, of the 100 ms
/// a tick has at normal speed (at a quarter of that, 1000 kt took 23 game
/// seconds to work through; 27 Nov). Counted in work
/// (a ray's step, a cell of the column or the cracked zone looked at, a
/// cell of rubble gone through at the end), not clock time, so a run comes
/// out the same every time. When it runs out, the work lags behind the
/// shock and catches up later: a big blast's work crawls (about 2 s of work
/// at 10,000 kt takes some 20 game seconds), but no tick stalls. (What is
/// seen when is set by the blast's timeline, not by this.)
pub(super) const BLAST_BUDGET: u64 = 120_000;
/// A blast keeps at most twice this much of its rubble's cells (see
/// `BlastJob::keep_rubble`).
const RUBBLE_KEPT: usize = 1_000_000;
/// The work a tick on blasts' fronts (their rays, column and cracks), between
/// them, on top of BLAST_BUDGET (Benjamin, 2 Dec: by the time the dome
/// starts rising the shock should have moved all the ground under it). With
/// its ground made ahead and its cracks decided on all cores (`GroundPrep`,
/// `blast_cracks_many`), a 10 Mt blast's front up to the ground is about
/// 0.4 s of work: at BLAST_BUDGET it reached the ground 14 to 16 s after the
/// shock had, just before the dome burst; at this, in about a second.
pub(super) const FRONT_BUDGET: u64 = 1_600_000;
/// Of the countdown's time a tick (`Sim::prime_time_s`), the least its
/// charges' ground made ahead gets during the countdown, and what blasts'
/// ground gets a tick between them once they have gone off.
const PRIME_GROUND_SHARE: f64 = 0.5;
const BLAST_GROUND_SHARE: f64 = 0.8;
/// Blasts up to this yield (kt) have their front's whole time a tick in the
/// game (`Sim::front_time_s`); bigger ones less (see `blast_work`).
const FRONT_FULL_KT: f64 = 1.0e7;
/// A front's column and cracks are gone through in batches of about this
/// much work, once its rays are through them (see `front_batch`).
const FRONT_BATCH: u64 = 200_000;

/// The work of generating a leaf of the world cell by cell (4,096 cells:
/// a fraction of a millisecond deep down, a few near the surface, more for
/// the first in a part of the world nothing has touched), which the first
/// change in it does: a blast throwing rock out of fresh ground pays it.
const FRESH_LEAF: u64 = 20_000;

/// The work of asking the world what is in a cell (in ground nothing has
/// changed yet, the generator works it out: dearer near the surface), and
/// of changing a cell (loosening or cracking it), against a cell looked at;
/// and how many cells of a shell can be passed over (outside the column, or
/// over the ground) for the work of looking at one.
const WORK_LOOK: u64 = 4;
const WORK_CHANGE: u64 = 3;
const WORK_PASS: u64 = 8;
/// Looking up the ground's height in one direction, walking down from over
/// the highest it could be, and from just over the ground beside it.
const WORK_GROUND: u64 = 5_000;
const WORK_GROUND_NEAR: u64 = 1_500;
/// Lifting a cell of rubble out into a blast's plume.
const WORK_PLUME: u64 = 500;
/// Going on from a node of the shock's field to its 16 neighbours (see
/// `ShockField`).
const WORK_FIELD: u64 = 3;
/// Looking at one place in a node's square: the cell alone, with none of
/// what a ray does there (measured, 27 Nov: 130 to 270 ns each, against
/// about 135 ns a unit of work over a blast's dearest tick).
const WORK_FIELD_LOOK: u64 = 3;

/// The shock's field (see `ShockField`) is worked out on a grid of nodes
/// this many to a blast radius: 3.4 m apart at 10 kt and 33 m at 10,000 kt,
/// about 130 across at any yield.
const FIELD_PER_R: f64 = 9.0;
/// How many places across (and down) each node's square are looked at, to
/// find how much of it is open space, where its side spans more than one
/// cell more than this (from about 20 kt up); a smaller square has every
/// cell it overlaps looked at. (One place alone made a 1 m hole a node
/// lands on a wall a node wide, and missed one a little way off: the
/// shadows came and went with where the grid fell.)
const FIELD_LOOKS: usize = 4;
/// How thick open space must lie across the straight line from the charge
/// (in nodes: a ninth of a blast radius) to cast a shadow at all, and to
/// cast a whole one. Thinner than that, a fissure or a cutter's pit, the
/// shock carries on past it (it isn't open all the way across, or its
/// sides are pressed shut).
const SHADOW_FROM: f64 = 1.0;
const SHADOW_FULL: f64 = 1.4;
/// What the shock loses (energy; a ray starts with 1) where open space lies
/// across the straight line from the charge: it has to turn a corner to get
/// there, and a shock that does loses most of its strength (most of it
/// reflects off the cave's wall, and what bends round spreads thin).
const SHADOW_TURN: f64 = 1.5;
/// How many times over the extra cost of the way round open space counts
/// against the shock as well: behind a big cave, the further round the
/// shock has to go, the less of it gets there.
const SHADOW_COST: f64 = 10.0;
/// The most a shadow takes off the shock's energy (a ray starts with 1).
const SHADOW_MAX: f64 = 3.0;
/// A ray that gives out in a shadow deeper than this (energy) leaves no
/// crack running on into it.
const SHADOW_CRACK: f64 = 0.2;
/// Along a soft layer the rock cracked all through runs on further past the
/// broken rock than CRACK_REACH, by what the shock spends getting there, but
/// at most this many times as far.
const CRACK_SOFT: f64 = 1.25;
/// What the cheapest way to a place must save over the straight line (a
/// share of the straight line's cost) before a ray there gains by it: in
/// rock of mixed layers some way is always a little cheaper, and without
/// this every blast broke 5 to 8% more rock than in even rock.
const GAIN_SLACK: f64 = 0.05;

/// The cells whose middles lie from `lo` to `hi` m from `at`, into `out`:
/// each cell round a blast is in exactly one shell, so the column and the
/// cracks deal with it once. With `wedge` (two edges' inward normals),
/// only the cells in the wedge between them (and a metre either side) are
/// wanted: the rest of each row is not walked at all.
pub(super) fn shell_cells(out: &mut Vec<(i64, i64)>, at: (f64, f64), lo: f64, hi: f64, wedge: Option<[(f64, f64); 2]>) {
    out.clear();
    if hi <= 0.0 {
        return;
    }
    let (lo2, hi2) = (lo.max(0.0).powi(2), hi * hi);
    let mut push = |x: i64, y: i64, dy2: f64| {
        let dx = x as f64 + 0.5 - at.0;
        let d2 = dx * dx + dy2;
        if d2 >= lo2 && d2 < hi2 {
            out.push((x, y));
        }
    };
    let cx = at.0 - 0.5;
    for y in (at.1 - 0.5 - hi).floor() as i64..=(at.1 - 0.5 + hi).ceil() as i64 {
        let dy = y as f64 + 0.5 - at.1;
        let dy2 = dy * dy;
        if dy2 >= hi2 {
            continue;
        }
        let xmax = (hi2 - dy2).sqrt();
        let xmin = if lo2 > dy2 { (lo2 - dy2).sqrt() } else { 0.0 };
        // The part of the row in the wedge: n.0 * dx + n.1 * dy >= -1 for
        // both edges bounds dx from one side each.
        let (mut wlo, mut whi) = (i64::MIN, i64::MAX);
        if let Some(ns) = wedge {
            let mut none = false;
            for n in ns {
                let c = -1.0 - n.1 * dy;
                if n.0.abs() < 1e-9 {
                    none |= c > 0.0;
                } else if n.0 > 0.0 {
                    wlo = wlo.max((c / n.0 + cx).floor() as i64);
                } else {
                    whi = whi.min((c / n.0 + cx).ceil() as i64);
                }
            }
            if none || wlo > whi {
                continue;
            }
        }
        // Left of the middle and right of it (one run where they meet).
        let (l0, l1) = ((cx - xmax).floor() as i64, (cx - xmin).ceil() as i64);
        let (r0, r1) = ((cx + xmin).floor() as i64, (cx + xmax).ceil() as i64);
        if l1 >= r0 {
            for x in l0.max(wlo)..=r1.min(whi) {
                push(x, y, dy2);
            }
        } else {
            for x in l0.max(wlo)..=l1.min(whi) {
                push(x, y, dy2);
            }
            for x in r0.max(wlo)..=r1.min(whi) {
                push(x, y, dy2);
            }
        }
    }
}

/// The cells whose middles lie from `h0` to `h1` m up the line from `at`
/// along `up` (a unit vector), and less than `w` m either side of it, into
/// `out`: each cell over a blast is in exactly one such band, so the
/// chimney deals with it once, bottom up. Only the part of each row inside
/// the band is walked.
fn band_cells(out: &mut Vec<(i64, i64)>, at: (f64, f64), up: (f64, f64), h0: f64, h1: f64, w: f64) {
    out.clear();
    if h1 <= h0 || w <= 0.0 {
        return;
    }
    let side = (-up.1, up.0);
    let corners = [(h0, -w), (h0, w), (h1, -w), (h1, w)].map(|(a, b)| (at.0 + up.0 * a + side.0 * b, at.1 + up.1 * a + side.1 * b));
    let span = |v: [f64; 4]| ((v.iter().fold(f64::INFINITY, |a, &b| a.min(b)) - 0.5).floor() as i64, (v.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)) - 0.5).ceil() as i64);
    let ((x0, x1), (y0, y1)) = (span(corners.map(|p| p.0)), span(corners.map(|p| p.1)));
    for y in y0..=y1 {
        let dy = y as f64 + 0.5 - at.1;
        // Each of the band's two pairs of sides bounds the row from both
        // ends, where it isn't parallel to the row (a cell either way to
        // spare: each cell is then tested exactly).
        let (mut a, mut b) = (x0, x1);
        for (n, p, q) in [(up, h0, h1), (side, -w, w)] {
            if n.0.abs() > 1e-9 {
                let (s, t) = ((p - n.1 * dy) / n.0, (q - n.1 * dy) / n.0);
                a = a.max((s.min(t) + at.0 - 0.5).floor() as i64 - 1);
                b = b.min((s.max(t) + at.0 - 0.5).ceil() as i64 + 1);
            }
        }
        for x in a..=b {
            let dx = x as f64 + 0.5 - at.0;
            let along = dx * up.0 + dy * up.1;
            if along >= h0 && along < h1 && (dx * side.0 + dy * side.1).abs() < w {
                out.push((x, y));
            }
        }
    }
}

/// How far into the far cracked zone a point lies (see `BlastJob::far_u`),
/// from how far into the near zone it lies by the rays alone.
fn far_u_of(tr: f64) -> f64 {
    (tr - FAR_FROM) * CRACK_REACH / FAR_W
}

/// How hard a material is for a blast's rays (0.05 to 0.95).
fn blast_hardness(s: &Sim, m: MatId) -> f64 {
    (s.world.planet.mats.get(m).hardness as f64 / 10.0).clamp(0.05, 0.95)
}

/// The big piece cell (x, y) is in, for hard rock held together by a blast:
/// a Voronoi pattern of pieces about `size` across.
fn blast_piece(x: i64, y: i64, size: f64) -> u64 {
    let (i0, j0) = ((x as f64 / size).floor() as i64, (y as f64 / size).floor() as i64);
    let (mut best, mut id) = (f64::INFINITY, 0u64);
    for i in i0 - 1..=i0 + 1 {
        for j in j0 - 1..=j0 + 1 {
            let px = (i as f64 + crate::noise::unit(hash(41, i, j, 0))) * size;
            let py = (j as f64 + crate::noise::unit(hash(43, j, i, 0))) * size;
            let d = (px - x as f64).powi(2) + (py - y as f64).powi(2);
            if d < best {
                best = d;
                id = hash(0x91EC, i, j, 0);
            }
        }
    }
    id
}

/// The big piece a blast's loosened column holds cell `c` in, if it holds
/// it (`hd`: its rock's hardness, 0.05 to 0.95; `blast`: the blast's roll of
/// the dice): only hard rock, in squares bigger in harder rock, now and
/// then. It is a key for the piece (from the column, its square's size, and
/// which square). The same whenever it is asked: the crater, planned before
/// the column gets to its ground, asks it too (see `crater_work`).
fn column_piece(c: (i64, i64), hd: f64, blast: u64) -> Option<(bool, u64, u64)> {
    if hd <= 0.6 {
        return None;
    }
    let size = 6.0 + 10.0 * hd;
    let id = hash(0x91ED, (c.0 as f64 / size).floor() as i64, (c.1 as f64 / size).floor() as i64, 0);
    (crate::noise::unit(hash(id, blast as i64, 0, 62)) < (hd - 0.5) * 1.1).then_some((true, size.to_bits(), id))
}

/// One ray out from a charge: its direction, the energy it has left, the
/// next step (m) it takes, and the crack running on past where it gave out.
#[derive(Clone, Copy)]
struct Ray {
    a: f64,
    ca: f64,
    sa: f64,
    e: f64,
    step: i64,
    stopped: bool,
    crack: Option<Crack>,
}

/// A crack wandering on from where a ray gave out: where it has got to, its
/// heading, steps taken and to take, and the hardness of the rock it began in.
#[derive(Clone, Copy)]
struct Crack {
    x: f64,
    y: f64,
    a: f64,
    k: i64,
    len: i64,
    h: f64,
}

/// A block of the far cracked zone (see CRACK_FAR) waiting for the front:
/// how far out the front must be before it is decided (m from the charge:
/// past all of it and all its neighbours' sites, so that the rays round it
/// have all given out or gone by and every neighbour is judged the same
/// whenever it is asked about), how far out its site is, which of the far
/// patterns it is in, and its square in that pattern.
#[derive(Clone, Copy)]
struct FarBlock {
    due: f64,
    d: f64,
    b: u8,
    i: i64,
    k: i64,
}

/// A block's outline: its corners, each with the neighbouring block whose
/// edge runs from it to the next corner (none for the sides of the square
/// it was cut from).
type Outline = Vec<((f64, f64), Option<(i64, i64)>)>;

/// A convex outline cut down to the side of the line through `m` that the
/// normal `n` points away from; the new side is block `by`'s edge.
fn clip_outline(poly: &mut Outline, m: (f64, f64), n: (f64, f64), by: (i64, i64)) {
    let side = |p: (f64, f64)| (p.0 - m.0) * n.0 + (p.1 - m.1) * n.1;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for e in 0..poly.len() {
        let (a, ta) = poly[e];
        let b = poly[(e + 1) % poly.len()].0;
        let (sa, sb) = (side(a), side(b));
        let cut = || {
            let f = sa / (sa - sb);
            (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
        };
        if sa <= 0.0 {
            out.push((a, ta));
            if sb > 0.0 {
                out.push((cut(), Some(by)));
            }
        } else if sb <= 0.0 {
            out.push((cut(), ta));
        }
    }
    *poly = out;
}

/// Where a crater being worked out has got to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CraterStage {
    /// Looking up the ground along it.
    Ground,
    /// Finding the cells to throw.
    Scan,
    /// A big crater, or one seen zoomed out: its cells found and thrown a
    /// block at a time (see `crater_blocks`).
    Blocks,
    /// Finding the highest of them, and of each column.
    Tops,
    /// Working out where and how fast each flies.
    Throw,
    /// Waiting for the front to reach the ground.
    Ready,
}

/// A blast's crater (see `crater_plan`), worked out a budget's worth at a
/// time ahead of the shock front (it looks only at the ground over the
/// blast, which the front leaves as it was until it gets there), and
/// thrown when the front reaches the ground.
pub(super) struct Crater {
    blast: u64,
    /// Its middle's angle round the body and its ground's distance from the
    /// centre; how far it reaches either side and how deep it is.
    a0: f64,
    g0: f64,
    wl: f64,
    wr: f64,
    dmax: f64,
    /// How far across its depth wanders, how hard it throws, the ground's
    /// slope, and the body's pull there (m/s2).
    period: f64,
    pw: f64,
    /// How far out round it its ground comes down (0: just past its rim;
    /// 1: thinning out to four radii): see `crater_plan`.
    blanket: f64,
    slope: f64,
    pull: f64,
    /// The ground looked up so far (where the next look starts, and the
    /// next place across), and along it: (across, ground, depth).
    near: f64,
    x: f64,
    cols: Vec<(f64, f64, f64)>,
    /// How many places to look through, and the share of its depth that
    /// gives about that many.
    want: f64,
    share: f64,
    /// The next column (or cell) to go through.
    i: usize,
    /// (cell, offset across, depth share, depth m)
    take: Vec<((i64, i64), f64, f64, f64)>,
    seen: CellSet,
    /// The highest of the cells, how far they reach down, and the highest
    /// of each column; how long (s) it takes to throw it all out, and the
    /// side of its clumps (m; 1, single cells, for a small crater).
    top: f64,
    span: f64,
    col_top: HashMap<i64, f64>,
    spread: f64,
    side: f64,
    /// What is thrown: the pieces that fly (while being worked out, a
    /// clump's `from` and `vel` are the sums over its cells), the clumps
    /// still taking cells, by when they go and their block of the crater (a
    /// square `side` m across, in its own frame: across it, and down from
    /// its top), and the cells.
    pieces: Vec<Ejecta>,
    open: std::collections::BTreeMap<(u64, i64, i64), usize>,
    cells: crate::swarm::CellBits,
    stage: CraterStage,
    /// A kinetic strike's: how much it throws downrange (see
    /// `BlastTimeline::lean`; 0 for any other blast), and how much deeper
    /// it is towards one side (the end its channel went off at: its depth
    /// across times 1 + tilt x / reach, at least KINETIC_SHALLOW).
    lean: f64,
    /// A kinetic strike's: the trough its crater follows down its channel,
    /// across from and to (where it went in, where it went off) and how
    /// deep at the far end (see `crater_for`).
    trough: Option<(f64, f64, f64)>,
    /// Its cells that the loosened column holds in big pieces (see
    /// `column_piece`), by piece: the clump each is in (in `pieces`), and
    /// how it would fly on its own. Thrown out whole as rock bodies, where
    /// there are enough of them joined up.
    held: std::collections::BTreeMap<(bool, u64, u64), Vec<(usize, Ejecta)>>,
    /// How fast the ground right over the charge jumps when the shock gets
    /// there, and how deep the charge is (m), for the dome it rises as
    /// (0: no dome; see `BlastTimeline::domed`).
    v0: f64,
    depth: f64,
    /// How long its dome rises before it bursts (s).
    rise_s: f64,
    /// The plant cells it throws, and the top of its ground (looked round
    /// for plants left hanging: see `Hang`).
    plants: Vec<(i64, i64)>,
    /// Planned during a countdown: the screen's block over it as it will be
    /// when the view gets there (see `Sandbox::detail`); otherwise None, the
    /// screen's block as it is when each stage asks (see `Sim::crater_block`).
    block: Option<i64>,
}

/// A piece of a crater's ground to be thrown: when (the tick; while being
/// worked out, ticks after the crater goes), its cells (one, or a clump of
/// neighbours lifted and flying together), where it flies from and how fast,
/// and how far along its way it starts (s: see `blast_tick`); or (`whole`)
/// a held piece of hard rock, thrown out whole as a tumbling rock body from
/// where it lies (`lead` is then how fast it turns, radians a second), with
/// each of its cells as it would fly on its own (`each`), should it not be
/// able to go whole.
///
/// A crater's ground first rises with the dome over the charge, from where
/// it lies (`at`, the middle of its cells) at `dome` m/s from game time
/// `rise_t`, until the dome of blast `key` bursts (see `BlastJob::vented`)
/// and throws it at `vel`; with `key` 0 it is thrown at `vel` from `from`
/// straight away (the dome burst already, or there is none). Ground kicked
/// up round the crater (`hop`, the pull it falls back by) jumps at `vel`
/// from `at` and comes down near where it was.
pub(super) struct Ejecta {
    pub(super) due: u64,
    pub(super) cells: Vec<(i64, i64)>,
    pub(super) from: (f64, f64),
    pub(super) vel: (f64, f64),
    pub(super) lead: f64,
    pub(super) whole: bool,
    pub(super) each: Vec<Ejecta>,
    pub(super) at: (f64, f64),
    pub(super) dome: (f64, f64),
    pub(super) key: u32,
    pub(super) rise_t: f64,
    pub(super) hop: f64,
}

impl crate::dueq::Due for Ejecta {
    fn due(&self) -> u64 {
        self.due
    }
}

impl Ejecta {
    /// A piece thrown straight out: from `from` at `vel`, `lead` s along.
    pub(super) fn thrown(due: u64, cells: Vec<(i64, i64)>, from: (f64, f64), vel: (f64, f64), lead: f64) -> Ejecta {
        Ejecta { due, cells, from, vel, lead, whole: false, each: Vec::new(), at: from, dome: (0.0, 0.0), key: 0, rise_t: 0.0, hop: 0.0 }
    }
}

/// Where a blast's spall has got to (see `Spall`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SpallStage {
    /// Looking along the ground for what it kicks up.
    Scan,
    /// Working out when and how fast each piece goes.
    Pieces,
    /// Waiting for the shock to reach the ground; then, out of sight, the
    /// plants being killed where they stand (the next to do).
    Ready,
    Kill(usize),
}

/// The ground a buried blast's shock kicks up when it reaches the surface
/// (spall), round its crater (whose own ground rises as its dome) and out to
/// where it jumps at SPALL_MIN_MPS: the top metre or two of the ground and
/// the plants on it, which fall back near where they were (the plants, cut
/// off, wilt). Worked out a budget's worth at a time from the moment it goes
/// off, along the ground as it was, and thrown as the shock reaches each
/// place. Out of sight nothing is thrown: the plants are killed where they
/// stand (set down again in place, so they wilt), and the ground is left.
struct Spall {
    /// A fissure charge's heave: how far either side it reaches (m; 0 for
    /// an ordinary spall). It goes as the detonation gets under each place,
    /// higher and deeper nearer the middle, straight up (see fissure.rs).
    heave: f64,
    /// Over the charge: its angle round the body, and the ground's distance
    /// from the centre there (the crater's own frame, so their edges meet);
    /// how deep the charge is, how fast the ground over it jumps, and how
    /// far either side the ground jumps (m).
    a0: f64,
    g0: f64,
    depth: f64,
    v0: f64,
    reach: f64,
    /// How fast the shock runs up to the ground (m/s): it gets to each place
    /// as far from the charge over that.
    shock: f64,
    /// The crater's reach either side (m), whose ground goes as its dome.
    hole: Option<(f64, f64)>,
    seen: bool,
    /// The next place along to look at, and the ground last found.
    x: f64,
    near: f64,
    looked: CellSet,
    /// What it kicks up: (cell, place along, depth under the ground; less
    /// than 0 for a plant over it), and the plants among them with the top
    /// of its ground (see `Crater::plants`; out of sight, the plants alone).
    take: Vec<((i64, i64), f64, f64)>,
    plants: Vec<(i64, i64)>,
    /// Which materials are plants' roots (left in the ground when a plant
    /// over it is taken whole), and which their wood; and on a body with
    /// air, the blast's air blast, whose wind throws the plants on it
    /// downwind as they jump.
    root: Vec<bool>,
    wood: Vec<bool>,
    air: Option<AirReport>,
    /// Its pieces, their `due` ticks after the blast went off; while they
    /// are worked out, the next of `take` (gone through nearest the charge
    /// first), the clumps still taking cells (by when they go and their
    /// square along and down), the clumps' side (m), and when the shock
    /// reaches the nearest of it (s after the blast).
    pieces: Vec<Ejecta>,
    i: usize,
    open: std::collections::BTreeMap<(u64, i64, i64), usize>,
    side: f64,
    first: f64,
    stage: SpallStage,
}

/// Plants left hanging once a blast has thrown the ground from under them
/// (see `Sim::blast_hang`).
enum Hang {
    /// Waiting for the blast's crater and kicked-up ground to be all lifted.
    Wait,
    /// Looking round the plants thrown (the next one), and the plant cells
    /// found to be held up.
    Look(usize, CellSet),
    Done,
}

/// What a blast's air blast reaches (see `AirBlast`), when (the tick), what
/// it is (`kind`: 0 a cutter, 1 a hauler, 2 a walker, 3 an animal) and its
/// number, and the overpressure there (kPa, as an f32's bits): ordered by
/// when, so the soonest comes first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Hit {
    due: u64,
    kind: u8,
    id: u32,
    /// (Kind 4, a slot cutter on a trip: its number in flock `id`.)
    sub: u32,
    kpa: u32,
}

/// A blast's air blast, on a body with air (docs/explosion-sequence.md, step
/// 7): its front runs out at the speed of sound from where the blast meets
/// the air (the ground over a buried charge, as its shock reaches it; the
/// charge itself on or over the ground), at the overpressure the
/// Kinney-Graham fit gives, cut by what the burial lets out, or what the
/// ground jumping pushes, the stronger. As it passes, plants are stripped
/// and blown down (thrown downwind in sight, killed where they stand out of
/// it), animals thrown and killed, and the swarm's machines blown away and
/// a little damaged. The machines and animals are all looked at once (the
/// cutters a budget's worth at a time) and each dealt with when the front
/// gets to it; the ground is walked out from the blast for plants, a
/// budget's worth at a time, each plant thrown when the front gets to it.
struct AirBlast {
    rep: AirReport,
    /// The blast's roll of the dice, the tick it went off, and when (game s).
    blast: u64,
    born_tick: u64,
    born: f64,
    tick_s: f64,
    /// The machines and animals: whether those other than the cutters have
    /// been looked at, the next cutter to look at, and those it reaches,
    /// soonest first.
    units_done: bool,
    drone: usize,
    hits: BinaryHeap<Reverse<Hit>>,
    /// The plants (on a body with any): over the charge, its angle round the
    /// body and the ground's distance from the centre there; from how far out
    /// along the ground (where the ground's jump took them already); the next
    /// step out, and the ground last found that side (left, right); whether
    /// the walk is over.
    a0: f64,
    g0: f64,
    from_m: f64,
    step: u32,
    near: [f64; 2],
    walked: bool,
    /// Zoomed out, the last block (along the ground, either side) whose
    /// ground was torn up (see `air_plants`).
    scour_block: [i64; 2],
    /// The plant cells already gone through; each material's species (or
    /// u16::MAX), whether it is a root (left in the ground) and whether it
    /// is wood (heavier, thrown less far); and which species are ground
    /// cover.
    grouped: CellSet,
    /// The plant cells it has thrown (the ground under a plant left
    /// standing is not torn up: see SCOUR_KPA).
    thrown: CellSet,
    species: Vec<u16>,
    root: Vec<bool>,
    wood: Vec<bool>,
    cover: Vec<bool>,
}

/// A blast's air blast (see `AirBlast`), for tests and the director's log:
/// how strong it is and how far it reaches, and what it did.
#[derive(Debug, Clone, Copy, Default)]
pub struct AirReport {
    /// Where its front leaves from, and when (s after the blast went off);
    /// and when the gas's own front leaves from there (a buried conventional
    /// charge's, when its dome bursts: its hot gas, which does more of its
    /// work, comes out as a sharp second pulse; `t0` for all else).
    pub src: (f64, f64),
    pub t0: f64,
    pub t_gas: f64,
    /// How fast its front runs out (see `AirFront`).
    pub front: AirFront,
    /// The cube root of its TNT (kg, reflected by the ground), the share the
    /// burial lets out, and how deep it was (m; 0 on or over the ground);
    /// and the ground's push: kPa over the charge, and how far from where it
    /// meets the air that holds before falling off (m).
    pub w13: f64,
    pub trans: f64,
    pub depth_m: f64,
    pub piston_kpa: f64,
    pub piston_m: f64,
    /// How far from `src` it blows machines away, and strips plants (m; 0
    /// on a body with no plants).
    pub push_m: f64,
    pub plant_m: f64,
    /// How far from `src` it scours the ground (m; see SCOUR_KPA), and how
    /// many cells of ground it threw.
    pub scour_m: f64,
    pub scoured: u64,
    /// The overpressure that scours the top metre, and how many times more
    /// for each metre down: SCOUR_KPA and SCOUR_DOWN as the spectacle
    /// lever's `scour` has them (see `scour_rule`).
    pub scour_kpa: f64,
    pub scour_down: f64,
    /// What it did: plants blown down and stripped (and of those, killed
    /// where they stood, out of sight), and the plant cells thrown; animals
    /// thrown (and up again) and killed; machines blown away, cutters
    /// wrecked, haulers and walkers hurt.
    pub blown: u64,
    pub stripped: u64,
    pub killed_in_place: u64,
    pub plant_cells: u64,
    pub animals_flung: u64,
    pub animals_killed: u64,
    pub pushed: u64,
    pub wrecked: u64,
    pub hurt: u64,
}

impl AirReport {
    /// Its overpressure `d` m from where it leaves (kPa). (A buried charge's
    /// fit is taken at the distance from the charge itself: what gets out
    /// comes from it, and taken from the ground over it, the fit's huge
    /// pressures close in had a contained shot flatten trees 50 m round.)
    pub fn kpa(&self, d: f64) -> f64 {
        let (fit, piston) = self.parts(d);
        fit.max(piston)
    }

    /// Its overpressure `d` m from where it leaves: what the charge lets out
    /// (the fit), and the ground's push (kPa).
    fn parts(&self, d: f64) -> (f64, f64) {
        let fit = self.trans * kinney_graham(d.hypot(self.depth_m) / self.w13.max(1e-9)) * AIR_KPA;
        let piston = self.piston_kpa * (self.piston_m / d.max(1e-9)).min(1.0);
        (fit, piston)
    }

    /// How far out it is at least `kpa` (m).
    pub fn reach(&self, kpa: f64) -> f64 {
        if self.kpa(1.0) < kpa {
            return 0.0;
        }
        let (mut lo, mut hi) = (1.0f64, 1.0e6f64);
        for _ in 0..60 {
            let m = (lo * hi).sqrt();
            if self.kpa(m) >= kpa {
                lo = m;
            } else {
                hi = m;
            }
        }
        lo
    }

    /// When its front gets `d` m out (s after the blast went off): the
    /// stronger of the ground's push and the gas there is what does its
    /// work, when that front gets there.
    pub fn t_at(&self, d: f64) -> f64 {
        let (fit, piston) = self.parts(d);
        (if fit >= piston { self.t_gas } else { self.t0 }) + self.front.secs(d)
    }
}

impl AirBlast {
    /// The tick its front gets `d` m out.
    fn due(&self, d: f64) -> u64 {
        self.born_tick + (self.rep.t_at(d) / self.tick_s).round() as u64
    }

    /// The way from where it leaves to `p`, and how far.
    fn away(&self, p: (f64, f64)) -> ((f64, f64), f64) {
        let (dx, dy) = (p.0 - self.rep.src.0, p.1 - self.rep.src.1);
        let d = dx.hypot(dy);
        let l = d.max(1e-9);
        ((dx / l, dy / l), d)
    }
}

/// A nuclear blast in the open (docs/explosion-sequence.md, "A blast in the
/// open"; step 9): its fireball, on a body with air, vaporises the plants and
/// animals in it and glazes the ground under it, as it grows; its flash of
/// heat, in sight of it, sets plants alight (on a body with no oxygen,
/// scorches them dead) and burns animals to death; and its prompt radiation
/// kills animals in sight close by. The swarm's machines are not harmed by any
/// of it (Benjamin, 27 Nov). In sight of it is worked out by walking out along
/// the ground from under it, a step either side at a time, keeping the
/// highest the ground has risen so far as seen from the fireball (the
/// ground's rises and the body's curve hide what is behind them), a budget's
/// worth at a time: each place once the fireball has grown to it, or the
/// flash has come. A plant in sight is lit at its highest cell in sight, and
/// the fire spreads from there (on screen the sandbox's fire, off it a fire
/// burned as math, see `Fire`).
struct Flash {
    /// The fireball's middle (the charge) and how far it reaches (0 with no
    /// air), how far that is along the ground under it, and when it is full
    /// size (s after the blast).
    at: (f64, f64),
    fireball: f64,
    ground_r: f64,
    full_s: f64,
    /// When its heat is at its strongest (s), how strong (cal/cm2 at a km,
    /// for its kt), what lights a plant, whether plants burn (a body with
    /// oxygen) or are only scorched, and how far its radiation kills (m).
    peak_s: f64,
    q: f64,
    ignite: f64,
    burn: bool,
    rad_m: f64,
    /// Where its light is seen from (the fireball's middle, or just over the
    /// charge), and the ground under that: its angle round the body and its
    /// distance from the centre; how far along the ground either side it is
    /// walked.
    src: (f64, f64),
    a0: f64,
    g0: f64,
    reach: f64,
    /// Each side (left, right): the next place along, the ground last found,
    /// the highest the ground has risen as seen from `src` (radians over its
    /// line along the ground), and whether that side is done; the animals
    /// that side (how far along, and their number), nearest first, and the
    /// next to look at; the plant cells set alight out of sight.
    x: [f64; 2],
    near: [f64; 2],
    horizon: [f64; 2],
    done: [bool; 2],
    animals: [Vec<(f64, u32)>; 2],
    next: [usize; 2],
    unseen: [Vec<(i64, i64)>; 2],
    /// Whether the body has plants to look for.
    flora: bool,
    rep: FlashReport,
}

/// What a blast in the open's fireball and flash reach and did (see
/// `Flash`), for tests and the director's log.
#[derive(Debug, Clone, Copy, Default)]
pub struct FlashReport {
    /// How far its fireball reaches (m; 0 with no air) and how far along the
    /// ground under it; when its heat is strongest (s); how strong it is at a
    /// km (cal/cm2); what lights a plant (cal/cm2), and how far out that is
    /// and how far it burns animals to death (m, from where its light is seen
    /// from); how far its radiation kills (m); and how far either side the
    /// ground is walked (m).
    pub fireball_m: f64,
    pub ground_m: f64,
    pub peak_s: f64,
    pub q_km: f64,
    pub ignite_cal: f64,
    pub ignite_m: f64,
    pub burn_m: f64,
    pub rad_m: f64,
    pub reach_m: f64,
    /// What it did: plant cells vaporised, ground cells glazed, plant cells
    /// set alight (in sight, and out of it as fires burned as math),
    /// plant cells scorched dead where they stand; animals vaporised, burned
    /// to death and killed by its radiation; and whether it is done.
    pub vaporised: u64,
    pub glazed: u64,
    pub lit: u64,
    pub lit_unseen: u64,
    pub scorched: u64,
    pub animals_vaporised: u64,
    pub animals_burned: u64,
    pub animals_irradiated: u64,
    pub done: bool,
}

impl Crater {
    /// The depth wandering across it (smooth noise).
    fn wander(&self, s: f64) -> f64 {
        let un = |k: i64| crate::noise::unit(hash(self.blast, k, 0, 0xC2));
        let t = s / self.period;
        let i = t.floor();
        let f = t - i;
        let f = f * f * (3.0 - 2.0 * f);
        un(i as i64) * (1.0 - f) + un(i as i64 + 1) * f
    }

    /// Only the top layers of a big bowl are thrown (CRATER_MAX cells), so
    /// only the share of its depth with about `want` places in it is looked
    /// through (each cell is met about twice): a big crater's whole bowl was
    /// ten times as many cells, and looking at each was most of its time.
    fn share_for(&self) -> f64 {
        let places = |q: f64| self.cols.iter().map(|c| ((q * c.2.max(1.0)).min(c.2) / 0.7).floor() + 1.0).sum::<f64>();
        if places(1.0) <= self.want {
            return 1.0;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..30 {
            let q = (lo + hi) / 2.0;
            if places(q) < self.want {
                lo = q;
            } else {
                hi = q;
            }
        }
        hi
    }
}

/// What a blast still has to do once all its rubble is made (its rays
/// have all given out, the column is loosened and the crater thrown), while
/// the shock's cracks may still be running out.
#[derive(Clone, Copy)]
enum Fin {
    /// Rubble is still being made.
    Rubble,
    /// The plume is next.
    Plume,
    /// Finding the rubble still here (cells gone through).
    Count(usize),
    /// Doping it with the unreacted uranium (cells gone through, kg each).
    Dope(usize, f64),
    Done,
}

/// A blast's plume being worked out (see `way_up` and `blast_plume`), kept
/// from one tick to the next: the search for its way up (where it started,
/// how far it may go, and the cells seen, still to look from, and the
/// ground's height by direction); then the way up found, and its rubble
/// gone through so far for what it could blow out (how far, and what).
struct WayUp {
    from: (i64, i64),
    limit: f64,
    r0: f64,
    seen: CellSet,
    queue: std::collections::VecDeque<(i64, i64)>,
    tops: HashMap<i64, f64>,
    mouth: Option<(i64, i64)>,
    next: usize,
    pick: Vec<(u64, (i64, i64))>,
    /// Then how many of what it picked it blows out, the tick it began, and
    /// how many it has lifted out so far.
    take: Option<usize>,
    start: u64,
    launched: usize,
}

impl WayUp {
    /// A search starting from cell `from`, within reach of a blast of
    /// radius `r`.
    fn new(from: (i64, i64), r: f64) -> WayUp {
        let mut seen = CellSet::default();
        seen.insert(from);
        WayUp { from, limit: r * 3.0 + 90.0, r0: len(mid(from)).max(1.0), seen, queue: [from].into(), tops: HashMap::new(), mouth: None, next: 0, pick: Vec::new(), take: None, start: 0, launched: 0 }
    }
}

/// How far a blast has got with throwing out its held pieces (see
/// `blast_chunks`).
enum Chunks {
    /// Waiting for all its rock to be broken and loosened, and its crater
    /// to be all lifted out.
    Wait,
    /// Going through its pieces, highest first: their order, and the next.
    Next(Vec<usize>, usize),
    Done,
}

/// The steps from a node of the shock's grid to its 16 nearest: across,
/// down, and how long (in nodes). Every step is as long as the straight line,
/// so in even rock the cheapest way over the grid is at most 2.7% longer than
/// the straight line (between the steps' directions; see `grid_len`).
const SQ5: f64 = 2.236_067_977_499_79;
const FIELD_STEPS: [(i64, i64, f64); 16] = [
    (1, 0, 1.0),
    (-1, 0, 1.0),
    (0, 1, 1.0),
    (0, -1, 1.0),
    (1, 1, std::f64::consts::SQRT_2),
    (1, -1, std::f64::consts::SQRT_2),
    (-1, 1, std::f64::consts::SQRT_2),
    (-1, -1, std::f64::consts::SQRT_2),
    (2, 1, SQ5),
    (2, -1, SQ5),
    (-2, 1, SQ5),
    (-2, -1, SQ5),
    (1, 2, SQ5),
    (1, -2, SQ5),
    (-1, 2, SQ5),
    (-1, -2, SQ5),
];

/// How long the shortest way is over the grid's steps (in nodes) to a node
/// `a` across and `b` down from where it starts: the two steps whose
/// directions lie either side of the straight line's.
fn grid_len(a: i64, b: i64) -> f64 {
    let (a, b) = (a.abs().max(b.abs()) as f64, a.abs().min(b.abs()) as f64);
    if 2.0 * b <= a {
        b * SQ5 + (a - 2.0 * b)
    } else {
        (a - b) * SQ5 + (2.0 * b - a) * std::f64::consts::SQRT_2
    }
}

/// The places looked at along one side of a node's square, from `lo` to
/// `lo + g` (m), into `out` as (where, its share of the side): every cell
/// the side overlaps, by how much it overlaps, while that is no more than
/// FIELD_LOOKS + 1 cells, and otherwise FIELD_LOOKS places evenly spread.
/// (Weighed by how much of each cell is in the square, a thin layer of open
/// space counts the same wherever the grid falls on it.)
fn field_looks(out: &mut Vec<(f64, f64)>, lo: f64, g: f64) {
    out.clear();
    let (a, b) = (lo.floor() as i64, (lo + g).ceil() as i64);
    if b - a <= FIELD_LOOKS as i64 + 1 {
        for c in a..b {
            let w = ((lo + g).min(c as f64 + 1.0) - lo.max(c as f64)) / g;
            if w > 0.0 {
                out.push((c as f64 + 0.5, w));
            }
        }
    } else {
        let each = 1.0 / FIELD_LOOKS as f64;
        for k in 0..FIELD_LOOKS {
            out.push((lo + (k as f64 + 0.5) * each * g, each));
        }
    }
}

/// Where the working out of a shock's field has got to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldStage {
    /// Looking at what is at each node.
    Look,
    /// Giving open space the cost of the rock round it.
    Fill,
    /// The cheapest ways out, open space carried as rock...
    Free,
    /// ...and open space stopping the shock.
    Shut,
    /// The straight lines out, and what the rays read.
    Line,
    Done,
}

/// What it costs a blast's shock to reach each place round it, worked out
/// before its rays set off (docs/explosions-research.md: "arrival time with
/// fast marching"), so that a cave shields the rock behind it and a soft
/// layer carries the shock along it. On a grid of nodes round the charge
/// (FIELD_PER_R to a blast radius, out as far as the cracks can reach), each
/// node's ground costs the shock what it costs a ray, (0.45 + 1.7 x
/// hardness) / r a metre in rock, rubble 0.3 / r, water or magma 0.12 / r
/// (a liquid carries a shock well), and how much of each node's square is
/// open space (vacuum or gas) is looked at in FIELD_LOOKS^2 places. The
/// cheapest way out to each node over the grid is found (Dijkstra's way)
/// twice: once with open space carried as if it were the rock round it,
/// and once with nodes mostly open stopping the shock: it reaches a cave's
/// wall but doesn't cross the cave (a free surface reflects a shock). The
/// cost along the straight line to each node is worked out too, nearest the
/// charge first, and with it how thick the open space is that lies across
/// that line. A ray then has, at each cell, its own energy left (as it
/// always had), plus what the cheapest way there saves over the straight
/// one past GAIN_SLACK (so along a soft layer, and in the rock beside one, a
/// blast breaks further), less the shadow: SHADOW_TURN where open space
/// lies across the straight line, and the extra cost of the way round it,
/// counted SHADOW_COST times over, both in full where the open space is
/// SHADOW_FULL thick, and not at all under SHADOW_FROM. (The way round alone
/// is not enough: behind a cave a few nodes across it is only a few per
/// cent longer, and the shadow came out a faint line.) The cracks read the
/// same field.
///
/// Open space in the charge's own chamber (within the melt radius: the
/// fireball fills it), up the sapper's own shaft and along a tunneler's own
/// bore carries the shock as the rock round it would, so such a blast comes
/// out as it did.
struct ShockField {
    at: (f64, f64),
    /// The nodes' spacing (m), how many across, and the middle one's
    /// place across (and down) the grid, which is at the charge.
    g: f64,
    n: usize,
    h: i64,
    /// What it is worked out for: the blast's radius, what the rock round
    /// the charge costs a metre, and the melt radius.
    r: f64,
    k_ref: f64,
    melt: f64,
    /// The unit's own hole (the sapper's shaft, a tunneler's bore): the
    /// nodes it runs through, whose open space carries the shock.
    hole: Vec<bool>,
    /// Each node's cost a metre (for open space, the rock round it's),
    /// whether any of it carries the shock, how much of it is open space
    /// (0 to 1), and whether it stops the shock (mostly open).
    k: Vec<f64>,
    solid: Vec<bool>,
    open: Vec<f64>,
    stops: Vec<bool>,
    /// The cheapest cost out to each node with open space carried, and
    /// stopped; the cost along the straight line out, and that line's length
    /// (in nodes) as worked out the same way, to put its errors right.
    free: Vec<f64>,
    shut: Vec<f64>,
    line: Vec<f64>,
    unit: Vec<f64>,
    /// How thick the open space is across the straight line out to each
    /// node, the node itself included (in nodes: the shadow's edge is soft
    /// over a node or so).
    thick: Vec<f64>,
    /// What a ray gains at each node over its own energy (less than nothing
    /// in a shadow), what the shock spends getting there, and its shadow.
    gain: Vec<f32>,
    cost: Vec<f32>,
    shade: Vec<f32>,
    /// The nodes nearest the charge first, and the ways still to go on from
    /// (by cost, then node).
    order: Vec<u32>,
    heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, u32)>>,
    stage: FieldStage,
    next: usize,
    /// The work it took, and how long (s; for the timings).
    work: u64,
    secs: f64,
}

impl ShockField {
    /// A field round a charge at `at` of blast radius `r`, out to `reach` m;
    /// `hole` is the unit's own hole (a line of points, and how far either
    /// side of it the hole reaches).
    fn new(at: (f64, f64), r: f64, k_ref: f64, melt: f64, hole: (&[(f64, f64)], f64), reach: f64) -> ShockField {
        let g = (r / FIELD_PER_R).max(1.0);
        let h = (reach / g).ceil() as i64 + 1;
        let n = (2 * h + 1) as usize;
        let nn = n * n;
        // The nodes within a node of the hole, found along each of its
        // pieces half a node at a time.
        let mut mark = vec![false; nn];
        let wide = hole.1 + g;
        let span = (wide / g).ceil() as i64;
        for w in hole.0.windows(2) {
            let (a, b) = (w[0], w[1]);
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) / (0.5 * g)).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let (u, v) = (((p.0 - at.0) / g).round() as i64, ((p.1 - at.1) / g).round() as i64);
                if u.abs() > h + span || v.abs() > h + span {
                    continue;
                }
                for y in (v - span).max(-h)..=(v + span).min(h) {
                    for x in (u - span).max(-h)..=(u + span).min(h) {
                        let q = (at.0 + x as f64 * g, at.1 + y as f64 * g);
                        if (q.0 - p.0).hypot(q.1 - p.1) <= wide {
                            mark[((y + h) * n as i64 + x + h) as usize] = true;
                        }
                    }
                }
            }
        }
        ShockField {
            at,
            g,
            n,
            h,
            r,
            k_ref,
            melt,
            hole: mark,
            k: vec![0.0; nn],
            solid: vec![false; nn],
            open: vec![0.0; nn],
            stops: vec![false; nn],
            free: vec![f64::INFINITY; nn],
            shut: vec![f64::INFINITY; nn],
            line: vec![0.0; nn],
            unit: vec![0.0; nn],
            thick: vec![0.0; nn],
            gain: vec![0.0; nn],
            cost: vec![0.0; nn],
            shade: vec![0.0; nn],
            order: Vec::new(),
            heap: Default::default(),
            stage: FieldStage::Look,
            next: 0,
            work: 0,
            secs: 0.0,
        }
    }

    fn ready(&self) -> bool {
        self.stage == FieldStage::Done
    }

    /// Where node `i` is.
    fn pos(&self, i: usize) -> (f64, f64) {
        let (x, y) = ((i % self.n) as i64 - self.h, (i / self.n) as i64 - self.h);
        (self.at.0 + x as f64 * self.g, self.at.1 + y as f64 * self.g)
    }

    /// At `p`, from the nodes round it: what a ray gains over its own
    /// energy, what the shock spends getting there, and its shadow (None
    /// off the grid).
    fn at(&self, p: (f64, f64)) -> Option<(f64, f64, f64)> {
        let u = (p.0 - self.at.0) / self.g + self.h as f64;
        let v = (p.1 - self.at.1) / self.g + self.h as f64;
        let top = (self.n - 1) as f64;
        if !(u >= 0.0 && v >= 0.0 && u < top && v < top) {
            return None;
        }
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f64, v - j as f64);
        let ix = j * self.n + i;
        let ids = [ix, ix + 1, ix + self.n, ix + self.n + 1];
        let w = [(1.0 - fu) * (1.0 - fv), fu * (1.0 - fv), (1.0 - fu) * fv, fu * fv];
        let mix = |v: &[f32]| ids.iter().zip(w).map(|(&i, w)| v[i] as f64 * w).sum::<f64>();
        Some((mix(&self.gain), mix(&self.cost), mix(&self.shade)))
    }

    /// `v` between the nodes round the point (`x`, `y`) across and down the
    /// grid.
    fn mix(&self, v: &[f64], x: f64, y: f64) -> f64 {
        let (i, j) = (x as usize, y as usize);
        let (fu, fv) = (x - i as f64, y - j as f64);
        let ix = j * self.n + i;
        v[ix] * (1.0 - fu) * (1.0 - fv) + v[ix + 1] * fu * (1.0 - fv) + v[ix + self.n] * (1.0 - fu) * fv + v[ix + self.n + 1] * fu * fv
    }

    /// Open space at node `i` that carries the shock as the rock round it
    /// would: the charge's own chamber, and the unit's own hole.
    fn carries(&self, i: usize) -> bool {
        let p = self.pos(i);
        let (dx, dy) = (p.0 - self.at.0, p.1 - self.at.1);
        (dx * dx + dy * dy).sqrt() <= self.melt.max(1.5 * self.g) || self.hole[i]
    }

    /// Open space carried as the rock round it: its cost is that rock's
    /// (the nodes of rock beside it, or the rock round the charge), and the
    /// nodes that stop the shock (mostly open) are marked. Then the nodes
    /// are put in order, nearest the charge first, and the first search set
    /// going. Returns the work done.
    fn fill(&mut self) -> u64 {
        let (n, h) = (self.n as i64, self.h);
        for i in 0..self.n * self.n {
            if self.open[i] > 0.0 && self.carries(i) {
                self.open[i] = 0.0;
            }
            self.stops[i] = self.open[i] >= 0.5;
            if self.solid[i] {
                continue;
            }
            let (x, y) = ((i as i64) % n, (i as i64) / n);
            let (mut sum, mut cnt) = (0.0, 0);
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (a, b) = (x + dx, y + dy);
                if a >= 0 && b >= 0 && a < n && b < n && self.solid[(b * n + a) as usize] {
                    sum += self.k[(b * n + a) as usize];
                    cnt += 1;
                }
            }
            self.k[i] = if cnt > 0 { sum / cnt as f64 } else { self.k_ref };
        }
        // (By distance squared, in whole nodes: counted, not sorted.)
        let mut counts = vec![0u32; (2 * h * h + 2) as usize];
        for i in 0..self.n * self.n {
            let (x, y) = ((i as i64) % n - h, (i as i64) / n - h);
            counts[(x * x + y * y) as usize + 1] += 1;
        }
        for d in 1..counts.len() {
            counts[d] += counts[d - 1];
        }
        self.order = vec![0; self.n * self.n];
        for i in 0..self.n * self.n {
            let (x, y) = ((i as i64) % n - h, (i as i64) / n - h);
            let d = (x * x + y * y) as usize;
            self.order[counts[d] as usize] = i as u32;
            counts[d] += 1;
        }
        let c = (h * n + h) as usize;
        self.free[c] = 0.0;
        self.heap.push(std::cmp::Reverse((0, c as u32)));
        (self.n * self.n) as u64 / 2
    }

    /// The cheapest ways out from the charge, open space carried (`shut`
    /// false) or stopping the shock (true): it can be reached, but the
    /// shock goes no further from it, and doesn't slip between two such
    /// nodes. While `budget` lasts; true once all done.
    fn march(&mut self, shut: bool, budget: &mut u64) -> bool {
        let (n, g) = (self.n as i64, self.g);
        let (k, stops) = (&self.k, &self.stops);
        let (dist, heap) = (if shut { &mut self.shut } else { &mut self.free }, &mut self.heap);
        let stop = |x: i64, y: i64| shut && stops[(y * n + x) as usize];
        while *budget > 0 {
            let Some(std::cmp::Reverse((bits, i))) = heap.pop() else { return true };
            *budget = budget.saturating_sub(WORK_FIELD);
            self.work += WORK_FIELD;
            let (i, c) = (i as usize, f64::from_bits(bits));
            let (x, y) = ((i as i64) % n, (i as i64) / n);
            if c > dist[i] || stop(x, y) {
                continue;
            }
            for &(dx, dy, l) in &FIELD_STEPS {
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= n || b >= n {
                    continue;
                }
                let j = (b * n + a) as usize;
                // A long step costs what the two nodes it passes between
                // do as well; it and a slanting one are closed if both of
                // the nodes they pass between stop the shock. (Closing a long
                // step if either did made the shock's way along a cave's
                // wall or the ground a few per cent dearer than its way
                // through the rock beside them, a shadow where there is none.)
                let mut sum = (k[i] + k[j]) * 0.5;
                if dx.abs() == 2 || dy.abs() == 2 {
                    let (m1, m2) = if dx.abs() == 2 { ((x + dx / 2, y), (x + dx / 2, b)) } else { ((x, y + dy / 2), (a, y + dy / 2)) };
                    if stop(m1.0, m1.1) && stop(m2.0, m2.1) {
                        continue;
                    }
                    sum = (sum + (k[(m1.1 * n + m1.0) as usize] + k[(m2.1 * n + m2.0) as usize]) * 0.5) * 0.5;
                } else if dx != 0 && dy != 0 && stop(a, y) && stop(x, b) {
                    continue;
                }
                let to = c + l * g * sum;
                if to < dist[j] {
                    dist[j] = to;
                    heap.push(std::cmp::Reverse((to.to_bits(), j as u32)));
                }
            }
        }
        heap.is_empty()
    }

    /// The straight line out to node `i` (all nodes nearer the charge done
    /// already), and what the rays and cracks read there.
    fn line_to(&mut self, i: usize) {
        let (x, y) = ((i % self.n) as i64 - self.h, (i / self.n) as i64 - self.h);
        let d2 = x * x + y * y;
        if d2 == 0 {
            return;
        }
        let d = (d2 as f64).sqrt();
        let c = (self.h * self.n as i64 + self.h) as usize;
        // (How thick the open space across the line is short of this node:
        // open space itself is not in its own shadow, so the rock on the
        // charge's side of a cave, between this node and the next, is not.)
        let before = if d2 <= 2 {
            self.line[i] = self.g * d * (self.k[c] + self.k[i]) * 0.5;
            self.unit[i] = d;
            0.0
        } else {
            // From the line's point two nodes back towards the charge
            // (the nodes round it are all nearer the charge than this one),
            // and the open space there and one node back. (Summed a node at
            // a time along the line, between the nodes round each point, a
            // thin layer of open space counts as thick as it is wherever
            // the grid falls.)
            let s = 1.0 - 2.0 / d;
            let (qx, qy) = (self.h as f64 + x as f64 * s, self.h as f64 + y as f64 * s);
            self.line[i] = self.mix(&self.line, qx, qy) + self.g * (self.k[i] + self.mix(&self.k, qx, qy));
            self.unit[i] = self.mix(&self.unit, qx, qy) + 2.0;
            let s1 = 1.0 - 1.0 / d;
            let (mx, my) = (self.h as f64 + x as f64 * s1, self.h as f64 + y as f64 * s1);
            self.mix(&self.thick, qx, qy) + self.mix(&self.open, mx, my)
        };
        self.thick[i] = before + self.open[i];
        let f = ((before - SHADOW_FROM) / (SHADOW_FULL - SHADOW_FROM)).clamp(0.0, 1.0);
        // The grid's errors put right: in even rock, the cheapest ways and
        // the straight line then cost what the straight line truly does.
        let fix = d / grid_len(x, y);
        let free = self.free[i] * fix;
        // The way round open space counts only where it blocks the straight
        // line (elsewhere the grid's small turns round a node that stops
        // the shock are no shadow), and only so far.
        let extra = (self.shut[i] * fix - free).clamp(0.0, SHADOW_MAX / SHADOW_COST);
        let shade = (f * (SHADOW_COST * extra + SHADOW_TURN)).min(SHADOW_MAX);
        let shut = free + f * extra;
        let line = self.line[i] * d / self.unit[i];
        self.gain[i] = ((line * (1.0 - GAIN_SLACK) - shut).max(0.0) - shade) as f32;
        self.cost[i] = (shut + shade) as f32;
        self.shade[i] = shade as f32;
    }
}

static START_NS: std::sync::Mutex<Vec<(&'static str, f64)>> = std::sync::Mutex::new(Vec::new());

/// A sapper's blast going off (Benjamin's idea, 26 Nov: the shock as a
/// moving front). Its front runs out from the charge at the rock's own speed
/// (see `BlastTimeline`), and each tick the rock the front has passed is
/// dealt with, out from where the work had got to: the rays step on to it,
/// and each cell they break is held, melted, thrown or left as rubble right
/// then; the column is loosened and the rock round it cracked, shell by
/// shell by distance from the charge. When the shock reaches the surface
/// (`BlastTimeline::t_surface`) the ground jumps: what stands on it is caught
/// (`spall_harm`), the crater's ground rises as a dome, and the ground round
/// it is kicked up and falls back (`Spall`); the dome bursts and throws its
/// ground out (`BlastTimeline::t_vent`), all by the clock, and then plants
/// left hanging fall (`blast_hang`). On a body with air its air blast runs
/// out from the ground over it, blowing down plants and blowing animals and
/// the swarm's machines away as it reaches each (`AirBlast`), and its
/// crater's dust rolls out as a base surge (`Surge`).
/// Once all the rubble is made, the plume and the uranium left in the rubble
/// follow, while the shock's cracks may still be running out. The work is
/// capped per tick (BLAST_BUDGET), so a blast of any yield costs little a
/// tick, and lags the shock in a big one. Not saved: `finish_blasts` before
/// a save.

pub(super) struct BlastJob {
    at: (f64, f64),
    /// When it went off (game s), and how long ago that is as of the end of
    /// the tick being worked out (infinite once `finish_blasts` finishes it
    /// at once).
    born: f64,
    age: f64,
    /// When each of its events happens.
    time: BlastTimeline,
    c0: (i64, i64),
    /// Its radius (m), and the column's half-width at the top in radii.
    r: f64,
    lt: f64,
    yield_kt: f64,
    /// Kg of unreacted uranium still to leave through the rubble.
    unreacted: f64,
    /// Its roll of the dice.
    blast: u64,
    /// Whether it is on screen when it goes off (out of sight it is
    /// approximated: nothing thrown, the heart straight to glass).
    seen: bool,
    up: (f64, f64),
    side: (f64, f64),
    /// How far the ground is over the charge (0: no column), and the same
    /// whether or not there is a column (what the cracks and the chimney
    /// stop under).
    height: f64,
    ground_h: f64,
    /// The tick it went off; its name for the dome its crater's ground rises
    /// as (see `bodies::Flight`).
    born_tick: u64,
    key: u32,
    /// The ground its shock kicks up round the crater, until it is thrown
    /// (see `Spall`); once it is, how late it goes (s: the whole of it put
    /// off by as much as its plan, worked out on the budget, came too late
    /// for, less SPALL_CATCH_S); how far either side of over the charge what
    /// stands on the jumping ground has been caught so far (m, as the ground
    /// under it goes: see `spall_harm`), and whether all of it has; and
    /// whether its dome has burst.
    spall: Option<Spall>,
    spall_late: Option<f64>,
    harm_x: f64,
    spalled: bool,
    vented: bool,
    /// Its air blast, on a body with air, until it has run its course (see
    /// `AirBlast`).
    air: Option<AirBlast>,
    /// A nuclear blast in the open: its fireball and flash, until they have
    /// run their course (see `Flash`).
    flash: Option<Flash>,
    /// Once its flash is done: the ground to scar once the blast's ground
    /// has all moved (see `blast_scar`): the angle round the body of over
    /// the blast, the ground's distance from the centre there, and how far
    /// along it the ground is glazed and scorched (m).
    scar: Option<(f64, f64, f64, f64)>,
    /// How far its crater reaches either side (m; 0 for none), for its base
    /// surge.
    hole_m: f64,
    /// The plants it threw (with its crater and the kicked-up ground), the
    /// tick by which all of those are lifted, and the look for plants left
    /// hanging after.
    plants: Vec<(i64, i64)>,
    lifted_by: u64,
    hang: Hang,
    /// How hard it throws; the share of what could be thrown that is; how
    /// many cells are likely to be able to be thrown, and have been so far;
    /// and how many have been.
    power: f64,
    throw_share: f64,
    likely: f64,
    cand: u64,
    thrown: usize,
    rays: Vec<Ray>,
    /// The rays still going (or whose cracks are), how many have not given
    /// out yet, and how far they can go.
    live: Vec<u32>,
    going: usize,
    reach: i64,
    /// Where each ray stopped breaking rock (m; `reach` if it never did),
    /// and what the shock had spent getting there by the field, outside any
    /// shadow, less the energy the ray was short by (not a number if it
    /// never stopped), which its cracks run on from.
    stop: Vec<f64>,
    stop_cost: Vec<f64>,
    /// The shock's field (see `ShockField`), worked out before the rays set
    /// off; and what the shock spends in the rock round the charge going
    /// CRACK_REACH radii (how its spending past a ray's end is turned into
    /// how far into the cracked zone a place is).
    field: ShockField,
    crack_cost: f64,
    /// Once all the rays are done: how far out their cracks reach (m).
    ray_end: Option<f64>,
    /// What it broke (a bit a cell: with the ray's energy and distance in
    /// a map, never read, a 1 Gt blast's 3.7 million broken cells were a
    /// good part of its rays' time; 2 Dec).
    broken: crate::swarm::CellBits,
    /// What it left as rubble where it was, and of that what is still
    /// there once the rubble is all made (to dope).
    rubble: Vec<(i64, i64)>,
    /// Of the rubble it made, one in this many is kept in `rubble` (every
    /// one until RUBBLE_KEPT, then thinned: see `keep_rubble`), and how
    /// much it made in all.
    rubble_every: u64,
    rubble_made: u64,
    /// The shell up to which its cracks' blocks have been let go (see
    /// `Blocks::free_within`).
    blocks_freed: u64,
    here: Vec<(i64, i64)>,
    /// How far the shock has run (m, at its speed by the clock), the shells
    /// of rock dealt with so far (the work, which may lag it), and whether
    /// that has run its course (past the column and every crack).
    front: f64,
    shell: u64,
    front_done: bool,
    /// The farthest the column reaches from the charge (m).
    column_end: f64,
    blocks: [Blocks; 4],
    /// The far cracked zone (CRACK_FAR): its three patterns of blocks,
    /// bigger further out; the distances from the charge each pattern's
    /// sites are looked for in; its blocks waiting for the front, the
    /// soonest last (listed on the first shell); and whether those too far
    /// out to crack have been dropped (once all the rays are done).
    far_blocks: [Blocks; 3],
    far_range: [(f64, f64); 3],
    far: Option<Vec<FarBlock>>,
    far_pruned: bool,
    /// Which of the far blocks asked about so far crack (see `far_cracked`).
    far_seen: HashMap<(u8, i64, i64), bool>,
    /// Its crater, worked out ahead of the front (on screen, with a
    /// column), and the cells thrown out once the front reaches the ground.
    plan: Option<Crater>,
    crater: crate::swarm::CellBits,
    crater_done: bool,
    cratered: bool,
    /// (The cells of a shell, kept to save allocating them every shell.)
    cells: Vec<(i64, i64)>,
    fin: Fin,
    /// Its plume's search for a way up, while that goes on.
    way: Option<WayUp>,
    /// The molten heart's radius (m); how tall its rubble chimney is over
    /// the charge (m; 0 where a loosened column already took that ground),
    /// and whether that is settled yet (once the rays are all done, from
    /// where those going up stopped); where its collapse starts climbing
    /// from (m over the charge), and how far up it has fallen in so far.
    melt_r: f64,
    chimney: f64,
    chimney_set: bool,
    chimney_from: f64,
    chimney_up: f64,
    /// Its held pieces (on screen only): the cells of each, in the order
    /// found, and which is which (from the rays or the column, the size of
    /// its pattern, and its piece of that); the tick by which its crater's
    /// ground has all been lifted out; how far it has got with throwing
    /// pieces out, and how many it threw and how many cells they held.
    held: Vec<Vec<(i64, i64)>>,
    held_ix: HashMap<(bool, u64, u64), usize>,
    crater_open: u64,
    chunks: Chunks,
    flung: usize,
    flung_cells: usize,
    /// Which of its stages DFT_BLAST_LOG has told of (bits: see `stage_log`).
    told: u32,
    /// The ground its shock breaks, made ahead (see `GroundPrep`): the
    /// front's work goes no further than that.
    ground: GroundPrep,
    /// Time spent on its front's work so far (s; DFT_BLAST_LOG).
    front_s: f64,
    /// ...of which rays, column, cracks, far cracks (s).
    part_s: [f64; 4],
}

impl BlastJob {
    /// Whether its crater will throw the ground at `c` (planned, or thrown
    /// and still to go). The shock leaves that ground as it is: loosened
    /// first, it slid and poured into the holes the crater's upper layers
    /// had left before its own turn came, and was skipped as gone, a fifth
    /// of a 10 kt crater left lying in its middle as a mound (8 Dec; only
    /// when the shock's work was ready ahead, the charge primed).
    fn will_throw(&self, c: (i64, i64)) -> bool {
        self.crater.contains(&c) || self.plan.as_ref().is_some_and(|cr| cr.cells.contains(&c))
    }

    /// Whether it has run its course: its front, all it does after, its
    /// chimney, and its held pieces thrown out.
    fn done(&self) -> bool {
        self.front_done && matches!(self.fin, Fin::Done) && self.chimney_up >= self.chimney && matches!(self.chunks, Chunks::Done) && self.spall.is_none() && self.spalled && self.vented && matches!(self.hang, Hang::Done) && self.air.is_none() && self.flash.is_none()
    }

    /// Rubble it made at `c`, kept for the uranium left through it (see
    /// `Fin`): every cell up to 2 RUBBLE_KEPT, then thinned to half, and
    /// half as many of those made after kept, and so on (all of a 10 Gt
    /// blast's 46 million, 730 MB, kept for that and freed at once when it
    /// was done, took a second's step: 2 Dec).
    fn keep_rubble(&mut self, c: (i64, i64)) {
        self.rubble_made += 1;
        if self.rubble_made % self.rubble_every != 0 {
            return;
        }
        self.rubble.push(c);
        if self.rubble.len() >= 2 * RUBBLE_KEPT {
            let mut k = 0usize;
            self.rubble.retain(|_| {
                k += 1;
                k % 2 == 0
            });
            self.rubble_every *= 2;
        }
    }

    /// Cell `c` is held in piece `key` (kept on screen only, where some of
    /// the pieces may be thrown out whole).
    fn hold(&mut self, key: (bool, u64, u64), c: (i64, i64)) {
        if !self.seen {
            return;
        }
        let n = self.held.len();
        let i = *self.held_ix.entry(key).or_insert(n);
        if i == n {
            self.held.push(Vec::new());
        }
        self.held[i].push(c);
    }

    /// How far either side of the chimney's middle it reaches at `h` m over
    /// the charge: narrowing upwards, and rounded off over its top fifth.
    fn chimney_w(&self, h: f64) -> f64 {
        if h < 0.0 || h > self.chimney {
            return 0.0;
        }
        let f = h / self.chimney;
        let w = self.melt_r * (CHIMNEY_BASE - (CHIMNEY_BASE - CHIMNEY_TOP) * f);
        if f <= 0.8 {
            return w;
        }
        let g = (f - 0.8) / 0.2;
        w * (1.0 - g * g).max(0.0).sqrt()
    }

    /// How far into the cracked zone the point `p` lies, from 0 where the
    /// rays stopped breaking rock (or beside the loosened column) to 1
    /// CRACK_REACH radii further; and the same from the rays alone, for the
    /// far zone (which never reaches further out than it would in even rock).
    fn crack_t(&self, p: (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (p.0 - self.at.0, p.1 - self.at.1);
        let rays = self.stop.len().max(1);
        // Round the charge, past where the rays stopped.
        let d = (dx * dx + dy * dy).sqrt();
        let k = ((dy.atan2(dx) / std::f64::consts::TAU * rays as f64).round() as i64).rem_euclid(rays as i64) as usize;
        let td = ((d - self.stop[k]) / (self.r * CRACK_REACH)).max(0.0);
        // By what the shock spends getting there past the ray's end, as
        // the field has it: further along a soft layer (up to CRACK_SOFT
        // times), never less far than in even rock (measured so, a place
        // where the rock was harder than round the charge had its cracks
        // cut short, by up to half at 2 radii), and less far into the
        // shadow of open space. The far zone takes the shadow alone.
        let (tr, mut t, shade) = match self.field.at(p) {
            Some((_, cost, raw)) => {
                let shade = raw / self.crack_cost;
                if self.stop_cost[k].is_finite() {
                    let tf = ((cost - raw - self.stop_cost[k]) / self.crack_cost).max(0.0);
                    (td + shade, td.min(tf.max(td / CRACK_SOFT)) + shade, shade)
                } else {
                    (td + shade, td + shade, shade)
                }
            }
            None => (td, td, 0.0),
        };
        // Either side of the column, more widely near the surface.
        if self.height > 0.0 {
            let along = dx * self.up.0 + dy * self.up.1;
            if along >= -0.5 * self.r && along <= self.height + 2.0 {
                let f = (along / self.height).clamp(0.0, 1.0);
                let half = self.r * (1.0 + (self.lt - 1.0) * f);
                let out = (dx * self.side.0 + dy * self.side.1).abs() - half;
                t = t.min((out / (self.r * (0.35 + 0.65 * f))).max(0.0) + shade);
            }
        }
        (t, tr)
    }

    /// How far into the far cracked zone the point `p` lies, from 0 at its
    /// inner edge (FAR_FROM into the near zone past where the rays stopped)
    /// to 1 at its outer edge (CRACK_FAR past the near zone).
    fn far_u(&self, p: (f64, f64)) -> f64 {
        far_u_of(self.crack_t(p).1)
    }
}

impl Sim {
    /// A sapper's yield (kt): the economy's, times the run tree's `sapper_yield` (the hull's
    /// branch, data/hulls/sapper.toml; 1 until researched).
    pub(super) fn sapper_kt(&self) -> f64 {
        self.eco.units.sapper.yield_kt * self.rmult("sapper_yield")
    }

    /// A sapper's blast radius (m) for its yield.
    pub(super) fn sapper_radius(&self) -> f64 {
        let sp = &self.eco.units.sapper;
        sp.radius_m_per_cbrt_kt * self.sapper_kt().max(0.0).cbrt()
    }

    /// How deep a sapper goes off (m under the ground where it landed): from
    /// its yield (Benjamin, 25 Nov), or the old rule (blast radius + bury_m).
    pub(super) fn sapper_depth(&self) -> f64 {
        let sp = &self.eco.units.sapper;
        if sp.depth_m_per_cbrt_kt > 0.0 {
            sp.depth_m_per_cbrt_kt * self.sapper_kt().max(0.0).cbrt()
        } else {
            self.sapper_radius() + sp.bury_m
        }
    }

    /// How hard the ground flock `i` has been cutting lately is, as the hull's rule reads it
    /// (units/hulls.rs builds sappers while a flock is past `stall_ratio`): its cuts' mix
    /// (by mass, the last 200 t or so), each material's hardness as times slower than
    /// hardness-3 rock at HARD_STEP a point, the step `stall_ratio` was set by ("granite and
    /// harder"). (The timing rule, `flock_stall`, never reached 3 in a tutorial economy: its
    /// hardness step is 1.2, so granite cuts only 1.7 times slower, and slope falls and specks
    /// are picked up as loose; on the sapper testbed granite read 1.3 to 2.2 and no sapper was
    /// ever built. 30 Dec.) A flock cutting faster than in hardness-3 rock is eating loose
    /// ground (a blast's column, a slide) and isn't stalled whatever it is made of. 0 if it
    /// has cut too little to tell.
    pub(super) fn flock_hard(&self, i: usize) -> f64 {
        let timing = self.flock_stall(i);
        if timing < 1.0 {
            return timing;
        }
        let Some(mix) = self.flock_mix.get(i) else { return timing };
        let (mut w, mut sum) = (0.0, 0.0);
        for &(m, kg) in mix.iter().filter(|e| e.1 > 0.0) {
            let mt = self.world.planet.mats.get(m);
            if mt.state != State::Solid {
                continue;
            }
            w += kg as f64;
            sum += kg as f64 * HARD_STEP.powf((mt.hardness as f64).max(1.0) - 3.0);
        }
        if w > 0.0 { sum / w } else { timing }
    }

    /// The hull's stall measure when the swarm builds sappers itself, else the old timing one
    /// (the replicator's bays, the tests).
    fn stall_of(&self, i: usize) -> f64 {
        if self.hull_on("sapper") { self.flock_hard(i) } else { self.flock_stall(i) }
    }

    /// Where the hull's rule orders a sapper: `stall_ratio` times the run tree's `sapper_stall`
    /// (a survey line lowers it, sending sappers to softer ground too).
    fn stall_line(&self) -> f64 {
        let sp = &self.eco.units.sapper;
        if self.hull_on("sapper") { sp.stall_ratio * self.rmult("sapper_stall") } else { sp.stall_ratio }
    }

    /// How much slower than in hardness-3 rock flock `i` has been cutting
    /// lately, per kg (1: as fast; 0 if it has cut too little to tell).
    pub(super) fn flock_stall(&self, i: usize) -> f64 {
        let f = &self.flock[i];
        // At least a few loads' worth lately, or it can't be told.
        if f.kg < 3.0 * self.eco.harvester.cargo_kg {
            return 0.0;
        }
        let soft = self.eco.harvester.dig_s_for(3.0) / self.eco.harvester.cargo_kg.max(1.0) / (self.up("dig speed") * self.perk_dig).max(1e-9);
        f.dig_s / f.kg / soft.max(1e-12)
    }

    /// Flocks where the cutters are struggling (cutting `stall_ratio` times
    /// slower than in soft rock), worst first, leaving out those a sapper is
    /// already headed for: (flock, how much slower).
    pub(super) fn stalled_sites(&self) -> Vec<(usize, f64)> {
        let sp = &self.eco.units.sapper;
        let keep_off = self.sapper_radius() * sp.loosen_top.max(1.0) * 2.0;
        let line = self.stall_line();
        let mut out: Vec<(usize, f64)> = self
            .live_sites()
            .into_iter()
            .filter_map(|i| {
                let k = self.stall_of(i);
                // (A flock that has cut too little to tell is never stalled: with the line at
                // 0, as while a built sapper is launched, every other flock is, worst first.)
                if k < line || k <= 0.0 && self.hull_on("sapper") {
                    return None;
                }
                let (x, y) = self.site_pos(i);
                let taken = self.units.sappers.iter().any(|s| dist2(s.goal, (x, y)) < keep_off * keep_off);
                (!taken).then_some((i, k))
            })
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }

    /// Where a sapper is wanted: the flock struggling most (with need-driven
    /// ordering), else the flock where the going is hardest (slowest per kg
    /// lately), away from where other sappers are headed.
    pub(super) fn sapper_site(&self) -> Option<usize> {
        // (A sapper the swarm built (units/hulls.rs) is launched with the line at 0: the
        // flock on the hardest ground, then.)
        if self.eco.units.sapper.stall_ratio > 0.0 || self.units.summoning && self.hull_on("sapper") {
            if let Some(&(i, _)) = self.stalled_sites().first() {
                return Some(i);
            }
        }
        let sites = self.live_sites();
        let mut best: Option<(usize, f64)> = None;
        for &i in &sites {
            let f = &self.flock[i];
            let hard = if f.kg > 1.0 { f.dig_s / f.kg * 1000.0 } else { 1.0 };
            let (x, y) = self.site_pos(i);
            let taken = self.units.sappers.iter().filter(|s| dist2(s.goal, (x, y)) < 80.0 * 80.0).count();
            let jitter = crate::noise::unit(hash(self.tick, i as i64, self.units.next_id as i64, 0x5A9)) * 0.5;
            let score = hard * (1.0 + jitter) / (1.0 + 4.0 * taken as f64);
            if best.is_none_or(|b| score > b.1) {
                best = Some((i, score));
            }
        }
        best.map(|b| b.0)
    }

    pub(super) fn launch_sapper(&mut self) {
        // Its charge, as cast when its bay started it (one made free to
        // watch, a new one: it takes nothing the swarm made).
        let fissile = if self.units.summoning { self.fissile_per_charge() } else { self.units.charges.pop_front().unwrap_or_else(|| self.fissile_per_charge()) };
        // No flock on view struggling, but a far sector is: it goes off
        // there, as math.
        let near = self.eco.units.sapper.stall_ratio <= 0.0 || !self.stalled_sites().is_empty();
        if !near {
            if let Some(&(k, _)) = self.far_stalled().first() {
                self.far_sapper_blast(k, fissile > 0.0);
                return;
            }
        }
        let Some(site) = self.sapper_site() else { return };
        let (hx, hy) = self.site_pos(site);
        let a = hy.atan2(hx);
        let g = self.ground_at(a, true);
        let goal = (a.cos() * (g + 1.0), a.sin() * (g + 1.0));
        let start = self.mother_over(a);
        let id = self.units.new_id();
        let want = self.sapper_depth();
        let kt = self.sapper_kt();
        self.units.sappers.push(Sapper { id, state: SapState::Fly, pos: start, prev: start, moved_at: self.tick, goal, path: Vec::new(), along: 0.0, drilled: 0.0, armed_s: 0.0, want, ground_r: g, fissile, side: (0.0, 0.0), sideways: 0.0, kt });
        self.director_log_push(format!("a sapper is sent where the cutters struggle ({:.0} m deep, {} kt)", want, kt));
        // (The hull's branch, `sapper_gap`: the next one sooner. units/hulls.rs set the next
        // order `order_gap_s` after this one's; it is moved to that gap times the factor, from
        // the same start. A built one leaves `build_s` (20 s) after its order, well inside
        // the gap, so the next order is still to come. Once only, for the one launched.)
        let quick = self.rmult("sapper_gap");
        if self.units.summoning && self.hull_on("sapper") && quick != 1.0 {
            let gap = self.ticks(self.eco.units.sapper.order_gap_s.max(1.0));
            let from = self.units.next_sapper_tick.saturating_sub(gap);
            self.units.next_sapper_tick = from + self.ticks(self.eco.units.sapper.order_gap_s.max(1.0) * quick);
        }
    }

    /// The sapper test (Benjamin, 7 Dec): a sapper made at once, free, with
    /// a charge of `kt`, sent to the ground under `over` (no flock needed).
    /// It flies down from the mother swarm, crawls or drills to its yield's
    /// depth, arms and goes off as any sapper does. Its id.
    pub fn send_sapper(&mut self, over: (f64, f64), kt: f64) -> Result<u32, String> {
        if !(kt > 0.0) {
            return Err("a sapper's yield must be more than 0".into());
        }
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        let goal = (a.cos() * (g + 1.0), a.sin() * (g + 1.0));
        // (Dropped in from straight above, a few hundred metres up, not
        // flown from wherever the mother swarm is: there to be watched.)
        let h = (self.mother_radius() - g).clamp(50.0, 300.0);
        let start = (a.cos() * (g + h), a.sin() * (g + h));
        let id = self.units.new_id();
        let sp = &self.eco.units.sapper;
        let want = if sp.depth_m_per_cbrt_kt > 0.0 { sp.depth_m_per_cbrt_kt * kt.cbrt() } else { sp.radius_m_per_cbrt_kt * kt.cbrt() + sp.bury_m };
        let fissile = self.fissile_per_charge();
        self.units.sappers.push(Sapper { id, state: SapState::Fly, pos: start, prev: start, moved_at: self.tick, goal, path: Vec::new(), along: 0.0, drilled: 0.0, armed_s: 0.0, want, ground_r: g, fissile, side: (0.0, 0.0), sideways: 0.0, kt });
        self.director_log_push(format!("a test sapper is sent ({:.0} m deep, {} kt)", want, kt));
        Ok(id)
    }

    /// Where a blast at `at` would catch a tunneler (its head or its body
    /// within the loosened column and a margin): the nearest such point.
    pub(super) fn tunneler_in_blast(&self, at: (f64, f64)) -> Option<(f64, f64)> {
        let sp = &self.eco.units.sapper;
        let r = self.sapper_radius();
        let clear = r * sp.loosen_top.max(1.0) + 2.0 * sp.kill_margin_m + 12.0;
        self.tunneler_points()
            .into_iter()
            .filter(|&p| dist2(p, at) < clear * clear)
            .min_by(|a, b| dist2(*a, at).total_cmp(&dist2(*b, at)))
    }

    /// From where it landed, its way down: the deepest open cell it can
    /// crawl to (along cracks and through caves, always touching rock)
    /// within crawl_m, stopping at the first deep enough.
    /// Spots within `keep_off` of `taken` (where other sappers are headed)
    /// are left to them.
    pub(super) fn sapper_path(&self, from: (f64, f64), ground_r: f64, want: f64, limit_m: f64, taken: &[(f64, f64)], keep_off: f64) -> Vec<(i64, i64)> {
        let start = cell_of(from);
        let solid = |c: (i64, i64)| self.world.material(c.0, c.1) != VACUUM;
        let crawlable = |c: (i64, i64)| {
            !solid(c) && len(mid(c)) < ground_r + 3.0 && [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].iter().any(|d| solid((c.0 + d.0, c.1 + d.1)))
        };
        let mut parent: std::collections::HashMap<(i64, i64), ((i64, i64), u32)> = std::collections::HashMap::new();
        let mut queue = std::collections::VecDeque::new();
        parent.insert(start, (start, 0));
        queue.push_back(start);
        let (mut best, mut best_depth) = (start, ground_r - len(mid(start)));
        while let Some(c) = queue.pop_front() {
            let (_, d) = parent[&c];
            let depth = ground_r - len(mid(c));
            let claimed = taken.iter().any(|&t| dist2(t, mid(c)) < keep_off * keep_off);
            if depth > best_depth && !claimed {
                best = c;
                best_depth = depth;
                if depth >= want {
                    break;
                }
            }
            if d as f64 >= limit_m || parent.len() > 40_000 {
                continue;
            }
            for (dx, dy) in [(0, -1), (1, 0), (-1, 0), (0, 1), (1, -1), (-1, -1), (1, 1), (-1, 1)] {
                let n = (c.0 + dx, c.1 + dy);
                if parent.contains_key(&n) || !crawlable(n) {
                    continue;
                }
                parent.insert(n, (c, d + 1));
                queue.push_back(n);
            }
        }
        let mut path = vec![best];
        let mut c = best;
        while c != start {
            c = parent[&c].0;
            path.push(c);
        }
        path.reverse();
        path
    }

    pub(super) fn sappers_work(&mut self) {
        // (DFT_SAPPERDBG=1: once a game minute, how hard each flock finds its ground, as the
        // director's stall reckoning sees it.)
        if crate::flag!("DFT_SAPPERDBG") && self.tick % self.ticks(60.0).max(1) == 0 {
            let v: Vec<String> = self
                .live_sites()
                .into_iter()
                .map(|i| {
                    let top = self.flock_mix.get(i).and_then(|m| m.iter().filter(|e| e.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).copied());
                    let name = top.map_or("-".to_string(), |(m, _)| { let mt = self.world.planet.mats.get(m); format!("{}/{}", mt.name, mt.hardness) });
                    format!("{i}:{:.2}/{:.2}:{name}", self.flock_stall(i), self.stall_of(i))
                })
                .collect();
            let core = self.prize.as_ref().map_or(String::new(), |p| {
                let mut ms: std::collections::BTreeMap<String, u32> = Default::default();
                for &c in p.cells.iter() {
                    let m = self.world.material(c.0, c.1);
                    if m != VACUUM {
                        let mt = self.world.planet.mats.get(m);
                        *ms.entry(format!("{}{}", mt.name, if self.loose.contains(&c) { "(loose)" } else { "" })).or_default() += 1;
                    }
                }
                let few: Vec<String> = if p.left <= 4 {
                    p.cells.iter().filter(|&&c| self.world.material(c.0, c.1) != VACUUM).map(|&c| {
                        let open = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|d| self.world.material(c.0 + d.0, c.1 + d.1) == VACUUM).count();
                        format!("{c:?} r {:.1} open {open} res {:?} prog {:?} frac {} sites {}", len(mid(c)), self.reserved.get(&c), self.progress.get(&c), self.fractured.contains(&c), self.live_sites().len())
                    }).collect()
                } else { Vec::new() };
                format!(" core left {} {:?} {:?}", p.left, ms, few)
            });
            eprintln!("sapperdbg {:.0} s: flocks [{}] stalled {} far stalled {} sappers {}{core}", self.time(), v.join(" "), self.stalled_sites().len(), self.far_stalled().len(), self.units.sappers.len());
        }
        if self.units.sappers.is_empty() {
            return;
        }
        let mut sp = self.eco.units.sapper.clone();
        // (The hull's branch: faster in flight, crawling and drilling; a shorter countdown.)
        let quick = self.rmult("sapper_speed");
        sp.fly_speed *= quick;
        sp.crawl_speed *= quick;
        sp.drill_speed *= quick;
        sp.arm_s *= self.rmult("sapper_arm");
        let mut blasts = Vec::new();
        for k in 0..self.units.sappers.len() {
            let mut s = self.units.sappers[k].clone();
            s.prev = s.pos;
            s.moved_at = self.tick;
            // Anything that destroys a sapper sets it off: buried by falling
            // rock, or touched by magma or a blast's heat.
            // (Not while drilling: its own spoil falling back into the hole
            // is pushed up past it by the drill. Drilling into magma it stops
            // and arms, and the magma then destroys it.)
            // Buried while crawling (rubble came down on it): it drills on.
            if s.state == SapState::Crawl && {
                let c = cell_of(s.pos);
                let m = self.world.material(c.0, c.1);
                m != VACUUM && self.world.planet.mats.get(m).state == State::Solid
            } {
                s.state = SapState::Drill;
            }
            if !matches!(s.state, SapState::Fly | SapState::Drill) && s.armed_s >= 0.0 && !(s.state == SapState::Arm && s.armed_s >= sp.arm_s) && self.sapper_destroyed(s.pos) {
                self.units.destroyed += 1;
                blasts.push((s.pos, s.fissile, s.kt));
                s.armed_s = -1.0;
                self.units.sappers[k] = s;
                continue;
            }
            match s.state {
                SapState::Fly => {
                    // It flies FLY_HIGH_M over the ground (Benjamin, 7 Dec:
                    // 40 to 50 m up until it is ready to drop), first to
                    // over where it lands, where it works out its way down;
                    // then along the part of that way that lies open to the
                    // sky, still up there; then it drops onto where its way
                    // goes under, and crawls, drills or arms from there.
                    // (Until 7 Dec it came down at once and crept along the
                    // ground a few metres up.)
                    if s.path.is_empty() {
                        let over = self.high_over(s.goal);
                        if approach(&mut s.pos, over, sp.fly_speed) {
                            // Where the others are going (the end of their way).
                            let taken: Vec<(f64, f64)> = self.units.sappers.iter().filter(|o| o.id != s.id && !o.path.is_empty()).map(|o| mid(*o.path.last().unwrap())).collect();
                            let r = sp.radius_m_per_cbrt_kt * s.kt.max(0.0).cbrt();
                            s.path = self.sapper_path(s.goal, s.ground_r, s.want, sp.crawl_m, &taken, 0.7 * r);
                            s.along = 0.0;
                        }
                    } else {
                        let drop = self.sapper_drop_at(&s.path);
                        if (s.along as usize) < drop {
                            // Along its way, high up.
                            s.along = (s.along + sp.fly_speed).min(drop as f64);
                            let i = (s.along as usize).min(s.path.len() - 1);
                            s.pos = self.high_over(mid(s.path[i]));
                        } else {
                            // Dropping onto it.
                            let c = s.path[drop.min(s.path.len() - 1)];
                            let to = if drop + 1 >= s.path.len() { mid(c) } else { self.hover_over(mid(c)) };
                            if approach(&mut s.pos, to, sp.fly_speed) {
                                s.state = SapState::Crawl;
                                s.along = drop as f64;
                            }
                        }
                    }
                }
                SapState::Crawl => {
                    s.along += sp.crawl_speed;
                    let last = s.path.len().saturating_sub(1);
                    let i = (s.along as usize).min(last);
                    // Along its way hovering over the ground (Benjamin, 26
                    // Nov), then down to its bottom to bore or go off.
                    if let Some(&c) = s.path.get(i) {
                        s.pos = if i >= last { mid(c) } else { self.hover_over(mid(c)) };
                    }
                    if i >= last {
                        s.state = if s.ground_r - len(s.pos) >= s.want { SapState::Arm } else { SapState::Drill };
                    }
                }
                SapState::Drill => {
                    // Straight down (or sideways, keeping clear of a
                    // tunneler), a shaft as wide as its hull; what it bores
                    // through spouts up out of the hole and lands round it.
                    let down = unit_of(s.pos);
                    let sideways = s.side != (0.0, 0.0);
                    let dir = if sideways { s.side } else { (-down.0, -down.1) };
                    let mut stop = false;
                    for _ in 0..sp.drill_speed.ceil().max(1.0) as usize {
                        let next = (s.pos.0 + dir.0, s.pos.1 + dir.1);
                        let across = (-dir.1, dir.0);
                        for o in -SHAFT_HALF..=SHAFT_HALF {
                            let o = o as f64;
                            let q = cell_of((next.0 + across.0 * o, next.1 + across.1 * o));
                            let m = self.world.material(q.0, q.1);
                            if m != VACUUM && self.world.planet.mats.get(m).state == State::Liquid {
                                stop = true;
                            }
                        }
                        if stop {
                            // Drilled into liquid: magma destroys it (it goes
                            // off at once, next second); water or brine it
                            // just stops at and arms.
                            break;
                        }
                        for (k, o) in (-SHAFT_HALF..=SHAFT_HALF).enumerate() {
                            let o = o as f64;
                            let q = cell_of((next.0 + across.0 * o, next.1 + across.1 * o));
                            let Some(m) = self.world.lift_cell(q.0, q.1) else { continue };
                            self.undope(q, false);
                            self.progress.remove(&q);
                            self.reserved.remove(&q);
                            self.open_cell(q);
                            self.cell_mined(q);
                            let h = hash(self.tick, q.0, q.1, 0xD811 + k as u64);
                            let vs = 45.0 + 35.0 * crate::noise::unit(h);
                            let vx = (crate::noise::unit(hash(h, 1, 0, 0)) - 0.5) * 3.0;
                            let side = (-down.1, down.0);
                            let from = (s.pos.0 + down.0 * 2.0, s.pos.1 + down.1 * 2.0);
                            if let Some(t) = self.bodies.throw(&mut self.world, from, m, (down.0 * vs + side.0 * vx, down.1 * vs + side.1 * vx)) {
                                self.loose.insert(t);
                                self.world.set_look(t.0, t.1, Look::RUBBLE);
                                self.settling.insert(t);
                                self.scrap_landed(t);
                            }
                        }
                        s.pos = next;
                        if sideways {
                            s.sideways += 1.0;
                            if s.sideways >= SIDEWAYS_MAX_M || self.tunneler_in_blast(s.pos).is_none() {
                                stop = true;
                                break;
                            }
                        } else {
                            s.drilled += 1.0;
                            // (As deep as its yield wants, up to drill_m; a
                            // test sapper's bigger charge deeper still.)
                            if s.ground_r - len(s.pos) >= s.want || s.drilled >= sp.drill_m.max(s.want) {
                                stop = true;
                                break;
                            }
                        }
                    }
                    if stop {
                        s.state = SapState::Arm;
                        s.side = (0.0, 0.0);
                    }
                }
                SapState::Arm => {
                    // A tunneler within reach of its blast: it drills
                    // sideways away from it first (Benjamin: sappers never
                    // catch a tunneler; they can dig sideways to steer clear).
                    let near = self.tunneler_in_blast(s.pos);
                    if near.is_some() && s.sideways >= SIDEWAYS_MAX_M {
                        // As far sideways as it goes: it waits, armed, for
                        // the tunneler to move on.
                        s.armed_s = 0.0;
                    } else if let Some(t) = near {
                        let down = unit_of(s.pos);
                        let side = (-down.1, down.0);
                        let away = if (s.pos.0 - t.0) * side.0 + (s.pos.1 - t.1) * side.1 >= 0.0 { side } else { (-side.0, -side.1) };
                        s.side = away;
                        s.state = SapState::Drill;
                        s.armed_s = 0.0;
                    } else {
                        // Armed where it stays: its blast worked out during
                        // its countdown, as the test panel's charges are
                        // (rule 10). (Not until 7 Dec: a sapper's blast was
                        // worked out only once it went off, so for its first
                        // two seconds nothing happened round the charge while
                        // the ground over it jumped and domed; its heart
                        // melted only after that: "the effects don't happen
                        // in the proper order", Benjamin.)
                        if s.armed_s == 0.0 {
                            self.prime_sapper(s.pos, s.kt, s.fissile);
                        }
                        s.armed_s += 1.0;
                        if s.armed_s >= sp.arm_s {
                            blasts.push((s.pos, s.fissile, s.kt));
                            s.armed_s = -1.0;
                        }
                    }
                }
            }
            self.units.sappers[k] = s;
        }
        self.units.sappers.retain(|s| s.armed_s >= 0.0);
        for (at, fissile, kt) in blasts {
            self.sapper_blast(at, kt, fissile);
        }
    }

    /// A sapper's charge at `at`, about to go off: its crater, kicked-up
    /// ground and shock field worked out ahead (see `prime_blast`), in the
    /// blocks the screen shows it in. Off screen there is nothing to plan.
    fn prime_sapper(&mut self, at: (f64, f64), kt: f64, fissile: f64) {
        let block = self.sandbox.detail(cell_of(at));
        if block == 0 {
            return;
        }
        let charge = Charge::of_fissile(fissile);
        let depth = self.blast_setup(at, kt, charge, None).depth;
        self.prime_blast(at, kt, charge, depth, block.max(1));
    }

    /// Where a flying sapper is over `p`: FLY_HIGH_M over the ground there.
    pub(super) fn high_over(&self, p: (f64, f64)) -> (f64, f64) {
        let a = p.1.atan2(p.0);
        let g = self.ground_at(a, true) + FLY_HIGH_M;
        (a.cos() * g, a.sin() * g)
    }

    /// How far along its way (cells) a sapper flies before it drops: to the
    /// last of the first stretch lying open to the sky (within a few metres
    /// of the top of the ground), where its way goes under.
    pub(super) fn sapper_drop_at(&self, path: &[(i64, i64)]) -> usize {
        let mut drop = 0;
        for (i, &c) in path.iter().enumerate() {
            let p = mid(c);
            if len(p) < self.ground_at(p.1.atan2(p.0), true) - 3.0 {
                break;
            }
            drop = i;
        }
        drop
    }

    /// Where a sapper hovers over the ground at `p`: HOVER_M up, or less
    /// under a low roof.
    pub(super) fn hover_over(&self, p: (f64, f64)) -> (f64, f64) {
        let up = unit_of(p);
        let mut h = 0.0;
        while h < HOVER_M + 1.5 {
            let c = cell_of((p.0 + up.0 * (h + 1.0), p.1 + up.1 * (h + 1.0)));
            if self.world.material(c.0, c.1) != VACUUM {
                break;
            }
            h += 1.0;
        }
        let h = (h - 1.5).clamp(0.0, HOVER_M);
        (p.0 + up.0 * h, p.1 + up.1 * h)
    }

    /// A test: a nuclear charge of `kt` going off under the ground at
    /// `over`, as deep as a sapper would bury it (the game's --test-blast,
    /// for seeing how big a blast the screen can show).
    pub fn test_blast(&mut self, over: (f64, f64), kt: f64) {
        let depth = self.test_blast_depth(kt);
        self.test_blast_of(over, kt, depth, Charge::Nuclear);
    }

    /// A test (benchmarks of the ground moving in bulk, no charge going
    /// off): under direction `a`, the ground from `depth` m under the
    /// surface to `h` m below that, `w` m wide, taken away (mined), and all
    /// the solid ground over it up to the surface made loose rubble, so it
    /// falls in. Returns (cells hollowed, cells loosened).
    pub fn test_collapse(&mut self, a: f64, w: f64, h: f64, depth: f64) -> (usize, usize) {
        self.test_collapse_of(a, w, h, depth, None)
    }

    /// `test_collapse`, the ground over the cavity made `powder` instead
    /// (regolith, say: the sandbox's own sand) if given, rather than rubble.
    pub fn test_collapse_of(&mut self, a: f64, w: f64, h: f64, depth: f64, powder: Option<MatId>) -> (usize, usize) {
        let g = self.ground_at(a, true);
        let (ux, uy) = (a.cos(), a.sin());
        let (tx, ty) = (-uy, ux);
        let cells_in = |r0: f64, r1: f64| {
            let mut v: Vec<(i64, i64)> = Vec::new();
            let mut x = -0.5 * w;
            while x <= 0.5 * w {
                let mut r = r0;
                while r <= r1 {
                    v.push(((ux * r + tx * x).floor() as i64, (uy * r + ty * x).floor() as i64));
                    r += 0.5;
                }
                x += 0.5;
            }
            v.sort_unstable();
            v.dedup();
            v
        };
        let hollow = cells_in(g - depth - h, g - depth);
        let mut n_hollow = 0;
        for &c in &hollow {
            if self.world.mine_cell(c.0, c.1).is_some() {
                n_hollow += 1;
                self.cell_mined(c);
                self.progress.remove(&c);
                self.reserved.remove(&c);
            }
        }
        for &c in &hollow {
            if self.world.material(c.0, c.1) == VACUUM {
                self.open_cell(c);
            }
        }
        let mut n_loose = 0;
        for c in cells_in(g - depth, g + 2.0) {
            let m = self.world.material(c.0, c.1);
            // (Plants under the ground, roots and cave plants, are torn up
            // with it: see `tear_up_buried`.)
            if m != VACUUM && self.units.is_flora.get(m as usize).copied().unwrap_or(false) && len(mid(c)) < g - BURIED_PLANT_M {
                // (Made sand with the rest when the ground is: left as
                // plants, every column of falling sand stopped at them.)
                if let Some(pw) = powder {
                    if self.world.mine_cell(c.0, c.1).is_some() && self.world.land_cell(c.0, c.1, pw) {
                        n_loose += 1;
                        self.sandbox.wake(c);
                    }
                    continue;
                }
                if self.loose.insert(c) {
                    n_loose += 1;
                    self.settling.insert(c);
                }
                continue;
            }
            if m == VACUUM || self.units.is_flora.get(m as usize).copied().unwrap_or(false) || self.world.planet.mats.get(m).state != State::Solid {
                continue;
            }
            if let Some(pw) = powder {
                if self.world.mine_cell(c.0, c.1).is_some() && self.world.land_cell(c.0, c.1, pw) {
                    n_loose += 1;
                    self.sandbox.wake(c);
                }
                continue;
            }
            if self.loose.insert(c) {
                n_loose += 1;
                self.world.set_look(c.0, c.1, Look::RUBBLE);
                self.settling.insert(c);
            }
        }
        // (Its slopes fail as a blast's do: see talus.rs.)
        if self.fresh_spots.len() < 64 {
            self.fresh_spots.push((self.time(), (ux * g, uy * g), w + 2.0 * (h + depth)));
        }
        (n_hollow, n_loose)
    }

    /// How deep a sapper buries a charge of `kt` (m), never past where it
    /// would throw a crater (nine tenths of CRATER_TO, by the gravity
    /// scaling the crater's kind is worked out by: by the cube root alone,
    /// a charge of 10 Gt went in 7.9 km down and only sank the ground over
    /// it; the cap bites from about 130 Mt).
    pub fn test_blast_depth(&self, kt: f64) -> f64 {
        let sp = &self.eco.units.sapper;
        let d = if sp.depth_m_per_cbrt_kt > 0.0 {
            sp.depth_m_per_cbrt_kt * kt.max(0.0).cbrt()
        } else {
            sp.radius_m_per_cbrt_kt * kt.max(0.0).cbrt() + sp.bury_m
        };
        d.min(0.9 * CRATER_TO * kt.max(1e-3).powf(0.294))
    }

    /// A test: a charge of `kt` going off `depth_m` under the ground at
    /// `over` (0: on the surface; less than 0: that high in the air over
    /// it), nuclear or `conventional` (the game's --test-blast with a depth,
    /// for trying blasts at any depth: sappers bury theirs at their cratering
    /// depth, the routine handles any).
    pub fn test_blast_at(&mut self, over: (f64, f64), kt: f64, depth_m: f64, conventional: bool) {
        self.test_blast_of(over, kt, depth_m, if conventional { Charge::Conventional } else { Charge::Nuclear });
    }

    /// The same for any kind of charge (the game's test-blast panel).
    /// Where a test charge over `over`, `depth_m` m down, goes off.
    fn test_blast_point(&self, over: (f64, f64), depth_m: f64) -> (f64, f64) {
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        (a.cos() * (g - depth_m), a.sin() * (g - depth_m))
    }

    /// A test charge that `test_blast_of` will set off in a few seconds,
    /// counting down, with the view on its way to `mpp` m a pixel: its
    /// crater and the ground it kicks up are worked out meanwhile (see
    /// `prime_blast`), so that it starts on time.
    pub fn prime_test_blast(&mut self, over: (f64, f64), kt: f64, depth_m: f64, charge: Charge, mpp: f64) {
        // (A fissure charge's heave is worked out when its dart is shot,
        // where it goes in: see `fissure_shoot`.)
        if charge == Charge::Fissure {
            return;
        }
        let at = self.test_blast_point(over, depth_m);
        // (Up to 2 m a pixel the view has its attention box, cell by cell.)
        let block = if mpp <= 2.0 { 1 } else { crate::sandbox::block_for_mpp(mpp) };
        self.prime_blast(at, kt, charge, depth_m, block);
    }

    pub fn test_blast_of(&mut self, over: (f64, f64), kt: f64, depth_m: f64, charge: Charge) {
        // (A fissure charge's dart goes in from the ground, at any depth
        // asked for.)
        if charge == Charge::Fissure {
            self.fissure_shoot(over, kt);
            return;
        }
        let at = self.test_blast_point(over, depth_m);
        let fissile = if charge.fissile() { self.fissile_per_charge() } else { 0.0 };
        // (Its depth as asked: there is no shaft to look past here, and
        // looked for again beside it, the ground either side of a spike or
        // over an overhang put a charge asked for on the surface hundreds of
        // metres down, buried with no fireball.)
        self.blast_start(at, kt, fissile, charge, &[], 0.0, Some(depth_m));
    }

    /// Whether a blast still going on (its crater, its thrown ground) is
    /// within `r` m of `p`.
    pub(super) fn blasts_near(&self, p: (f64, f64), r: f64) -> bool {
        self.blast_jobs.iter().any(|j| (j.at.0 - p.0).hypot(j.at.1 - p.1) < r)
    }

    /// The timelines of the blasts going off now (for tests and the screen).
    pub fn blast_timelines(&self) -> Vec<BlastTimeline> {
        self.blast_jobs.iter().map(|j| j.time).collect()
    }

    /// How fast a shock runs through the cell `c` (m/s), or None for open
    /// space or gas (it goes round).
    fn shock_mps_in(&self, c: (i64, i64)) -> Option<f64> {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM {
            return None;
        }
        if self.loose.contains(&c) {
            return Some(SHOCK_LOOSE_MPS);
        }
        let mat = self.world.planet.mats.get(m);
        match mat.state {
            State::Solid => Some((SHOCK_MPS_PER_HARDNESS * mat.hardness as f64 + 100.0).clamp(SHOCK_LOOSE_MPS, SHOCK_HARD_MPS)),
            State::Powder => Some(SHOCK_LOOSE_MPS),
            State::Liquid => Some(SHOCK_LIQUID_MPS),
            State::Gas => None,
        }
    }

    /// How fast a blast's shock at `at` runs up to the ground `depth` m over
    /// it (m/s): the time it takes over a dozen stretches of the way, each as
    /// fast as the ground in its middle, so a soft layer slows it as much as
    /// it is thick. Looked at `off` m either side of the straight line up,
    /// clear of the charge's own shaft. A burst on or over the ground: the
    /// ground under it, `under` m down. With nothing solid on the way,
    /// `fallback`.
    fn shock_up(&self, at: (f64, f64), up: (f64, f64), side: (f64, f64), depth: f64, off: f64, under: f64, fallback: f64) -> f64 {
        const N: usize = 12;
        let (from, dir, long) = if depth > 0.0 { (at, up, depth) } else { ((at.0 + up.0 * depth, at.1 + up.1 * depth), (-up.0, -up.1), under) };
        let (mut slow, mut n) = (0.0, 0);
        for i in 0..N {
            let h = long * (i as f64 + 0.5) / N as f64;
            let s = if i % 2 == 0 { off } else { -off };
            let p = (from.0 + dir.0 * h + side.0 * s, from.1 + dir.1 * h + side.1 * s);
            if let Some(v) = self.shock_mps_in(cell_of(p)) {
                slow += 1.0 / v;
                n += 1;
            }
        }
        if n == 0 {
            fallback
        } else {
            n as f64 / slow
        }
    }

    /// Whether the body has air for a blast's shock to run through.
    pub(super) fn has_air(&self) -> bool {
        let spec = &self.world.planet.spec;
        spec.oxygen > 0.0 || spec.atmosphere_m > 0.0
    }

    /// Whether whatever is round a sapper at `p` destroys it: magma, or
    /// ground hot from a blast, touching it.
    pub(super) fn sapper_destroyed(&self, p: (f64, f64)) -> bool {
        let c = cell_of(p);
        let m = self.world.material(c.0, c.1);
        // (Rock or rubble coming down on it doesn't: it is sealed in, which
        // a charge doesn't mind, and one buried while crawling drills on.
        // Magma flowing over it does.)
        if m != VACUUM && self.units.freeze_to.get(m as usize).copied().flatten().is_some() {
            return true;
        }
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (c.0 + d.0, c.1 + d.1);
            let m = self.world.material(n.0, n.1);
            if m == VACUUM {
                continue;
            }
            if self.units.freeze_to.get(m as usize).copied().flatten().is_some() {
                return true;
            }
            if self.sandbox.temps.get(&n).is_some_and(|&k| k >= SAPPER_COOK_K) {
                return true;
            }
        }
        false
    }

    /// Sappers within `r` of a blast at `at` are destroyed by it, and go
    /// off a moment later (the next second): one blast can set off a chain.
    pub(super) fn sappers_caught(&mut self, at: (f64, f64), r: f64) {
        let mut caught = Vec::new();
        for s in self.units.sappers.iter_mut() {
            if s.armed_s >= 0.0 && dist2(s.pos, at) < r * r {
                // Gone from the field; it goes off a moment later.
                s.armed_s = -1.0;
                self.units.destroyed += 1;
                caught.push((s.id, s.pos, s.fissile, s.kt));
            }
        }
        self.units.sappers.retain(|s| s.armed_s >= 0.0);
        for (id, pos, fissile, kt) in caught {
            let d = 0.12 + 0.1 * crate::noise::unit(hash(self.tick, id as i64, 0, 0xC4A1));
            let due = self.tick + self.ticks(d);
            self.chain.push((due, pos, fissile, kt));
        }
    }

    /// The blasts' moving parts, every tick: sappers caught in a blast going
    /// off, the shock fronts of blasts going off, the crater's ground thrown
    /// out, broken rock pouring out of a plume, and loose rubble and melt
    /// settling.
    /// The ground's heights (see `ground_heights`) round `at`, `reach` m
    /// either way along the ground, looked at again now, up as well as down,
    /// and told to the screen. (Only the minute's sweep, and only ever
    /// lower, the screen's sky over a blast's crater stood for a minute in
    /// the shape of the ground it threw out: Benjamin's review, 7 Dec.)
    #[inline(never)]
    pub(crate) fn heights_near(&mut self, at: (f64, f64), reach: f64) {
        let n = self.peaks.len();
        if n == 0 {
            return;
        }
        let tau = std::f64::consts::TAU;
        let r = (at.0 * at.0 + at.1 * at.1).sqrt().max(1.0);
        let a0 = at.1.atan2(at.0).rem_euclid(tau);
        let half = ((reach / r) / tau * n as f64).ceil() as i64 + 1;
        let k0 = (a0 / tau * n as f64).round() as i64;
        for k in k0 - half..=k0 + half {
            let k = k.rem_euclid(n as i64) as usize;
            let a = tau * k as f64 / n as f64;
            // (Looked for from the top, not from just over the height it
            // had: a heap thrown up since over open ground was looked past,
            // the open ground under it taken for the ground, and the sky's
            // haze drawn down to there, a dark line in the sky over it.)
            self.peaks[k] = self.ground_from(a, true, f64::INFINITY);
            self.fine_peaks[k] = f64::NAN;
        }
        self.peaks_version += 1;
    }

    /// Ground left hanging in the air round `at` (`reach` m either way along
    /// the ground): the top cell of each column, open under it, comes down.
    /// Loose, it is queued to settle; a plant is looked at for hanging; a
    /// lone cell of anything else, nothing round it, is loosened. (Single
    /// cells of a 10 Mt kinetic strike's rubble hung 100 m up over its heaps
    /// for good, specks in the sky: 7 Dec.)
    #[inline(never)]
    fn strays_near(&mut self, at: (f64, f64), reach: f64) {
        let r0 = at.0.hypot(at.1).max(1.0);
        let a0 = at.1.atan2(at.0);
        let n = reach.ceil() as i64;
        // (Leaves still as generated, looked up once each this pass: in
        // one, a cell more than plants can stand (flora::REACH) over the
        // generated ground is air, passed over without asking the generator.
        // Read cell by cell from 600 m up, a 10 Mt blast's twenty thousand
        // columns held the simulation 600-850 ms a step for half a minute
        // (performance sub-milestone, 10 Dec). The same cells found.)
        // (Each column's top found first, on the simulation's helper
        // threads: it only reads the world, and nothing below changes what a
        // cell is, only its look and which cells are loose, so the tops and
        // all that follows are as they were. One column after another, a
        // 10 Mt blast's seven thousand took half a second a pass; 10 Dec.)
        let lf = crate::totals::LEAF;
        let t_scan = clock();
        let tops: Vec<(i64, i64)> = {
            use rayon::prelude::*;
            let w = &self.world;
            (0..(2 * n + 1) as usize)
                .into_par_iter()
                .with_min_len(64)
                .map(|k| {
                    let i = k as i64 - n;
                    let a = a0 + i as f64 / r0;
                    let (ux, uy) = (a.cos(), a.sin());
                    // (From well over the ground: what was thrown highest.)
                    let surface = w.planet.surface_radius(ux, uy);
                    let mut t = (surface + 600.0).min(w.planet.max_radius + 1.0);
                    let cell = |t: f64| ((ux * t).floor() as i64, (uy * t).floor() as i64);
                    let sky = surface + crate::flora::REACH + 4.0;
                    let mut k = 0;
                    // (Each leaf looked at once as the walk enters it: with
                    // nothing stored, air over the generated sky (the far
                    // field only ever opens ground: World::leaf_unstored);
                    // stored as nothing but air, air anywhere (leaf_air);
                    // stored cell by cell, read straight from its cells
                    // (leaf_dense). Asking leaf_untouched, which counts the
                    // far field's reach as touched, every surface leaf of a
                    // body the swarm eats out of sight was read through the
                    // generator, 600 cells a column: 80-120 ms every two
                    // seconds at 10 Mt, now about 13; 11 Dec.)
                    let mut last: ((i64, i64), bool, bool) = ((i64::MIN, i64::MIN), false, false);
                    let mut dense: Option<(&[crate::materials::MatId], i64, i64)> = None;
                    while k < 4000 && t > 1.0 {
                        let c = cell(t);
                        let lk = (c.0.div_euclid(lf), c.1.div_euclid(lf));
                        if lk != last.0 {
                            last = (lk, w.leaf_unstored(lk.0 * lf, lk.1 * lf), w.leaf_air(lk.0 * lf, lk.1 * lf));
                            dense = w.leaf_dense(lk.0 * lf, lk.1 * lf);
                        }
                        if last.2 || (t > sky && last.1) {
                            t -= 1.0;
                            k += 1;
                            continue;
                        }
                        let m = match dense {
                            Some((cells, x0, y0)) => cells[((c.1 - y0) * lf + (c.0 - x0)) as usize],
                            None => w.material(c.0, c.1),
                        };
                        if m != VACUUM {
                            break;
                        }
                        t -= 1.0;
                        k += 1;
                    }
                    cell(t)
                })
                .collect()
        };
        let t_tops = clock();
        if crate::flag!("DFT_SCANT") {
            eprintln!("SCANT strays: tops {:.1} ms on {} threads", (t_tops - t_scan) * 1e3, rayon::current_num_threads());
        }
        for c in tops {
            let m = self.world.material(c.0, c.1);
            if m == VACUUM {
                continue;
            }
            let p = mid(c);
            let r = len(p).max(1.0);
            let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
            let down = (-step(p.0 / r), -step(p.1 / r));
            let open = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.holds(q);
            // (Loose on a slope steeper than it rests at, nothing round it
            // moving to wake it: looked at again. Left, a heap's flanks a
            // slump had left at 45 degrees stood so for good.)
            if !open((c.0 + down.0, c.1 + down.1)) {
                // (Broken rock not marked loose, set down whole somewhere
                // along the way: it is loose. Left whole, a cell of it
                // capped a heap's top as a point.)
                if !self.loose.contains(&c) && self.world.look(c.0, c.1) == Look::RUBBLE {
                    self.loose.insert(c);
                }
                if self.loose.contains(&c) && self.could_settle(c) {
                    self.settling.insert(c);
                }
                continue;
            }
            if self.loose.contains(&c) {
                self.settling.insert(c);
            } else if self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                if self.hang_queue.len() < 100_000 {
                    self.hang_queue.push(c);
                }
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| open((c.0 + d.0, c.1 + d.1))) {
                self.loose.insert(c);
                self.world.set_look(c.0, c.1, Look::RUBBLE);
                self.settling.insert(c);
            }
        }
        if crate::flag!("DFT_SCANT") {
            eprintln!("SCANT strays: decisions {:.1} ms", (clock() - t_tops) * 1e3);
        }
    }

    #[inline(never)]
    pub(super) fn blast_tick(&mut self) {
        // (How long a blast's ground is looked over: see `heights_near` and
        // `strays_near`.)
        const FRESH_S: f64 = 120.0;
        self.hang_queued();
        if !self.scars.is_empty() {
            let now = self.time();
            let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.scars).into_iter().partition(|s| s.0 <= now);
            self.scars = later;
            for (_, scar) in due {
                self.blast_scar(scar);
            }
        }
        // The ground's heights round blasts of the last minute, every couple
        // of seconds (see `heights_near`), every quarter second over a
        // blast's first few. (Every two from the first, the screen's sky
        // haze lay over the ground as it was before the blast for its first
        // two seconds, a pale ghost of the hill over the crater; seen as a
        // "tent" over buried and surface blasts alike, 8 Dec.)
        let early = self.fresh_spots.iter().any(|s| self.time() - s.0 < 6.0);
        if !self.fresh_spots.is_empty() && self.tick % self.ticks(if early { 0.25 } else { 2.0 }) == 0 {
            let now = self.time();
            self.fresh_spots.retain(|s| now - s.0 < FRESH_S);
            for (_, at, reach) in self.fresh_spots.clone() {
                let t0 = clock();
                self.heights_near(at, reach);
                let t1 = clock();
                self.strays_near(at, reach);
                if crate::flag!("DFT_SCANT") {
                    eprintln!("SCANT heights {:.1} strays {:.1} ms reach {:.0}", (t1 - t0) * 1e3, (clock() - t1) * 1e3, reach);
                }
            }
        }
        if !self.chain.is_empty() {
            let tick = self.tick;
            let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.chain).into_iter().partition(|c| c.0 <= tick);
            self.chain = later;
            for (_, at, fissile, kt) in now {
                self.sapper_blast(at, kt, fissile);
            }
        }
        let bt0 = clock();
        self.settle_log = [0; 6];
        self.fissures_advance();
        let bt1 = clock();
        self.primes_advance();
        let bt2 = clock();
        self.blasts_advance();
        let bt3 = clock();
        // (DFT_BLAST_LOG: how a blast's aftermath stands, every 5 s.)
        if blast_log() && !self.blast_jobs.is_empty() && self.tick % self.ticks(5.0) == 0 {
            let (now, was) = (self.sandbox.stats.cells_stepped, self.sand_logged);
            self.sand_logged = now;
            eprintln!("blast log: at {:.0} s: sand stepped {} cells in 5 s, {} hot; {} settling, {} loose; {} clumps in the air", self.time(), now.saturating_sub(was), self.sandbox.temps.len(), self.settling.len(), self.loose.len(), self.bodies.drops());
        }
        self.eject_due(self.tick);
        while let Some(&(due, from, m, vel)) = self.plume_out.front() {
            if due > self.tick {
                break;
            }
            self.plume_out.pop_front();
            if let Some(t) = self.bodies.throw(&mut self.world, from, m, vel) {
                self.loose.insert(t);
                self.world.set_look(t.0, t.1, Look::RUBBLE);
                self.settling.insert(t);
                self.scrap_landed(t);
            }
        }
        let bt4 = clock();
        // (Over-steep loose rubble near fresh blasts slumping in bulk: see
        // talus.rs.)
        self.talus();
        if !self.settling.is_empty() {
            let q0 = clock();
            self.settle();
            let dt = clock() - q0;
            self.settle_prof[0] += dt;
            self.settle_prof[1] = self.settle_prof[1].max(dt);
        }
        if self.pour.showing() {
            self.pour.step_shown(self.eco.tick_s);
        }
        // (Also while cells just landed are still drawn where they landed:
        // they count down in its step. Left, they were drawn there on and
        // on once nothing else was pouring.)
        if !self.pour.is_empty() || self.pour.has_ghosts() {
            let q0 = clock();
            // (Out of sight it comes down at once.)
            // (On screen at any zoom it pours: see `sandbox::Shown`.)
            let (att, sh) = (self.sandbox.attention_now(), self.sandbox.shown_now());
            let t = self.pour.land_unseen(&mut self.world, &|c| !crate::sandbox::in_attention(att, c) && !crate::sandbox::in_shown(sh, c));
            self.poured_landed(t.landed);
            self.pour_left(t.left);
            let q1 = clock();
            let t = self.pour.step(&mut self.world, self.eco.tick_s);
            let q2 = clock();
            // (Rock that caved in lies as cracked rubble: see cave.rs.)
            for &c in &t.caved {
                self.fractured.insert(c);
                self.world.set_look(c.0, c.1, Look::RUBBLE);
            }
            self.poured_landed(t.landed);
            let q3 = clock();
            self.pour_left(t.left);
            self.settle_prof[4] += q2 - q1;
            self.settle_prof[5] += q3 - q2;
            self.settle_prof[6] += clock() - q3;
            for c in t.tops {
                if self.loose.contains(&c) {
                    self.settling.insert(c);
                }
            }
            self.settle_prof[3] += clock() - q0;
        }
        if blast_log() && clock() - bt0 > 0.08 {
            let bt5 = clock();
            let l = self.settle_log;
            eprintln!("blast log: slow blast tick {:.0} ms: fissures {:.0}, primes {:.0}, blasts {:.0}, thrown {:.0}, settle+pour {:.0} (settling {}, pouring {}; looked at {}, {} falls of {} cells, {} slumps of {}, {} single moves)", (bt5 - bt0) * 1e3, (bt1 - bt0) * 1e3, (bt2 - bt1) * 1e3, (bt3 - bt2) * 1e3, (bt4 - bt3) * 1e3, (bt5 - bt4) * 1e3, self.settling.len(), self.pour.len(), l[5], l[0], l[1], l[2], l[3], l[4]);
        }
    }

    /// Grains of pouring ground set back into the grid: loose rubble, as
    /// thrown rock that lands, told to the swarm and the sand.
    pub(super) fn poured_landed(&mut self, landed: Vec<((i64, i64), MatId, bool)>) {
        if landed.is_empty() {
            return;
        }
        if let Some(log) = self.landed_log.as_mut() {
            log.extend(landed.iter().map(|e| e.0));
        }
        let mut changes = Vec::with_capacity(landed.len());
        // (Not queued to settle: a grain is set down only once it has
        // nowhere to slide; queued, every one was looked at again, and many
        // lifted again for a slope a neighbour still settling left open.
        // What opens round it later wakes it as for any loose cell.)
        for (c, m, loose) in landed {
            // (What was loose rubble lies as loose rubble again; sand, soil
            // and liquid go back to the sand.)
            if loose {
                self.loose.insert(c);
                self.world.set_look(c.0, c.1, Look::RUBBLE);
                // (One with open space over it, on top, settles on: a few
                // set down side by side at once could stand as a pillar.)
                let p = mid(c);
                let r = len(p).max(1.0);
                let st = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
                let up = (st(p.0 / r), st(p.1 / r));
                // (Nor one left over a gap the pour's own way down, rounded
                // to the grid, missed: see `fall_ways`.)
                if self.world.material(c.0 + up.0, c.1 + up.1) == VACUUM || self.could_settle(c) {
                    self.settling.insert(c);
                }
            } else {
                self.sandbox.wake(c);
            }
            self.sandbox.wake_poured(&self.world, c);
            changes.push(crate::sandbox::Change { cell: c, from: VACUUM, to: m });
        }
        self.apply_sandbox(changes);
    }

    /// A column of loose cells (bottom first, each over the last; `dn` the
    /// way down) lifted out of the grid to fall as one (see pour.rs).
    /// Returns how many.
    pub(super) fn pour_lift_run(&mut self, cells: &[(i64, i64)], dn: (i64, i64)) -> usize {
        let q0 = clock();
        let n = self.pour_lift_run_(cells, dn, None);
        self.settle_prof[7] += clock() - q0;
        n
    }

    /// `pour_lift_run` for rock caving into a void: it falls, and lands
    /// swollen by `pores` open cells, as cracked rubble (see cave.rs).
    pub(super) fn pour_cave_run(&mut self, cells: &[(i64, i64)], dn: (i64, i64), pores: u32, stop: i64) -> usize {
        let q0 = clock();
        let n = self.pour_lift_run_(cells, dn, Some((pores, stop)));
        self.settle_prof[7] += clock() - q0;
        n
    }

    fn pour_lift_run_(&mut self, cells: &[(i64, i64)], dn: (i64, i64), cave: Option<(u32, i64)>) -> usize {
        let mut lifted = Vec::with_capacity(cells.len());
        let loose: Vec<bool> = cells.iter().map(|c| self.loose.contains(c)).collect();
        // (Lifted out of the world all at once: see `World::lift_run`.)
        let mats = self.world.lift_run(cells);
        let n = mats.len();
        for (k, (&c, m)) in cells.iter().zip(mats).enumerate() {
            // (Its top is open at once, as a column moving in the grid
            // empties its top first: what stood on it, plants on rubble,
            // comes down with it; the rest opens once it has landed.)
            if k + 1 == n {
                self.cell_lifted(c);
            } else {
                self.pour_lifted(c);
            }
            lifted.push((c, m, loose[k]));
        }
        match cave {
            Some((p, stop)) => self.pour.add_run_jam(&lifted, dn, p, true, stop),
            None => self.pour.add_run(&lifted, dn),
        }
        lifted.len()
    }

    /// Loose cells lifted out of the grid to pour (see pour.rs), each set
    /// moving at `v`. Returns how many.
    pub(super) fn pour_lift(&mut self, cells: &[(i64, i64)], v: (f64, f64)) -> usize {
        let mut n = 0;
        for &c in cells {
            let loose = self.loose.contains(&c);
            let Some(m) = self.world.lift_cell(c.0, c.1) else { continue };
            if let Some(u) = self.units.dope.remove(&c) {
                // (Its ore goes back into the books as mined-out ore isn't:
                // kept with the cell it was in, it would be lost; for now
                // it stays at the cell it was lifted from.)
                self.units.dope.insert(c, u);
            }
            self.cell_lifted(c);
            self.pour.add(c, m, loose, v);
            n += 1;
        }
        n
    }

    /// The ground blasts throw that is due by tick `upto` (the crater's,
    /// the ground round it kicked up, the plants an air blast blows down):
    /// all of it lifted first, then thrown (thrown one by one, a piece could
    /// fly into a neighbour due the same tick but not yet lifted, and fall
    /// back in). A clump's cells are lifted together and fly as one piece.
    /// (`finish_blasts` throws all that is still waiting at once: left
    /// queued, it was thrown in the game that went on after a save, but
    /// never in one loaded from it.)
    fn eject_due(&mut self, upto: u64) {
        let mut flying = Vec::new();
        let mut whole = Vec::new();
        while let Some(e) = self.eject.pop_due(upto) {
            if e.whole {
                whole.push(e);
                continue;
            }
            let mut mats = Vec::with_capacity(e.cells.len());
            if e.cells.len() > 16 {
                // A big clump (a crater worked out in blocks): all its cells
                // lifted and marked open first, then only those at its edge
                // opened in full (waking what is round them, the rock beside
                // them checked for breaking free, the dig face round them):
                // a cell with all four neighbours lifted with it has nothing
                // round it to tell, and needs only its own heat and dig face
                // cleared.
                let mut lifted = Vec::with_capacity(e.cells.len());
                for &c in &e.cells {
                    let Some(m) = self.world.lift_cell(c.0, c.1) else { continue };
                    self.cell_mined(c);
                    self.progress.remove(&c);
                    self.reserved.remove(&c);
                    self.open.insert(c);
                    lifted.push(c);
                    mats.push(m);
                }
                let set: CellSet = lifted.iter().copied().collect();
                for &c in &lifted {
                    if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| set.contains(&(c.0 + d.0, c.1 + d.1))) {
                        self.sandbox.temps.remove(&c);
                        self.remove_face(c);
                    } else {
                        self.open_cell(c);
                    }
                }
            } else {
                for &c in &e.cells {
                    let Some(m) = self.world.lift_cell(c.0, c.1) else { continue };
                    // (Off the cracked cells too: left there, the hole was
                    // taken for cracked rock once something filled it.)
                    self.cell_mined(c);
                    self.progress.remove(&c);
                    self.reserved.remove(&c);
                    self.open_cell(c);
                    mats.push(m);
                }
            }
            if mats.is_empty() {
                continue;
            }
            let (from, vel, how) = self.eject_flight(&e);
            flying.push((from, mats, vel, how));
        }
        // Held pieces of hard rock, thrown out whole as rock bodies once the
        // rest of the ground due with them is out of their way (rising with
        // the dome from where they lie while it rises). (Out of sight, or
        // with too many bodies in the air already, its cells fly each as it
        // would have with the rest of the crater, one by one; so does any of
        // its cells that is no longer solid rock.)
        for e in whole {
            let mut gone = if e.key != 0 {
                self.bodies.throw_chunk(&mut self.world, &e.cells, e.dome, 0.0, Some((e.key, e.vel, e.lead)))
            } else {
                self.bodies.throw_chunk(&mut self.world, &e.cells, e.vel, e.lead, None)
            };
            let taken: CellSet = gone.iter().copied().collect();
            for q in &e.each {
                let c = q.cells[0];
                if taken.contains(&c) {
                    continue;
                }
                if let Some(m) = self.world.lift_cell(c.0, c.1) {
                    let (from, vel, how) = self.eject_flight(q);
                    flying.push((from, vec![m], vel, how));
                    gone.push(c);
                }
            }
            for c in gone {
                self.loose.remove(&c);
                self.fractured.remove(&c);
                self.progress.remove(&c);
                self.reserved.remove(&c);
                self.open_cell(c);
            }
        }
        let mut landed = Vec::new();
        for (from, mats, vel, how) in flying {
            self.bodies.throw_flight(&mut self.world, from, &mats, vel, how, &mut landed);
        }
        self.thrown_landed(landed);
    }

    /// Rock thrown by a blast set down in the ground (out of sight, or with
    /// no room in the air): it lies there loose, as rubble.
    pub(super) fn thrown_landed(&mut self, landed: Vec<((i64, i64), MatId)>) {
        if let Some(log) = self.landed_log.as_mut() {
            log.extend(landed.iter().map(|e| e.0));
        }
        for (t, _) in landed {
            self.loose.insert(t);
            self.world.set_look(t.0, t.1, Look::RUBBLE);
            // (Only what could roll on: see `could_settle`.)
            if self.could_settle(t) {
                self.settling.insert(t);
            }
            self.scrap_landed(t);
        }
    }

    /// Where a piece of ground a blast throws starts, how fast, and how it
    /// flies (see `Ejecta`): kicked up from where it lies; rising with the
    /// dome from as far up as the dome has got since it began to rise (the
    /// deeper ground goes a little after the top, and keeps its place in
    /// it); or thrown straight out (`eject_start`).
    fn eject_flight(&self, e: &Ejecta) -> ((f64, f64), (f64, f64), crate::bodies::Flight) {
        use crate::bodies::Flight;
        if e.hop > 0.0 {
            // Going late, from as far along its way as it would have got (at
            // most SPALL_CATCH_S along), falling back at its own pull; where
            // that place isn't open, from where it lies.
            let t = (self.tick.saturating_sub(e.due) as f64 * self.eco.tick_s).min(SPALL_CATCH_S);
            if t > 0.0 {
                let u = unit_of(e.at);
                let vel = (e.vel.0 - u.0 * e.hop * t, e.vel.1 - u.1 * e.hop * t);
                let p = (e.at.0 + (e.vel.0 + vel.0) * 0.5 * t, e.at.1 + (e.vel.1 + vel.1) * 0.5 * t);
                let c = cell_of(p);
                if self.world.in_bounds(c.0, c.1) && self.world.material(c.0, c.1) == VACUUM {
                    return (p, vel, Flight::hop(e.hop));
                }
            }
            return (e.at, e.vel, Flight::hop(e.hop));
        }
        if e.key != 0 {
            let dt = (self.time() - e.rise_t).max(0.0);
            let p = (e.at.0 + e.dome.0 * dt, e.at.1 + e.dome.1 * dt);
            let c = cell_of(p);
            let p = if self.world.in_bounds(c.0, c.1) && self.world.material(c.0, c.1) == VACUUM { p } else { e.at };
            return (p, e.dome, Flight::dome(e.key, e.vel));
        }
        let (from, vel) = self.eject_start(e.from, e.vel, e.lead);
        (from, vel, Flight::default())
    }

    /// Where and how fast a piece of a crater's ground thrown from `from` at
    /// `vel` starts, `lead` s along its way. It starts as far along as it
    /// would have got had it left with the top of its column (the deeper,
    /// the further), so a column goes up as a stream, not as a sheet over
    /// the hole: slow ground all thrown from the column's mouth a tick or so
    /// apart hung there in one layer (27 Nov). Where that place isn't open,
    /// it goes from the mouth.
    fn eject_start(&self, from: (f64, f64), vel: (f64, f64), lead: f64) -> ((f64, f64), (f64, f64)) {
        if lead <= 0.0 {
            return (from, vel);
        }
        let a = crate::bodies::pull(&self.world.planet, from.0, from.1);
        let t = lead;
        let p = (from.0 + vel.0 * t + 0.5 * a.0 * t * t, from.1 + vel.1 * t + 0.5 * a.1 * t * t);
        let c = cell_of(p);
        if self.world.in_bounds(c.0, c.1) && self.world.material(c.0, c.1) == VACUUM {
            (p, (vel.0 + a.0 * t, vel.1 + a.1 * t))
        } else {
            (from, vel)
        }
    }

    /// Loose rubble settles, as in the proving ground: down, or down a
    /// slope (both cells beside it open); melt runs sideways too, into the
    /// cracks. Bottom first. Cells that can't move stop being looked at
    /// until something beside them opens. At most SETTLE_LOOK cells are
    /// looked at a tick and SETTLE_PER_TICK moved; the rest wait their turn.
    pub(super) fn settle(&mut self) {
        // Nearest the centre first (the proving ground goes bottom up).
        let cells = self.settling.take_nearest(SETTLE_LOOK);
        self.settle_log[5] += cells.len() as u64;
        // (Ground going down slopes in bulk pours as grains; a little rubble
        // here and there, thrown back down, moves a cell at a time: as
        // grains, a light sprinkle on a gentle slope slid off further than
        // it lay.)
        let bulk = cells.len() >= POUR_BULK;
        let mut moves = 0usize;
        // Where cells moved to this tick as part of a falling column (they
        // have had their move).
        let mut moved = crate::swarm::CellBits::default();
        for c in cells {
            if moves >= SETTLE_PER_TICK {
                self.settling.insert(c);
                continue;
            }
            if moved.contains(&c) {
                continue;
            }
            let m = self.world.material(c.0, c.1);
            if m == VACUUM || !self.loose.contains(&c) {
                continue;
            }
            let look = self.world.look(c.0, c.1);
            if look == Look::GLASS {
                continue;
            }
            // Out of sight it waits, and settles once the view comes over it
            // (on screen at any zoom it settles: see `sandbox::Shown`).
            if !self.sandbox.shows(c) {
                self.settle_wait.add(c);
                continue;
            }
            // In ground a fissure charge is still to slump, it waits for the
            // slump (settling on its own first, straight down into the
            // fissures under it, each column by the room under it alone,
            // it tore the ground's beds into spikes; 29 Nov).
            if self.fissure_holds(c) {
                self.fissure_held.insert(c);
                continue;
            }
            let melt = look == Look::MELT;
            let p = mid(c);
            let r = len(p).max(1.0);
            let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
            let mut down = (-step(p.0 / r), -step(p.1 / r));
            // (Nor the gaps in caved rock: see `Pour::pores`.)
            let open = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.holds(q) && !self.pour.pores.contains(&q);
            // Blocked the one way down rounded to the grid, but open another
            // way nearly as far down: it falls that way (see `fall_ways`).
            if !open((c.0 + down.0, c.1 + down.1)) {
                // (A corner way only past an open side: not squeezed
                // between two corners.)
                if let Some(d) = fall_ways(p, down).into_iter().find(|d| open((c.0 + d.0, c.1 + d.1)) && (d.0 == 0 || d.1 == 0 || open((c.0 + d.0, c.1)) || open((c.0, c.1 + d.1)))) {
                    down = d;
                }
            }
            let side = (-down.1, down.0);
            let h = hash(self.tick, c.0, c.1, 0x5E77);
            let s = if h & 1 == 0 { 1 } else { -1 };
            let below = (c.0 + down.0, c.1 + down.1);
            let mut to = None;
            // (Ground pouring through under it: looked at again next tick,
            // once it has moved on. Dropped, rubble over a column falling
            // past was never woken again.)
            if !melt && self.pour.holds(below) && self.world.material(below.0, below.1) == VACUUM {
                self.settling.insert(c);
                continue;
            }
            if open(below) && !melt {
                // How far it falls this time: no further than the columns
                // round it (see `shared_fall`), so they come down together;
                // the rest of its gap the next time it is looked at. (Kept
                // open as broken rock's pores, the rock over them hung over
                // a kinetic strike's crater as spires: 7 Dec.)
                let own = self.void_below(below, down, FALL_LOOK_MAX);
                // (Broken rock only: a blast's, or caved; not other loose
                // ground, as round a magma vent.)
                let stop = if rubbly(look) { self.shared_fall(c, down, own) } else { own };
                if stop < own {
                    // (Looked at again next tick.)
                    self.settling.insert(c);
                }
                let open = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.holds(q) && !self.pour.pores.contains(&q);
                // Straight down through open space it falls up to
                // RUBBLE_FALL cells a tick, as the sandbox's sand does
                // (one a tick, rubble poured into a crater or a blown-open
                // fissure at a walking pace), and the loose column resting
                // on it falls with it, in one go (see `fall_column`).
                let mut d = 1;
                let mut n = below;
                while d < RUBBLE_FALL {
                    let f = (n.0 + down.0, n.1 + down.1);
                    if !self.world.in_bounds(f.0, f.1) || !open(f) {
                        break;
                    }
                    n = f;
                    d += 1;
                }
                // Zoomed out (ground on screen in blocks: see
                // sandbox::Shown), the column falls all the way at once in
                // the grid, only its ends told, and is shown falling there
                // under the pour's pull (`Pour::show_fall`): lifted out and
                // set down cell by cell, each one waking what is round it,
                // the rubble of a 10 Gt crater seen from far out was some
                // 25 s of a five-minute blast's work (1 Dec).
                if self.sandbox.detail(c) > 1 {
                    let k = self.fall_column_shown(c, down, stop, &mut moved);
                    moves += k;
                    self.settle_log[0] += 1;
                    self.settle_log[1] += k as u64;
                    continue;
                }
                // It pours: the column lifted out to fall as one (see
                // pour.rs), all of it at once.
                // (Held back by the columns round it, see `shared_fall`: it
                // moves down in the grid by as much as it may, a few cells
                // a tick, shown sliding, and is looked at again. Poured as
                // runs falling a set way short, a collapse's last runs
                // never came to rest.)
                if stop < own {
                    moves += self.fall_column(c, down, stop.min(d), &mut moved);
                    continue;
                }
                if POUR_ON && self.pour.room(RUN_POUR) {
                    let run = self.loose_column(c, down, &moved);
                    moves += self.pour_lift_run(&run, down);
                    continue;
                }
                moves += self.fall_column(c, down, d.min(stop), &mut moved);
                continue;
            } else if open(below) {
                let mut n = below;
                for _ in 1..RUBBLE_FALL {
                    let f = (n.0 + down.0, n.1 + down.1);
                    if !self.world.in_bounds(f.0, f.1) || !open(f) {
                        break;
                    }
                    n = f;
                }
                to = Some(n);
            } else {
                for k in [s, -s] {
                    let sd = (c.0 + side.0 * k, c.1 + side.1 * k);
                    let dg = (below.0 + side.0 * k, below.1 + side.1 * k);
                    if open(sd) && open(dg) {
                        to = Some(dg);
                        break;
                    }
                }
                // Broken rock rests at about 35 degrees, not the 45 that a
                // step down a diagonal makes: at the top of a step two
                // across, now and then it goes two over and one down. (At
                // 45 the heaps a big blast's dome fell back in stood as a
                // row of spikes 20 m tall: Benjamin, 7 Dec.)
                // (Rubble baked near a nuclear charge's heart too: at 45
                // degrees, a 10 Mt blast's stood round ground zero in
                // spires 60 to 160 m tall; accuracy critic, 11 Dec.)
                if to.is_none() && !melt && (rubbly(look) || look == Look::BAKED) && repose_far(c) {
                    for k in [s, -s] {
                        let sd = (c.0 + side.0 * k, c.1 + side.1 * k);
                        let sd2 = (c.0 + side.0 * 2 * k, c.1 + side.1 * 2 * k);
                        let dg2 = (below.0 + side.0 * 2 * k, below.1 + side.1 * 2 * k);
                        let up = (c.0 - down.0, c.1 - down.1);
                        // (Not by a liquid: rock slid off into a magma
                        // vent at that angle and set it going again.)
                        let wet = || (-3..=3).any(|i| (-3..=3).any(|j| {
                            let m = self.world.material(dg2.0 + i, dg2.1 + j);
                            m != VACUUM && self.world.planet.mats.get(m).state == State::Liquid
                        }));
                        if open(up) && open(sd) && open(sd2) && open(dg2) && !wet() {
                            to = Some(dg2);
                            break;
                        }
                    }
                }
                if to.is_none() && melt {
                    let sd = (c.0 + side.0 * s, c.1 + side.1 * s);
                    if open(sd) && crate::noise::unit(hash(h, 1, 0, 0)) < 0.6 {
                        to = Some(sd);
                    }
                }
            }
            // (Kept from its way down only by grains pouring past, it looks
            // again next tick: dropped, nothing woke it once they had gone
            // (grains moving aren't changes to the ground), and a steep face
            // with grains sliding down it slept behind them for good, a
            // kinetic rod's crater's heap 200 m tall at 80 degrees for
            // minutes; 8 Dec.)
            if to.is_none() && [below, (c.0 + side.0, c.1 + side.1), (c.0 - side.0, c.1 - side.1), (below.0 + side.0, below.1 + side.1), (below.0 - side.0, below.1 - side.1)].iter().any(|&q| self.pour.holds(q)) {
                // (On a tall face, with only grains in its way, it goes too,
                // poured out over the drop: the face runs down as one, as a
                // steep heap fails, not a cell at a time as gaps open in the
                // grains already going down it.)
                let air = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.pores.contains(&q);
                let tall = |k: i64| {
                    let mut q = (below.0 + side.0 * k, below.1 + side.1 * k);
                    let mut d = 0;
                    while d < SLIDE_TALL && air(q) {
                        d += 1;
                        q = (q.0 + down.0, q.1 + down.1);
                    }
                    d >= SLIDE_TALL
                };
                let way = [1i64, -1].into_iter().find(|&k| air((c.0 + side.0 * k, c.1 + side.1 * k)) && tall(k));
                if let (Some(k), true, false) = (way, rubbly(look), melt) {
                    if POUR_ON && self.pour.room(1) {
                        let v = (side.0 as f64 * k as f64 * POUR_SLIDE_V, side.1 as f64 * k as f64 * POUR_SLIDE_V);
                        moves += self.pour_lift(&[c], v);
                        continue;
                    }
                }
                self.settling.insert(c);
            }
            let Some(mut n) = to else { continue };
            // (The cell that moves: `c`, or the top of its column, see the
            // slide below.)
            let mut src = c;
            // Zoomed out, a slope slumps in blocks: the column resting here
            // sheds the top half of what it stands over the drop beside it,
            // all at once, shown falling (`slump_shown`). (A cell a tick
            // down a diagonal, a 1 Gt crater's fallen-back heaps stood as
            // spires for minutes; 1 Dec.)
            let k = (n.0 - below.0, n.1 - below.1);
            let detail = self.sandbox.detail(c);
            let far = k == (2 * side.0, 2 * side.1) || k == (-2 * side.0, -2 * side.1);
            if !melt && (k == side || k == (-side.0, -side.1) || far) && detail > 1 {
                let dir = if far { (k.0 / 2, k.1 / 2) } else { k };
                // The whole face open beside it slumps, not only its top
                // cell: from the lowest loose cell under it that the drop
                // beside still opens onto. (From the top cell alone, a cell
                // a column at a time, a 10 Mt kinetic strike's heaps stood
                // 400 m tall at 60 degrees for minutes; 7 Dec.)
                let b = {
                    let face = |q: (i64, i64)| {
                        let s1 = (q.0 + dir.0, q.1 + dir.1);
                        if far {
                            let s2 = (s1.0 + dir.0, s1.1 + dir.1);
                            open(s1) && open(s2) && open((s2.0 + down.0, s2.1 + down.1))
                        } else {
                            open(s1) && open((s1.0 + down.0, s1.1 + down.1))
                        }
                    };
                    let mut b = c;
                    for _ in 0..4096 {
                        let nb = (b.0 + down.0, b.1 + down.1);
                        let lk = self.world.look(nb.0, nb.1);
                        if moved.contains(&nb) || !self.loose.contains(&nb) || lk == Look::GLASS || lk == Look::MELT || !face(nb) {
                            break;
                        }
                        b = nb;
                    }
                    b
                };
                // A loose cell on top of a heap's slope (no tall face under
                // it) runs down the slope as far as it is steeper than
                // broken rock rests (`settle`'s ways down, diagonal or two
                // over and one down, taken over and over), and lands there
                // in one go. (Slumped a column over at a time, a few cells
                // a time, a 10 Mt kinetic strike's heaps took minutes to
                // come down from 60 degrees; 7 Dec.)
                // (A cell in the face, loose ground over it: the top of its
                // column runs down. Only the top cells moving, a slope's
                // face a few cells a column, the rest of it stood.)
                let low = (b.0 - c.0).abs().max((b.1 - c.1).abs());
                let tc = {
                    let mut q = c;
                    for _ in 0..4096 {
                        let u = (q.0 - down.0, q.1 - down.1);
                        let lk = self.world.look(u.0, u.1);
                        if moved.contains(&u) || !self.loose.contains(&u) || self.world.material(u.0, u.1) == VACUUM || !rubbly(lk) {
                            break;
                        }
                        q = u;
                    }
                    q
                };
                let tc_up = (tc.0 - down.0, tc.1 - down.1);
                if rubbly(look) && low < 3 && open(tc_up) {
                    let at = |j: i64, l: i64| (tc.0 + dir.0 * j - down.0 * l, tc.1 + dir.1 * j - down.1 * l);
                    // The level of the first ground at or under level `l` in
                    // column `j` (levels count up from `tc`'s); None, `l`
                    // itself is ground.
                    let top = |j: i64, l: i64| -> Option<i64> {
                        if !open(at(j, l)) {
                            return None;
                        }
                        let mut t = l;
                        for _ in 0..4096 {
                            t -= 1;
                            if !open(at(j, t)) {
                                return Some(t);
                            }
                        }
                        None
                    };
                    // (Over the next few columns, not only the next one or
                    // two: a block slump leaves a slope in steps, a few
                    // columns flat and a drop, and a cell going a column or
                    // two at a time stopped on the first step.)
                    let (mut j, mut t) = (0i64, -1i64);
                    for _ in 0..1024 {
                        let mut next = None;
                        for d in 1..=SLIDE_LOOK {
                            let Some(td) = top(j + d, t + 1) else { break };
                            if 2 * (t - td) >= d {
                                next = Some((j + d, td));
                                break;
                            }
                        }
                        let Some((jj, tt)) = next else { break };
                        j = jj;
                        t = tt;
                    }
                    if j >= 2 {
                        n = at(j, t + 1);
                        src = tc;
                    }
                }
                // (A screen block over at once where the screen's blocks are
                // SLUMP_WIDE_FROM cells or more, else a column over; two over,
                // for broken rock's gentler rest, see REPOSE_FAR.)
                let slid = src != c;
                // (Not broken rock, which slides, above: slumped a block
                // over at a time, its slopes were left in teeth a block
                // apart, that the cells sliding down them stopped in.)
                let mut done = if detail >= SLUMP_WIDE_FROM && !far && !slid && !rubbly(look) { self.slump_shown(b, down, dir, detail, &mut moved) } else { 0 };
                if done == 0 && !slid {
                    done = self.slump_shown(b, down, dir, if far { 2 } else { 1 }, &mut moved);
                }
                if done > 0 {
                    self.settle_log[2] += 1;
                    self.settle_log[3] += done as u64;
                    moves += done;
                    continue;
                }
            }
            // Rubble going down a slope in sight pours too, set moving
            // down it (what lay on it follows as it opens up).
            // (Ground two cells deep or more over it: a thin skin of rubble
            // thrown back down moves a cell at a time, and stays near
            // where it fell.)
            let thick = {
                let u1 = (c.0 - down.0, c.1 - down.1);
                let u2 = (u1.0 - down.0, u1.1 - down.1);
                self.loose.contains(&u1) && self.loose.contains(&u2)
            };
            if POUR_ON && bulk && thick && !melt && self.pour.room(1) && self.sandbox.detail(c) <= 1 {
                let way = (n.0 - c.0, n.1 - c.1);
                let l = ((way.0 * way.0 + way.1 * way.1) as f64).sqrt().max(1.0);
                moves += self.pour_lift(&[c], (way.0 as f64 / l * POUR_SLIDE_V, way.1 as f64 / l * POUR_SLIDE_V));
                continue;
            }
            let (c, m) = (src, self.world.material(src.0, src.1));
            if !self.world.swap_cells(c, n) {
                continue;
            }
            self.settle_log[4] += 1;
            moves += 1;
            self.settle_prof[2] += 1.0;
            // The rubble moves on and leaves an empty cell, not a cracked
            // one. (Where it lands it is cut as loose, so it needs no
            // cracked mark there either.)
            self.loose.remove(&c);
            self.fractured.remove(&c);
            self.loose.insert(n);
            if let Some(u) = self.units.dope.remove(&c) {
                self.units.dope.insert(n, u);
            }
            self.progress.remove(&c);
            self.reserved.remove(&c);
            // (Only the filled cells round them: an empty cell has nothing
            // to do, and whatever fills it later wakes it then.)
            self.sandbox.wake_around_filled(&self.world, c);
            self.sandbox.wake_around_filled(&self.world, n);
            self.apply_sandbox(vec![crate::sandbox::Change { cell: c, from: m, to: VACUUM }, crate::sandbox::Change { cell: n, from: VACUUM, to: m }]);
            self.settling.insert(n);
            // Melt that flowed takes its cooling with it (the queue's entry
            // for where it was finds no melt there; before this, melt that
            // had run never cooled and glowed on: Benjamin, 26 Nov). It cools
            // a couple of seconds on, or with the last melt queued if later,
            // keeping the queue in order.
            if melt {
                let due = (self.tick + self.ticks(2.0)).max(self.melt.back().map_or(0, |b| b.0));
                self.melt.push_back((due, n));
            }
            // What rested on it may follow.
            self.unsettle_around(c);
        }
    }

    /// The loose column standing on rubble cell `c` (c and the loose rubble
    /// straight over it, not melt or glass) falls `d` cells `down` into the
    /// open space under `c`, every cell of it alike: the cells shift down one
    /// by one, but only its ends change what is open and what is filled, so
    /// only they are told to the swarm, the sand and the loose and settling
    /// sets. (Cell by cell, each with all of that, a 700,000-cell collapse
    /// moved 200,000 cells a second and took minutes; 29 Nov.) Returns how
    /// many cells moved.
    /// The loose column standing on rubble cell `c`, bottom first: c and
    /// the loose rubble straight over it (not melt or glass, nor cells that
    /// moved this tick), up to RUN_POUR cells.
    fn loose_column(&mut self, c: (i64, i64), down: (i64, i64), moved: &crate::swarm::CellBits) -> Vec<(i64, i64)> {
        let up = (-down.0, -down.1);
        let mut run = vec![c];
        let mut q = (c.0 + up.0, c.1 + up.1);
        // (Soil, sand and liquid in it come too: left to the sand, a cell
        // a tick, they held everything over them up, and the ground over
        // a collapse drained down through them streak by streak.)
        while run.len() < RUN_POUR && !moved.contains(&q) {
            let m = self.world.material(q.0, q.1);
            if m == VACUUM {
                break;
            }
            if self.loose.contains(&q) {
                let look = self.world.look(q.0, q.1);
                if look == Look::GLASS || look == Look::MELT {
                    break;
                }
            } else if !matches!(self.world.planet.mats.get(m).state, State::Powder | State::Liquid) && !self.tear_up_buried(q, up) {
                break;
            }
            run.push(q);
            q = (q.0 + up.0, q.1 + up.1);
        }
        run
    }

    /// Loose ground at `c` over a drop beside it (`side`, open there and
    /// below), at a coarse level of detail: of the column from `c` up, the
    /// top cells move across onto the foot of the drop, as many as half the
    /// height between the column's top and the drop's floor (so the two end
    /// level, or the slope halves), all together, shown falling there. Mass
    /// moves cell by cell; a slope settles in a few ticks rather than a cell
    /// at a time. The drop looked at is `w` columns over (a screen block,
    /// zoomed far out: see SLUMP_WIDE_FROM), the cells going over the
    /// columns between only where those are open. Returns how many cells
    /// moved.
    fn slump_shown(&mut self, c: (i64, i64), down: (i64, i64), side: (i64, i64), w: i64, moved: &mut crate::swarm::CellBits) -> usize {
        let up = (-down.0, -down.1);
        let mut run = vec![c];
        let mut q = (c.0 + up.0, c.1 + up.1);
        while run.len() < 4096 && (self.loose.contains(&q) || self.tear_up_buried(q, up)) && !moved.contains(&q) {
            let look = self.world.look(q.0, q.1);
            if self.world.material(q.0, q.1) == VACUUM || look == Look::GLASS || look == Look::MELT {
                break;
            }
            run.push(q);
            q = (q.0 + up.0, q.1 + up.1);
        }
        // How far the drop beside goes down (open cells from beside `c`, `w`
        // columns over).
        let sd = (c.0 + side.0 * w, c.1 + side.1 * w);
        let mut f = 0i64;
        let mut b = sd;
        while f < 4096 && self.world.in_bounds(b.0, b.1) && self.world.material(b.0, b.1) == VACUUM && !self.pour.holds(b) && !self.pour.pores.contains(&b) {
            f += 1;
            b = (b.0 + down.0, b.1 + down.1);
        }
        let len = run.len() as i64;
        if f < 2 {
            return 0;
        }
        let q = ((len - 1 + f) / 2).clamp(1, len);
        // (Over a block, the columns in between are open where the lowest
        // and the highest of the top q cells go over: nothing goes through
        // ground.)
        for i in 1..w {
            for k in [len - q, len - 1] {
                let b = (c.0 + side.0 * i + up.0 * k, c.1 + side.1 * i + up.1 * k);
                if self.world.material(b.0, b.1) != VACUUM || self.pour.holds(b) || self.pour.pores.contains(&b) {
                    return 0;
                }
            }
        }
        // Each of the top q cells goes over and down by the same: from
        // level (len - q + i) over `c` to (1 - f + i).
        let m = len - q + f - 1;
        let off = (side.0 * w + down.0 * m, side.1 * w + down.1 * m);
        let mut cells = Vec::with_capacity(q as usize);
        for &p in &run[(len - q) as usize..] {
            if self.shift_run(&[p], off, 1, Some(moved)) == 0 {
                break;
            }
            let t = (p.0 + off.0, p.1 + off.1);
            cells.push((t, self.world.material(t.0, t.1)));
        }
        let n = cells.len();
        if n > 0 {
            self.pour.show_fall(cells, down, m as f64);
        }
        n
    }

    /// `fall_column` all the way down to what is under the open space at
    /// once (up to 4 km), shown falling there on screen. Returns how many
    /// cells moved.
    /// How many open cells there are from `from` on down (`down`), at most
    /// `most` (open: nothing there, falling through, or kept as a gap in
    /// broken rock).
    fn void_below(&self, from: (i64, i64), down: (i64, i64), most: usize) -> usize {
        let mut n = 0;
        let mut q = from;
        while n < most && self.world.in_bounds(q.0, q.1) && self.world.material(q.0, q.1) == VACUUM && !self.pour.holds(q) && !self.pour.pores.contains(&q) {
            n += 1;
            q = (q.0 + down.0, q.1 + down.1);
        }
        n
    }

    /// How far loose ground at `c` falls this time into the `own` open cells
    /// under it (the rest later, see `settle`):
    /// the middling of the gaps under it and under the FALL_SHARE_W columns
    /// either side at its level (or a cell lower), at least one cell and at
    /// most its own. Broken rock is wedged against its neighbours, so a
    /// column falls with them, not on its own; where its gap is taller than
    /// theirs it falls the rest once they have come down too.
    /// (Each one-metre column falling by its own gap, the rock over a big
    /// sapper's charge settled into vertical strips, its beds stepped up and
    /// down a few metres every few metres: "shouldn't stuff settle from the
    /// bottom up instead of in vertical strips?", Benjamin, 7 Dec. The
    /// fissure charge's caving had the same cure: see cave.rs.)
    fn shared_fall(&self, c: (i64, i64), down: (i64, i64), own: usize) -> usize {
        if own <= 1 {
            return own;
        }
        // (Its gap kept only deep enough down: see `keep_gap`. Nearer the
        // top, falling short it would only fall again, a cell at a time.)
        let g = (c.0 + down.0 * own as i64, c.1 + down.1 * own as i64);
        let (fx, fy) = (g.0 as f64 + 0.5, g.1 as f64 + 0.5);
        let l = fx.hypot(fy).max(1.0);
        if self.world.planet.surface_radius(fx / l, fy / l) - l <= crate::pour::PORE_DEEP_M {
            return own;
        }
        let side = (-down.1, down.0);
        let below = (c.0 + down.0, c.1 + down.1);
        // (Only a narrow gap, closed in by broken rock: over a wide one, a
        // crater or a cave or the room round a charge, nothing wedges it,
        // and it falls. Held up over a crater's open side, the broken rock
        // of a kinetic strike's crater wall hung over it as spires.)
        let open_at = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.holds(q);
        let mut across = 1;
        for s in [1, -1] {
            let mut k = 1;
            while k <= 2 * FALL_SHARE_W && open_at((below.0 + side.0 * k * s, below.1 + side.1 * k * s)) {
                k += 1;
                across += 1;
            }
        }
        if across > 2 * FALL_SHARE_W {
            return own;
        }
        let mut gaps = Vec::with_capacity(2 * FALL_SHARE_W as usize + 1);
        gaps.push(own);
        for k in 1..=FALL_SHARE_W {
            for s in [1, -1] {
                // (Not beside whole rock: wedged against it, or alone in a
                // crack, it just falls. Loose ground, or open where the
                // ground beside has fallen already, it falls with.)
                let n = (c.0 + side.0 * k * s, c.1 + side.1 * k * s);
                let fallen = || {
                    // (Open under loose ground a few cells up: not a shaft
                    // or a crack open to the sky.)
                    let up = (-down.0, -down.1);
                    (1..=4).map(|u| (n.0 + up.0 * u, n.1 + up.1 * u)).find(|q| self.world.material(q.0, q.1) != VACUUM).is_some_and(|q| self.loose.contains(&q))
                };
                if !self.loose.contains(&n) && !(self.world.material(n.0, n.1) == VACUUM && fallen()) {
                    continue;
                }
                let q = (below.0 + side.0 * k * s, below.1 + side.1 * k * s);
                let mut h = self.void_below(q, down, own);
                if h == 0 {
                    h = self.void_below((q.0 + down.0, q.1 + down.1), down, own);
                }
                gaps.push(h);
            }
        }
        if gaps.len() < 5 {
            return own;
        }
        gaps.sort_unstable();
        // (At least a third of its own: jammed much shorter, the steps it
        // left had grains sliding off them for a minute after.)
        gaps[gaps.len() / 2].max(own / 3).clamp(1, own)
    }

    fn fall_column_shown(&mut self, c: (i64, i64), down: (i64, i64), most: usize, moved: &mut crate::swarm::CellBits) -> usize {
        let mut d = 1usize;
        let mut n = (c.0 + down.0, c.1 + down.1);
        while d < 4096.min(most.max(1)) {
            let f = (n.0 + down.0, n.1 + down.1);
            if !self.world.in_bounds(f.0, f.1) || self.world.material(f.0, f.1) != VACUUM || self.pour.holds(f) || self.pour.pores.contains(&f) {
                break;
            }
            n = f;
            d += 1;
        }
        let up = (-down.0, -down.1);
        let mut run = vec![c];
        let mut q = (c.0 + up.0, c.1 + up.1);
        while run.len() < 4096 && (self.loose.contains(&q) || self.tear_up_buried(q, up)) && !moved.contains(&q) {
            let look = self.world.look(q.0, q.1);
            if self.world.material(q.0, q.1) == VACUUM || look == Look::GLASS || look == Look::MELT {
                break;
            }
            run.push(q);
            q = (q.0 + up.0, q.1 + up.1);
        }
        let k = self.shift_run(&run, down, d, Some(moved));
        if k > 0 {
            let dd = d as i64;
            let cells: Vec<((i64, i64), MatId)> = run[..k].iter().map(|p| {
                let t = (p.0 + down.0 * dd, p.1 + down.1 * dd);
                (t, self.world.material(t.0, t.1))
            }).collect();
            self.pour.show_fall(cells, down, d as f64);
        }
        k
    }

    fn fall_column(&mut self, c: (i64, i64), down: (i64, i64), d: usize, moved: &mut crate::swarm::CellBits) -> usize {
        const RUN_MAX: usize = 4096;
        let up = (-down.0, -down.1);
        // The column, bottom first.
        let mut run = vec![c];
        let mut q = (c.0 + up.0, c.1 + up.1);
        while run.len() < RUN_MAX && (self.loose.contains(&q) || self.tear_up_buried(q, up)) && !moved.contains(&q) {
            let look = self.world.look(q.0, q.1);
            if self.world.material(q.0, q.1) == VACUUM || look == Look::GLASS || look == Look::MELT {
                break;
            }
            run.push(q);
            q = (q.0 + up.0, q.1 + up.1);
        }
        self.shift_run(&run, down, d, Some(moved))
    }

    /// The cells of `run` (in order, the first nearest the open space it
    /// moves into: a column bottom first, or a row) each moved `d` cells
    /// `down` (any of the eight ways), into the open space there and the
    /// cells the ones before it left: matter moves, the run's ends change
    /// (filled `d` cells past its first, emptied its last `d`), and only
    /// they are told to the swarm, the sand and the loose and settling sets.
    /// Every cell of it loose. Returns how many cells moved.
    pub(super) fn shift_run(&mut self, run: &[(i64, i64)], down: (i64, i64), d: usize, mut moved: Option<&mut crate::swarm::CellBits>) -> usize {
        if run.is_empty() || d == 0 {
            return 0;
        }
        let d = d as i64;
        let look0 = self.world.look(run[0].0, run[0].1);
        let one_look = run.iter().all(|p| self.world.look(p.0, p.1) == look0);
        let to = |p: (i64, i64)| (p.0 + down.0 * d, p.1 + down.1 * d);
        // Bottom first, each into the open cell under it (the gap, then the
        // cells the ones under it just left). All one look, the looks stay
        // put and only the ends' change, below (each cell's look went with
        // it, two looks read and two set a cell: a fifth of a collapse's
        // time; 29 Nov).
        // (Sand, soil or liquid in it, which isn't marked loose: each
        // cell's mark goes with it, below, not only the ends'.)
        let marks: Option<Vec<bool>> = if run.iter().all(|p| self.loose.contains(p)) { None } else { Some(run.iter().map(|p| self.loose.contains(p)).collect()) };
        let n = self.world.shift_cells(run, (down.0 * d, down.1 * d), !one_look);
        for &p in &run[..n] {
            let t = to(p);
            if let Some(m) = moved.as_mut() {
                m.insert(t);
            }
            if let Some(u) = self.units.dope.remove(&p) {
                self.units.dope.insert(t, u);
            }
            self.progress.remove(&p);
            self.reserved.remove(&p);
            self.fractured.remove(&p);
        }
        if n == 0 {
            return 0;
        }
        let run = &run[..n];
        // The ends: the cells newly filled are the column's new bottom
        // (fall) cells, those emptied its old top ones; a column shorter
        // than its fall is emptied and filled whole. In between, cells stay
        // filled with loose rubble, and keep their loose marks.
        let k = (d as usize).min(n);
        let filled: Vec<(i64, i64)> = (0..k).map(|i| to(run[i])).collect();
        let emptied: Vec<(i64, i64)> = (0..k).map(|i| run[n - 1 - i]).collect();
        if one_look {
            for &e in &emptied {
                self.world.set_look(e.0, e.1, 0);
            }
            for &f in &filled {
                self.world.set_look(f.0, f.1, look0);
            }
        }
        let mut changes = Vec::with_capacity(2 * k);
        if let Some(marks) = &marks {
            for i in 0..n {
                if marks[i] {
                    self.loose.remove(&run[i]);
                }
            }
            for i in 0..n {
                if marks[i] {
                    self.loose.insert(to(run[i]));
                }
            }
        }
        let mut fell = None;
        for &e in &emptied {
            if marks.is_none() {
                self.loose.remove(&e);
            }
            let b = (e.0 >> 6, e.1 >> 6);
            if fell != Some(b) {
                self.bodies.ground_fell(e);
                fell = Some(b);
            }
            // (Only what round it can act: plain rock at its normal heat
            // has nothing to do. Woken all round, the rubble settling under
            // a 10 Gt dome as it rose had the sand stepping four million
            // cells every 5 s: 2 Dec.)
            self.sandbox.wake_poured(&self.world, e);
            // (What was there: what is now d cells down.)
            let was = to(e);
            changes.push(crate::sandbox::Change { cell: e, from: self.world.material(was.0, was.1), to: VACUUM });
        }
        for &f in &filled {
            if marks.is_none() {
                self.loose.insert(f);
            }
            self.sandbox.wake_poured(&self.world, f);
            changes.push(crate::sandbox::Change { cell: f, from: VACUUM, to: self.world.material(f.0, f.1) });
        }
        // The middle's cells on the swarm's dig face (a side open) now hold
        // what was over them.
        for &p in &run[..n - k] {
            if self.frontier.contains_key(&p) {
                let m = self.world.material(p.0, p.1);
                changes.push(crate::sandbox::Change { cell: p, from: m, to: m });
            }
        }
        self.apply_sandbox(changes);
        self.settle_prof[2] += n as f64;
        // The new bottom goes on falling next tick; what rested on the top
        // may follow.
        self.settling.insert(to(run[0]));
        for &e in &emptied {
            self.unsettle_around(e);
        }
        n
    }

    /// Loose cells round an opened cell `c` may be free to move again.
    /// Whether loose rubble at `c` could settle as things stand: open space
    /// (not ground pouring through it) under it, or beside it and under
    /// that, as `settle` looks. Rubble the shock loosens deep in the ground
    /// can't, and is only queued to settle once something round it opens
    /// (`unsettle_around`): queued all the same, a 10 Gt blast's tens of
    /// millions of loosened cells were each looked at once for nothing (2
    /// Dec).
    /// The ground straight up from `at` (60 m under it to 300 m over it),
    /// along five lines 3 m apart: where it changes, each stretch's
    /// material/look and L if loose; then how settling stands at the
    /// middle line's top (`settle_report`). For tracking down what the
    /// screen shows (the game's DFT_COLUMN, and replays: tests/replay.rs).
    pub fn column_report(&self, at: (f64, f64)) -> String {
        let r0 = at.0.hypot(at.1);
        let (ux, uy) = (at.0 / r0, at.1 / r0);
        let mut line = String::new();
        for dx in [-6.0, -3.0, 0.0, 3.0, 6.0] {
            line += &format!("
  {dx:+} m across:");
            let mut last = String::new();
            for k in -60..=300 {
                let d = k as f64;
                let c = ((ux * (r0 + d) - uy * dx).floor() as i64, (uy * (r0 + d) + ux * dx).floor() as i64);
                let m = self.world.material(c.0, c.1);
                let tag = if m == VACUUM { "air".to_string() } else { format!("{}/{}{}", self.world.planet.mats.get(m).name, self.world.look(c.0, c.1), if self.loose.contains(&c) { "L" } else { "" }) };
                if tag != last {
                    line += &format!(" {k}:{tag}");
                    last = tag;
                }
            }
        }
        let mut k = 300.0;
        while k > -60.0 && self.world.material((ux * (r0 + k)).floor() as i64, (uy * (r0 + k)).floor() as i64) == VACUUM {
            k -= 1.0;
        }
        let c = ((ux * (r0 + k)).floor() as i64, (uy * (r0 + k)).floor() as i64);
        line += &format!("
  top at {k} m: {}", self.settle_report(c));
        line
    }

    /// For tracking down ground that won't settle: whether the cell at `c`
    /// is loose, could settle, is queued to, is shown, is held for a
    /// fissure's slump; and how many cells are queued to settle.
    pub fn settle_report(&self, c: (i64, i64)) -> String {
        // Round it, a row at a time from above: '#' ground, 'p' a pore
        // kept open (`Pour::pores`), 'h' pouring ground, '.' open.
        let mut round = String::new();
        for j in (-2..=2).rev() {
            round.push(' ');
            for i in -2..=2 {
                let q = (c.0 + i, c.1 + j);
                round.push(if self.world.material(q.0, q.1) != VACUUM { '#' } else if self.pour.pores.contains(&q) { 'p' } else if self.pour.holds(q) { 'h' } else { '.' });
            }
        }
        format!("loose {} could {} queued {} shown {} held {} detail {}; {} queued in all; round it (rows down, +x across):{round}", self.loose.contains(&c), self.could_settle(c), self.settling.contains(&c), self.sandbox.shows(c), self.fissure_holds(c), self.sandbox.detail(c), self.settling.len())
    }

    pub fn could_settle(&self, c: (i64, i64)) -> bool {
        let p = mid(c);
        let r = len(p).max(1.0);
        let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
        let down = (-step(p.0 / r), -step(p.1 / r));
        let side = (-down.1, down.0);
        // (Ground pouring through counts as open: it moves on, and `settle`
        // looks again then.)
        let open = |q: (i64, i64)| self.world.material(q.0, q.1) == VACUUM && !self.pour.pores.contains(&q);
        let below = (c.0 + down.0, c.1 + down.1);
        if open(below) {
            return true;
        }
        // (Nor only the one way down rounded to the grid: see `fall_ways`.)
        if fall_ways(p, down).iter().any(|d| open((c.0 + d.0, c.1 + d.1)) && (d.0 == 0 || d.1 == 0 || open((c.0 + d.0, c.1)) || open((c.0, c.1 + d.1)))) {
            return true;
        }
        if [1, -1].iter().any(|&k| open((c.0 + side.0 * k, c.1 + side.1 * k)) && open((below.0 + side.0 * k, below.1 + side.1 * k))) {
            return true;
        }
        // (Two over and one down, broken rock now and then: see `settle`.)
        let up = (c.0 - down.0, c.1 - down.1);
        repose_far(c)
            && rubbly(self.world.look(c.0, c.1))
            && open(up)
            && [1, -1].iter().any(|&k| open((c.0 + side.0 * k, c.1 + side.1 * k)) && open((c.0 + side.0 * 2 * k, c.1 + side.1 * 2 * k)) && open((below.0 + side.0 * 2 * k, below.1 + side.1 * 2 * k)))
    }

    pub(super) fn unsettle_around(&mut self, c: (i64, i64)) {
        if self.loose.is_empty() {
            return;
        }
        for d in [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let q = (c.0 + d.0, c.1 + d.1);
            if self.loose.contains(&q) {
                self.settling.insert(q);
            }
        }
        // A plant over it that loose ground rests on is torn up and comes
        // down with it (see `tear_up_buried`): left, it hung in the air
        // and held the ground over it up.
        let p = mid(c);
        let r = len(p).max(1.0);
        let st = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
        let up = (st(p.0 / r), st(p.1 / r));
        let q = (c.0 + up.0, c.1 + up.1);
        if !self.loose.contains(&q) && self.tear_up_buried(q, up) {
            self.settling.insert(q);
        }
        // A plant standing on it: looked at for hanging (see
        // `hang_queued`). (Only while a blast's own look was going on, the
        // ground that settled from under trees afterwards left them
        // standing in the air for good; Benjamin's review, 7 Dec.)
        let m = self.world.material(q.0, q.1);
        if m != VACUUM && self.units.is_flora.get(m as usize).copied().unwrap_or(false) && self.hang_queue.len() < 100_000 {
            self.hang_queue.push(q);
        }
    }

    /// Plants whose ground settled away from under them (see
    /// `unsettle_around`), looked at for hanging, a few thousand a tick;
    /// what falls is looked round in turn.
    pub(super) fn hang_queued(&mut self) {
        if self.hang_queue.is_empty() {
            return;
        }
        let mut cells = std::mem::take(&mut self.hang_queue);
        cells.sort_unstable();
        cells.dedup();
        let mut held = CellSet::default();
        let mut more = Vec::new();
        let mut work = 0u64;
        for (i, c) in cells.iter().enumerate() {
            if work > 400_000 {
                self.hang_queue.extend_from_slice(&cells[i..]);
                break;
            }
            let (w, fell) = self.hang_round(*c, &mut held);
            work += w;
            more.extend(fell);
        }
        if more.len() + self.hang_queue.len() < 100_000 {
            self.hang_queue.extend(more);
        }
    }

    /// A plant (stem, root, a cave plant's organ) at `q` with loose ground
    /// resting on it, `up` the way up: it and the plant cells over it up to
    /// that ground are torn up, loose, to come down with the ground. (Blasts
    /// and collapses loosen the rock round plants but not the plants: deep
    /// in a 2 km collapse a cave plant's stem was left hanging in the air,
    /// a pillar of loose ground hundreds of metres tall standing on it,
    /// dripping down for minutes; 30 Nov.) Plants standing on the ground,
    /// with nothing loose over them, aren't. True if torn up.
    pub(super) fn tear_up_buried(&mut self, q: (i64, i64), up: (i64, i64)) -> bool {
        let flora = |s: &Self, c: (i64, i64)| {
            let m = s.world.material(c.0, c.1);
            m != VACUUM && s.units.is_flora.get(m as usize).copied().unwrap_or(false) && !s.loose.contains(&c)
        };
        if !flora(self, q) {
            return false;
        }
        let mut cells = vec![q];
        let mut p = (q.0 + up.0, q.1 + up.1);
        while cells.len() < 32 && flora(self, p) {
            cells.push(p);
            p = (p.0 + up.0, p.1 + up.1);
        }
        if !self.loose.contains(&p) || matches!(self.world.look(p.0, p.1), Look::GLASS | Look::MELT) {
            return false;
        }
        for c in cells {
            self.loose.insert(c);
        }
        true
    }

    /// A sapper goes off at `at`, as the sapper proving ground
    /// (mockups/sapper-proving-ground.html) has it, as a shock front running
    /// out from the charge over the next ticks (see `BlastJob`):
    /// - rays out from the charge, each spending its energy on what it passes
    ///   through (little in open passages and rubble, far more in hard rock);
    ///   everything a ray gets through is broken; where one gives out in
    ///   rock, now and then a crack runs on, further in harder rock;
    /// - hard rock away from the heart does not always go to rubble: some of
    ///   it holds together in big pieces, split off along seams (cracked);
    /// - the heart of it melts; of the rest, what the blast still had plenty
    ///   of energy for is thrown clear (softer rock harder), the rest left
    ///   loose where it was, as rubble;
    /// Some of the plant overlay blasts will read built ahead of them, on
    /// all cores, on a helper thread (see `prepare_flora`).
    fn prepare_flora(&mut self) {
        if self.world.planet.flora.is_none() {
            self.flora_todo.clear();
            return;
        }
        // (On a helper thread, off the step: it only fills the plants'
        // cache, which the screen fills too from its own thread, so it
        // changes nothing in the world and nothing waits for it; a cell
        // asked for before it is done is worked out as it is asked, as
        // before. Done in the step in batches of 16 with the clock looked at
        // between, a batch's first chunks took 38 ms against its 20 ms and a
        // 50 kt sapper's countdown held a step 90 ms; code review, 14 Dec.
        // One fill at a time.)
        static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if self.flora_todo.is_empty() || BUSY.swap(true, std::sync::atomic::Ordering::AcqRel) {
            return;
        }
        let keys: Vec<(i64, i64)> = std::mem::take(&mut self.flora_todo).into_iter().collect();
        let p = self.world.planet.clone();
        rayon::spawn(move || {
            if let Some(f) = p.flora.as_ref() {
                for some in keys.chunks(PREP_BATCH) {
                    f.prepare(&p, some);
                }
            }
            BUSY.store(false, std::sync::atomic::Ordering::Release);
        });
    }

    /// - the loosened column up to the surface, the crater thrown out over
    ///   it once the front reaches the ground, and the shock's cracks round it;
    /// - a plume: if there is an open way from the blast up to the surface
    ///   (cracks, caves, its drill hole, through the rubble), most blasts
    ///   drive a share of the rubble up it and out of the top;
    /// - sappers caught in it go off too.
    /// Rubble, melt and thrown rock are loose: cutters pick them up quickly.
    /// `fissile`: kilograms of uranium in its charge (0: conventional);
    /// what didn't react is partly left in the rubble.
    pub fn sapper_blast(&mut self, at: (f64, f64), yield_kt: f64, fissile: f64) {
        self.blast_in_hole(at, yield_kt, fissile, &[], 0.0);
    }

    /// A blast going off in a unit's own hole (a tunneler's bore: a line of
    /// points, and how far either side of it the bore reaches), whose open
    /// space carries the shock as the rock round it would (see
    /// `ShockField`).
    pub(super) fn blast_in_hole(&mut self, at: (f64, f64), yield_kt: f64, fissile: f64, bore: &[(f64, f64)], half: f64) {
        let q0 = clock();
        self.blast_start(at, yield_kt, fissile, Charge::of_fissile(fissile), bore, half, None);
        self.prof2[7] += clock() - q0;
    }

    /// A test: a charge of `kt` going off at `at` with no loosened column,
    /// in a bore along `bore` reaching `half` m either side of it, as a
    /// tunneler's end.
    pub fn test_bore_blast(&mut self, at: (f64, f64), kt: f64, bore: &[(f64, f64)], half: f64) {
        let fissile = self.fissile_per_charge();
        self.unit_blast(at, kt, fissile, bore, half);
    }

}

/// Ground about to be worked in bulk, made cell by cell ahead on all cores
/// (`World::prepare_leaves`; physics rule 5): its leaves within a reach of
/// a point, nearest it first, each with how near the point it comes, and
/// how many are made so far (see `Sim::ground_prep`). The world is the
/// same, only built sooner.
pub(super) struct GroundPrep {
    list: Vec<(f64, (i64, i64))>,
    done: usize,
    /// Time spent making it (s; DFT_BLAST_LOG).
    pub(super) secs: f64,
}

impl GroundPrep {
    /// The leaves within `reach` of `at` (one cell of each).
    pub(super) fn disc(world: &crate::world::World, at: (f64, f64), reach: f64) -> GroundPrep {
        Self::within(world, at, reach, |_, _| true)
    }

    /// The leaves within `reach` of `at` whose middle `keep` keeps (given
    /// it and how near `at` the leaf comes).
    pub(super) fn within(world: &crate::world::World, at: (f64, f64), reach: f64, keep: impl Fn((f64, f64), f64) -> bool) -> GroundPrep {
        use crate::totals::LEAF;
        let (l0, l1) = (world.leaf_of((at.0 - reach).floor() as i64, (at.1 - reach).floor() as i64), world.leaf_of((at.0 + reach).ceil() as i64, (at.1 + reach).ceil() as i64));
        let mut list = Vec::new();
        for ly in l0.1..=l1.1 {
            for lx in l0.0..=l1.0 {
                let (x, y) = world.leaf_corner(lx, ly);
                let nx = at.0.clamp(x as f64, (x + LEAF) as f64);
                let ny = at.1.clamp(y as f64, (y + LEAF) as f64);
                let d = (nx - at.0).hypot(ny - at.1);
                let half = LEAF as f64 / 2.0;
                if d <= reach && keep((x as f64 + half, y as f64 + half), d) {
                    list.push((d, (x, y)));
                }
            }
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // (The nearest PREP_LEAVES_MAX at most: past that, as generated.)
        list.truncate(PREP_LEAVES_MAX);
        GroundPrep { list, done: 0, secs: 0.0 }
    }

    /// How far out from its point its ground is all made (m).
    pub(super) fn made_to(&self) -> f64 {
        self.list.get(self.done).map_or(f64::INFINITY, |e| e.0)
    }

    /// How many of how many leaves are made.
    pub(super) fn count(&self) -> (usize, usize) {
        (self.done, self.list.len())
    }
}

/// Leaves of ground made a tick ahead of work in bulk in the simulation
/// alone (the game goes by time: see `Sim::ground_prep`).
pub(super) const PREP_LEAVES: usize = 48;
/// The most leaves made ahead for one charge (each 8 kB once made, kept:
/// a 10 Gt blast's ground is about 42,000 leaves, 100 Gt's twice that,
/// 1 Tt's over a million). Past them the ground is read as generated, and
/// the work waits for none.
const PREP_LEAVES_MAX: usize = 48_000;

/// A charge counting down, its crater worked out ahead (see
/// `Sim::prime_blast`): the cell it is in, its yield and kind, its blast's
/// seed, its crater and the ground round it kicked up, the world's watch on the ground under it, and the tick
/// it was planned from.
pub(crate) struct Primed {
    c0: (i64, i64),
    kt: f64,
    charge: Charge,
    blast: u64,
    plan: Option<Crater>,
    spall: Option<Spall>,
    field: Option<ShockField>,
    /// The ground its shock will break, loosen and crack, made ahead.
    ground: GroundPrep,
    watch: u64,
    since: u64,
}

impl Primed {
    /// Whether its crater and kicked-up ground are all worked out.
    fn ready(&self) -> bool {
        self.plan.as_ref().is_none_or(|cr| cr.stage == CraterStage::Ready) && self.spall.as_ref().is_none_or(|sp| !matches!(sp.stage, SpallStage::Scan | SpallStage::Pieces)) && self.field.as_ref().is_none_or(|f| f.ready())
    }
}

/// The work a tick on charges counting down, between them (see
/// `Sim::prime_blast`): more than a blast going off gets, as nothing else
/// of theirs is going on yet (at BLAST_BUDGET a 1 Gt crater was not ready
/// by the end of a 5 s countdown).
const PRIME_BUDGET: u64 = 5 * BLAST_BUDGET;
/// How long a charge planned ahead is kept waiting to go off (game s: a
/// countdown is in real seconds, and at 30 times speed 5 s of it is 150 of
/// the game's).
const PRIMED_FOR_S: f64 = 1200.0;
/// The share of a crater planned ahead that may change under it by the time
/// it goes off before it is planned again.
const PRIMED_CHANGED: f64 = 0.05;

/// How far out a blast's shock field reaches (m): as far as any crack can
/// (the far zone past the farthest a ray can go, or beside the column), for
/// a blast radius `r`, a loosened column `lt` blast radii across at its top
/// and `height` m tall.
fn field_reach_of(r: f64, lt: f64, height: f64) -> f64 {
    let reach = (r * 2.4).min(1500.0) as i64;
    (reach as f64 + r * (CRACK_REACH + CRACK_FAR)).max((height + 2.0).hypot(r * lt + r)) + 2.0
}

/// How a charge goes off (see `Sim::blast_setup`): its blast radius, whether
/// it loosens a column up to the ground (and how far over it, `lt` blast
/// radii across at its top), the ground over it (its distance from the
/// centre, and its height over the charge), its depth and the rock's
/// hardness round it, how fast its shock goes, its timeline, and the top of
/// its loosened column and how tall that is (the charge itself and 0, with
/// no column).
struct BlastSetup {
    r: f64,
    column: bool,
    lt: f64,
    ground: f64,
    ground_h: f64,
    depth: f64,
    h: f64,
    shock: f64,
    time: BlastTimeline,
    top: (f64, f64),
    height: f64,
}

impl Sim {
    /// The crater a charge throws (none for one too deep, or a blast in the
    /// open too high for its fireball to reach the ground), as set up for
    /// `crater_work` (see `crater_plan`, `crater_plan_at`).
    #[allow(clippy::too_many_arguments)]
    fn crater_for(&self, at: (f64, f64), yield_kt: f64, ground: f64, r: f64, column: bool, height: f64, time: &BlastTimeline, blast: u64) -> Option<Crater> {
        let mut cr = if time.open() {
            (time.bowl_d >= 1.0).then(|| self.crater_plan_at(at.1.atan2(at.0), ground, time.bowl_m, time.bowl_d, yield_kt, blast))
        } else {
            (column && time.kind == CraterKind::Crater).then(|| self.crater_plan(at, r, yield_kt, height, time.nuclear, blast))
        }?;
        // A kinetic strike's crater reaches further downrange than up (more
        // the shallower it came in: KINETIC_REACH), and throws that way.
        if time.lean != 0.0 {
            let k = time.lean.abs();
            let (down, up) = (1.0 + KINETIC_REACH[0] * k * k, 1.0 - KINETIC_REACH[1] * k * k);
            if time.lean > 0.0 {
                cr.wr *= down;
                cr.wl *= up;
            } else {
                cr.wl *= down;
                cr.wr *= up;
            }
            cr.lean = time.lean;
        }
        // And along its channel (Benjamin, 3 Dec: "the geometry of the
        // crater and bowl doesn't match the angle of penetration"): from
        // over where it went in to past where it went off, its middle half
        // way, deeper at the end it went off at (KINETIC_TILT_DEPTH).
        // (Not a bowl turned over: the blast where it stops is a point, its
        // shock about even all round; but the ground it vents through has
        // been crushed along the channel, so it gives way there first, a
        // trough down along the line of attack from where it went in to
        // where it went off, deepest there: `Crater::trough`.)
        // (Only where the channel runs some way along the ground: straight
        // down, a run of a rounding error laid a trough's full depth all
        // down one side.)
        if time.run_m.abs() >= 1.0 {
            let half = 0.5 * time.run_m.abs();
            cr.a0 -= 0.5 * time.run_m / cr.g0;
            cr.wl += half;
            cr.wr += half;
            // In its own frame: from where it went in to where it went off.
            cr.trough = Some((-0.5 * time.run_m, 0.5 * time.run_m, KINETIC_TROUGH * cr.dmax));
        }
        Some(cr)
    }

    /// The ground round a blast that its shock kicks up (see `Spall`), as
    /// set up for `spall_work` (none if it kicks up nothing): `hole` is its
    /// crater's reach either side, whose ground goes as the dome.
    #[allow(clippy::too_many_arguments)]
    fn spall_for(&self, at: (f64, f64), ground_h: f64, time: &BlastTimeline, hole: Option<(f64, f64)>, seen: bool, fissure: bool) -> Option<Spall> {
        (time.spall_m > 0.0).then(|| {
        let g0 = len(at) + ground_h;
        Spall {
            a0: at.1.atan2(at.0),
            g0,
            depth: time.depth_m,
            v0: time.spall_v0,
            reach: time.spall_m,
            shock: time.shock_mps,
            hole,
            seen,
            x: -time.spall_m,
            near: g0,
            looked: CellSet::default(),
            take: Vec::new(),
            plants: Vec::new(),
            root: Vec::new(),
            wood: Vec::new(),
            air: None,
            pieces: Vec::new(),
            i: 0,
            open: Default::default(),
            side: 1.0,
            first: 0.0,
            stage: SpallStage::Scan,
            heave: if fissure { time.spall_m } else { 0.0 },
        }
        })
    }

    /// A charge that will go off at `at` in a few seconds (a test blast
    /// counting down; Benjamin, 1 Dec: we always know when a blast is about
    /// to go off, so work ahead): its crater is worked out now, a budget's
    /// worth a tick (`primes_advance`), on the ground as it is, so it is
    /// ready to rise the moment the charge goes off, rather than seconds
    /// after (a 1 Gt crater takes some 2.6 s to work out). `block` is the
    /// screen's block over it when it goes (see `Sandbox::detail`: the view
    /// may still be on its way there). The patch of ground it throws is
    /// watched meanwhile; changed much by then, it is planned again.
    /// Some of `p`'s ground made (see `GroundPrep`), nearest its point first:
    /// all of it, or for up to `most_s` (the game: results must not depend on
    /// the machine, and they don't, as the world is the same either way) or,
    /// in the simulation alone, PREP_LEAVES leaves.
    pub(super) fn ground_prep(&mut self, p: &mut GroundPrep, most_s: Option<f64>, all: bool) {
        if p.done >= p.list.len() {
            return;
        }
        let q0 = clock();
        // (A set number, not one per core: how much is made between two
        // looks at the clock must not depend on the machine, or a replay
        // parts from the game; 8 Dec.)
        let batch = PREP_BATCH;
        let mut n = 0;
        loop {
            // (In the simulation alone, never past PREP_LEAVES a tick,
            // whatever the batch: how much is made must not depend on how
            // many cores the machine has.)
            let mut end = (p.done + batch).min(p.list.len());
            if most_s.is_none() && !all {
                end = end.min(p.done + PREP_LEAVES - n);
            }
            let some: Vec<(i64, i64)> = p.list[p.done..end].iter().map(|e| e.1).collect();
            self.world.prepare_leaves(&some);
            n += end - p.done;
            p.done = end;
            if end >= p.list.len() || (!all && self.paced(|| most_s.map_or(n >= PREP_LEAVES, |m| clock() - q0 >= m))) {
                break;
            }
        }
        p.secs += clock() - q0;
    }

    /// The ground a blast's shock breaks, loosens and cracks all through,
    /// made ahead (see `GroundPrep`): as far as its rays reach and their
    /// cracks past them, and its column up to the ground and the cracks
    /// beside it.
    fn blast_ground(&self, at: (f64, f64), r: f64, lt: f64, height: f64, column: bool) -> GroundPrep {
        let reach = (r * 2.4).min(1500.0);
        let cracks = reach + r * CRACK_REACH * CRACK_SOFT + 2.0;
        let half = r * lt + r + 2.0;
        let col = if column { (height + 2.0).hypot(half) } else { 0.0 };
        let up = unit_of(at);
        let leaf = crate::totals::LEAF as f64;
        Self::within_ground(&self.world, at, cracks.max(col), move |p, d| {
            if d <= cracks {
                return true;
            }
            let (dx, dy) = (p.0 - at.0, p.1 - at.1);
            let along = dx * up.0 + dy * up.1;
            let across = (dx * -up.1 + dy * up.0).abs();
            column && along >= -r - leaf && along <= height + leaf && across <= half + leaf
        })
    }

    fn within_ground(world: &crate::world::World, at: (f64, f64), reach: f64, keep: impl Fn((f64, f64), f64) -> bool) -> GroundPrep {
        GroundPrep::within(world, at, reach, keep)
    }

    pub(super) fn prime_blast(&mut self, at: (f64, f64), yield_kt: f64, charge: Charge, depth: f64, block: i64) {
        // (A fissure charge's: only its heave, worked out while its dart
        // goes in; it has no crater, nor rays to need the field.)
        let fissure = charge == Charge::Fissure;
        let c0 = cell_of(at);
        if let Some(i) = self.primed.iter().position(|p| p.c0 == c0) {
            let p = self.primed.swap_remove(i);
            self.world.unwatch(p.watch);
        }
        let BlastSetup { r, column, lt, ground, ground_h, height, time, h, top, .. } = self.blast_setup(at, yield_kt, charge, Some(depth));
        // (One in the air too high to reach the ground breaks no rock.)
        if time.kind == CraterKind::Air {
            return;
        }
        let blast = hash(self.tick, c0.0, c0.1, 0x9A1E);
        let mut plan = if fissure { None } else { self.crater_for(at, yield_kt, ground, r, column, height, &time, blast) };
        if let Some(cr) = plan.as_mut() {
            cr.block = Some(block);
            // Its dome, as `blast_start` sets it, before any of it is worked
            // out (each piece's rise is worked out with it: left at 0, a
            // planned dome's ground sat still until it burst, then was thrown
            // from deep in the bowl into its rim, and a 10 Gt crater's 7.7
            // million cells came down at once, 1 to 3 s steps; 1 Dec).
            if time.domed(self.eco.tick_s) {
                cr.v0 = time.spall_v0;
                cr.depth = time.depth_m;
                cr.rise_s = (time.t_vent - time.t_surface).max(0.05);
            }
        }
        // Its shock's field, as `blast_start` sets it up (no bore: a test
        // charge's own).
        let inner = r * 0.3 * (1.15 - 0.4 * h);
        let shaft = [at, top];
        let hole: (&[(f64, f64)], f64) = if column { (&shaft, SHAFT_HALF as f64) } else { (&[], 0.0) };
        let field_reach = field_reach_of(r, lt, height);
        let field = (!fissure).then(|| ShockField::new(at, r, (0.45 + 1.7 * h) / r, inner, hole, field_reach));
        // The plant overlay over all it reaches built first, on all cores, a
        // few chunks a tick, as `blast_start` has it (grown one look at a
        // time, a 10 Gt charge's field took a second a tick).
        if let Some(f) = self.world.planet.flora.as_ref() {
            let todo = f.unbuilt_near(&self.world.planet, at, if fissure { time.spall_m.max(r) } else { field_reach }, top);
            self.flora_todo.extend(todo);
        }
        // The ground round it kicked up too, as `blast_start` sets it up (the
        // air blast's wind on its plants as it will blow).
        let spall = self.spall_for(at, ground_h, &time, plan.as_ref().map(|cr| (cr.wl, cr.wr)), true, fissure).map(|mut sp| {
            (sp.root, sp.wood) = self.plant_mats();
            let hole_m = if time.open() { time.bowl_m } else if column && time.kind == CraterKind::Crater { self.buried_crater(r, lt, yield_kt, time.depth_m, time.nuclear).0 } else { 0.0 };
            let flash = self.flash_new(&time, at);
            sp.air = (self.has_air() && !fissure).then(|| {
                let taken = time.spall_m.max(hole_m).max(flash.as_ref().map_or(0.0, |f| f.ground_r));
                self.air_blast(&time, at, unit_of(at), blast, taken).rep
            });
            sp
        });
        // The patch it throws: its bowl, from under its bottom to over the
        // tallest plants on it.
        // (No crater: round the charge, a blast radius.)
        let (mut x0, mut y0, mut x1, mut y1) = (at.0 - r, at.1 - r, at.0 + r, at.1 + r);
        if let Some(plan) = plan.as_ref() {
            (x0, y0, x1, y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for k in 0..=8 {
                let x = -plan.wl + (plan.wl + plan.wr) * k as f64 / 8.0;
                let a = plan.a0 + x / plan.g0;
                for rr in [plan.g0 - plan.dmax - 4.0, plan.g0 + 120.0] {
                    let (px, py) = (a.cos() * rr, a.sin() * rr);
                    x0 = x0.min(px);
                    y0 = y0.min(py);
                    x1 = x1.max(px);
                    y1 = y1.max(py);
                }
            }
        }
        let watch = self.world.watch(x0.floor() as i64, y0.floor() as i64, x1.ceil() as i64, y1.ceil() as i64);
        let ground = if fissure { GroundPrep::disc(&self.world, at, 0.0) } else { self.blast_ground(at, r, lt, height, column) };
        self.primed.push(Primed { c0, kt: yield_kt, charge, blast, plan, spall, field, ground, watch, since: self.tick });
    }

    /// Charges counting down: their craters worked out, a budget's worth a
    /// tick between them (see `prime_blast`). One left PRIMED_FOR_S (its
    /// charge never went off) is let go.
    pub(super) fn primes_advance(&mut self) {
        if self.primed.is_empty() {
            return;
        }
        let qf = clock();
        self.prepare_flora();
        if blast_log() && clock() - qf > 0.02 {
            eprintln!("blast log: slow countdown work: the plants' cache {:.0} ms", (clock() - qf) * 1e3);
        }
        let stale = self.ticks(PRIMED_FOR_S);
        let now = self.tick;
        let mut primed = std::mem::take(&mut self.primed);
        for p in primed.iter().filter(|p| now.saturating_sub(p.since) >= stale) {
            self.world.unwatch(p.watch);
        }
        primed.retain(|p| now.saturating_sub(p.since) < stale);
        // In slices, until the tick's work or its time is used up (the
        // shock field's looks at fresh ground cost far more than their
        // count says: a whole budget's worth at once took 0.4 to 0.8 s).
        let q0 = clock();
        let mut left = PRIME_BUDGET;
        // (Paced: see `Sim::paced`.)
        while left > 0 && self.paced(|| self.prime_time_s.is_none_or(|most| clock() - q0 < most)) {
            let n = primed.iter().filter(|p| !p.ready()).count() as u64;
            if n == 0 {
                break;
            }
            let slice = (PRIME_BUDGET / 64).min(left);
            left -= slice;
            for p in primed.iter_mut().filter(|p| !p.ready()) {
                // (The ground kicked up first, as it goes first.)
                let mut b = slice / n;
                let t0 = clock();
                if let Some(sp) = p.spall.as_mut().filter(|sp| matches!(sp.stage, SpallStage::Scan | SpallStage::Pieces)) {
                    self.spall_work(sp, &mut b);
                }
                let t1 = clock();
                let stage = p.plan.as_ref().map(|cr| cr.stage as u8);
                if let Some(cr) = p.plan.as_mut().filter(|cr| cr.stage != CraterStage::Ready) {
                    self.crater_work(cr, &mut b);
                }
                let t2 = clock();
                if blast_log() && t2 - t0 > 0.05 {
                    eprintln!("blast log: slow countdown work: kicked-up ground {:.0} ms, crater {:.0} ms (stage {stage:?})", (t1 - t0) * 1e3, (t2 - t1) * 1e3);
                }
                // Then its shock's field (left to the blast's first ticks,
                // 0.5 s of work at 10 Mt).
                if let Some(f) = p.field.as_mut().filter(|f| !f.ready() && b > 0) {
                    let q = clock();
                    let b0 = b;
                    self.field_work(f, &mut b);
                    f.secs += clock() - q;
                    if blast_log() && clock() - q > 0.02 {
                        eprintln!("blast log: slow countdown work: the shock's field {:.0} ms for {} of its work units", (clock() - q) * 1e3, b0 - b);
                    }
                }
            }
        }
        // Then the ground their shocks will break made ahead, with what
        // time is left (in the simulation alone, PREP_LEAVES leaves a tick
        // each).
        // (At least PRIME_GROUND_SHARE of the countdown's time a tick, even
        // once the craters have had theirs: nothing else is going on, and a
        // 1 Gt blast's crater took the countdown's whole time, its ground a
        // tenth made when it went off.)
        let g0 = clock();
        if blast_log() && g0 - q0 > 0.05 {
            eprintln!("blast log: slow countdown: {:.0} ms before the ground", (g0 - q0) * 1e3);
        }
        for p in primed.iter_mut() {
            let left = self.prime_time_s.map(|most| (most - (g0 - q0)).max(PRIME_GROUND_SHARE * most) - (clock() - g0));
            if self.paced(|| left.is_some_and(|l| l <= 0.0)) {
                break;
            }
            self.ground_prep(&mut p.ground, left, false);
        }
        primed.append(&mut self.primed);
        self.primed = primed;
    }

    /// The charge planned ahead at `at` (see `prime_blast`), now going off:
    /// its blast's seed, and its crater, if worked out on ground that has
    /// not changed much since (a few cells changed are of no matter: each is
    /// lifted as it then is, or not at all if gone).
    #[allow(clippy::type_complexity)]
    fn primed_take(&mut self, at: (f64, f64), yield_kt: f64, charge: Charge) -> Option<(u64, Option<(Option<Crater>, Option<Spall>, Option<ShockField>)>, Option<GroundPrep>)> {
        let c0 = cell_of(at);
        let i = self.primed.iter().position(|p| (p.c0.0 - c0.0).abs() <= 1 && (p.c0.1 - c0.1).abs() <= 1 && p.charge == charge && (p.kt - yield_kt).abs() <= 1e-9 * yield_kt.abs().max(1.0))?;
        let p = self.primed.swap_remove(i);
        let changed = self.world.watch_changes(p.watch).unwrap_or(u64::MAX);
        self.world.unwatch(p.watch);
        let bowl = p.plan.as_ref().map_or(0.0, |cr| 0.6 * (cr.wl + cr.wr) * cr.dmax);
        // (Planned in blocks bigger than the screen now wants, the view
        // zoomed in during the countdown, it is planned again: its clumps
        // would fly as slabs close in.)
        let fine = p.plan.as_ref().is_none_or(|cr| {
            // (Its middle off screen, 0: nothing finer is wanted there.)
            let now = self.sandbox.detail(cell_of((cr.a0.cos() * cr.g0, cr.a0.sin() * cr.g0)));
            now == 0 || cr.block.is_none_or(|b| b <= 2 * now)
        });
        let fresh = (changed as f64) <= (bowl * PRIMED_CHANGED).max(64.0);
        if blast_log() {
            eprintln!("blast log: planned during its countdown: {} ({} cells changed under it; {})", if fresh && fine { "used" } else if fresh { "crater planned again for the zoom" } else { "planned again" }, changed, if p.ready() { "all ready" } else { "not finished" });
        }
        // (The shock's field is kept whatever changed: it is the rock round
        // the charge, deep under what changes at the surface.)
        if blast_log() {
            eprintln!("blast log: its ground made during the countdown: {} of {} leaves ({:.0} ms)", p.ground.count().0, p.ground.count().1, p.ground.secs * 1e3);
        }
        Some((p.blast, Some((p.plan.filter(|_| fresh && fine), p.spall.filter(|_| fresh), p.field)), Some(p.ground)))
    }

    /// How a charge at `at` goes off, from its kind, yield and depth (None:
    /// found from the ground over it) and the ground round it: what
    /// `blast_start` sets off, and what `prime_blast` plans its crater by
    /// during the countdown.
    fn blast_setup(&self, at: (f64, f64), yield_kt: f64, charge: Charge, depth: Option<f64>) -> BlastSetup {
        let sp = &self.eco.units.sapper;
        let r = sp.radius_m_per_cbrt_kt * yield_kt.max(0.0).cbrt();
        let column = sp.depth_m_per_cbrt_kt > 0.0;
        // (The hull's branch widens the loosened column: `sapper_loosen`.)
        let lt = sp.loosen_top.max(1.0) * self.rmult("sapper_loosen");
        let up = unit_of(at);
        let side = (-up.1, up.0);
        // The surface over it, looked at either side of its own shaft
        // (straight down the shaft, the first solid cell is the bottom of the
        // hole): the loosened column runs up to it (Benjamin, 25 Nov: the
        // yield sets the depth, deep enough that the ground over it is
        // loosened for the cutters to scoop up).
        // (Looked up with no column too: the cracks stop at the ground, and
        // the chimney under it.)
        let ground = self.ground_beside(at, r);
        let ground_h = (ground - len(at)).max(1.0);
        // How deep it is, for its timeline (unless given): the ground just clear of its own
        // shaft either side, the two taken together (the highest within a
        // blast radius, as above, is the uphill side's on a slope: 70 m too
        // high on a steep one), and less than 0 for a charge in the air.
        let depth = depth.unwrap_or_else(|| {
            let (a, r0) = (at.1.atan2(at.0), len(at).max(1.0));
            let w = SHAFT_HALF as f64 + 2.0;
            let mut near = ground;
            let mut sum = 0.0;
            for k in [-1.0, 1.0] {
                let g = self.ground_from(a + k * w / r0, true, near);
                near = g;
                sum += g;
            }
            0.5 * sum - len(at)
        });
        let (mut sum, mut n) = (0.0, 0);
        for k in 0..16 {
            let (ca, sa) = crate::noise::cos_sin(k as f64 / 16.0 * std::f64::consts::TAU);
            let c = cell_of((at.0 + ca * r * 0.33, at.1 + sa * r * 0.33));
            let m = self.world.material(c.0, c.1);
            if m != VACUUM && self.world.planet.mats.get(m).state == State::Solid {
                sum += blast_hardness(self, m);
                n += 1;
            }
        }
        let h = if n > 0 { sum / n as f64 } else { 0.5 };
        // Its timeline: when its shock reaches the surface and when the dome
        // over it bursts, from its kind, yield and depth and the ground over
        // it (where nothing solid is, as fast as in the rock round it).
        let fallback = (SHOCK_MPS_PER_HARDNESS * 10.0 * h + 100.0).clamp(SHOCK_LOOSE_MPS, SHOCK_HARD_MPS);
        let off = if column { SHAFT_HALF as f64 + 2.0 } else { 0.0 };
        let shock = self.shock_up(at, up, side, depth, off, r, fallback);
        let mut time = BlastTimeline::of(charge, yield_kt, depth, shock, self.has_air());
        // (A kinetic strike: its projectile's way and speed.)
        if let Some((imp, share)) = (charge == Charge::Kinetic).then(|| self.impact_at(at)).flatten() {
            time.lean = imp.lean();
            time.impact_mps = imp.speed_mps;
            let a = imp.angle_deg.clamp(5.0, 90.0).to_radians();
            time.run_m = imp.penetration_m(2_700.0) * share * a.cos() * imp.heading.signum();
        }
        // Only a charge that throws a crater (as a sapper's does, at its
        // cratering depth) loosens the ground up to the surface for the
        // cutters. One deeper (a test blast) breaks the rock round it, and
        // its cavity's roof falls in as a rubble chimney, as a tunneler's
        // does: loosened 200 m up to the ground, the column sank the ground
        // over a mound shot 8 m.
        let column = column && (time.open() || time.kind == CraterKind::Crater);
        let (top, height) = if column {
            let a = at.1.atan2(at.0);
            ((a.cos() * ground, a.sin() * ground), ground_h)
        } else {
            (at, 0.0)
        };
        BlastSetup { r, column, lt, ground, ground_h, depth, h, shock, time, top, height }
    }

    /// What happens the moment a charge goes off: the flash, the counts, the
    /// drones and sappers caught in it; then its shock front is set going.
    /// `depth`: how deep it is (m; less than 0 in the air), when that is
    /// known (a test blast), or None to look at the ground over it.
    // (DFT_BLAST_LOG: marks through `blast_start`.)
    pub(super) fn blast_start(&mut self, at: (f64, f64), yield_kt: f64, fissile: f64, charge: Charge, bore: &[(f64, f64)], half: f64, depth: Option<f64>) {
        let t_start = std::time::Instant::now();
        let sp = &self.eco.units.sapper;
        let unreacted = (fissile - yield_kt / sp.kt_per_kg_fissioned.max(1e-9)).max(0.0) * sp.unreacted_doped.clamp(0.0, 1.0);
        self.explosions += 1;
        self.units.blasts += 1;
        self.units.last_blast_at = Some(at);
        self.happen(Happening::Explosion, at);
        let c0 = cell_of(at);
        if blast_log() { START_NS.lock().unwrap().push(("primed", clock())); }
        let (blast, primed_plan, primed_spall, primed_field, primed_ground) = match self.primed_take(at, yield_kt, charge) {
            Some((b, Some((cr, sp, f)), g)) => (b, cr, sp, f, g),
            Some((b, None, g)) => (b, None, None, None, g),
            None => (hash(self.tick, c0.0, c0.1, 0x5A99), None, None, None, None),
        };
        if blast_log() { START_NS.lock().unwrap().push(("setup", clock())); }
        let BlastSetup { r, column, lt, ground, ground_h, depth, h, shock, time, top, height } = self.blast_setup(at, yield_kt, charge, depth);
        // Out of sight (no part of it on screen) it is approximated: the
        // heart goes straight to glass, and nothing is thrown or blown out of
        // a plume (it all lies as rubble where it broke).
        let seen = {
            let k = (r * 2.4).ceil() as i64;
            [(0, 0), (k, k), (k, -k), (-k, k), (-k, -k), (k, 0), (-k, 0), (0, k), (0, -k)].iter().any(|d| self.sandbox.shows((c0.0 + d.0, c0.1 + d.1)))
        };
        let up = unit_of(at);
        let side = (-up.1, up.0);
        let rays = ((r * 10.0).round() as usize).clamp(360, 5000);
        let reach = (r * 2.4).min(1500.0) as i64;
        let ray_list: Vec<Ray> = (0..rays)
            .map(|k| {
                let a = k as f64 / rays as f64 * std::f64::consts::TAU + (crate::noise::unit(hash(blast, k as i64, 0, 5)) - 0.5) * 0.01;
                let (ca, sa) = crate::noise::cos_sin(a);
                Ray { a, ca, sa, e: 1.0, step: 0, stopped: false, crack: None }
            })
            .collect();
        // A fissure charge going off (see fissure.rs): no rays of its own,
        // no crater, chimney, air blast or flash; its ground heaves, and it
        // kills what is in the ground it loosens. (Its boom went up when its
        // dart was shot.)
        let fissure = charge == Charge::Fissure;
        let born = self.time();
        // How much of what could be thrown flies: THROW_MAX over how many
        // cells are likely to be thrown, worked out up front so each cell
        // can be decided the moment it breaks. In rock as hard as round the
        // charge, one ray alone has energy enough to throw a cell between
        // where the heart's melt ends and where its energy falls under the
        // throw's bar; but near the charge the rays cross each other's
        // broken rock, which costs them little, and carry on further, so
        // measured (10 to 10,000 kt) about 4.5 times that ring's area could
        // fly. Aimed a little under THROW_MAX, and put right as the front
        // goes should more turn up than that (see `blast_work`), so the cap
        // seldom cuts off the outer part of the throw.
        let outer = r * (0.65 - 0.35 * h) / (0.45 + 1.7 * h);
        let inner = r * 0.3 * (1.15 - 0.4 * h);
        let likely = 4.5 * std::f64::consts::PI * (outer * outer - inner * inner).max(0.0);
        // (`inner` is also how far the heart melts in rock this hard: the
        // cavity whose roof falls in as the chimney, where there is no
        // loosened column. This is the least the chimney rises; it may rise
        // more once the rays show how far they broke the ground.)
        let chimney = if column || fissure { 0.0 } else { CHIMNEY_TALL * inner };
        let throw_share = (THROW_MAX as f64 / likely.max(1.0)).min(1.0);
        // The box the cracks' blocks are kept over: as far as the cracks can
        // reach (CRACK_REACH past the farthest a ray can go, or beside the
        // column).
        let far = reach as f64 + r * CRACK_REACH;
        let reach_all = far.max((height + 2.0).hypot(r * lt + r)) + 2.0;
        let (x0, y0, x1, y1) = ((at.0 - reach_all) as i64, (at.1 - reach_all) as i64, (at.0 + reach_all) as i64, (at.1 + reach_all) as i64);
        let blocks = [3.5, 5.0, 7.0, 10.0].map(|size| Blocks::new(size, blast, x0, y0, x1, y1));
        // The far zone's blocks, and how far out each pattern's sites may
        // lie: its third of the far zone, from as near as a ray can stop
        // (each step costs a ray at most 2.07 / r of its energy, so none
        // stops short of about half a radius) to as far as
        // one can reach, widened by how far a block reaches from its site
        // (no further than 1.42 sides: every point has a site in its own
        // square of the grid).
        let far_sizes = FAR_SIZES.map(|s| s * (r / 30.0).sqrt().max(1.0));
        let far_range: [(f64, f64); 3] = std::array::from_fn(|b| {
            let (third, spill, inner) = (r * FAR_W / 3.0, 1.42 * far_sizes[b], r * CRACK_REACH * FAR_FROM);
            (0.4 * r + inner + third * b as f64 - spill, reach as f64 + inner + third * (b + 1) as f64 + spill)
        });
        let out = far_range[2].1;
        let far_blocks = far_sizes.map(|size| Blocks::new(size, blast, (at.0 - out) as i64, (at.1 - out) as i64, (at.0 + out) as i64, (at.1 + out) as i64));
        // (A blast in the open leaves a shallow bowl, by the table, in the
        // ground under it, if its fireball reaches the ground: see
        // `BlastTimeline::bowl_m`.)
        let open = time.open();
        // Buried, only a charge shallow enough for its kind and yield throws
        // a crater out (`CraterKind::Crater`). One deeper lifts the ground
        // over it, which falls back where it was, kicked up as the ground
        // round a crater is (see `Spall`), and the rubble chimney and the
        // settling under it sink it later (subsidence, a mound); one deeper
        // still only jumps it, if that. (A full crater was thrown out from
        // any depth until 27 Nov: popping out of the ground 250 m over a
        // contained shot, with no vent to show why.)
        let crater = time.kind == CraterKind::Crater;
        let hole_m = if open { time.bowl_m } else if column && crater { self.buried_crater(r, lt, yield_kt, time.depth_m, time.nuclear).0 } else { 0.0 };
        // (Planned during its countdown, if it was and the ground under it
        // has not changed much since: see `prime_blast`.)
        let mut plan = match primed_plan {
            Some(cr) if seen => Some(cr),
            _ => seen.then(|| self.crater_for(at, yield_kt, ground, r, column, height, &time, blast)).flatten(),
        };
        // Its crater's ground rises as a dome from when the shock reaches it
        // until the dome bursts; the ground round it is kicked up and falls
        // back (see `Spall`).
        let domed = time.domed(self.eco.tick_s);
        if let Some(cr) = plan.as_mut().filter(|_| domed) {
            cr.v0 = time.spall_v0;
            cr.depth = time.depth_m;
            cr.rise_s = (time.t_vent - time.t_surface).max(0.05);
        }
        let spall = match primed_spall {
            Some(sp) if seen => Some(sp),
            _ => self.spall_for(at, ground_h, &time, plan.as_ref().map(|cr| (cr.wl, cr.wr)), seen, fissure),
        };
        // Its air blast, on a body with air (see `AirBlast`): the plants it
        // looks at start past what the ground's jump (or the crater) takes.
        // In the open, past its crater and what its fireball takes.
        if blast_log() { START_NS.lock().unwrap().push(("flash", clock())); }
        let flash = self.flash_new(&time, at);
        if let Some(f) = flash.as_ref() {
            self.flash_last = Some(f.rep);
        }
        if blast_log() { START_NS.lock().unwrap().push(("air", clock())); }
        let air = (self.has_air() && !fissure).then(|| {
            let taken = time.spall_m.max(hole_m).max(flash.as_ref().map_or(0.0, |f| f.ground_r));
            self.air_blast(&time, at, up, blast, taken)
        });
        if let Some(a) = air.as_ref() {
            self.air_last = Some(a.rep);
        }
        let mut spall = spall;
        if let Some(sp) = spall.as_mut() {
            if sp.root.is_empty() {
                (sp.root, sp.wood) = self.plant_mats();
            }
            sp.air = air.as_ref().map(|a| a.rep);
        }
        let air_rep = air.as_ref().map(|a| a.rep).unwrap_or_default();
        // (Its ground's heights looked at again for two minutes: see
        // `heights_near`.)
        if self.fresh_spots.len() < 64 {
            let reach = (2.0 * r).max(1.5 * hole_m).max(time.spall_m).max(time.fireball_m) + 20.0;
            self.fresh_spots.push((self.time(), at, reach));
        }
        let boom = Boom {
            x: at.0,
            y: at.1,
            size_m: (2.2 * r) as f32,
            // (A charge on the ground, or just under it, is drawn as a
            // blast in the open.)
            buried: depth > OPEN_DEPTH_M,
            t: born,
            shock_mps: shock as f32,
            t_surface: time.t_surface as f32,
            t_vent: time.t_vent as f32,
            depth_m: depth as f32,
            // (A kinetic strike fast enough to vaporise itself and the rock
            // glows as a hot blast does: see units/kinetic.rs.)
            nuclear: time.nuclear || (charge == Charge::Kinetic && time.impact_mps >= super::kinetic::VAPOUR_MPS),
            charge: time.charge,
            glow_m: time.glow_m as f32,
            fireball_m: time.fireball_m as f32,
            fireball_s: time.fireball_s as f32,
            air_x: air_rep.src.0,
            air_y: air_rep.src.1,
            air_t: air_rep.t_gas as f32,
            air_m: air_rep.push_m as f32,
            air_front: air_rep.front,
            spall_m: time.spall_m as f32,
            hole_m: plan.as_ref().map_or([0.0; 2], |cr| [(0.5 * (cr.wl + cr.wr)) as f32, cr.dmax as f32]),
            // (Its middle's speed, capped as the crater's own: see DOME_RISE_MAX.)
            dome_mps: if time.domed(self.eco.tick_s) {
                let rise = time.t_vent - time.t_surface;
                let most = plan.as_ref().filter(|_| rise >= DOME_CAP_FROM_S).map_or(f64::MAX, |cr| DOME_RISE_MAX * 0.5 * (cr.wl + cr.wr) / rise);
                (DOME_SHARE * time.spall_v0).min(most) as f32
            } else {
                0.0
            },
            fissure_m: 0.0,
            seed: blast,
            fissure_ground: [0.0; super::fissure::FISSURE_GROUND_N],
            impact: match (charge == Charge::Kinetic).then(|| self.impact_at(at).map(|e| e.0)).flatten() {
                Some(imp) => [imp.speed_mps as f32, imp.angle_deg.to_radians() as f32, imp.heading.signum() as f32, imp.size_m().1 as f32],
                None => [0.0; 4],
            },
            hole_x: plan.as_ref().map_or(0.0, |cr| ((cr.a0 - at.1.atan2(at.0)) * cr.g0) as f32),
            cavity_m: inner as f32,
            pull: { let p = crate::bodies::pull(&self.world.planet, at.0, at.1); p.0.hypot(p.1) as f32 },
        };
        if !fissure {
            self.booms.push(boom);
            // (Its fireball and air blast reaching the mother swarm.)
            // (Storage drones torn apart only where its overpressure reaches
            // STORAGE_WRECK_KPA, what flattens heavy structures: out as far
            // as its front pushes machines about, a third of that, every
            // sapper's charge on the lava world wrecked the mother swarm
            // and sappers stopped being built.)
            let wreck_m = if air_rep.push_m > 0.0 && air_rep.kpa(0.0) >= STORAGE_WRECK_KPA {
                let (mut lo, mut hi) = (0.0, air_rep.push_m);
                while hi - lo > 1.0 {
                    let mid = 0.5 * (lo + hi);
                    if air_rep.kpa(mid) >= STORAGE_WRECK_KPA {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                lo
            } else {
                0.0
            };
            if blast_log() { START_NS.lock().unwrap().push(("mother", clock())); }
            self.mother_struck(at, time.fireball_m, wreck_m, time.kt);
        }
        if blast_log() { START_NS.lock().unwrap().push(("after the mother swarm", clock())); }
        let column_end = if column { ((height + 1.0).powi(2) + (r * lt).powi(2)).sqrt() + 1.0 } else { 0.0 };
        // The shock's field, out as far as any crack can reach (the far zone
        // past the farthest a ray can go, or beside the column).
        let field_reach = field_reach_of(r, lt, height);
        // (Its own hole: the sapper's shaft up to the ground, or the bore
        // it was given.)
        let shaft = [at, top];
        let hole: (&[(f64, f64)], f64) = if column { (&shaft, SHAFT_HALF as f64) } else { (bore, half) };
        // (Worked out during its countdown, if it was: see `prime_blast`.
        // Left to its first ticks, a 10 Mt blast's took 0.5 s of them.)
        if blast_log() { START_NS.lock().unwrap().push(("the field", clock())); }
        let field = match primed_field {
            Some(f) if bore.is_empty() => f,
            _ => ShockField::new(at, r, (0.45 + 1.7 * h) / r, inner, hole, field_reach),
        };
        // The plant overlay over all it reaches, built ahead of it on all
        // cores, a few chunks a tick, round its crater first.
        if blast_log() { START_NS.lock().unwrap().push(("plants near", clock())); }
        if let Some(f) = self.world.planet.flora.as_ref() {
            let todo = f.unbuilt_near(&self.world.planet, at, field_reach, top);
            self.flora_todo.extend(todo);
        }
        // A burst too high over the ground for its fireball to reach it
        // breaks no rock: it has no rays, column, cracks or rubble.
        if blast_log() { START_NS.lock().unwrap().push(("ground", clock())); }
        let groundless = time.kind == CraterKind::Air || fissure;
        // The ground its shock breaks made ahead, so the front need not ask
        // the generator for each cell one by one (60% of a 10 Mt blast's
        // front work: 2 Dec): what the countdown made of it, or from now.
        let ground = if groundless { GroundPrep::disc(&self.world, at, 0.0) } else { primed_ground.unwrap_or_else(|| self.blast_ground(at, r, lt, height, column)) };
        if blast_log() { START_NS.lock().unwrap().push(("the job", clock())); }
        self.blast_jobs.push(BlastJob {
            at,
            born,
            age: 0.0,
            time,
            c0,
            r,
            lt,
            yield_kt,
            unreacted,
            blast,
            seen,
            up,
            side,
            height,
            ground_h,
            born_tick: self.tick,
            key: ((blast >> 32) as u32).max(1),
            spall,
            spall_late: None,
            harm_x: -1.0,
            spalled: false,
            vented: false,
            air,
            flash,
            scar: None,
            hole_m,
            plants: Vec::new(),
            lifted_by: 0,
            // (Out of sight its air blast may still throw plants in sight.)
            hang: Hang::Wait,
            power: (0.6 + yield_kt.max(0.0).cbrt() * 0.4).min(3.0),
            throw_share,
            likely,
            cand: 0,
            thrown: 0,
            rays: ray_list,
            live: if groundless { Vec::new() } else { (0..rays as u32).collect() },
            going: if groundless { 0 } else { rays },
            reach,
            stop: vec![reach as f64; rays],
            stop_cost: vec![f64::NAN; rays],
            field,
            crack_cost: CRACK_REACH * (0.45 + 1.7 * h),
            ray_end: None,
            broken: Default::default(),
            rubble: Vec::new(),
            rubble_every: 1,
            rubble_made: 0,
            blocks_freed: 0,
            here: Vec::new(),
            front: 0.0,
            shell: 0,
            front_done: groundless,
            column_end,
            blocks,
            far_blocks,
            far_range,
            far: None,
            far_pruned: false,
            far_seen: HashMap::new(),
            crater_done: plan.is_none(),
            plan,
            crater: crate::swarm::CellBits::default(),
            cratered: false,
            cells: Vec::new(),
            fin: if groundless { Fin::Done } else { Fin::Rubble },
            way: None,
            melt_r: inner,
            chimney,
            chimney_set: false,
            chimney_from: 0.0,
            chimney_up: 0.0,
            held: Vec::new(),
            held_ix: HashMap::new(),
            crater_open: 0,
            chunks: if seen && !groundless { Chunks::Wait } else { Chunks::Done },
            flung: 0,
            flung_cells: 0,
            told: 0,
            ground,
            front_s: 0.0,
            part_s: [0.0; 4],
        });
        // Sappers caught in it go off too, a moment later.
        // (A fissure charge's: all through the rock it loosens.)
        let r = if fissure { time.spall_m } else { r };
        if blast_log() { START_NS.lock().unwrap().push(("sappers caught", clock())); }
        self.sappers_caught(at, r * 0.9);
        // Drones caught in the rock it breaks, and haulers near it: the
        // director never pulls them back. (Those on the ground it throws are
        // caught when its shock gets there: see `spall_harm`.)
        if blast_log() { START_NS.lock().unwrap().push(("harm", clock())); }
        self.blast_harm(at, top, r);
        if blast_log() {
            {
                let mut v = START_NS.lock().unwrap();
                let end = clock();
                let mut parts = String::new();
                for k in 0..v.len() {
                    let next = v.get(k + 1).map_or(end, |x| x.1);
                    parts += &format!("{} {:.0}, ", v[k].0, (next - v[k].1) * 1e3);
                }
                v.clear();
                eprintln!("blast log: setting off, ms from each mark to the next: {parts}");
            }
            eprintln!("blast log: {yield_kt:.0} kt {charge:?} {depth:.0} m deep at ({:.0}, {:.0}) set off in {:.1} ms (seen {seen}, shock at the ground {:.2} s, dome bursts {:.2} s)", at.0, at.1, t_start.elapsed().as_secs_f64() * 1e3, time.t_surface, time.t_vent);
        }
    }

    /// Blasts going off, every tick: each one's shock moves on at its own
    /// speed by the clock, and the rock it has passed is broken, loosened and
    /// cracked up to it, within BLAST_BUDGET between them (past that, the
    /// work lags and catches up later). Each blast gets an even share first,
    /// so one going off later (a chain blast, a second sapper) breaks its ground
    /// at once and doesn't wait for a big one before it; what a blast leaves
    /// of its share goes to the others, those on screen first, then the
    /// oldest first.
    pub(super) fn blasts_advance(&mut self) {
        // (Kinetic strikes and salvos' charges called in that are due go off
        // first.)
        self.kinetic_due();
        self.kinetic_work();
        self.impact_flows_step();
        self.ion_work();
        self.charges_due();
        if self.blast_jobs.is_empty() {
            return;
        }
        let q0 = clock();
        self.prepare_flora();
        let mut jobs = std::mem::take(&mut self.blast_jobs);
        // (A stable sort: otherwise the oldest first, the same every run.)
        jobs.sort_by_key(|j| !j.seen);
        // As of the end of this tick (what is published after it): a blast
        // that went off after this tick's turn came round (a sapper going off
        // in the swarm's work) is first worked out a tick later, as two ticks
        // old, so that what it shows is never behind its own clock, which the
        // screen draws its shock by.
        let end = self.time() + self.eco.tick_s;
        for j in jobs.iter_mut() {
            j.age = end - j.born;
            j.front = j.time.shock_mps * j.age;
        }
        // The ground their shocks break made ahead of their fronts (half the
        // countdown's time a tick, between them; in the simulation alone,
        // PREP_LEAVES leaves a tick each).
        {
            let g0 = clock();
            for j in jobs.iter_mut() {
                // (Past 10 Gt less, as its front's time: see `blast_work`.)
                let share = (FRONT_FULL_KT / j.yield_kt.max(1.0)).sqrt().min(1.0);
                // (Past 1 Gt tapering, to 0.5 at 10 Gt: at 0.8 a 10 Gt blast's
                // rock was worked out to the ground at 51 s, not 73, but the
                // game ran 21 s behind real time, not 2.)
                let taper = (1.0e6 / j.yield_kt.max(1.0)).powf(0.2).min(1.0);
                let left = self.prime_time_s.map(|most| (BLAST_GROUND_SHARE * taper * most * share - (clock() - g0)).max(0.0));
                if self.paced(|| left.is_some_and(|l| l <= 0.0)) {
                    break;
                }
                let mut g = std::mem::replace(&mut j.ground, GroundPrep { list: Vec::new(), done: 0, secs: 0.0 });
                self.ground_prep(&mut g, left, j.front.is_infinite());
                j.ground = g;
            }
        }
        self.front_left = FRONT_BUDGET;
        self.front_t0 = clock();
        let share = BLAST_BUDGET / jobs.len() as u64;
        let mut left = BLAST_BUDGET;
        for j in jobs.iter_mut() {
            let mut b = share;
            self.blast_work(j, &mut b);
            left -= share - b;
        }
        for j in jobs.iter_mut() {
            if left == 0 {
                break;
            }
            if !j.done() {
                self.blast_work(j, &mut left);
            }
        }
        let q1 = clock();
        jobs.retain(|j| !j.done());
        let q2 = clock();
        if blast_log() && q2 - q0 > 0.1 {
            eprintln!("blast log: slow blasts tick {:.0} ms: work {:.0}, finished ones let go {:.0}", (q2 - q0) * 1e3, (q1 - q0) * 1e3, (q2 - q1) * 1e3);
        }
        jobs.append(&mut self.blast_jobs);
        self.blast_jobs = jobs;
        self.prof2[7] += clock() - q0;
    }

    /// Every blast going off is finished at once, and the sappers caught in
    /// one go off now rather than a moment later (a save keeps no blast half
    /// done, and doesn't keep those: call this before `write_save`).
    pub fn finish_blasts(&mut self) {
        self.fissures_finish();
        while !self.chain.is_empty() {
            for (_, at, fissile, kt) in std::mem::take(&mut self.chain) {
                self.sapper_blast(at, kt, fissile);
            }
        }
        let mut jobs = std::mem::take(&mut self.blast_jobs);
        for j in jobs.iter_mut() {
            j.age = f64::INFINITY;
            j.front = f64::INFINITY;
            let mut budget = u64::MAX;
            self.blast_work(j, &mut budget);
        }
        jobs.retain(|j| !j.done());
        jobs.append(&mut self.blast_jobs);
        self.blast_jobs = jobs;
        // Nothing left waiting in the air either: every dome bursts, the
        // ground still due to be thrown goes now (straight out, its dome
        // burst), and the ground kicked up comes down where it is (a save
        // keeps none of the three).
        self.bodies.vent_all();
        for e in self.eject.iter_mut() {
            e.key = 0;
            for q in e.each.iter_mut() {
                q.key = 0;
            }
        }
        self.eject_due(u64::MAX);
        let mut landed = Vec::new();
        self.bodies.land_hops(&mut self.world, &mut landed);
        self.thrown_landed(landed);
        let blocked: crate::swarm::CellSet = self.bodies.drop_cells().into_iter().collect();
        let t = self.pour.settle_all(&mut self.world, &blocked);
        self.poured_landed(t.landed);
        self.pour_left(t.left);
    }

    /// How many blasts are still going off (their fronts still running, or
    /// their rubble still being gone through; a fissure charge from when its
    /// dart is shot until its ground has slumped).
    /// (Profiling) what each blast going off still has to do.
    pub fn blasts_state(&self) -> String {
        self.blast_jobs
            .iter()
            .map(|j| format!("[age {:.1} front {} fin {} chimney {} chunks {} spall {} spalled {} vented {} hang {} air {} flash {}]", j.age, j.front_done, matches!(j.fin, Fin::Done), j.chimney_up >= j.chimney, matches!(j.chunks, Chunks::Done), j.spall.is_none(), j.spalled, j.vented, match &j.hang { Hang::Done => "done".to_string(), Hang::Wait => format!("wait crater_done {} lifted_by {} tick {}", j.crater_done, j.lifted_by, self.tick), Hang::Look(i, held) => format!("look {i} of {} held {}", j.plants.len(), held.len()) }, j.air.is_none(), j.flash.is_none()))
            .collect()
    }

    pub fn blasts_pending(&self) -> usize {
        self.blast_jobs.len() + self.fissure_jobs.len() + self.kinetic_calls.len() + self.kinetic_jobs.len() + self.impact_flows.len() + self.charge_calls.len()
    }

    /// How many pieces of ground blasts throw are still waiting to go (for
    /// the tests: none once `finish_blasts` is done).
    pub fn ejecta_pending(&self) -> usize {
        self.eject.len()
    }

    /// The cells cracked so far (by blasts' shocks and held pieces, and by
    /// tunnelers and openers), which are cut in half the time.
    pub fn cracked_cells(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.fractured.iter()
    }

    /// The loose cells (rubble, melt and thrown rock, which cutters take
    /// quickly, and which settle).
    pub fn loose_cells(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.loose.iter()
    }

    /// One blast's work, shell by shell out to its front while the budget
    /// lasts, and what is done once its rubble is all made.
    fn blast_work(&mut self, j: &mut BlastJob, budget: &mut u64) {
        let mut tl: Vec<(&str, f64)> = vec![("start", clock())];
        tl.push(("-", clock()));
        self.blast_fin(j, budget);
        // What is seen on time is worked out first, so that it is ready soon
        // after the shock reaches the ground: first the ground the shock
        // kicks up round the crater, which goes as the shock gets there, a
        // tick or two after the blast (worked out after the crater, it went
        // 0.4 s late at 10 kt and 1 s at 1000 kt, the surface still till
        // then); then the crater, which rises slowly as a dome until it
        // bursts, with all that is left (until 30 Nov half, for its looks at
        // fresh ground cost more than their count says, about 15 ms for half
        // a budget; but then a 10 Mt dome began to rise 4 s late, and all of
        // it cost no frames and no more time behind). The rock's own work,
        // which may lag, has what they leave.
        tl.push(("fin_a", clock()));
        let spalling = j.spall.as_ref().is_some_and(|sp| matches!(sp.stage, SpallStage::Scan | SpallStage::Pieces));
        if let Some(sp) = j.spall.as_mut().filter(|_| spalling) {
            self.spall_work(sp, budget);
        }
        tl.push(("spall_plan", clock()));
        if let Some(cr) = j.plan.as_mut().filter(|cr| cr.stage != CraterStage::Ready) {
            let mut part = *budget;
            let had = part;
            self.crater_work(cr, &mut part);
            *budget -= had - part;
        }
        tl.push(("crater_plan", clock()));
        let tick_s = self.eco.tick_s;
        // The ground right over it goes (in sight), leaving a crater: from
        // when the shock reaches it, it rises as a dome, and it is thrown out
        // when the dome bursts (`BlastTimeline::t_vent`; see `Ejecta`), all
        // by the clock, not by how far the budget has got through the rock
        // (a big blast's cracks take a while to work out, and its crater
        // sat still for some 15 s waiting for them; 27 Nov). Queued a tick
        // early, as its top layer goes the tick after it is queued (see
        // `crater_throw`). What it throws is planned on the ground as it
        // was; the rays and column meet what is left of it there. (Should it
        // not be worked out yet, it goes a little late, and once the dome
        // has burst, straight out.)
        if !j.crater_done && j.height > 0.0 && j.age + tick_s >= j.time.t_surface && j.plan.as_ref().is_some_and(|cr| cr.stage == CraterStage::Ready) {
            if let Some(mut cr) = j.plan.take() {
                // (Its pieces are in the order they go.)
                j.crater_open = self.tick + cr.pieces.last().map_or(0, |p| p.due);
                j.lifted_by = j.lifted_by.max(j.crater_open);
                // Its held pieces thrown out whole count towards the
                // blast's CHUNKS_MAX.
                for p in cr.pieces.iter().filter(|p| p.whole) {
                    j.flung += 1;
                    j.flung_cells += p.cells.len();
                }
                j.plants.append(&mut cr.plants);
                // (It rises from when the shock reached it, its top layer
                // going a tick on. Worked out late, as a big crater is, it
                // starts at most SPALL_CATCH_S along, and late beyond that,
                // rather than jumping up to where it would have got.)
                let rise_t = (j.born + j.time.t_surface).max(self.time() + tick_s - SPALL_CATCH_S);
                if blast_log() {
                    eprintln!("blast log: crater of {} cells in {} pieces thrown {:.2} s after the blast, {:.2} s late (shock at the ground {:.2} s)", cr.cells.len(), cr.pieces.len(), self.time() - j.born, self.time() + tick_s - (j.born + j.time.t_surface), j.time.t_surface);
                    eprintln!("blast log: crater shape: {:.0} + {:.0} m across, {:.0} m deep, g0 {:.0}, side {}, share {:.3}, block {:?}, {} columns, top {:.0}, span {:.0}, spread {:.1} s, dome v0 {:.1}, rise {:.0} s", cr.wl, cr.wr, cr.dmax, cr.g0, cr.side, cr.share, cr.block, cr.cols.len(), cr.top, cr.span, cr.spread, cr.v0, cr.rise_s);
                }
                let dome = (cr.v0 > 0.0 && !j.vented).then_some((j.key, rise_t));
                if dome.is_some() && self.lifts.len() < 200 {
                    self.lifts.push(crate::swarm::Lift { seed: j.blast, t: self.time(), dur: (j.crater_open - self.tick) as f64 * tick_s });
                }
                j.crater = self.crater_throw(cr, dome);
            }
            j.cratered = !j.crater.is_empty();
            j.crater_done = true;
            *budget = budget.saturating_sub(j.crater.len() as u64);
        }
        // The ground round it kicked up, each place as the shock gets there
        // (or, planned too late for that, see SPALL_CATCH_S).
        if j.age + tick_s >= j.time.t_surface && j.spall.as_ref().is_some_and(|sp| sp.stage == SpallStage::Ready) {
            if let Some(mut sp) = j.spall.take() {
                if sp.seen {
                    let n = sp.pieces.len() as u64;
                    let base = j.born_tick;
                    // (Its pieces are in the order they go.)
                    let first = sp.pieces.first().map_or(0, |p| p.due);
                    let late = self.tick.saturating_sub(base + first).saturating_sub(self.ticks(SPALL_CATCH_S));
                    j.spall_late = Some(late as f64 * tick_s);
                    if blast_log() {
                        eprintln!("blast log: kicked-up ground of {} pieces thrown {:.2} s after the blast, {:.2} s late", n, self.time() - j.born, late as f64 * tick_s);
                    }
                    let last = sp.pieces.iter().map(|p| p.due).max().unwrap_or(0);
                    j.lifted_by = j.lifted_by.max(base + last + late);
                    j.plants.append(&mut sp.plants);
                    self.eject.extend(sp.pieces.drain(..).map(|p| Ejecta { due: base + p.due + late, ..p }));
                    *budget = budget.saturating_sub(n);
                } else {
                    sp.stage = SpallStage::Kill(0);
                    j.spall = Some(sp);
                }
            }
        }
        tl.push(("throws", clock()));
        // Out of sight: the plants on it killed where they stand.
        if let Some(sp) = j.spall.as_mut().filter(|sp| matches!(sp.stage, SpallStage::Kill(_))) {
            if self.spall_kill(sp, budget) {
                j.spall = None;
            }
        }
        tl.push(("spall_kill", clock()));
        // What stands on the jumping ground is caught as the ground under it
        // goes, by the clock: each place as the shock reaches it (as late as
        // the ground there goes, in sight; see `spall_late`), out to the
        // zone's edge. (Caught all at once when the shock reached the
        // surface, the cutters were wrecked and the animals' gore flew a few
        // ticks before the ground under them moved.)
        if !j.spalled && (!j.seen || j.time.spall_m <= 0.0 || j.spall_late.is_some()) {
            // (By the clock the ground goes by, a tick behind the blast's
            // age: the kicked-up ground goes at the tick nearest the shock
            // getting there, the crater's dome from the tick after the
            // blast. By the age alone, where the shock got to the nearest
            // ground just past half a tick, the cutters on it were wrecked
            // a tick before it went.)
            let t = j.age - tick_s - j.spall_late.unwrap_or(0.0);
            let (d, r) = (j.time.depth_m.max(0.0), t * j.time.shock_mps);
            let x = if t.is_infinite() {
                f64::INFINITY
            } else if r >= d {
                (r * r - d * d).sqrt()
            } else {
                -1.0
            };
            if x > j.harm_x {
                self.spall_harm(j, j.harm_x, x);
                j.harm_x = x;
            }
            j.spalled = j.harm_x >= j.time.spall_m;
        }
        tl.push(("harm", clock()));
        // A nuclear blast in the open: its fireball and flash (see `Flash`).
        if let Some(mut f) = j.flash.take() {
            let over = self.flash_work(&mut f, j.age, &mut j.plants, budget);
            self.flash_last = Some(f.rep);
            if over {
                let r = f.rep;
                // Its scar on the ground, for when the ground is done moving.
                let scorch = (f.q / (SCORCH_X * f.ignite).max(1e-9)).sqrt() * 1000.0;
                j.scar = Some((f.a0, f.g0, f.ground_r, scorch.min(f.reach)));
                if blast_log() {
                    eprintln!("blast log: flash done: fireball {:.0} m (ground {:.0} m), ignites from {:.1} cal/cm2 out to {:.0} m, walked {:.0} m; vaporised {}, glazed {}, lit {} (+{} unseen), scorched {}", r.fireball_m, r.ground_m, r.ignite_cal, r.ignite_m, r.reach_m, r.vaporised, r.glazed, r.lit, r.lit_unseen, r.scorched);
                }
                if r.vaporised + r.lit + r.lit_unseen + r.scorched + r.animals_vaporised + r.animals_burned + r.animals_irradiated > 0 {
                    self.director_log_push(format!(
                        "a blast's fireball vaporises {} plant cells and {} animals; its flash sets {} plant cells alight and scorches {}, burns {} animals to death, and its radiation kills {}",
                        r.vaporised,
                        r.animals_vaporised,
                        r.lit + r.lit_unseen,
                        r.scorched,
                        r.animals_burned,
                        r.animals_irradiated
                    ));
                }
            } else {
                j.flash = Some(f);
            }
        }
        tl.push(("flash", clock()));
        // Its air blast (on a body with air): what its front has reached is
        // dealt with, and the cutters and the plants are looked for (see
        // `AirBlast`).
        if let Some(mut a) = j.air.take() {
            let over = self.air_work(j, &mut a, budget);
            self.air_last = Some(a.rep);
            if over {
                let r = a.rep;
                if blast_log() {
                    eprintln!("blast log: air blast done at {:.1} s: scoured {} cells out to {:.0} m, plants {} cells, pushed {}", self.time() - j.born, r.scoured, r.scour_m, r.plant_cells, r.pushed);
                }
                if r.blown + r.stripped + r.animals_flung + r.animals_killed + r.pushed + r.wrecked + r.hurt + r.scoured > 0 {
                    self.director_log_push(format!(
                        "a blast's air blast blows down {} plants and strips {}, throws {} animals and kills {}, blows away {} machines, wrecks {} cutters and damages {} haulers and walkers, and tears up {} cells of ground out to {:.0} m",
                        r.blown, r.stripped, r.animals_flung, r.animals_killed, r.pushed, r.wrecked, r.hurt, r.scoured, r.scour_m
                    ));
                }
            } else {
                if blast_log() && self.tick % ((5.0 / self.eco.tick_s) as u64).max(1) == 0 {
                    eprintln!("blast log: air blast at {:.1} s: scoured {} cells so far (out to {:.0} m), walk at {:.0} m", self.time() - j.born, a.rep.scoured, a.rep.scour_m, 0.35 * a.step as f64);
                }
                j.air = Some(a);
            }
        }
        tl.push(("air", clock()));
        // Its dome bursts: what of its crater's ground is rising with it is
        // thrown out in its fan (and what is still to go goes straight
        // out), and the gas vents (a glow of hot gas for a nuclear charge, a
        // puff of fumes for a conventional one: see `Vent`).
        if !j.vented && j.age >= j.time.t_vent {
            j.vented = true;
            self.bodies.vent(j.key);
            for e in self.eject.iter_mut().filter(|e| e.key == j.key) {
                e.key = 0;
                for q in e.each.iter_mut() {
                    q.key = 0;
                }
            }
            if j.time.depth_m > OPEN_DEPTH_M && j.time.kind == CraterKind::Crater && j.time.domed(tick_s) {
                let d = j.time.depth_m;
                self.vents.push(crate::swarm::Vent {
                    x: j.at.0 + j.up.0 * d,
                    y: j.at.1 + j.up.1 * d,
                    size_m: (j.r * j.lt * CRATER_W * 2.0) as f32,
                    t: j.born + j.time.t_vent,
                    nuclear: j.time.nuclear,
                    air: self.has_air(),
                });
            }
            // On a body with air, the dust the crater throws out rolls out
            // along the ground as a low cloud, slowing (the base surge; for
            // the screen only, and no lasting radiation: Benjamin, 27 Nov).
            if self.has_air() && j.time.kind == CraterKind::Crater && j.hole_m > 0.0 && self.surges.len() < 64 {
                // (From the ground over the charge, or under it for one in
                // the air.)
                let d = j.time.depth_m;
                let reach = j.hole_m * SURGE_RADII;
                let tau = reach / SURGE_MPS;
                self.surges.push(crate::swarm::Surge {
                    x: j.at.0 + j.up.0 * d,
                    y: j.at.1 + j.up.1 * d,
                    t: j.born + j.time.t_vent,
                    reach_m: reach as f32,
                    tau_s: tau as f32,
                    life_s: SURGE_LIFE_S.max(4.0 * tau) as f32,
                    nuclear: j.time.nuclear,
                    slide: false,
                });
            }
        }
        tl.push(("vent", clock()));
        // The shock's field is worked out before the rays set off (they
        // and the cracks read it): its grid is as many nodes across at any
        // yield, 670,000 to 830,000 work (35 to 70 ms, most of it looking at
        // the ground all over each node), so it takes a blast's first six
        // or seven ticks, and the front catches up after.
        if !j.field.ready() && !j.front_done && *budget > 0 {
            let q0 = clock();
            self.field_work(&mut j.field, budget);
            j.field.secs += clock() - q0;
            if j.field.ready() {
                self.last_field = (j.field.n * j.field.n, j.field.work, j.field.secs);
            }
        }
        tl.push(("field", clock()));
        let f0 = clock();
        // (The shells' cracks are gone through together once the rays and
        // the column have been through them: see `blast_cracks_many`.)
        let mut crack_shells: Vec<(f64, f64)> = Vec::new();
        let mut pending = 0u64;
        // (No further than its ground is made: see `GroundPrep`.)
        let made = if j.front.is_infinite() { f64::INFINITY } else { j.ground.made_to() };
        // (On its own budget, shared between the blasts this tick, and
        // BLAST_BUDGET's left over: see FRONT_BUDGET.)
        let mut front_budget = if j.front.is_infinite() { u64::MAX } else { self.front_left.saturating_add(*budget) };
        let had = front_budget;
        let budget_was = *budget;
        let budget_out = budget;
        let budget = &mut front_budget;
        // (In the game, as long as `front_time_s` lets it too, between all
        // the blasts this tick: at 10 Gt the front's work, at its own budget,
        // put the game 20 s behind real time in a minute and a half; what
        // waits is done the next tick.)
        // (Past 10 Gt, less a tick by the square root of its yield: at its
        // full time a 100 Gt front ran a quarter of every tick for five
        // minutes, and with the settling it set off put the game 200 s
        // behind real time in 400; 2 Dec.)
        let finishing = j.front.is_infinite();
        let share = (FRONT_FULL_KT / j.yield_kt.max(1.0)).sqrt().min(1.0);
        let in_time = |s: &Sim| s.paced(|| finishing || s.front_time_s.is_none_or(|most| clock() - s.front_t0 < most * share));
        while j.field.ready() && !j.front_done && *budget > 0 && j.shell as f64 * SHELL_M < j.front.min(made) && in_time(self) {
            let lo = j.shell as f64 * SHELL_M;
            let hi = lo + SHELL_M;
            // The rays run a little ahead (3 m) of the column and the
            // cracks, so that no cell is loosened or cracked that a ray would
            // yet break (a ray's step can fall in a cell a metre or so nearer
            // or farther); in each shell the column goes first, and the
            // cracks leave what it loosened.
            let p0 = clock();
            let (mut work, ready) = self.blast_rays(j, hi + 3.0, *budget);
            let p1 = clock();
            j.part_s[0] += p1 - p0;
            if !ready {
                // (The budget ran out with rays still short of the shell:
                // they go on from there next tick.)
                *budget = budget.saturating_sub(work.max(1));
                continue;
            }
            // (What its column and cracks will cost, as their cells: about
            // what they came to, decided one by one. They are gone through
            // once the rays have been through all this tick's shells: the
            // rays run ahead of them anyway.)
            crack_shells.push((lo, hi));
            let mut owed = (std::f64::consts::PI * (hi * hi - lo * lo) * 2.0) as u64;
            if j.height > 0.0 && lo <= j.column_end {
                owed += (2.0 * (j.r * j.lt + j.r) * SHELL_M * 2.0).min(std::f64::consts::PI * (hi * hi - lo * lo)) as u64 * (1 + WORK_LOOK);
            }
            work += owed;
            pending += owed;
            j.shell += 1;
            // (Gone through a batch at a time, so the time a tick is seen.)
            if pending >= FRONT_BATCH {
                self.front_batch(j, &mut crack_shells);
                pending = 0;
            }
            *budget = budget.saturating_sub(work.max(1));
            // More could be thrown than was reckoned: the share is cut so
            // that what is left of THROW_MAX is spread over the rest (taking
            // that the count so far is 80% of all), and not used up before
            // the front gets to the outer part.
            if j.seen && j.cand as f64 > 0.8 * j.likely {
                j.likely = j.cand as f64 / 0.8;
                j.throw_share = (THROW_MAX.saturating_sub(j.thrown) as f64 / (j.likely - j.cand as f64).max(1.0)).clamp(0.0, 1.0);
            }
            // All the rubble made: the plume and the uranium can follow,
            // while the shock's cracks still run out.
            if matches!(j.fin, Fin::Rubble) && j.going == 0 && j.crater_done && (j.height <= 0.0 || lo > j.column_end) {
                j.fin = Fin::Plume;
            }
            let crack_end = j.ray_end.unwrap_or(f64::INFINITY).max(if j.height > 0.0 { ((j.height + 2.0).powi(2) + (j.r * j.lt + j.r).powi(2)).sqrt() } else { 0.0 });
            if j.live.is_empty() && j.crater_done && lo > j.column_end && lo > crack_end && j.far.as_ref().is_some_and(|q| q.is_empty()) {
                j.front_done = true;
            }
        }
        self.front_batch(j, &mut crack_shells);
        // (The cracks' blocks the front has passed let go: their cracks are
        // done. A shell's cracks look a few metres either side of it.)
        if j.shell > j.blocks_freed + 400 {
            j.blocks_freed = j.shell;
            let behind = j.shell as f64 * SHELL_M - 10.0;
            for b in j.blocks.iter_mut() {
                b.free_within(j.at, behind);
            }
        }
        // (What it spent comes out of the front's budget first.)
        let spent = had - front_budget;
        let budget: &mut u64 = budget_out;
        if !j.front.is_infinite() {
            let from_front = spent.min(self.front_left);
            self.front_left -= from_front;
            *budget = budget_was.saturating_sub(spent - from_front);
        }
        j.front_s += clock() - f0;
        tl.push(("front", clock()));
        // What the front left of the budget goes to the crater too (a big
        // one takes many ticks to work out, and once the rock is all dealt
        // with, the blast only waits for it).
        if let Some(cr) = j.plan.as_mut().filter(|cr| cr.stage != CraterStage::Ready) {
            self.crater_work(cr, budget);
        }
        tl.push(("crater_plan2", clock()));
        self.blast_chunks(j, budget);
        tl.push(("chunks", clock()));
        // (The plume before the chimney: see `blast_chimney`.)
        self.blast_fin(j, budget);
        tl.push(("fin_b", clock()));
        self.blast_chimney(j, budget);
        tl.push(("chimney", clock()));
        self.blast_hang(j, budget);
        tl.push(("hang", clock()));
        if blast_log() {
            Self::stage_log(j);
        }
        if blast_log() && tl.last().unwrap().1 - tl[0].1 > 0.03 {
            let parts: Vec<String> = tl.windows(2).filter(|w| w[1].1 - w[0].1 > 0.002).map(|w| format!("{} {:.0}", w[1].0, (w[1].1 - w[0].1) * 1e3)).collect();
            eprintln!("blast log: slow blast work at age {:.1} s: {} ms ({})", j.age, ((tl.last().unwrap().1 - tl[0].1) * 1e3) as i64, parts.join(", "));
        }
    }

    /// DFT_BLAST_LOG: when each of a blast's stages happens, against when
    /// its shock gets there (to see what lags what).
    fn stage_log(j: &mut BlastJob) {
        let shock_at = |m: f64| m / j.time.shock_mps.max(1e-9);
        let worked = j.shell as f64 * SHELL_M;
        let mut told = j.told;
        let age = j.age;
        let (front_s, part, broken, rubble) = (j.front_s, j.part_s, j.broken.len(), j.rubble_made);
        let mut tell = |bit: u32, on: bool, what: String| {
            if on && told & (1 << bit) == 0 {
                told |= 1 << bit;
                eprintln!("blast log: stage at {:.2} s: {} [front work so far {:.0} ms (rays {:.0}, column {:.0}, cracks {:.0}, far {:.0}), {} cells broken, {} rubble]", age, what, front_s * 1e3, part[0] * 1e3, part[1] * 1e3, part[2] * 1e3, part[3] * 1e3, broken, rubble);
            }
        };
        tell(0, j.field.ready(), "shock field ready".into());
        tell(1, j.height > 0.0 && worked >= j.height, format!("rock worked out up to the ground ({:.0} m; the shock got there at {:.2} s)", j.height, shock_at(j.height)));
        tell(2, j.height > 0.0 && worked >= j.column_end, format!("column loosened ({:.0} m out; shock {:.2} s)", j.column_end, shock_at(j.column_end)));
        tell(3, j.ray_end.is_some(), format!("rays done (cracks out to {:.0} m; shock {:.2} s)", j.ray_end.unwrap_or(0.0), shock_at(j.ray_end.unwrap_or(0.0))));
        tell(4, j.crater_done, "crater thrown".into());
        tell(5, j.vented, format!("dome burst (due {:.2} s)", j.time.t_vent));
        tell(6, !matches!(j.fin, Fin::Rubble), "all rubble made: plume next".into());
        tell(7, matches!(j.fin, Fin::Done), "plume and uranium done".into());
        tell(8, j.chimney_set && j.chimney_up > j.chimney_from, format!("cavity roof falling in ({:.0} to {:.0} m over the charge)", j.chimney_from, j.chimney));
        tell(9, j.chimney_set && j.chimney_up >= j.chimney, "cavity roof all fallen in".into());
        tell(10, j.front_done, format!("front done ({:.0} m worked out; shock now {:.0} m)", worked, j.front));
        let over = j.done();
        tell(11, over, "blast over".into());
        j.told = told;
    }

    /// The shells the rays have been through (`shells`, emptied) gone
    /// through by the column (past its top corners it has nothing left to
    /// loosen), then the cracks, then the far zone's, each shell in order.
    fn front_batch(&mut self, j: &mut BlastJob, shells: &mut Vec<(f64, f64)>) {
        if shells.is_empty() {
            return;
        }
        let p1 = clock();
        let col: Vec<(f64, f64)> = shells.iter().copied().filter(|&(lo, _)| j.height > 0.0 && lo <= j.column_end).collect();
        if !col.is_empty() {
            self.blast_column_many(j, &col);
        }
        let p2 = clock();
        self.blast_cracks_many(j, shells);
        let p3 = clock();
        for &(_, hi) in shells.iter() {
            self.blast_far_cracks(j, hi);
        }
        let p4 = clock();
        j.part_s[1] += p2 - p1;
        j.part_s[2] += p3 - p2;
        j.part_s[3] += p4 - p3;
        shells.clear();
    }

    /// What a blast does once all its rubble is made, while the budget
    /// lasts: the plume, then the unreacted uranium left through the rubble.
    fn blast_fin(&mut self, j: &mut BlastJob, budget: &mut u64) {
        loop {
            match j.fin {
                Fin::Rubble | Fin::Done => return,
                Fin::Plume => {
                    if Self::plume_wanted(j) {
                        if *budget == 0 {
                            return;
                        }
                        // Its way up searched for, its rubble gone through,
                        // and what it blows out lifted, a budget's worth at
                        // a time.
                        let mut way = j.way.take().unwrap_or_else(|| WayUp::new(j.c0, j.r));
                        if way.mouth.is_none() {
                            match self.way_up(&mut way, budget) {
                                None => {
                                    j.way = Some(way);
                                    return;
                                }
                                Some(m) => way.mouth = m,
                            }
                        }
                        if way.mouth.is_some() && !(self.plume_rubble(j, &mut way, budget) && self.blast_plume(j, &mut way, budget)) {
                            j.way = Some(way);
                            return;
                        }
                    }
                    j.fin = if j.unreacted > 0.0 && !j.rubble.is_empty() { Fin::Count(0) } else { Fin::Done };
                }
                // Unreacted uranium: a share is left through the rubble still
                // here (not thrown out of the crater or the plume), gone
                // through a budget's worth at a time: found, then doped.
                Fin::Count(i) => {
                    if *budget == 0 {
                        return;
                    }
                    let end = (i as u64).saturating_add(*budget).min(j.rubble.len() as u64) as usize;
                    for &c in &j.rubble[i..end] {
                        if self.loose.contains(&c) && !j.crater.contains(&c) {
                            j.here.push(c);
                        }
                    }
                    *budget -= (end - i) as u64;
                    j.fin = if end < j.rubble.len() {
                        Fin::Count(end)
                    } else if !j.here.is_empty() {
                        Fin::Dope(0, j.unreacted / j.here.len() as f64)
                    } else {
                        Fin::Done
                    };
                }
                // (What has gone since it was found gets none, and the kg
                // left never runs over what didn't react: rubble that
                // settled into a place found empty would otherwise make
                // uranium out of nothing.)
                Fin::Dope(i, each) => {
                    if *budget == 0 {
                        return;
                    }
                    let end = (i as u64).saturating_add(*budget).min(j.here.len() as u64) as usize;
                    for &c in &j.here[i..end] {
                        let kg = each.min(j.unreacted);
                        if kg > 0.0 && self.loose.contains(&c) {
                            *self.units.dope.entry(c).or_insert(0.0) += kg;
                            self.units.doped_kg += kg;
                            j.unreacted -= kg;
                        }
                    }
                    *budget -= (end - i) as u64;
                    j.fin = if end < j.here.len() { Fin::Dope(end, each) } else { Fin::Done };
                }
            }
        }
    }

    /// A blast's shock field (see `ShockField`) worked out while `budget`
    /// lasts; the rest next tick. What is at each node is looked at in the
    /// world as it is when the blast goes off, all over the node's square
    /// (see `field_looks`).
    fn field_work(&self, f: &mut ShockField, budget: &mut u64) {
        let nn = f.n * f.n;
        let space = self.world.planet.max_radius + 1.0;
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        while *budget > 0 && !f.ready() {
            let before = f.work;
            let (t0, st) = (clock(), f.stage as u8);
            match f.stage {
                FieldStage::Look => {
                    let end = (f.next + 64).min(nn);
                    for i in f.next..end {
                        let (x, y) = ((i % f.n) as i64 - f.h, (i / f.n) as i64 - f.h);
                        // (The grid's corners, past where any crack can reach,
                        // are taken to be rock like that round the charge.)
                        if x * x + y * y > f.h * f.h {
                            f.solid[i] = true;
                            f.k[i] = f.k_ref;
                            f.work += 1;
                            continue;
                        }
                        let p = f.pos(i);
                        field_looks(&mut xs, p.0 - 0.5 * f.g, f.g);
                        field_looks(&mut ys, p.1 - 0.5 * f.g, f.g);
                        let (mut open, mut sum, mut held) = (0.0, 0.0, 0.0);
                        for &(qx, wx) in &xs {
                            for &(qy, wy) in &ys {
                                let (q, w) = ((qx, qy), wx * wy);
                                // (Out in space there is nothing to ask the
                                // world.)
                                if len(q) > space {
                                    open += w;
                                    f.work += 1;
                                    continue;
                                }
                                f.work += WORK_FIELD_LOOK;
                                let c = cell_of(q);
                                // (As the rays have it: powder is rock, and a
                                // liquid carries the shock cheaply.)
                                let m = self.world.material(c.0, c.1);
                                if m == VACUUM {
                                    open += w;
                                    continue;
                                }
                                let k = if self.loose.contains(&c) {
                                    0.3
                                } else {
                                    match self.world.planet.mats.get(m).state {
                                        State::Gas => {
                                            open += w;
                                            continue;
                                        }
                                        State::Liquid => 0.12,
                                        _ => 0.45 + 1.7 * blast_hardness(self, m),
                                    }
                                };
                                sum += k * w;
                                held += w;
                            }
                        }
                        f.open[i] = open;
                        if held > 0.0 {
                            f.solid[i] = true;
                            f.k[i] = sum / held / f.r;
                        }
                    }
                    f.next = end;
                    if end == nn {
                        f.stage = FieldStage::Fill;
                    }
                }
                FieldStage::Fill => {
                    f.work += f.fill();
                    f.stage = FieldStage::Free;
                }
                FieldStage::Free => {
                    if f.march(false, budget) {
                        let c = (f.h * f.n as i64 + f.h) as usize;
                        f.shut[c] = 0.0;
                        f.heap.push(std::cmp::Reverse((0, c as u32)));
                        f.stage = FieldStage::Shut;
                    }
                    continue;
                }
                FieldStage::Shut => {
                    if f.march(true, budget) {
                        f.stage = FieldStage::Line;
                        f.next = 0;
                    }
                    continue;
                }
                FieldStage::Line => {
                    let end = (f.next + 1024).min(nn);
                    for k in f.next..end {
                        f.line_to(f.order[k] as usize);
                    }
                    f.work += (end - f.next) as u64;
                    f.next = end;
                    if end == nn {
                        // (Only what the rays and cracks read is kept.)
                        f.stage = FieldStage::Done;
                        f.order = Vec::new();
                        f.heap = Default::default();
                        f.hole = Vec::new();
                        f.k = Vec::new();
                        f.solid = Vec::new();
                        f.open = Vec::new();
                        f.stops = Vec::new();
                        f.free = Vec::new();
                        f.shut = Vec::new();
                        f.line = Vec::new();
                        f.unit = Vec::new();
                        f.thick = Vec::new();
                    }
                }
                FieldStage::Done => {}
            }
            *budget = budget.saturating_sub(f.work - before);
            if blast_log() && clock() - t0 > 0.05 {
                eprintln!("blast log: slow shock field step: stage {st}, {:.0} ms, {} work, grid {} a side", (clock() - t0) * 1e3, f.work - before, f.n);
            }
        }
    }

    /// The rays of a blast, each stepped on to `limit` (m from the charge)
    /// or until it gives out; the cracks running on past where they gave
    /// out follow, up to the same distance. Once `budget` is spent the rest
    /// of the rays wait for the next call. Returns the work done, and
    /// whether every ray got there.
    fn blast_rays(&mut self, j: &mut BlastJob, limit: f64, budget: u64) -> (u64, bool) {
        let lim = (limit.ceil() as i64).min(j.reach);
        let r = j.r;
        let mut work = 0u64;
        let live = std::mem::take(&mut j.live);
        let mut keep = Vec::with_capacity(live.len());
        let mut ready = true;
        for (n, &i) in live.iter().enumerate() {
            if work >= budget {
                keep.extend_from_slice(&live[n..]);
                ready = false;
                break;
            }
            let k = i as usize;
            let mut ray = j.rays[k];
            let was = ray.stopped;
            while !ray.stopped && ray.step < lim {
                let step = ray.step;
                ray.step += 1;
                work += 2;
                let c = ((j.at.0 + ray.ca * step as f64).round() as i64, (j.at.1 + ray.sa * step as f64).round() as i64);
                // (Broken by another ray already: rubble to pass through,
                // even where it has since been thrown out.)
                if j.broken.contains(&c) {
                    ray.e -= 0.3 / r;
                    continue;
                }
                let m = self.world.material(c.0, c.1);
                if m == VACUUM {
                    ray.e -= 0.12 / r;
                    continue;
                }
                if self.loose.contains(&c) {
                    ray.e -= 0.3 / r;
                    continue;
                }
                let st = self.world.planet.mats.get(m).state;
                if st == State::Liquid || st == State::Gas {
                    ray.e -= 0.12 / r;
                    continue;
                }
                let h = blast_hardness(self, m);
                ray.e -= (0.45 + 1.7 * h) / r;
                // What the shock has here by the field: more where it gets
                // here more cheaply another way than straight along the ray
                // (along a soft layer), less in the shadow of open space.
                let (gain, cost, shade) = j.field.at(mid(c)).unwrap_or((0.0, f64::NAN, 0.0));
                let e = (ray.e + gain).min(1.0);
                if e <= 0.0 {
                    ray.stopped = true;
                    j.stop[k] = step as f64;
                    // (Its cracks run on from what the shock spent here
                    // outside any shadow: in one, they get the shadow's
                    // whole cost on top.)
                    j.stop_cost[k] = cost - shade + (e + shade).min(0.0);
                    // A crack may run on, wandering, further in harder rock
                    // (not into a shadow).
                    if k % 4 == 0 && shade < SHADOW_CRACK {
                        ray.crack = Some(Crack { x: c.0 as f64, y: c.1 as f64, a: ray.a, k: 0, len: (r * (0.3 + 0.9 * h)) as i64, h });
                    }
                    break;
                }
                j.broken.insert(c);
                if j.will_throw(c) {
                    continue;
                }
                self.units.cracked += 1;
                work += self.blast_broken(j, c, h, e, step as f64);
            }
            if ray.step >= j.reach {
                ray.stopped = true;
            }
            if ray.stopped && !was {
                j.going -= 1;
            }
            if let Some(mut cr) = ray.crack {
                let mut ended = false;
                while cr.k < cr.len {
                    let aa = cr.a + (crate::noise::unit(hash(j.blast, k as i64, cr.k, 9)) - 0.5) * (1.2 - cr.h);
                    let (cc, ss) = crate::noise::cos_sin(aa);
                    let (x, y) = (cr.x + cc, cr.y + ss);
                    // (It runs no faster than the front.)
                    if (x - j.at.0).hypot(y - j.at.1) >= limit {
                        break;
                    }
                    cr = Crack { x, y, a: aa, k: cr.k + 1, ..cr };
                    work += 1;
                    let q = (x.round() as i64, y.round() as i64);
                    if self.world.material(q.0, q.1) == VACUUM {
                        ended = true;
                        break;
                    }
                    // (Rock this blast broke, and rubble, keep their look.)
                    if j.broken.contains(&q) || self.loose.contains(&q) {
                        continue;
                    }
                    if self.fractured.insert(q) {
                        self.units.cracked += 1;
                    }
                    self.world.set_look(q.0, q.1, Look::CRACKED);
                }
                ray.crack = if ended || cr.k >= cr.len { None } else { Some(cr) };
            }
            j.rays[k] = ray;
            if !ray.stopped || ray.crack.is_some() {
                keep.push(i);
            }
        }
        j.live = keep;
        // All the rays done: how far out the shock can crack rock all
        // through (further along a soft layer: see `crack_t`).
        if j.live.is_empty() && j.ray_end.is_none() {
            j.ray_end = Some(j.stop.iter().fold(0.0f64, |a, &b| a.max(b)) + j.r * CRACK_REACH * CRACK_SOFT + 1.0);
        }
        (work, ready)
    }

    /// A cell a blast's ray has just broken (`e`: the ray's energy left,
    /// `d`: m from the charge): held in a big piece, melted, thrown clear, or
    /// left loose as rubble. Returns the work done (deciding and changing a
    /// cell costs about as much as five of a ray's steps, throwing one
    /// twenty, and more where that is the first change in its leaf).
    fn blast_broken(&mut self, j: &mut BlastJob, c: (i64, i64), h: f64, e: f64, d: f64) -> u64 {
        let (r, blast) = (j.r, j.blast);
        if h > 0.6 && e < 0.85 && d > r * 0.3 {
            let size = 5.0 + 9.0 * h;
            let id = blast_piece(c.0, c.1, size);
            if crate::noise::unit(hash(id, blast as i64, 0, 61)) < (h - 0.5) * 1.3 {
                let edge = blast_piece(c.0 + 1, c.1, size) != id || blast_piece(c.0 - 1, c.1, size) != id || blast_piece(c.0, c.1 + 1, size) != id || blast_piece(c.0, c.1 - 1, size) != id;
                if !edge {
                    // Held together, cracked through, hot.
                    if self.fractured.insert(c) {
                        self.units.cracked += 1;
                    }
                    self.world.set_look(c.0, c.1, Look::HELD);
                    j.hold((false, size.to_bits(), id), c);
                    return 10;
                }
            }
        }
        // The heart melts (a nuclear charge's: a conventional one's hot gas
        // only crushes it, and leaves it where it was, as rubble baked by its
        // heat; nothing further out is baked).
        // (Its edge in lobes, by the direction from the charge: a circle
        // cut clean, the molten heart showed as a round disc pasted in the
        // rock, and stayed one; Benjamin's review, 7 Dec.)
        let lobe = {
            let p = mid(c);
            let (dx, dy) = (p.0 - j.at.0, p.1 - j.at.1);
            let l = dx.hypot(dy).max(1e-9);
            let n = 0.6 * crate::noise::value(blast ^ 0x4EA7, 2.2 * dx / l, 2.2 * dy / l) + 0.4 * crate::noise::value(blast ^ 0x4EA8, 6.0 * dx / l, 6.0 * dy / l);
            0.72 + 0.56 * n
        };
        let heart = d < r * 0.3 * (1.15 - 0.4 * h) * lobe;
        if heart && !j.time.nuclear {
            self.loose.insert(c);
            if self.could_settle(c) {
                self.settling.insert(c);
            }
            self.world.set_look(c.0, c.1, Look::BAKED);
            j.keep_rubble(c);
            return 10;
        }
        if heart {
            if !j.seen {
                // (Out of sight: cooled to glass already.)
                self.loose.insert(c);
                self.world.set_look(c.0, c.1, Look::GLASS);
                return 10;
            }
            // (Seen from far out, it glows and cools to glass on its timer
            // as close in, but its heat is not worked out cell by cell by the
            // sandbox: a 100 Gt charge's heart, millions of molten cells,
            // was the biggest cost of its blast, for nothing the eye could
            // see; 1 Dec.)
            if self.sandbox.detail(c) <= 1 {
                self.sandbox.heat_cell(&self.world, c, MELT_K);
            }
            self.loose.insert(c);
            self.settling.insert(c);
            self.world.set_look(c.0, c.1, Look::MELT);
            let cool = self.ticks(MELT_COOL_S * (0.7 + 0.6 * crate::noise::unit(hash(blast, c.0, c.1, 21))));
            self.melt.push_back((self.tick + cool, c));
            return 10;
        }
        // Thrown clear, out from the blast: a random share of what could be
        // (the same every run, and at most THROW_MAX), so a blast on screen
        // never stalls the sim flying thousands of pieces.
        // (Only where it has a way out: near the ground over the charge. Thrown from deep in the rock, every ray left a
        // dotted line of holes through the ground from the charge up, and
        // a big blast's ground was streaked with them: Benjamin, 4 Dec.)
        let way_out = {
            let p = mid(c);
            let hc = (p.0 - j.at.0) * j.up.0 + (p.1 - j.at.1) * j.up.1;
            // (Not "or beside open space": each cell thrown opened the next
            // beside it, and the rays chained down through the rock again,
            // a spray of holes glinting under a ground burst's fireball.)
            j.ground_h - hc < (0.35 * r).max(3.0)
        };
        let can = j.seen && way_out && e > 0.35 + 0.35 * h;
        j.cand += can as u64;
        if can && j.thrown < THROW_MAX && crate::noise::unit(hash(blast, c.0, c.1, 0x7E40)) < j.throw_share {
            let fresh = if self.world.dense_leaf(c.0, c.1).is_none() { FRESH_LEAF } else { 0 };
            if let Some(m) = self.world.lift_cell(c.0, c.1) {
                // (A cell a ray cracked on its way may be thrown: it leaves
                // no cracked mark on the hole.)
                self.cell_mined(c);
                self.progress.remove(&c);
                self.reserved.remove(&c);
                self.open_cell(c);
                let p = mid(c);
                let dd = ((p.0 - j.at.0).powi(2) + (p.1 - j.at.1).powi(2)).sqrt().max(1e-6);
                let (ox, oy) = ((p.0 - j.at.0) / dd, (p.1 - j.at.1) / dd);
                let sp = (18.0 + 70.0 * e * (1.0 - 0.6 * h)) * (0.7 + 0.6 * crate::noise::unit(hash(blast, c.0, c.1, 12))) * j.power;
                let mut vel = (ox * sp + j.up.0 * 6.0, oy * sp + j.up.1 * 6.0);
                // A kinetic strike's: faster downrange and much slower up
                // (KINETIC_THROW), and carried on downrange by what is left
                // of the projectile's own way (KINETIC_CARRY).
                let lean = j.time.lean;
                if lean != 0.0 {
                    let t = (-j.up.1 * lean.signum(), j.up.0 * lean.signum());
                    let (k, down) = (lean.abs(), ox * t.0 + oy * t.1);
                    let f = if down > 0.0 { 1.0 + KINETIC_THROW[0] * k * down } else { (1.0 + (KINETIC_THROW[1] * k + KINETIC_THROW[2] * k * k) * down).max(0.1) };
                    let carry = KINETIC_CARRY * k * sp;
                    vel = (vel.0 * f + t.0 * carry, vel.1 * f + t.1 * carry);
                }
                j.thrown += 1;
                if let Some(t) = self.bodies.throw(&mut self.world, p, m, vel) {
                    self.loose.insert(t);
                    self.world.set_look(t.0, t.1, Look::RUBBLE);
                    self.settling.insert(t);
                    self.scrap_landed(t);
                }
                return 40 + fresh;
            }
        }
        // Left loose where it was: baked near the heart.
        self.loose.insert(c);
        if self.could_settle(c) {
            self.settling.insert(c);
        }
        // (Out to a ragged edge, in lobes as the heart's, and thinning out
        // cell by cell: cut to a circle it stood as a round pale disc
        // round the charge; 7 Dec.)
        let baked = j.time.nuclear && {
            let p = mid(c);
            let (dx, dy) = (p.0 - j.at.0, p.1 - j.at.1);
            let l = dx.hypot(dy).max(1e-9);
            let n = 0.6 * crate::noise::value(blast ^ 0xBA6E, 2.2 * dx / l, 2.2 * dy / l) + 0.4 * crate::noise::value(blast ^ 0xBA6F, 7.0 * dx / l, 7.0 * dy / l);
            let edge = r * 0.6 * (0.7 + 0.6 * n);
            d < edge * (0.75 + 0.35 * crate::noise::unit(hash(blast, c.0, c.1, 0xBA70)))
        };
        self.world.set_look(c.0, c.1, if baked { Look::BAKED } else { Look::RUBBLE });
        j.keep_rubble(c);
        10
    }

    /// A blast's loosened column, shell by shell (`shells`, each from and to
    /// m from the charge, in order): every solid cell from the charge up to the surface,
    /// blast-wide at the bottom and `loosen_top` radii each side at the top,
    /// not already broken, is left loose (rubble) where it is, or for hard
    /// rock now and then held in big cracked pieces (Benjamin: leaving big
    /// chunks is good). Returns the work done.
    fn blast_column_many(&mut self, j: &mut BlastJob, shells: &[(f64, f64)]) -> u64 {
        let (r, lt, height, at, up, side, blast) = (j.r, j.lt, j.height, j.at, j.up, j.side, j.blast);
        let mut cells = std::mem::take(&mut j.cells);
        cells.clear();
        let mut shell = Vec::new();
        let mut work = 0u64;
        for &(lo, hi) in shells {
            shell_cells(&mut shell, at, lo, hi, None);
            work += shell.len() as u64 / WORK_PASS;
            for &c in &shell {
                let p = mid(c);
                let (dx, dy) = (p.0 - at.0, p.1 - at.1);
                let h = dx * up.0 + dy * up.1;
                // (Its sides wandering in and out up the way, and ragged
                // cell by cell at the very edge: straight-sided, its
                // rubble and the cracks crowded against it stood in two
                // straight bands from the charge to the ground: Benjamin,
                // 4 Dec, "underground streaks".)
                let w = r * (1.0 + (lt - 1.0) * (h / height).clamp(0.0, 1.0));
                let s = dx * side.0 + dy * side.1;
                let wander = crate::noise::value(blast ^ if s > 0.0 { 0xC01A } else { 0xC01B }, h / (0.6 * r).max(2.0), 0.0);
                let w = w * (0.86 + 0.28 * wander);
                if h < -0.5 * r || h > height + 1.0 || s.abs() > w {
                    continue;
                }
                let fringe = 0.12 * w;
                if s.abs() > w - fringe && crate::noise::unit(hash(blast, c.0, c.1, 0xC01C)) > (w - s.abs()) / fringe.max(1e-6) {
                    continue;
                }
                if j.will_throw(c) {
                    continue;
                }
                cells.push(c);
            }
        }
        work += cells.len() as u64;
        // What becomes of each, decided on all cores (one by one, the
        // column was a big blast's dearest front work: 2 Dec): 0 left be, 1
        // a plant torn up, 2 held in a big piece (its key alongside), 3
        // rubble; and whether it was looked at.
        use rayon::prelude::*;
        let me: &Sim = self;
        let jr: &BlastJob = j;
        let what: Vec<(u8, bool, Option<(bool, u64, u64)>)> = cells
            .par_iter()
            .with_min_len(1024)
            .map(|&c| {
                if jr.broken.contains(&c) || me.loose.contains(&c) {
                    return (0, false, None);
                }
                // (4 and 5: as 1 and 3, where it could settle as things
                // stand: see `could_settle`.)
                let free = me.could_settle(c);
                let m = me.world.material(c.0, c.1);
                if m == VACUUM {
                    return (0, true, None);
                }
                if me.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    // Plants under the ground (roots, cave plants) are torn up
                    // with it (see `tear_up_buried`); those on it stay.
                    let p = mid(c);
                    let h = (p.0 - at.0) * up.0 + (p.1 - at.1) * up.1;
                    return (if h < height - BURIED_PLANT_M { if free { 4 } else { 1 } } else { 0 }, true, None);
                }
                let mat = me.world.planet.mats.get(m);
                if mat.state != State::Solid {
                    return (0, true, None);
                }
                let hd = (mat.hardness as f64 / 10.0).clamp(0.05, 0.95);
                // Hard rock: some of it holds in big pieces, cracked through.
                match column_piece(c, hd, blast) {
                    Some(key) => (2, true, Some(key)),
                    None => (if free { 5 } else { 3 }, true, None),
                }
            })
            .collect();
        let mut rubble = Vec::new();
        let mut held = Vec::new();
        let mut free = Vec::new();
        for (&c, &(k, looked, key)) in cells.iter().zip(&what) {
            work += if looked { WORK_LOOK } else { 0 };
            match k {
                1 | 4 => {
                    self.loose.insert(c);
                    if k == 4 {
                        self.settling.insert(c);
                    }
                    work += WORK_CHANGE;
                }
                2 => {
                    if self.fractured.insert(c) {
                        self.units.cracked += 1;
                    }
                    held.push(c);
                    j.hold(key.unwrap(), c);
                    work += WORK_CHANGE;
                }
                3 | 5 => {
                    rubble.push(c);
                    if k == 5 {
                        free.push(c);
                    }
                    work += WORK_CHANGE;
                }
                _ => {}
            }
        }
        self.world.set_looks(&held, Look::HELD);
        let mut new = Vec::with_capacity(rubble.len());
        self.loose.insert_all(&rubble, &mut new);
        for &c in &free {
            self.settling.insert(c);
        }
        self.world.set_looks(&rubble, Look::RUBBLE);
        for &c in &rubble {
            j.keep_rubble(c);
        }
        j.cells = cells;
        work
    }

    /// The roof of a blast's cavity falling in (where it has no loosened
    /// column: a tunneler's end): CHIMNEY_DELAY_S after the blast, the rock
    /// over the broken ground, in a chimney narrowing up to CHIMNEY_TALL melt
    /// radii over the charge (or CHIMNEY_OVER past the broken ground, if
    /// that is higher), is left loose (rubble) where it is, a band at a time
    /// from the top of the broken ground up over CHIMNEY_CLIMB_S, and
    /// settles into what opened under it. Only once the front has passed all
    /// of it, so the rays and the cracks have dealt with that rock first and
    /// come out as they would without it. While `budget` lasts; the rest
    /// goes on next tick.
    ///
    /// Its rubble is not in the blast's own (`rubble`): that is what the
    /// fireball broke, through which the unreacted uranium is left and out
    /// of which the plume blows. The chimney is rock from over it that falls
    /// in afterwards, which saw neither.
    fn blast_chimney(&mut self, j: &mut BlastJob, budget: &mut u64) {
        if j.chimney_up >= j.chimney || *budget == 0 || j.ray_end.is_none() {
            return;
        }
        // Once the rays are all done: where those going straight up stopped
        // breaking rock (the middle of them, as one may run far up a crack
        // or a cave), and the lowest of them, under which all is broken.
        if !j.chimney_set {
            j.chimney_set = true;
            use std::f64::consts::{PI, TAU};
            let a_up = j.up.1.atan2(j.up.0);
            let off_up = |a: f64| ((a - a_up + PI).rem_euclid(TAU) - PI).abs();
            let mut ups: Vec<f64> = j.rays.iter().zip(&j.stop).filter(|(ray, _)| off_up(ray.a) < CHIMNEY_RAYS).map(|(_, &d)| d).collect();
            *budget = budget.saturating_sub(j.rays.len() as u64);
            if !ups.is_empty() {
                ups.sort_by(|a, b| a.total_cmp(b));
                j.chimney = j.chimney.max(ups[ups.len() / 2] + CHIMNEY_OVER * j.melt_r);
            }
            // It stops a melt radius under the ground: there is almost no
            // empty space under it for the surface to sink into, so reaching
            // it only turned a strip of the surface to rubble where it lay,
            // which then ran down any slope beside it.
            j.chimney = j.chimney.min((j.ground_h - j.melt_r).max(0.0));
            if !ups.is_empty() {
                j.chimney_from = (ups[0] - 1.0).clamp(0.0, j.chimney);
            }
            j.chimney_up = j.chimney_from;
        }
        // (Not before the plume has found its way up, or not: it may go
        // through the broken rock but not the roof that falls in later, and
        // a save, which finishes the blast at once, must find the same way.)
        if matches!(j.fin, Fin::Rubble | Fin::Plume) {
            return;
        }
        let tall = j.chimney;
        let reach = tall.hypot(CHIMNEY_TOP * j.melt_r).max(CHIMNEY_BASE * j.melt_r) + 1.0;
        if !j.front_done && j.shell as f64 * SHELL_M <= reach {
            return;
        }
        // (`finish_blasts` sets its age to infinity, and all of it falls in.)
        let since = j.age - CHIMNEY_DELAY_S;
        let want = j.chimney_from + (tall - j.chimney_from) * (since / CHIMNEY_CLIMB_S).clamp(0.0, 1.0);
        let mut cells = std::mem::take(&mut j.cells);
        while j.chimney_up < want && *budget > 0 {
            let (h0, h1) = (j.chimney_up, j.chimney_up + SHELL_M);
            // (Narrowing upwards: the band is as wide as its bottom.)
            band_cells(&mut cells, j.at, j.up, h0, h1, j.chimney_w(h0).max(j.chimney_w(h1)) + 1.0);
            let mut work = 1 + cells.len() as u64 / WORK_PASS;
            for &c in &cells {
                let p = mid(c);
                let (dx, dy) = (p.0 - j.at.0, p.1 - j.at.1);
                let across = (dx * j.side.0 + dy * j.side.1).abs();
                let w = j.chimney_w(dx * j.up.0 + dy * j.up.1);
                // (Its sides and roof frayed, not cut clean.)
                if across >= w || (across > w - 1.5 && crate::noise::unit(hash(j.blast, c.0, c.1, 0xC41)) < 0.5) {
                    continue;
                }
                work += 1;
                if j.broken.contains(&c) || self.loose.contains(&c) {
                    continue;
                }
                let m = self.world.material(c.0, c.1);
                work += WORK_LOOK;
                // (Plants in it, all under the ground, torn up with it.)
                if m == VACUUM || (self.world.planet.mats.get(m).state != State::Solid && !self.units.is_flora.get(m as usize).copied().unwrap_or(false)) {
                    continue;
                }
                self.loose.insert(c);
                if self.could_settle(c) {
                    self.settling.insert(c);
                }
                if !self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    self.world.set_look(c.0, c.1, Look::RUBBLE);
                }
                work += WORK_CHANGE;
            }
            j.chimney_up = h1;
            *budget = budget.saturating_sub(work);
        }
        j.cells = cells;
    }

    /// A blast's held pieces (hard rock held together in big chunks) left in
    /// the ground once its crater is out (those in the crater's ground went
    /// with it, see `crater_chunks`), thrown out whole as tumbling rock
    /// bodies, on screen: once all its rock is broken and loosened and its
    /// crater all lifted out, so that the open space they can fly into is
    /// there (the crater, the cavity, the sky). Highest first (nearest the
    /// crater and the sky), each that can go (see `blast_chunk`), up to
    /// CHUNKS_MAX with the crater's; the rest stay held where they are.
    /// While `budget` lasts; the rest goes on next tick. A save
    /// (`finish_blasts`) throws none: it loses rock bodies in the air, so
    /// they stay held.
    fn blast_chunks(&mut self, j: &mut BlastJob, budget: &mut u64) {
        loop {
            match std::mem::replace(&mut j.chunks, Chunks::Done) {
                Chunks::Done => return,
                Chunks::Wait => {
                    if j.front.is_infinite() {
                        break;
                    }
                    let loosened = j.height <= 0.0 || j.shell as f64 * SHELL_M > j.column_end;
                    // (The crater's last layer goes on its tick only after
                    // this, in `blast_tick`: so not before the tick after.)
                    if !j.live.is_empty() || !j.crater_done || !loosened || self.tick <= j.crater_open {
                        j.chunks = Chunks::Wait;
                        return;
                    }
                    if j.held.is_empty() {
                        break;
                    }
                    let (at, up) = (j.at, j.up);
                    let over = |c: &(i64, i64)| {
                        let p = mid(*c);
                        (p.0 - at.0) * up.0 + (p.1 - at.1) * up.1
                    };
                    let mut order: Vec<(f64, usize)> = j.held.iter().enumerate().map(|(i, cells)| (cells.iter().map(over).fold(f64::MIN, f64::max), i)).collect();
                    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    *budget = budget.saturating_sub(j.held.iter().map(|c| c.len() as u64).sum::<u64>() + 2 * order.len() as u64);
                    j.chunks = Chunks::Next(order.into_iter().map(|o| o.1).collect(), 0);
                }
                Chunks::Next(order, k) => {
                    if j.front.is_infinite() || k >= order.len() || j.flung >= self.chunks_max() {
                        break;
                    }
                    if *budget == 0 {
                        j.chunks = Chunks::Next(order, k);
                        return;
                    }
                    let cells = std::mem::take(&mut j.held[order[k]]);
                    let work = self.blast_chunk(j, &cells);
                    *budget = budget.saturating_sub(work);
                    j.chunks = Chunks::Next(order, k + 1);
                }
            }
        }
        self.last_chunks = (j.held.len(), j.flung, j.flung_cells);
        j.held = Vec::new();
        j.held_ix = HashMap::new();
    }

    /// One held piece of a blast (`cells`, those it held in it) thrown out
    /// whole as a tumbling rock body, if it can go: of its cells still held
    /// (the crater may have taken some), the biggest joined-up part (far out,
    /// the gaps between the rays can split a piece), if that is big enough to
    /// be a body at all (`island_min_cells`) and small enough to tumble
    /// (`island_max_cells`), lies open to empty space and can move into it
    /// as far as it flies in its first moments (see CHUNK_CLEAR). It flies
    /// out from the charge, turned
    /// towards its open side (see `ways` below), at CHUNK_SHARE of the speed
    /// the blast throws its crater at, slower the bigger it is. It is lifted
    /// out of the ground as any chunk that breaks free is, so it is booked
    /// as in the air until it lands or leaves the body. Returns the work
    /// done.
    fn blast_chunk(&mut self, j: &mut BlastJob, cells: &[(i64, i64)]) -> u64 {
        let mut work = cells.len() as u64;
        let mut held = CellSet::default();
        for &c in cells {
            if self.world.look(c.0, c.1) != Look::HELD || self.loose.contains(&c) {
                continue;
            }
            let m = self.world.material(c.0, c.1);
            work += WORK_LOOK;
            if m != VACUUM && self.world.planet.mats.get(m).state == State::Solid {
                held.insert(c);
            }
        }
        let least = self.world.planet.mats.physics.island_min_cells.max(1);
        if held.len() < least {
            return work;
        }
        let mut part: Vec<(i64, i64)> = Vec::new();
        let mut seen = CellSet::default();
        for &c in cells {
            if !held.contains(&c) || !seen.insert(c) {
                continue;
            }
            let mut here = vec![c];
            let mut k = 0;
            while k < here.len() {
                let q = here[k];
                k += 1;
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let n = (q.0 + d.0, q.1 + d.1);
                    if held.contains(&n) && seen.insert(n) {
                        here.push(n);
                    }
                }
            }
            work += 4 * here.len() as u64;
            if here.len() > part.len() {
                part = here;
            }
        }
        // (Nor bigger than a tumbling body may be: see `Bodies::throw_chunk`.)
        if part.len() < least || part.len() > self.world.planet.mats.physics.island_max_cells.max(least) {
            return work;
        }
        part.sort_unstable();
        let mine: CellSet = part.iter().copied().collect();
        // The sides of it facing empty space, and its middle.
        let (mut open, mut sum) = ((0.0, 0.0), (0.0, 0.0));
        for &c in &part {
            let p = mid(c);
            sum = (sum.0 + p.0, sum.1 + p.1);
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + d.0, c.1 + d.1);
                work += 1;
                if mine.contains(&n) {
                    continue;
                }
                work += WORK_LOOK;
                if self.world.material(n.0, n.1) == VACUUM {
                    open = (open.0 + d.0 as f64, open.1 + d.1 as f64);
                }
            }
        }
        if open == (0.0, 0.0) {
            return work;
        }
        let n = part.len() as f64;
        let unit = |v: (f64, f64)| {
            let l = v.0.hypot(v.1);
            (l > 1e-9).then(|| (v.0 / l, v.1 / l))
        };
        let out = unit((sum.0 / n - j.at.0, sum.1 / n - j.at.1)).unwrap_or(j.up);
        let open = unit(open).unwrap_or(out);
        // Out from the charge turned towards the open side; or else to that
        // side, turned up to 60 degrees either way; or else straight up:
        // whichever it can move off along first, but never back towards the
        // charge. (A piece standing out of the crater's sloping wall is open
        // on its side, but slid straight that way it runs into the slope
        // under it.)
        let turn = |a: f64| (open.0 * a.cos() - open.1 * a.sin(), open.0 * a.sin() + open.1 * a.cos());
        let ways = [unit((out.0 + 2.0 * open.0, out.1 + 2.0 * open.1)).unwrap_or(open), open, turn(0.5), turn(-0.5), turn(1.0), turn(-1.0), j.up];
        // How fast it flies (as fast as the crater's middle flies, times the
        // share), and so how far it must be able to go clear: as far as it
        // flies in its first moments (CHUNK_LOOK_S), and at least its own
        // size. (Only CHUNK_CLEAR, a piece beside a narrow shaft or tunnel
        // went across it into the far wall.)
        let u = |k: u64| crate::noise::unit(hash(j.blast, part[0].0, part[0].1, 0xC4A0 + k));
        let fast = 35.0 * (0.8 + 0.35 * j.yield_kt.max(0.0).cbrt()).min(6.0) * self.spectacle(crate::spectacle::Part::EjectaSpeed);
        let v = CHUNK_SHARE * fast * (0.7 + 0.6 * u(0)) * (60.0 / n).sqrt().clamp(0.6, 1.2);
        let size = {
            let (x0, x1) = part.iter().fold((i64::MAX, i64::MIN), |a, c| (a.0.min(c.0), a.1.max(c.0)));
            let (y0, y1) = part.iter().fold((i64::MAX, i64::MIN), |a, c| (a.0.min(c.1), a.1.max(c.1)));
            (x1 - x0).max(y1 - y0) + 1
        };
        let clear = CHUNK_CLEAR.max(size).max((v * CHUNK_LOOK_S).ceil() as i64);
        let mut way = None;
        'ways: for w in ways {
            if w.0 * out.0 + w.1 * out.1 < 0.0 {
                continue;
            }
            for k in 1..=clear {
                let s = ((w.0 * k as f64).round() as i64, (w.1 * k as f64).round() as i64);
                for &c in &part {
                    let q = (c.0 + s.0, c.1 + s.1);
                    work += 1;
                    if mine.contains(&q) {
                        continue;
                    }
                    work += WORK_LOOK;
                    if self.world.material(q.0, q.1) != VACUUM {
                        continue 'ways;
                    }
                }
            }
            way = Some(w);
            break;
        }
        let Some(way) = way else { return work };
        let spin = (u(1) - 0.5) * 1.2;
        // (Lifting the first cell of a leaf nothing has changed yet makes it.)
        let mut fresh: Vec<(i64, i64)> = part.iter().filter(|c| self.world.dense_leaf(c.0, c.1).is_none()).map(|c| (c.0.div_euclid(crate::totals::LEAF), c.1.div_euclid(crate::totals::LEAF))).collect();
        fresh.sort_unstable();
        fresh.dedup();
        let lifted = self.bodies.throw_chunk(&mut self.world, &part, (way.0 * v, way.1 * v), spin, None);
        if lifted.is_empty() {
            return work;
        }
        for &c in &lifted {
            self.fractured.remove(&c);
            self.progress.remove(&c);
            self.reserved.remove(&c);
            self.open_cell(c);
        }
        j.flung += 1;
        j.flung_cells += lifted.len();
        work + 40 * lifted.len() as u64 + FRESH_LEAF * fresh.len() as u64
    }

    /// The ground at angle `a` for a crater, where a dip narrower than the
    /// two looks `side` either side of it (a shaft or crack) counts as not
    /// there. The three looks start from `near`, the highest ground found a
    /// step before, and set it to theirs, so each walks down only a few
    /// cells of air. It is the highest, not each look's own, because a look
    /// that went down a hole would carry the hole's floor on and then take a
    /// cave or bore beside the hole for the ground; a hole narrower than the
    /// looks always has one of them outside it, which keeps the start up at
    /// the surface.
    pub(super) fn crater_ground(&self, a: f64, side: f64, near: &mut f64) -> f64 {
        let at = |a: f64| self.ground_from(a, true, *near);
        let (c, l, r) = (at(a), at(a - side), at(a + side));
        *near = c.max(l).max(r);
        let side = l.min(r);
        if c < side - 3.0 { side } else { c }
    }

    /// The ground right over a blast to be thrown out, leaving a crater
    /// (Benjamin, 26 Nov: the top layer over the blast should be thrown
    /// off). A bowl `CRATER_W` of the loosened column's top half-width each
    /// side and `CRATER_D` of that deep at its middle (and the plants on it)
    /// is lifted and thrown, the top layer first and the deeper ground
    /// after: near the middle steeply up (much of it falls back in), towards
    /// the rim out at about 45 degrees, coming down round the crater.
    /// `height` is how far the ground is over the charge. This only sets it
    /// up: `crater_work` works it out, `crater_throw` throws it.
    pub(super) fn crater_plan(&self, at: (f64, f64), r: f64, yield_kt: f64, height: f64, nuclear: bool, blast: u64) -> Crater {
        let lt = self.eco.units.sapper.loosen_top.max(1.0);
        let (w0, dmax) = self.buried_crater(r, lt, yield_kt, height, nuclear);
        let (w0, dmax) = (w0.max(2.0), dmax.min(height * 0.8).max(1.0));
        let mut cr = self.crater_plan_at(at.1.atan2(at.0), len(at) + height, w0, dmax, yield_kt, blast);
        // (Spread out round it as far as it is bigger than today's, up to
        // twice: piled just past the rim, the lever's bigger craters left
        // walls and spires round them, 50 to 70 m tall; 8 Dec.)
        cr.blanket = ((w0 / (r * lt * CRATER_W).max(1.0)).ln() / 2f64.ln()).clamp(0.0, 1.0);
        cr
    }

    /// A crater as `crater_plan` sets one up, over the ground at angle `a0`
    /// round the body and `g0` m from its centre, reaching about `w0` m either
    /// side and `dmax` m deep at its middle (a blast in the open's shallow
    /// bowl is sized so).
    pub(super) fn crater_plan_at(&self, a0: f64, g0: f64, w0: f64, dmax: f64, yield_kt: f64, blast: u64) -> Crater {
        let (w0, dmax) = (w0.max(2.0), dmax.max(1.0));
        let un = |k: i64, salt: u64| crate::noise::unit(hash(blast, k, 0, salt));
        // A ragged bowl: each side reaches its own way out, and the depth
        // wanders a little (smooth noise, a fifth of the crater across).
        let (wl, wr) = (w0 * (0.85 + 0.3 * un(0, 0xC1)), w0 * (0.85 + 0.3 * un(1, 0xC1)));
        // The ground's slope across it: the throw goes out square to the
        // ground there, not to the sky straight up (on a hillside straight
        // up throws the uphill side into the hill).
        let (mut nl, mut nr) = (g0, g0);
        let right = self.crater_ground(a0 + wr / g0, 5.0 / g0, &mut nr);
        let left = self.crater_ground(a0 - wl / g0, 5.0 / g0, &mut nl);
        let slope = ((right - left) / (wl + wr)).clamp(-1.5, 1.5);
        let pull = {
            let p = crate::bodies::pull(&self.world.planet, a0.cos() * g0, a0.sin() * g0);
            (p.0 * p.0 + p.1 * p.1).sqrt()
        };
        Crater {
            blast,
            a0,
            g0,
            wl,
            wr,
            dmax,
            period: (w0 / 5.0).max(6.0),
            // How hard it throws (as the plume does).
            pw: (0.8 + 0.35 * yield_kt.max(0.0).cbrt()).min(6.0),
            blanket: 0.0,
            slope,
            pull,
            near: g0,
            x: -wl,
            cols: Vec::new(),
            want: CRATER_MAX as f64 * 2.5,
            share: 1.0,
            i: 0,
            take: Vec::new(),
            seen: CellSet::default(),
            top: 0.0,
            span: 1.0,
            col_top: HashMap::new(),
            spread: 0.6,
            side: 1.0,
            pieces: Vec::new(),
            open: Default::default(),
            cells: crate::swarm::CellBits::default(),
            stage: CraterStage::Ground,
            lean: 0.0,
            trough: None,
            held: Default::default(),
            v0: 0.0,
            depth: 0.0,
            rise_s: 1.0,
            plants: Vec::new(),
            block: None,
        }
    }

    /// A crater worked out on, while `budget` lasts: the ground along it,
    /// then the cells to throw, then where and how fast each flies.
    pub(super) fn crater_work(&mut self, cr: &mut Crater, budget: &mut u64) {
        let flora = |s: &Self, m: MatId| s.units.is_flora.get(m as usize).copied().unwrap_or(false);
        while *budget > 0 {
            match cr.stage {
                CraterStage::Ground => {
                    if cr.x > cr.wr {
                        cr.share = cr.share_for();
                        cr.stage = CraterStage::Scan;
                        self.crater_coarse(cr);
                        continue;
                    }
                    // (Down a shaft, a narrow dip, the ground either side of it.)
                    let x = cr.x;
                    let gr = self.crater_ground(cr.a0 + x / cr.g0, 5.0 / cr.g0, &mut cr.near);
                    let e = if x < 0.0 { x / cr.wl } else { x / cr.wr };
                    let mut d = cr.dmax * (1.0 - e * e) * (0.85 + 0.3 * cr.wander(x));
                    // (A kinetic strike's: down its channel, its floor
                    // following the line of attack.)
                    if let Some((x_in, x_end, deep)) = cr.trough {
                        let f = ((x - x_in) / (x_end - x_in)).clamp(0.0, 1.0);
                        let fade = (1.0 - e.abs()).clamp(0.0, 0.3) / 0.3;
                        d = d.max(deep * f.powf(0.8) * fade * (0.85 + 0.3 * cr.wander(x + 7.0)));
                    }
                    cr.cols.push((x, gr, d));
                    cr.x += 0.7;
                    *budget = budget.saturating_sub(40);
                }
                CraterStage::Scan => {
                    if cr.i >= cr.cols.len() {
                        // Too few, in caves: looked through deeper.
                        if cr.take.len() < CRATER_MAX && cr.share < 1.0 {
                            cr.want *= 2.0;
                            cr.share = cr.share_for();
                            cr.i = 0;
                            cr.take.clear();
                            cr.seen.clear();
                            continue;
                        }
                        // (The top layers kept: picked out in one pass, not
                        // sorted, as a big crater has a few hundred thousand.)
                        if cr.take.len() > CRATER_MAX {
                            cr.take.select_nth_unstable_by(CRATER_MAX, |a, b| a.2.total_cmp(&b.2));
                            cr.take.truncate(CRATER_MAX);
                        }
                        // The bigger the crater, the longer it takes to throw
                        // out, and the bigger the clumps it throws.
                        let n = cr.take.len();
                        let mut side = 1;
                        while side < CLUMP_SIDE && n > CRATER_PIECES * side * side {
                            side += 1;
                        }
                        // Zoomed out, at least the screen's block (about a
                        // pixel): finer than the eye can see is wasted.
                        side = side.max((self.crater_block(cr).max(0) as usize).min(CLUMP_SIDE_FAR));
                        // (Lifted faster the bigger its clumps: about as
                        // many pieces a second at any size. At 40,000 cells
                        // a second, a 1 Gt crater's million took 25 s.)
                        cr.spread = (n as f64 / (CRATER_LIFT_PER_S * (side as f64 / 4.0).max(1.0))).max(0.6);
                        cr.side = side as f64;
                        cr.top = f64::MIN;
                        cr.span = f64::MAX;
                        cr.seen = CellSet::default();
                        cr.i = 0;
                        cr.stage = CraterStage::Tops;
                        *budget = budget.saturating_sub(n as u64);
                        continue;
                    }
                    let (x, gr, d) = cr.cols[cr.i];
                    cr.i += 1;
                    let ang = cr.a0 + x / cr.g0;
                    let (ux, uy) = (ang.cos(), ang.sin());
                    // The plants on it, as tall as they stand (up to 24 m
                    // until 27 Nov: a tall tree's crown was left hanging).
                    let (found, mut work) = self.plants_over((ux, uy), gr, &mut cr.seen);
                    for (c, z) in found {
                        cr.take.push((c, x, 0.0, -z));
                        cr.plants.push(c);
                    }
                    let deep = d.min(cr.share * d.max(1.0));
                    let mut z = 0.0;
                    while z <= deep {
                        let c = cell_of((ux * (gr - 0.5 - z), uy * (gr - 0.5 - z)));
                        // (The bottom edge frayed.)
                        let frayed = z > d - 1.5 && crate::noise::unit(hash(cr.blast, c.0, c.1, 0xC3)) < 0.5;
                        if !frayed && cr.seen.insert(c) {
                            work += 2 * WORK_LOOK;
                            let m = self.world.material(c.0, c.1);
                            if m != VACUUM {
                                cr.take.push((c, x, z / d.max(1.0), z));
                                // (Its top, where plants stand, and any plant
                                // met in it, are looked round for plants left
                                // hanging.)
                                if z == 0.0 || flora(self, m) {
                                    cr.plants.push(c);
                                }
                            }
                        }
                        z += 0.7;
                        work += 1;
                    }
                    *budget = budget.saturating_sub(work);
                }
                CraterStage::Blocks => {
                    if !self.crater_blocks(cr, budget) {
                        // (All of it: on to the end of the throw, its
                        // pieces made already.)
                        cr.i = 0;
                        cr.take.clear();
                        cr.stage = CraterStage::Throw;
                    }
                }
                CraterStage::Tops => {
                    if cr.i >= cr.take.len() {
                        cr.span = (cr.top - cr.span).max(1.0);
                        cr.i = 0;
                        cr.stage = CraterStage::Throw;
                        continue;
                    }
                    // Highest first, by height (not depth under the ground
                    // just over it, which differs column to column: a piece
                    // flew into the cell beside it, as high but due later,
                    // and fell back in). (`span` holds the lowest until all
                    // are gone through.)
                    let end = cr.i.saturating_add((*budget / 2).max(1) as usize).min(cr.take.len());
                    for t in &cr.take[cr.i..end] {
                        let h = len(mid(t.0));
                        cr.top = cr.top.max(h);
                        cr.span = cr.span.min(h);
                        // The highest ground of each column (by its place
                        // across; not its plants, which may stand 100 m over
                        // it).
                        if t.3 >= 0.0 {
                            let e = cr.col_top.entry((t.1 / 0.7).round() as i64).or_insert(f64::MIN);
                            *e = e.max(h);
                        }
                    }
                    *budget = budget.saturating_sub(2 * (end - cr.i) as u64);
                    cr.i = end;
                }
                CraterStage::Throw => {
                    if cr.i >= cr.take.len() {
                        // The held pieces to throw out whole taken out of
                        // their clumps first.
                        let whole = self.crater_chunks(cr, budget);
                        // In the order they go (a stable sort: as they were
                        // found, among those due together); a clump flies
                        // from the middle of its cells, at their mean
                        // velocity, as far along as they are on average.
                        for p in cr.pieces.iter_mut() {
                            let n = p.cells.len() as f64;
                            p.from = (p.from.0 / n, p.from.1 / n);
                            p.vel = (p.vel.0 / n, p.vel.1 / n);
                            p.lead /= n;
                            p.at = (p.at.0 / n, p.at.1 / n);
                            p.dome = (p.dome.0 / n, p.dome.1 / n);
                        }
                        cr.pieces.extend(whole);
                        cr.pieces.sort_by_key(|p| p.due);
                        cr.take = Vec::new();
                        cr.col_top = HashMap::new();
                        cr.open = Default::default();
                        cr.stage = CraterStage::Ready;
                        continue;
                    }
                    let (c, x, q, zm) = cr.take[cr.i];
                    cr.i += 1;
                    let (after, from, vel, lead, dome, _f) = self.crater_flight(cr, c, x, q, zm);
                    let p = mid(c);
                    cr.cells.insert(c);
                    // Its leaf of the world generated now, a budget's worth
                    // at a time, not by the first of it lifted (dozens of
                    // leaves at once for a big crater).
                    let fresh = if self.world.generate_leaf(c.0, c.1) { FRESH_LEAF } else { 0 };
                    *budget = budget.saturating_sub(3 + WORK_LOOK + fresh);
                    // A small crater throws its ground cell by cell; a big
                    // one in clumps, a square of it at a time (those of its
                    // cells that go in the same tick, up to CLUMP_MAX).
                    let open = if cr.side > 1.0 {
                        let key = (after, (x / cr.side).floor() as i64, ((cr.top - len(p)) / cr.side).floor() as i64);
                        match cr.open.get(&key) {
                            Some(&i) if cr.pieces[i].cells.len() < crate::bodies::CLUMP_MAX => Some(i),
                            _ => {
                                cr.open.insert(key, cr.pieces.len());
                                None
                            }
                        }
                    } else {
                        None
                    };
                    let i = match open {
                        Some(i) => {
                            let pc = &mut cr.pieces[i];
                            pc.cells.push(c);
                            pc.from = (pc.from.0 + from.0, pc.from.1 + from.1);
                            pc.vel = (pc.vel.0 + vel.0, pc.vel.1 + vel.1);
                            pc.lead += lead;
                            pc.at = (pc.at.0 + p.0, pc.at.1 + p.1);
                            pc.dome = (pc.dome.0 + dome.0, pc.dome.1 + dome.1);
                            i
                        }
                        None => {
                            cr.pieces.push(Ejecta { at: p, dome, ..Ejecta::thrown(after, vec![c], from, vel, lead) });
                            cr.pieces.len() - 1
                        }
                    };
                    // Hard rock the loosened column holds in big pieces
                    // (the rays never reach this far up, so only the
                    // column's rule can hold it): also kept by piece, with
                    // the clump it is in, as some pieces are taken out of
                    // their clumps to be thrown out whole (`crater_chunks`).
                    let m = self.world.material(c.0, c.1);
                    let rock = m != VACUUM && !flora(self, m) && !self.loose.contains(&c) && self.world.planet.mats.get(m).state == State::Solid;
                    if let Some(key) = rock.then(|| column_piece(c, blast_hardness(self, m), cr.blast)).flatten() {
                        cr.held.entry(key).or_default().push((i, Ejecta { at: p, dome, ..Ejecta::thrown(after, vec![c], from, vel, lead) }));
                    }
                }
                CraterStage::Ready => return,
            }
        }
    }

    /// The screen's block over a crater (see `Crater::block`).
    fn crater_block(&self, cr: &Crater) -> i64 {
        cr.block.unwrap_or_else(|| self.sandbox.detail(cell_of((cr.a0.cos() * cr.g0, cr.a0.sin() * cr.g0))))
    }

    /// Whether a crater just looked along is big enough, or seen from far
    /// enough out, to be worked out in blocks (Benjamin, 1 Dec: a level of
    /// detail for ever bigger chunks of ground; the eye can only take in so
    /// much). Its clumps' side is then set from how many cells it has (about
    /// CRATER_PIECES pieces at most, up to CLUMP_SIDE) and the screen's block
    /// over it (about a pixel), and it goes to `CraterStage::Blocks`. Cell
    /// by cell, a 1 Gt crater's 1.9 million cells took some 40 s to work out
    /// before its dome could rise.
    fn crater_coarse(&self, cr: &mut Crater) {
        // (In blocks, the whole bowl, however deep: a block's cells are
        // found for a block's work. Its share of the depth, set to keep a
        // crater looked at cell by cell to about CRATER_MAX cells, left a
        // 10 Gt crater shallow, the rest of its bowl lying as rubble.)
        let share = if cr.share < 1.0 && self.crater_side_for(cr, 1.0) >= CRATER_BLOCK_SIDE { 1.0 } else { cr.share };
        let deep = |c: &(f64, f64, f64)| (share * c.2.max(1.0)).min(c.2).max(0.0);
        let est: f64 = cr.cols.iter().map(|c| deep(c) * 0.7).sum();
        let mut side = 1usize;
        while side < CLUMP_SIDE && est > (CRATER_PIECES * side * side) as f64 {
            side += 1;
        }
        side = side.max((self.crater_block(cr).max(0) as usize).min(CLUMP_SIDE_FAR));
        if side < CRATER_BLOCK_SIDE || cr.cols.is_empty() {
            return;
        }
        cr.share = share;
        cr.side = side as f64;
        cr.spread = (est / (CRATER_LIFT_PER_S * (side as f64 / 4.0))).max(0.6);
        // Its top and how far down it reaches, and each column's top (as the
        // Tops stage finds them from the cells).
        let top = cr.cols.iter().map(|c| c.1).fold(f64::MIN, f64::max);
        let bottom = cr.cols.iter().map(|c| c.1 - deep(c)).fold(f64::MAX, f64::min);
        cr.top = top;
        cr.span = (top - bottom).max(1.0);
        let tops: Vec<(i64, f64)> = cr.cols.iter().map(|c| ((c.0 / 0.7).round() as i64, c.1 - 0.5)).collect();
        cr.col_top.extend(tops);
        cr.i = 0;
        cr.stage = CraterStage::Blocks;
    }

    /// The side of the clumps a crater would be thrown in, all of its depth
    /// down to `share` of it (see `crater_coarse`).
    fn crater_side_for(&self, cr: &Crater, share: f64) -> usize {
        let est: f64 = cr.cols.iter().map(|c| (share * c.2.max(1.0)).min(c.2).max(0.0) * 0.7).sum();
        let mut side = 1usize;
        while side < CLUMP_SIDE && est > (CRATER_PIECES * side * side) as f64 {
            side += 1;
        }
        side.max((self.crater_block(cr).max(0) as usize).min(CLUMP_SIDE_FAR))
    }

    /// A big crater's ground worked out a strip of blocks at a time (each
    /// strip `side` m across, cut into blocks `side` m deep): each cell in
    /// it found once (by where it lies across and how deep under its
    /// column's ground, so each falls in one block, none missed or taken
    /// twice), and each block thrown as one clump, how it flies worked out
    /// once for its middle (`crater_flight`). The ground it covers is made
    /// first, on all cores (`World::prepare_leaves`). Returns false once all
    /// strips are done.
    fn crater_blocks(&mut self, cr: &mut Crater, budget: &mut u64) -> bool {
        let flora = |s: &Self, m: MatId| s.units.is_flora.get(m as usize).copied().unwrap_or(false);
        let sd = cr.side;
        let n = cr.cols.len();
        let xs = cr.cols[0].0;
        let xe = cr.cols[n - 1].0;
        let share = cr.share;
        let deep = |c: &(f64, f64, f64)| (share * c.2.max(1.0)).min(c.2).max(0.0);
        let col_of = |x: f64| ((((x - xs) / 0.7).round()).max(0.0) as usize).min(n - 1);
        while *budget > 0 {
            let x0 = xs - 0.35 + cr.i as f64 * sd;
            if x0 > xe + 0.35 {
                return false;
            }
            cr.i += 1;
            let x1 = x0 + sd;
            let (k0, k1) = (col_of(x0 + 0.35), col_of(x1 - 0.35));
            let mut work = 40u64;
            // The plants standing on it.
            let mut plants: Vec<(i64, i64)> = Vec::new();
            for k in k0..=k1 {
                let (x, gr, _) = cr.cols[k];
                let ang = cr.a0 + x / cr.g0;
                let (found, w) = self.plants_over((ang.cos(), ang.sin()), gr, &mut cr.seen);
                work += w;
                for (c, _) in found {
                    plants.push(c);
                    cr.plants.push(c);
                }
            }
            // The cells it covers: a box round its corners.
            let (mut gmin, mut gmax, mut dd) = (f64::MAX, f64::MIN, 0.0f64);
            for c in &cr.cols[k0..=k1] {
                gmin = gmin.min(c.1);
                gmax = gmax.max(c.1);
                dd = dd.max(deep(c));
            }
            let (mut bx0, mut bx1, mut by0, mut by1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            for x in [x0, x1] {
                let a = cr.a0 + x / cr.g0;
                for r in [gmin - dd - 2.0, gmax + 1.0] {
                    let (px, py) = (a.cos() * r, a.sin() * r);
                    bx0 = bx0.min(px);
                    bx1 = bx1.max(px);
                    by0 = by0.min(py);
                    by1 = by1.max(py);
                }
            }
            let (bx0, bx1, by0, by1) = (bx0.floor() as i64 - 1, bx1.ceil() as i64 + 1, by0.floor() as i64 - 1, by1.ceil() as i64 + 1);
            {
                let mut probe = Vec::new();
                let mut y = by0;
                while y <= by1 + 31 {
                    let mut x = bx0;
                    while x <= bx1 + 31 {
                        probe.push((x.min(bx1), y.min(by1)));
                        x += 32;
                    }
                    y += 32;
                }
                let fresh = probe.iter().filter(|c| self.world.dense_leaf(c.0, c.1).is_none()).count() as u64;
                self.world.prepare_leaves(&probe);
                work += fresh * (FRESH_LEAF / 16);
            }
            let rows = ((dd / sd).floor() as usize) + 1;
            let mut blocks: Vec<Vec<(i64, i64)>> = vec![Vec::new(); rows];
            let (pi, tau) = (std::f64::consts::PI, std::f64::consts::TAU);
            for cy in by0..=by1 {
                for cx in bx0..=bx1 {
                    let p = mid((cx, cy));
                    let da = (p.1.atan2(p.0) - cr.a0 + pi).rem_euclid(tau) - pi;
                    let x = da * cr.g0;
                    if x < x0 || x >= x1 {
                        continue;
                    }
                    let col = cr.cols[col_of(x)];
                    let z = col.1 - 0.5 - len(p);
                    if z < -0.5 || z > deep(&col) + 0.35 {
                        continue;
                    }
                    // (The bottom edge frayed.)
                    if z > col.2 - 1.5 && crate::noise::unit(hash(cr.blast, cx, cy, 0xC3)) < 0.5 {
                        continue;
                    }
                    let m = self.world.material(cx, cy);
                    if m == VACUUM {
                        continue;
                    }
                    if z < 0.7 || flora(self, m) {
                        cr.plants.push((cx, cy));
                    }
                    blocks[((z.max(0.0) / sd) as usize).min(rows - 1)].push((cx, cy));
                }
            }
            work += ((bx1 - bx0 + 1) * (by1 - by0 + 1)) as u64 / 4;
            if let Some(b) = blocks.iter_mut().find(|b| !b.is_empty()) {
                b.extend(plants);
            }
            // Each block one clump (split should it have more cells than a
            // clump may carry), flying as its middle does.
            let xm = 0.5 * (x0 + x1);
            let colm = cr.cols[col_of(xm)];
            let am = cr.a0 + xm / cr.g0;
            for (r, cells) in blocks.into_iter().enumerate() {
                if cells.is_empty() {
                    continue;
                }
                let zm = (r as f64 + 0.5) * sd;
                let rm = colm.1 - 0.5 - zm.min(deep(&colm));
                let c = cell_of((am.cos() * rm, am.sin() * rm));
                let q = (zm / colm.2.max(1.0)).min(1.0);
                let (after, from, vel, lead, dome, _) = self.crater_flight(cr, c, xm, q, zm);
                let at = mid(c);
                for part in cells.chunks(crate::bodies::CLUMP_MAX) {
                    let k = part.len() as f64;
                    for &q in part {
                        cr.cells.insert(q);
                    }
                    work += part.len() as u64 / 2;
                    cr.pieces.push(Ejecta { at: (at.0 * k, at.1 * k), dome: (dome.0 * k, dome.1 * k), ..Ejecta::thrown(after, part.to_vec(), (from.0 * k, from.1 * k), (vel.0 * k, vel.1 * k), lead * k) });
                }
            }
            *budget = budget.saturating_sub(work);
        }
        true
    }

    /// How a crater's ground at cell `c` (`x` m across from its middle, `q`
    /// its share of the depth there, `zm` m deep) flies: the tick after the
    /// crater goes that it is lifted, where from, how fast, how far along its
    /// way it starts (s), how fast it rises with the dome first, and how far
    /// out from the middle it is (0 to 1). For a cell or, at a coarse level
    /// of detail, for a block of them by its middle cell (see `crater_blocks`).
    fn crater_flight(&self, cr: &Crater, c: (i64, i64), x: f64, q: f64, zm: f64) -> (u64, (f64, f64), (f64, f64), f64, (f64, f64), f64) {
        let (wl, wr, slope) = (cr.wl, cr.wr, cr.slope);
        let k = (1.0 + slope * slope).sqrt();
        let u = |k: u64| crate::noise::unit(hash(cr.blast, c.0, c.1, 0xC0 + k));
        let f = (if x < 0.0 { -x / wl } else { x / wr }).min(1.0);
        let sgn = if x.abs() < 0.5 { if u(0) < 0.5 { -1.0 } else { 1.0 } } else { x.signum() };
        // Steep in the middle, about 45 degrees at the rim, and
        // always steeper than the crater's wall beside it (thrown
        // flatter, most of a big crater hit its own wall and fell
        // back in).
        let wall = (2.0 * cr.dmax * f / (if x < 0.0 { wl } else { wr })).atan().to_degrees() * 1.15;
        // (A kinetic strike's: flatter downrange, steeper up: see
        // KINETIC_TILT.)
        let down = sgn * cr.lean;
        let th = (82.0 - 40.0 * f - KINETIC_TILT * down).max(wall + 12.0).min(86.0);
        let th = (th + (u(1) - 0.5) * 12.0).clamp(wall + 6.0, 89.0);
        // That is measured from the slope; over the true level,
        // the ground it flies over rises at `rise` (uphill, the
        // slope's own angle; downhill, less than level). Kept
        // under 80 degrees over the level (steeper on the uphill
        // side of a hillside, it went up nearly straight and came
        // down in the crater), and under 88 even where its wall
        // is steeper than that.
        let rise = slope.atan().to_degrees() * sgn;
        let th = th.min((80.0 - rise).max(wall + 6.0)).min(88.0 - rise).to_radians();
        let (rise, lift) = (rise.to_radians(), th + rise.to_radians());
        // Fast in the middle, slower towards the rim
        // (EJECTA_RIM_SHARE), the deep ground slower again.
        let w = if x < 0.0 { wl } else { wr };
        let fast = 35.0 * cr.pw * self.spectacle(crate::spectacle::Part::EjectaSpeed);
        let fall = fast * (EJECTA_RIM_SHARE + (1.0 - EJECTA_RIM_SHARE) * (1.0 - f).powf(1.5)) * (1.0 - 0.45 * q) * (0.85 + 0.3 * u(2));
        // But never too slow to get past the rim over the ground
        // as it really lies (the rule above is for level ground:
        // on the uphill side of a hillside the slow ground came
        // down short, back in the crater). Over ground rising at
        // `rise`, thrown at `lift` over the level, it comes down
        // 2 v^2 cos(lift) sin(lift - rise) / (g cos(rise))
        // across (measured level, as the crater's own across
        // is); it should get 10% past the rim, and a metre.
        // (A crater bigger than today's (the lever's `crater`), out over
        // the ground round it too, up to two and a half radii from its middle, a
        // blanket thinning outwards: the cratering shots' lip is about
        // a quarter of the crater's depth high, the rest spread round it.
        // Just past the rim, a real-sized crater's ground piled into
        // walls 50 to 70 m tall round a 55 m hole; 8 Dec.)
        let blanket = cr.blanket;
        // (Aimed: where it comes down is how far out, thinning outwards
        // to four radii. This is a slice of the world, so all of a hole's
        // ground lands on its two sides, not round a widening ring as a
        // real one's does: spread only to two radii it stood 40 to 48 m
        // tall.)
        let out = blanket * w * BLANKET_REACH * u(5).powf(BLANKET_POW);
        let reach = (w - x.abs()).max(0.0) * 1.1 + 1.0 + out;
        // Too steep to get past the rim even at the fastest the blast
        // throws, it is thrown flatter: at the steepest angle that clears
        // it at that speed (or, too far even for that, at the angle that
        // carries furthest). The crater dug is the table's apparent one, its
        // fallback already counted, so none of it may come back down in the
        // hole: thrown at 82 to 89 degrees at 41 m/s, a 10 kt charge's
        // middle came down 24 m out and stood as a cone 16 to 29 m over the
        // floor (the critics, 8 Dec). Over ground rising at `rise`, at
        // `lift` over the level it lands v^2 (sin(2 lift - rise) - sin rise)
        // / (g cos rise) across.
        let (th, lift) = {
            let s = cr.pull * 1.21 * reach * rise.cos() / (fast * fast).max(1e-9) + rise.sin();
            let steepest = if s < 1.0 { 0.5 * (std::f64::consts::PI - s.asin() + rise) } else { 0.5 * (std::f64::consts::FRAC_PI_2 + rise) };
            if steepest < lift { (steepest - rise, steepest) } else { (th, lift) }
        };
        let need = (cr.pull * reach * rise.cos() / (2.0 * lift.cos().max(0.02) * th.sin().max(0.02))).sqrt();
        let v0 = fall.max(1.1 * need).min(fast);
        let v = v0 + (1.1 * need - v0) * blanket;
        // (A kinetic strike's: faster downrange, much slower up, where a
        // shallow one throws next to nothing: see KINETIC_THROW.)
        let v = if down > 0.0 { v * (1.0 + KINETIC_THROW[0] * down) } else { v * (1.0 + KINETIC_THROW[1] * down - KINETIC_THROW[2] * down * down).max(0.1) };
        let p = mid(c);
        let pr = len(p).max(1.0);
        let (ux, uy) = (p.0 / pr, p.1 / pr);
        // Square to the ground: its normal and its line across.
        let nrm = ((ux + uy * slope) / k, (uy - ux * slope) / k);
        let tan = (-nrm.1, nrm.0);
        let (vn, vt) = (v * th.sin(), sgn * v * th.cos());
        let vel = (nrm.0 * vn + tan.0 * vt, nrm.1 * vn + tan.1 * vt);
        // The top layer lifts off first, the deeper ground after
        // it, layer by layer (each on its way before the one under
        // it goes: a jumbled order threw cells into the ground
        // still over them, and the crater filled back in).
        let after = self.ticks(0.08 + cr.spread * ((cr.top - len(p)) / cr.span).clamp(0.0, 1.0));
        // It flies from the crater's mouth, over the top of its
        // column (a piece flown from down in the hole could snag on
        // a bit left standing or a pocket something fell into, and
        // drop back in; flown all from one height, pieces caught
        // on each other).
        let up_by = (cr.col_top.get(&((x / 0.7).round() as i64)).copied().unwrap_or(cr.top) - len(p) + 1.5).max(1.5);
        let from = (p.0 + nrm.0 * up_by, p.1 + nrm.1 * up_by);
        // And it starts as far along its way as it is deep under
        // its column's top (the time that takes), so a column
        // flies off as a stream as long as it was deep; at most
        // half way to the top of its path.
        let rise_v = (vel.0 * ux + vel.1 * uy).max(0.0);
        let lead = ((up_by - 1.5).max(0.0) / v.max(1e-3)).min(0.5 * rise_v / cr.pull.max(1e-6));
        // Before that, from when the shock reaches it, it rises
        // with the dome over the charge from where it lies: the
        // top of each column as fast as the ground jumps there,
        // the middle fastest, and straight up (the jump leans out
        // only some 10 degrees over the crater; leaning, a big
        // dome's edge ran into the slope beside it). The deeper,
        // a little slower (`DOME_SWELL`): the ground swells and
        // loosens as it rises, the gas under it (risen all as
        // one, it lifted out as a plug, flat underneath, over an
        // empty bowl, 27 Nov; the bottom standing still, it
        // pulled apart into stripes, 30 Nov).
        let dome = if cr.v0 > 0.0 {
            let (u, v) = (unit_of(p), {
                // (Slower by as much as opens it up a share of
                // how deep it lies by the time the dome bursts.)
                // (Held at its edge, where it joins the ground
                // round the crater, so it bulges up as a
                // blister, not lifts off as a slab.)
                // (Never so fast that its middle stands more than
                // DOME_RISE_MAX of the crater's half width over the ground
                // when it bursts: at its jump's speed for the whole of a big
                // charge's long rise, a 10 Gt dome stood up as a spire
                // taller than it was wide, 1 Dec.)
                let most = if cr.rise_s >= DOME_CAP_FROM_S { DOME_RISE_MAX * 0.5 * (cr.wl + cr.wr) / cr.rise_s } else { f64::MAX };
                let top = (DOME_SHARE * spall_v(cr.v0, cr.depth, x)).min(most) * (1.0 - f * f).max(0.15);
                (top - DOME_SWELL * zm.max(0.0) / cr.rise_s).max(0.3 * top)
            });
            (u.0 * v, u.1 * v)
        } else {
            (0.0, 0.0)
        };
        (after, from, vel, lead, dome, f)
    }
    /// A worked-out crater's held pieces (see `column_piece`): each with
    /// enough cells joined up in the crater to make a rock body
    /// (`island_min_cells`) and no more than a tumbling one may have
    /// (`island_max_cells`), the first CHUNKS_MAX to go, is taken out of the
    /// clumps its cells were in, to be thrown out whole when its lowest
    /// layer goes. By then the ground beside it and over its foot has gone,
    /// so it moves off only away from what is left. (Thrown when its top
    /// layer went, it flew out sideways into the ground still standing
    /// beside its lower part.) It flies from where it lies, the way the
    /// ground there flies but at CHUNK_SHARE of the speed the crater's
    /// middle flies at, slower the bigger it is. A piece cut in two (by the
    /// sapper's shaft up the crater's middle, or the crater's frayed bottom
    /// edge) goes as two, each if it is big enough; the rest of it flies in
    /// its clumps with the crater's other ground. Called before the clumps'
    /// sums are made means; returns the pieces thrown whole.
    fn crater_chunks(&self, cr: &mut Crater, budget: &mut u64) -> Vec<Ejecta> {
        let least = self.world.planet.mats.physics.island_min_cells.max(1);
        // (No bigger than a tumbling body may be: see `Bodies::throw_chunk`.)
        let most = self.world.planet.mats.physics.island_max_cells.max(least);
        let mut work = 0u64;
        // Each piece's joined-up parts big enough to go: (when its top goes,
        // its cells with the clump each is in).
        let mut parts: Vec<(u64, Vec<(usize, Ejecta)>)> = Vec::new();
        for list in std::mem::take(&mut cr.held).into_values() {
            work += 8 * list.len() as u64;
            let at: HashMap<(i64, i64), usize> = list.iter().enumerate().map(|(k, e)| (e.1.cells[0], k)).collect();
            let mut list: Vec<Option<(usize, Ejecta)>> = list.into_iter().map(Some).collect();
            let mut done = vec![false; list.len()];
            for s in 0..list.len() {
                if done[s] {
                    continue;
                }
                done[s] = true;
                let mut here = vec![s];
                let mut k = 0;
                while k < here.len() {
                    let c = list[here[k]].as_ref().map_or((0, 0), |e| e.1.cells[0]);
                    k += 1;
                    for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if let Some(&n) = at.get(&(c.0 + d.0, c.1 + d.1)) {
                            if !done[n] {
                                done[n] = true;
                                here.push(n);
                            }
                        }
                    }
                }
                if here.len() >= least && here.len() <= most {
                    let part: Vec<(usize, Ejecta)> = here.iter().filter_map(|&k| list[k].take()).collect();
                    parts.push((part.iter().map(|e| e.1.due).min().unwrap_or(0), part));
                }
            }
        }
        // (Stable: in the order of their keys, among those due together.)
        parts.sort_by_key(|p| p.0);
        let mut whole = Vec::new();
        for (_, part) in parts.into_iter().take(self.chunks_max()) {
            let n = part.len() as f64;
            let (mut at, mut sum, mut due, mut dome) = ((0.0, 0.0), (0.0, 0.0), 0, (0.0, 0.0));
            for (i, e) in &part {
                let c = e.cells[0];
                // Out of its clump (left empty, the clump is dropped below).
                let pc = &mut cr.pieces[*i];
                pc.cells.retain(|&q| q != c);
                pc.from = (pc.from.0 - e.from.0, pc.from.1 - e.from.1);
                pc.vel = (pc.vel.0 - e.vel.0, pc.vel.1 - e.vel.1);
                pc.lead -= e.lead;
                pc.at = (pc.at.0 - e.at.0, pc.at.1 - e.at.1);
                pc.dome = (pc.dome.0 - e.dome.0, pc.dome.1 - e.dome.1);
                let p = mid(c);
                at = (at.0 + p.0 / n, at.1 + p.1 / n);
                sum = (sum.0 + e.vel.0, sum.1 + e.vel.1);
                dome = (dome.0 + e.dome.0 / n, dome.1 + e.dome.1 / n);
                due = due.max(e.due);
            }
            work += 40 * part.len() as u64;
            let mut cells: Vec<(i64, i64)> = part.iter().map(|e| e.1.cells[0]).collect();
            cells.sort_unstable();
            let c = cells[0];
            let u = |k: u64| crate::noise::unit(hash(cr.blast, c.0, c.1, 0xC4A0 + k));
            let v = CHUNK_SHARE * 35.0 * cr.pw * (0.7 + 0.6 * u(0)) * (60.0 / n).sqrt().clamp(0.6, 1.2);
            let l = sum.0.hypot(sum.1).max(1e-9);
            // (Each cell as it would have flown, kept should the piece not
            // be able to go whole when its time comes: see `blast_tick`.)
            let each = part.into_iter().map(|e| e.1).collect();
            whole.push(Ejecta { whole: true, each, dome, ..Ejecta::thrown(due, cells, at, (sum.0 / l * v, sum.1 / l * v), (u(1) - 0.5) * 1.2) });
        }
        cr.pieces.retain(|p| !p.cells.is_empty());
        *budget = budget.saturating_sub(work + cr.pieces.len() as u64 / WORK_PASS);
        whole
    }

    /// A worked-out crater is thrown: its cells queued to be lifted and
    /// thrown from now on, a layer at a time (see `blast_tick`); with `dome`
    /// (the blast's name and when the dome began to rise, game s), rising
    /// with the dome over the charge until it bursts. Returns the cells.
    pub(super) fn crater_throw(&mut self, cr: Crater, dome: Option<(u32, f64)>) -> crate::swarm::CellBits {
        let now = self.tick;
        self.last_crater = (cr.cells.len(), cr.dmax);
        let (key, rise_t) = dome.unwrap_or((0, 0.0));
        self.eject.extend(cr.pieces.into_iter().map(|mut p| {
            for q in p.each.iter_mut() {
                q.key = key;
                q.rise_t = rise_t;
            }
            Ejecta { due: now + p.due, key, rise_t, ..p }
        }));
        cr.cells
    }

    /// The rock round a blast cracked by its shock, shell by shell (each
    /// from `lo` to `hi` m from the charge) (Benjamin, 26 Nov: the shockwave should
    /// crack and frack more): past where each ray stopped breaking rock,
    /// `CRACK_REACH` blast radii further, and either side of the loosened
    /// column (more widely near the surface, where the ground lifts), the
    /// rock is cracked into blocks: small near, bigger further out, fewer the
    /// further out, more in hard brittle rock. A cracked cell is cut in half
    /// the time (`fracture_dig`); the blocks' edges show as cracks. (Further
    /// out still, the thin far zone: `blast_far_cracks`.) Returns the work
    /// done. Many shells at once (`shells`, in order): the cells of each
    /// found in turn, what
    /// becomes of each decided on all cores, then written in order (one by
    /// one, the cracks were half a big blast's front work: 2 Dec).
    fn blast_cracks_many(&mut self, j: &mut BlastJob, shells: &[(f64, f64)]) -> u64 {
        let (at, r, lt, height, up, side, ground_h) = (j.at, j.r, j.lt, j.height, j.up, j.side, j.ground_h);
        let mut all = std::mem::take(&mut j.cells);
        all.clear();
        let mut work = 0u64;
        let mut shell = Vec::new();
        for &(lo, hi) in shells {
            if hi <= 0.0 {
                continue;
            }
            // Past where any ray's cracks reach, only either side of the column.
            let past_rays = j.ray_end.is_some_and(|e| lo >= e);
            let band = |h: f64| {
                if !past_rays {
                    return f64::INFINITY;
                }
                if height <= 0.0 || h < -0.5 * r || h > height + 2.0 {
                    return -1.0;
                }
                let f = (h / height).clamp(0.0, 1.0);
                r * (1.0 + (lt - 1.0) * f) + r * (0.35 + 0.65 * f)
            };
            // (Nor past the band's far corners: the front runs on that far for
            // the far zone's cracks, and walking the rows of its empty shells
            // here cost a big blast's last tick some 8 ms.)
            if past_rays && (height <= 0.0 || lo > (height + 2.0).hypot(r * (lt + 1.0))) {
                continue;
            }
            // Past the rays' cracks, and far enough out that nothing below the
            // charge is beside the column, the band either side of it lies
            // within asin(widest / lo) of straight up: only that wedge of the
            // shell is walked (late in a big blast, a quarter of it or less).
            let wedge = (past_rays && lo >= 1.5 * r).then(|| {
                let s = ((r * lt + r) / lo).min(1.0);
                let c = (1.0 - s * s).sqrt();
                let e1 = (up.0 * c - up.1 * s, up.0 * s + up.1 * c);
                let e2 = (up.0 * c + up.1 * s, -up.0 * s + up.1 * c);
                [(e1.1, -e1.0), (-e2.1, e2.0)]
            });
            shell_cells(&mut shell, at, lo, hi, wedge);
            work += shell.len() as u64 / WORK_PASS;
            for &c in &shell {
                let p = mid(c);
                let (dx, dy) = (p.0 - at.0, p.1 - at.1);
                // (Not over the ground over it: with no column too, or a blast
                // with none cracked only the rock under its charge's level.)
                let h = dx * up.0 + dy * up.1;
                // (Its outer edge ragged and thinning: cracked evenly to a
                // line, each side of the column stood as a straight band of
                // speckle from the charge to the ground: "underground
                // streaks", Benjamin, 4 Dec.)
                let s = (dx * side.0 + dy * side.1).abs();
                let bw = band(h);
                if h > ground_h + 1.0 || s > bw {
                    continue;
                }
                if bw.is_finite() {
                    let edge = 0.45 * bw;
                    let lump = crate::noise::value(j.blast ^ 0xBA4D, p.0 / (0.3 * r).max(2.0), p.1 / (0.3 * r).max(2.0));
                    let k = ((bw - s) / edge.max(1e-6)).min(1.0) * (0.55 + 0.9 * lump);
                    if crate::noise::unit(hash(j.blast, c.0, c.1, 0xED6E)) > k {
                        continue;
                    }
                }
                all.push(c);
            }
        }
        if all.is_empty() {
            j.cells = all;
            return work;
        }
        work += all.len() as u64;
        // (The blocks' sites round them worked out first, so each thread
        // only reads them.)
        for b in j.blocks.iter_mut() {
            b.make_for(&all);
        }
        // What becomes of each: 0 nothing, 1 cracked, 2 cracked and seen
        // to be (on its block's edge); and whether it was looked at.
        use rayon::prelude::*;
        let me: &Sim = self;
        let jr: &BlastJob = j;
        let what: Vec<(u8, bool)> = all
            .par_iter()
            .with_min_len(1024)
            .map(|&c| {
                let p = mid(c);
                let (t, _) = jr.crack_t(p);
                if t >= 1.0 {
                    return (0, false);
                }
                let blocks = &jr.blocks[((t * 4.0) as usize).min(3)];
                let (id, roll) = blocks.of_made(c.0, c.1);
                let near = (1.0 - t).powf(0.8);
                // Not cracked even if it were the hardest rock: no need to
                // look at what it is (asking the world is the dear part).
                if roll >= (near * (0.45 + 0.75 * 0.95)).min(1.0) || jr.broken.contains(&c) || me.loose.contains(&c) {
                    return (0, false);
                }
                let m = me.world.material(c.0, c.1);
                if m == VACUUM || me.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    return (0, true);
                }
                let mat = me.world.planet.mats.get(m);
                if mat.state != State::Solid {
                    return (0, true);
                }
                let hd = (mat.hardness as f64 / 10.0).clamp(0.05, 0.95);
                if roll >= (near * (0.45 + 0.75 * hd)).min(1.0) {
                    return (0, true);
                }
                let edge = (blocks.of_made(c.0 + 1, c.1).0 != id || blocks.of_made(c.0, c.1 + 1).0 != id) && crate::noise::unit(hash(jr.blast, c.0, c.1, 72)) < 0.9 - 0.4 * t;
                (if edge { 2 } else { 1 }, true)
            })
            .collect();
        let mut looks = Vec::new();
        for (&c, &(k, looked)) in all.iter().zip(&what) {
            work += if looked { WORK_LOOK } else { 0 };
            // (Newly cracked only: what an earlier blast held or cracked
            // keeps its look.)
            if k == 0 || !self.fractured.insert(c) {
                continue;
            }
            self.units.cracked += 1;
            work += WORK_CHANGE;
            if k == 2 {
                looks.push(c);
            }
        }
        if !looks.is_empty() {
            self.world.set_looks(&looks, Look::CRACKED);
        }
        j.cells = all;
        work
    }

    /// The far cracked zone (CRACK_FAR), out to `hi` m from the charge:
    /// past the rock cracked all through into blocks, the shock cracks it
    /// more and more thinly. Decided a block at a time, not a cell at a
    /// time (out there a cell-by-cell walk would look at ten times as many
    /// cells as it cracks): each block whose turn has come cracks or not,
    /// and only along the edges of those that do are cells looked at.
    /// Returns the work done.
    fn blast_far_cracks(&mut self, j: &mut BlastJob, hi: f64) -> u64 {
        let mut work = 0;
        // On the first shell, every block that might crack is listed, in
        // the order the front reaches it.
        let mut q = match j.far.take() {
            Some(q) => q,
            None => {
                let mut q = Vec::new();
                for b in 0..3 {
                    let size = j.far_blocks[b].size;
                    let (lo, top) = j.far_range[b];
                    let (i0, i1) = (((j.at.0 - top) / size).floor() as i64, ((j.at.0 + top) / size).floor() as i64);
                    let (k0, k1) = (((j.at.1 - top) / size).floor() as i64, ((j.at.1 + top) / size).floor() as i64);
                    for i in i0..=i1 {
                        for k in k0..=k1 {
                            let [px, py, _] = j.far_blocks[b].site(i, k);
                            let d = (px - j.at.0).hypot(py - j.at.1);
                            if d >= lo && d <= top {
                                q.push(FarBlock { due: d + 2.9 * size + 3.0, d, b: b as u8, i, k });
                            }
                        }
                    }
                    work += ((i1 - i0 + 1) * (k1 - k0 + 1)) as u64;
                }
                q.sort_by(|x, y| y.due.total_cmp(&x.due).then((y.b, y.i, y.k).cmp(&(x.b, x.i, x.k))));
                work += q.len() as u64;
                q
            }
        };
        // Once all the rays are done, the blocks too far out to crack are
        // dropped, so the front need not run on to where the farthest a ray
        // could have reached would have put them.
        if !j.far_pruned {
            if j.ray_end.is_some() {
                // (The far zone reaches no further out than in even rock.)
                let out = j.stop.iter().fold(0.0f64, |a, &b| a.max(b)) + j.r * (CRACK_REACH + CRACK_FAR);
                let sizes = [0, 1, 2].map(|b| j.far_blocks[b].size);
                work += q.len() as u64;
                q.retain(|f| f.d <= out + 1.42 * sizes[f.b as usize]);
                j.far_pruned = true;
            }
        }
        while q.last().is_some_and(|f| f.due <= hi) {
            let f = q.pop().unwrap();
            work += self.far_block(j, f);
        }
        j.far = Some(q);
        work
    }

    /// Whether block (i, k) of far pattern `b` cracks (see `far_judged`),
    /// kept the first time it is asked, so it is the same whenever it is
    /// asked again (what is at its site may change in between: the crater
    /// lifted out, or a cutter digging). Returns that and the work done.
    fn far_cracked(&self, j: &mut BlastJob, b: usize, i: i64, k: i64) -> (bool, u64) {
        if let Some(&yes) = j.far_seen.get(&(b as u8, i, k)) {
            return (yes, 1);
        }
        let (yes, work) = self.far_judged(j, b, i, k);
        j.far_seen.insert((b as u8, i, k), yes);
        (yes, work + 1)
    }

    /// Whether block (i, k) of far pattern `b` cracks: more often nearer the
    /// inner edge of the far zone and in harder rock (judged by what is at
    /// its site; in the air or in water, as middling rock), never outside
    /// its pattern's third of the zone (and the reach of its blocks past
    /// it). Returns that and the work done.
    fn far_judged(&self, j: &mut BlastJob, b: usize, i: i64, k: i64) -> (bool, u64) {
        let [px, py, roll] = j.far_blocks[b].site(i, k);
        let (lo, top) = j.far_range[b];
        let d = (px - j.at.0).hypot(py - j.at.1);
        if d < lo || d > top {
            return (false, 1);
        }
        let u = j.far_u((px, py));
        let spill = 1.42 * j.far_blocks[b].size / (j.r * FAR_W);
        if u < b as f64 / 3.0 - spill || u > (b + 1) as f64 / 3.0 + spill {
            return (false, 1);
        }
        // Coming in over the near zone's end (FAR_IN), then fewer further
        // out, slowly at first (as their edges crack less often too, and
        // their blocks grow); more of them for a bigger blast's bigger
        // blocks (as many times as they are bigger than at 10 kt), up to
        // three in four.
        let grow = j.far_blocks[0].size / FAR_SIZES[0];
        let u = u.clamp(0.0, 1.0);
        let p = (FAR_SHARE * grow).min(0.75) * (1.0 - u).sqrt() * (u / FAR_IN).min(1.0);
        // (Not cracked even in the hardest rock: no need to ask the world.)
        if roll >= p * (0.45 + 0.75 * 0.95) {
            return (false, 1);
        }
        let c = cell_of((px, py));
        let m = self.world.material(c.0, c.1);
        let hd = match (m != VACUUM).then(|| self.world.planet.mats.get(m)) {
            Some(mat) if mat.state == State::Solid => (mat.hardness as f64 / 10.0).clamp(0.05, 0.95),
            _ => 0.5,
        };
        (roll < p * (0.45 + 0.75 * hd), 1 + WORK_LOOK)
    }

    /// A block of the far cracked zone whose turn has come: if it cracks,
    /// its outline is found (a square round its site cut down by the line
    /// halfway to each neighbour's site), and some of its edges crack. An
    /// edge between two blocks that both crack is dealt with by the first of
    /// them in grid order only. Returns the work done.
    fn far_block(&mut self, j: &mut BlastJob, f: FarBlock) -> u64 {
        let (b, me) = (f.b as usize, (f.i, f.k));
        let (cracks, mut work) = self.far_cracked(j, b, f.i, f.k);
        if !cracks {
            return work;
        }
        let [px, py, _] = j.far_blocks[b].site(f.i, f.k);
        let w = 3.0 * j.far_blocks[b].size;
        let mut outline: Outline = vec![((px - w, py - w), None), ((px + w, py - w), None), ((px + w, py + w), None), ((px - w, py + w), None)];
        // (Its neighbours all lie within two squares of its own: there is a
        // site in every square, and a block reaches no further than 1.42
        // sides from its own site.)
        for di in -2..=2 {
            for dk in -2..=2 {
                if (di, dk) == (0, 0) {
                    continue;
                }
                let n = (f.i + di, f.k + dk);
                let [qx, qy, _] = j.far_blocks[b].site(n.0, n.1);
                clip_outline(&mut outline, ((px + qx) * 0.5, (py + qy) * 0.5), (qx - px, qy - py), n);
                work += 2;
            }
        }
        for e in 0..outline.len() {
            let (a, Some(n)) = outline[e] else { continue };
            let z = outline[(e + 1) % outline.len()].0;
            if (z.0 - a.0).hypot(z.1 - a.1) < 0.5 {
                continue;
            }
            if n < me {
                let (theirs, w) = self.far_cracked(j, b, n.0, n.1);
                work += w;
                if theirs {
                    continue;
                }
            }
            // Fewer of the edges further out.
            let (s0, s1) = if me < n { (me, n) } else { (n, me) };
            let ([ax, ay, _], [bx, by, _]) = (j.far_blocks[b].site(s0.0, s0.1), j.far_blocks[b].site(s1.0, s1.1));
            let u = j.far_u(((ax + bx) * 0.5, (ay + by) * 0.5)).clamp(0.0, 1.0);
            let key = hash(hash(j.blast, s0.0, s0.1, 0xFA0 + b as u64), s1.0, s1.1, 74);
            if crate::noise::unit(key) >= FAR_EDGE - 0.5 * u {
                continue;
            }
            // Bent a little at its middle, across it, so the cracks don't
            // run dead straight from corner to corner.
            let l = (bx - ax).hypot(by - ay).max(1e-9);
            let bend = (crate::noise::unit(hash(key, 0, 0, 75)) - 0.5) * 0.3 * (z.0 - a.0).hypot(z.1 - a.1);
            let m = ((a.0 + z.0) * 0.5 + (bx - ax) / l * bend, (a.1 + z.1) * 0.5 + (by - ay) / l * bend);
            work += self.far_crack_line(j, b, a, m) + self.far_crack_line(j, b, m, z);
        }
        work
    }

    /// The cells along a crack of the far zone from `a` to `z`, cracked
    /// where they are in pattern `b`'s third of the zone (outside the rock
    /// cracked all through, or in its faded end, FAR_FROM on), under the
    /// ground, and solid rock not already broken, loosened or cracked.
    /// Returns the work done.
    fn far_crack_line(&mut self, j: &BlastJob, b: usize, a: (f64, f64), z: (f64, f64)) -> u64 {
        let (lo, hi) = (b as f64 / 3.0, (b + 1) as f64 / 3.0);
        // (Steps of 0.7 m: no cell of the line is skipped over.)
        let n = ((z.0 - a.0).hypot(z.1 - a.1) / 0.7).ceil().max(1.0) as i64;
        let (mut work, mut last) = (0, None);
        for s in 0..=n {
            let f = s as f64 / n as f64;
            let c = cell_of((a.0 + (z.0 - a.0) * f, a.1 + (z.1 - a.1) * f));
            if last == Some(c) {
                continue;
            }
            last = Some(c);
            work += 1;
            let p = mid(c);
            if (p.0 - j.at.0) * j.up.0 + (p.1 - j.at.1) * j.up.1 > j.ground_h + 1.0 {
                continue;
            }
            let (t, tr) = j.crack_t(p);
            let u = far_u_of(tr);
            if t < FAR_FROM || u < lo || u >= hi || j.broken.contains(&c) || self.loose.contains(&c) {
                continue;
            }
            let m = self.world.material(c.0, c.1);
            work += WORK_LOOK;
            if m == VACUUM || self.units.is_flora.get(m as usize).copied().unwrap_or(false) || self.world.planet.mats.get(m).state != State::Solid {
                continue;
            }
            // (Newly cracked only: what an earlier blast held or cracked
            // keeps its look.)
            if !self.fractured.insert(c) {
                continue;
            }
            self.units.cracked += 1;
            work += WORK_CHANGE;
            self.world.set_look(c.0, c.1, Look::CRACKED);
        }
        work
    }

    /// Whether a blast blows a plume, once its rubble is all made: most
    /// blasts on screen find a way up. (Not where the ground over it was
    /// thrown out as a crater: a jet out of one hole beside the crater's even
    /// fan looked lopsided; Benjamin, 26 Nov.)
    fn plume_wanted(j: &BlastJob) -> bool {
        j.seen && !j.cratered && crate::noise::unit(hash(j.blast, 0, 0, 77)) < 0.9 && !j.rubble.is_empty()
    }

    /// A blast's rubble gone through for what its plume could blow out, from
    /// where `way` has got to while `budget` lasts: a random share of the
    /// rubble still lying where it broke, the same every run. (By now some
    /// of it may have settled away or been taken, and melt or other rubble
    /// come into its place: only loose rubble is blown out, never liquid
    /// that flowed in.) Returns whether it is all gone through. (Done all at
    /// once, a big blast's few hundred thousand cells of rubble took 15 to
    /// 45 ms.)
    fn plume_rubble(&self, j: &BlastJob, way: &mut WayUp, budget: &mut u64) -> bool {
        while way.next < j.rubble.len() {
            if *budget == 0 {
                return false;
            }
            let end = (way.next as u64).saturating_add((*budget / (1 + WORK_LOOK)).max(1)).min(j.rubble.len() as u64) as usize;
            for &c in &j.rubble[way.next..end] {
                if self.loose.contains(&c) && self.world.look(c.0, c.1) != Look::MELT {
                    way.pick.push((hash(j.blast, c.0, c.1, 13), c));
                }
            }
            *budget = budget.saturating_sub((1 + WORK_LOOK) * (end - way.next) as u64);
            way.next = end;
        }
        true
    }

    /// The plume blown out of the way up `way` found, of the rubble it
    /// picked (see `plume_wanted`, `plume_rubble`): the share of it that
    /// goes chosen first, then lifted out while `budget` lasts (each cell
    /// lifted opens the ground round it, which took up to 20 ms for a big
    /// blast's 500 all at once), each queued to fly when its turn in the
    /// stream comes, counted from when the plume began. Returns whether it
    /// is all blown out.
    fn blast_plume(&mut self, j: &BlastJob, way: &mut WayUp, budget: &mut u64) -> bool {
        let blast = j.blast;
        let Some(mouth) = way.mouth else { return true };
        if way.take.is_none() {
            let pick = &mut way.pick;
            *budget = budget.saturating_sub(pick.len() as u64);
            let share = 0.35 + 0.25 * crate::noise::unit(hash(blast, 0, 0, 7));
            let take = ((pick.len() as f64 * share).round() as usize).min(pick.len()).min(PLUME_MAX);
            // (The lowest hashes found without sorting them all.)
            if take < pick.len() {
                pick.select_nth_unstable(take);
                pick.truncate(take);
            }
            pick.sort_unstable();
            way.take = Some(take);
            way.start = self.tick;
        }
        let (pick, take) = (&way.pick, way.take.unwrap_or(0));
        if take == 0 {
            return true;
        }
        let pw = (0.8 + j.yield_kt.max(0.0).cbrt() * 0.35).min(4.0);
        // How long it pours out (the proving ground's plume).
        let dur = 0.6 + 0.35 * (j.yield_kt * 10.0 + 1.0).log10();
        if way.launched == 0 && self.plumes.len() < 100 {
            let m = mid(mouth);
            self.plumes.push((m.0, m.1, pw as f32));
        }
        let mu = unit_of(mid(mouth));
        let side = (-mu.1, mu.0);
        while way.launched < pick.len() && *budget > 0 {
            let k = way.launched;
            let (h, c) = pick[k];
            way.launched += 1;
            *budget = budget.saturating_sub(WORK_PLUME);
            // (Picked over a few ticks: looked at again.)
            if !self.loose.contains(&c) || self.world.look(c.0, c.1) == Look::MELT {
                continue;
            }
            let Some(m) = self.world.lift_cell(c.0, c.1) else { continue };
            self.cell_mined(c);
            self.undope(c, false);
            self.progress.remove(&c);
            self.reserved.remove(&c);
            self.open_cell(c);
            let vx = (crate::noise::unit(hash(h, k as i64, 1, 0)) - 0.5) * 16.0 * pw;
            let vy = (50.0 + 60.0 * crate::noise::unit(hash(h, k as i64, 2, 0))) * pw;
            let from = mid(mouth);
            let from = (from.0 + side.0 * (crate::noise::unit(hash(h, k as i64, 3, 0)) - 0.5) * 2.0, from.1 + side.1 * (crate::noise::unit(hash(h, k as i64, 3, 0)) - 0.5) * 2.0);
            // Out over the plume's time, a steady stream.
            let at = way.start + self.ticks(dur * k as f64 / take.max(1) as f64);
            self.plume_out.push_back((at, from, m, (side.0 * vx + mu.0 * vy, side.1 * vx + mu.1 * vy)));
        }
        self.plume_out.make_contiguous().sort_by_key(|p| p.0);
        way.launched >= pick.len()
    }

    /// What a blast does to the swarm the moment it goes off (Benjamin, 25
    /// Nov: blasts kill cutters; haulers are damaged and can die; nothing is
    /// pulled back): cutters in the rock it breaks (its radius and
    /// kill_margin_m round the charge) are wrecked; on a body with no air,
    /// haulers near `top` (the ground over it) lose life, the nearer the
    /// more. (Cutters on the ground its shock throws, or in it, are wrecked
    /// when the shock gets there: see `spall_harm`; with air, its air blast
    /// blows the machines away: see `AirBlast`.)
    pub(super) fn blast_harm(&mut self, at: (f64, f64), top: (f64, f64), r: f64) {
        let sp = &self.eco.units.sapper;
        // (The hull's branch: `sapper_harm` under 1 spares more of the swarm round it.)
        let harm = self.rmult("sapper_harm");
        let (reach, harm_r) = (r + sp.kill_margin_m * harm, sp.hauler_harm_r * r * harm);
        let killed = self.wreck_cutters(&|p| dist2(p, at) <= reach * reach);
        self.units.blast_kills += killed;
        let life = self.eco.hauler.life_s;
        let mut hurt = 0u64;
        // (On a body with air, its air blast hurts them as it reaches them,
        // by its overpressure there: see `AirBlast`. With no air there is no
        // pressure wave, and they are hurt by how near they are, as before.)
        let haulers = if self.has_air() { 0 } else { self.haulers.len() };
        for k in 0..haulers {
            if !self.haulers[k].alive {
                continue;
            }
            let p = self.hauler_pos(k);
            let d = dist2(p, top).sqrt().min(dist2(p, at).sqrt());
            let harm = (1.0 - d / harm_r.max(1.0)).clamp(0.0, 1.0);
            if harm > 0.0 {
                // Within the first third of the reach: wrecked.
                self.haulers[k].life_left -= life * harm * 1.5;
                hurt += 1;
            }
        }
        self.units.blast_hurt_haulers += hurt;
        if killed > 0 || hurt > 0 {
            self.director_log_push(format!("a blast kills {killed} cutters and damages {hurt} haulers"));
        }
    }

    /// Cutters at a place where `hit` says, wrecked: where each is, where its
    /// trip goes or came from, and where it last cut (off screen, cutters do
    /// their trips at once and wait at their hauler, so where they work
    /// tells, not where they are). Returns how many.
    fn wreck_cutters(&mut self, hit: &(dyn Fn((f64, f64)) -> bool + Sync)) -> u64 {
        use rayon::prelude::*;
        let t0 = crate::swarm::clock();
        let now = self.time();
        let speed = self.leg_speed();
        // (Side by side, in order: the scan only reads, and the wrecking
        // after it goes in drone order as before. One after another it
        // passed every cutter on the body some eight times a blast: the
        // code review of 14 Dec 2026.)
        let dead: Vec<(u32, (f64, f64))> = {
            let me = &*self;
            me.drones
                .par_iter()
                .enumerate()
                .with_min_len(4096)
                .filter_map(|(id, d)| {
                    if !d.alive {
                        return None;
                    }
                    let leg = me.leg_of(d, speed);
                    if leg.state == Leg::RESTING {
                        return None;
                    }
                    let p = leg.at(now);
                    (hit(p) || (leg.state != 0 && (hit(leg.from) || hit(leg.to))) || d.last.is_some_and(|c| hit(mid(c)))).then_some((id as u32, p))
                })
                .collect()
        };
        let n = dead.len() as u64;
        for (id, p) in dead {
            self.wreck_drone(id, p, (0.0, 0.0));
        }
        // (Cutters as slots, where they are on their trips: the same rule.)
        let n = n + self.wreck_slots(hit);
        if crate::flag!("DFT_SLOW") && crate::swarm::clock() - t0 > 0.005 {
            eprintln!("slow wreck: {:.1} ms, {} drones, {} slots, {n} wrecked", (crate::swarm::clock() - t0) * 1000.0, self.drones.len(), self.slot_count());
        }
        n
    }

    /// A blast's shock reaches the surface, and the ground jumps (Benjamin,
    /// 27 Nov: the ground thrown under them wrecks them): where it jumps at
    /// SPALL_WRECK_MPS or more, the cutters on it (up to kill_margin_m over
    /// it, the ground rising up to 1 in 2 either way allowed for) and in it
    /// down to the charge (as the loosened column's rule had it) are wrecked,
    /// the walkers standing on it lose a forester's whole health (an
    /// abductor's huge pool shrugs that off), and the animals on it are flung
    /// and killed. (This replaced the column's own rule, which reached about
    /// a third as far.) Those more than `lo` and at most `hi` m either side
    /// of over the charge, as the ground under them goes. An animal killed so
    /// is counted with those lost otherwise (fallen, drowned), as a burst of
    /// gore with a herd's alarm, as an abductor's laser leaves; its biomass
    /// is not credited, as the laser's is: the blast scatters it through the
    /// rubble, and no cutter scoops it up whole.
    fn spall_harm(&mut self, j: &BlastJob, lo: f64, hi: f64) {
        let (at, up, r, depth, v0) = (j.at, j.up, j.r, j.time.depth_m, j.time.spall_v0);
        // (A fissure charge's heave: everything over the ground it loosens.)
        let heave = if j.time.charge == Charge::Fissure { j.time.spall_m } else { 0.0 };
        let r = if heave > 0.0 { heave } else { r };
        if v0 <= 0.0 || depth <= 0.0 {
            return;
        }
        let side = (-up.1, up.0);
        let margin = self.eco.units.sapper.kill_margin_m;
        let hit_at = move |p: (f64, f64), wreck: f64| {
            let (dx, dy) = (p.0 - at.0, p.1 - at.1);
            let (along, x) = (dx * up.0 + dy * up.1, dx * side.0 + dy * side.1);
            x.abs() > lo && x.abs() <= hi && along >= -r && along <= depth + margin + 0.5 * x.abs() && (if heave > 0.0 { super::fissure::heave_v(v0, heave, x) } else { spall_v(v0, depth, x) }) >= wreck
        };
        let hit = move |p: (f64, f64)| hit_at(p, SPALL_WRECK_MPS);
        // (The hull's branch, `sapper_harm` under 1: the cutters ride out a harder jump; the
        // walkers and animals as before.)
        let wreck = SPALL_WRECK_MPS / self.rmult("sapper_harm").max(0.05);
        let killed = self.wreck_cutters(&move |p| hit_at(p, wreck));
        self.units.blast_kills += killed;
        let hp = self.eco.units.forester.hp;
        let mut walkers = 0u64;
        for w in self.units.walkers.iter_mut().filter(|w| w.life > 0.0 && hit(w.pos)) {
            w.hp -= hp;
            walkers += 1;
        }
        let mut flung = 0u64;
        let mut k = 0;
        while k < self.fauna.animals.len() {
            if !hit(self.fauna.animals[k].pos) {
                k += 1;
                continue;
            }
            let an = self.fauna.animals.remove(k);
            self.fauna.alarms.push((an.herd, an.pos));
            self.fauna.lost += 1;
            flung += 1;
            if self.gore.len() < 64 {
                self.gore.push((an.pos.0, an.pos.1, an.kg as f32));
            }
        }
        if killed > 0 || flung > 0 || walkers > 0 {
            self.director_log_push(format!("the ground a blast throws kills {killed} cutters and {flung} animals, and hits {walkers} walkers"));
        }
    }

    /// A blast's air blast as it goes off (see `AirBlast`), from its
    /// timeline, where the charge is and which way is up, its roll of the
    /// dice, and how far either side of over it the ground's jump (or its
    /// crater) takes the plants already.
    fn air_blast(&self, time: &BlastTimeline, at: (f64, f64), up: (f64, f64), blast: u64, taken: f64) -> AirBlast {
        let w = time.kt.max(1e-3);
        let tnt_kg = w * 1.0e6 * if time.charge == Charge::Antimatter && time.open() { ANTI_BLAST_SHARE } else if time.nuclear { NUCLEAR_BLAST_SHARE } else { 1.0 };
        let deeper = if time.nuclear { 1.0 } else { CONVENTIONAL_DEEPER };
        // A buried charge's front leaves the ground over it as its shock
        // gets there (the ground jumping pushes the air, and its gas follows
        // when the dome bursts: one front, the stronger of the two); one on
        // or over the ground, the charge, at once.
        let (src, t0, l) = if time.depth_m > 0.0 {
            ((at.0 + up.0 * time.depth_m, at.1 + up.1 * time.depth_m), time.t_surface, time.depth_m / w.powf(0.294) / deeper)
        } else {
            (at, 0.0, 0.0)
        };
        // (A buried conventional charge's gas comes out when its dome bursts.)
        let t_gas = if !time.open() && !time.nuclear { time.t_vent.max(t0) } else { t0 };
        let mut rep = AirReport { src, t0, t_gas, w13: (tnt_kg * GROUND_REFLECT).cbrt(), trans: transmit(l), depth_m: time.depth_m.max(0.0), piston_kpa: PISTON_KPA_PER_MPS * time.spall_v0, piston_m: time.depth_m.max(1.0), ..AirReport::default() };
        rep.front = AirFront::new(|d| rep.kpa(d));
        rep.push_m = rep.reach(PUSH_KPA);
        (rep.scour_kpa, rep.scour_down) = self.scour_rule();
        rep.scour_m = rep.reach(rep.scour_kpa);
        // The plants' own materials.
        let mats = &self.world.planet.mats;
        let n = mats.len();
        let (mut species, mut root, mut wood, mut cover) = (vec![u16::MAX; n], vec![false; n], vec![false; n], Vec::new());
        if let Some(f) = self.world.planet.flora.as_ref() {
            for (i, sp) in f.species.iter().enumerate() {
                for m in [sp.stem_m, sp.foliage_m, sp.organ_m, sp.root_m] {
                    if m != VACUUM && (m as usize) < n {
                        species[m as usize] = i as u16;
                    }
                }
                if sp.root_m != VACUUM && sp.root_m != sp.stem_m && (sp.root_m as usize) < n {
                    root[sp.root_m as usize] = true;
                }
                if sp.stem_m != VACUUM && (sp.stem_m as usize) < n {
                    wood[sp.stem_m as usize] = true;
                }
                cover.push(sp.cover);
            }
            if !f.species.is_empty() {
                rep.plant_m = rep.reach(STRIP_KPA);
            }
        }
        let g0 = len(at) + time.depth_m;
        let from_m = taken.max(0.0);
        AirBlast {
            rep,
            blast,
            born_tick: self.tick,
            born: self.time(),
            tick_s: self.eco.tick_s,
            units_done: false,
            drone: 0,
            hits: BinaryHeap::new(),
            a0: at.1.atan2(at.0),
            g0: g0.max(1.0),
            from_m,
            step: 0,
            near: [g0; 2],
            walked: from_m >= rep.plant_m.max(rep.scour_m),
            scour_block: [i64::MIN; 2],
            grouped: CellSet::default(),
            thrown: CellSet::default(),
            species,
            root,
            wood,
            cover,
        }
    }

    /// A charge of `kt` going off `depth` m down at `at` in a far sector, out
    /// of sight and worked out as math (see `far_sapper_blast`): the animals
    /// are real anywhere on the body, so the ground's jump kills those on
    /// ground that jumps at SPALL_WRECK_MPS or more, and (with air) its air
    /// blast kills or throws those it reaches by the same rules as in sight
    /// (see `air_hit`; the thrown ones are only scared off here). All at
    /// once. Returns how many were killed, and how many thrown.
    pub(super) fn far_blast_animals(&mut self, at: (f64, f64), kt: f64, nuclear: bool, depth: f64) -> (u64, u64) {
        if self.fauna.animals.is_empty() {
            return (0, 0);
        }
        let time = BlastTimeline::new(nuclear, kt, depth, SHOCK_LOOSE_MPS, self.has_air());
        let up = unit_of(at);
        let blast = hash(self.tick, at.0 as i64, at.1 as i64, 0xFA5B);
        let rep = self.has_air().then(|| self.air_blast(&time, at, up, blast, 0.0).rep);
        let (a0, g0) = (at.1.atan2(at.0), len(at) + depth);
        let (mut killed, mut scared) = (0, 0);
        let mut k = 0;
        while k < self.fauna.animals.len() {
            let an = &self.fauna.animals[k];
            let d = an.pos.1.atan2(an.pos.0) - a0;
            let x = d.sin().atan2(d.cos()).abs() * g0;
            let kpa = rep.map_or(0.0, |r| r.kpa(dist2(an.pos, r.src).sqrt()));
            let roll = crate::noise::unit(hash(blast, 3, an.id as i64, 0xA1B5));
            let dies = (time.spall_v0 > 0.0 && spall_v(time.spall_v0, depth, x) >= SPALL_WRECK_MPS)
                || kpa >= KILL_ALL_KPA
                || (kpa >= KILL_KPA && roll < ANIMAL_KILL_LOW + (1.0 - ANIMAL_KILL_LOW) * (kpa - KILL_KPA) / (KILL_ALL_KPA - KILL_KPA));
            if dies {
                let an = self.fauna.animals.remove(k);
                self.fauna.alarms.push((an.herd, an.pos));
                self.fauna.lost += 1;
                killed += 1;
                continue;
            }
            if kpa >= FLING_KPA {
                self.fauna.alarms.push((an.herd, an.pos));
                scared += 1;
            }
            k += 1;
        }
        (killed, scared)
    }

    /// A blast's air blast's work while `budget` lasts: what its front has
    /// reached dealt with (all it reaches, once the blast is finished at
    /// once), the machines and animals it reaches looked for, and the ground
    /// walked out from the blast for its plants. Returns whether it has run
    /// its course.
    fn air_work(&mut self, j: &mut BlastJob, a: &mut AirBlast, budget: &mut u64) -> bool {
        let all = j.age.is_infinite();
        // (Its front leaves from the jumping ground: in sight, what it
        // reaches waits for the ground there to go, should its plan be late,
        // and then goes at once. Dealt with on time, the animal over a
        // charge was killed ticks before the ground under it moved.)
        let hold = !all && j.seen && j.time.spall_m > 0.0 && j.spall_late.is_none();
        if !hold {
            self.air_hits(a, all);
        }
        // The haulers, walkers and animals (a few hundred at most), at once.
        if !a.units_done {
            a.units_done = true;
            let mut work = 0;
            // (A hauler by its own number, not its place in the list, which
            // shifts as others retire before the front gets to it.)
            for k in 0..self.haulers.len() {
                work += 2;
                if self.haulers[k].alive {
                    let (_, d) = a.away(self.hauler_pos(k));
                    if d <= a.rep.push_m {
                        a.hits.push(Reverse(Hit { due: a.due(d), kind: 1, id: self.haulers[k].id, sub: 0, kpa: (a.rep.kpa(d) as f32).to_bits() }));
                    }
                }
            }
            for w in &self.units.walkers {
                work += 2;
                let u = unit_of(w.pos);
                let (_, d) = a.away((w.pos.0 + u.0 * w.lift, w.pos.1 + u.1 * w.lift));
                if d <= a.rep.push_m {
                    a.hits.push(Reverse(Hit { due: a.due(d), kind: 2, id: w.id, sub: 0, kpa: (a.rep.kpa(d) as f32).to_bits() }));
                }
            }
            for an in &self.fauna.animals {
                work += 2;
                let (_, d) = a.away(an.pos);
                let kpa = a.rep.kpa(d);
                if kpa >= FLING_KPA {
                    a.hits.push(Reverse(Hit { due: a.due(d), kind: 3, id: an.id, sub: 0, kpa: (kpa as f32).to_bits() }));
                }
            }
            // Cutters as slots (stage 4): each on a trip where it is now
            // (kind 4), and each flock's cloud at its drop-off point (kind 5).
            if self.slots_on() {
                let now = self.tick;
                // (A flock whose slots can't be within reach is skipped
                // whole: they fly within twice the search reach of its
                // landing point, and to a neighbour's; performance critic,
                // 13 Dec: every slot on the planet was looked at.)
                let slack = 2.0 * self.eco.harvester.search_m + self.eco.fleet.wait_cloud_m + 100.0;
                for h in 0..self.slot_flocks.len().min(self.hubs.len()) {
                    work += 1;
                    let (_, dh) = a.away(self.site_pos(h));
                    if dh > a.rep.push_m + slack {
                        continue;
                    }
                    let f = &self.slot_flocks[h];
                    for (&i, trip) in &f.trips {
                        work += 2;
                        // (Waiting at home with a load: in the cloud, below.)
                        if trip.home_at != u64::MAX && trip.home_at <= now && f.waiting.contains(&i) {
                            continue;
                        }
                        let (_, d) = a.away(self.slot_pos(trip, now));
                        if d <= a.rep.push_m {
                            a.hits.push(Reverse(Hit { due: a.due(d), kind: 4, id: h as u32, sub: i, kpa: (a.rep.kpa(d) as f32).to_bits() }));
                        }
                    }
                    if !f.idle.is_empty() || !f.waiting.is_empty() {
                        let at = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
                        let (_, d) = a.away(at);
                        if d <= a.rep.push_m {
                            a.hits.push(Reverse(Hit { due: a.due(d), kind: 5, id: h as u32, sub: 0, kpa: (a.rep.kpa(d) as f32).to_bits() }));
                        }
                    }
                }
            }
            *budget = budget.saturating_sub(work);
        }
        // The cutters (maybe hundreds of thousands), a budget's worth at a
        // time: where each is now along its way.
        if a.drone < self.drones.len() && *budget > 0 {
            let (speed, now) = (self.leg_speed(), self.time());
            while a.drone < self.drones.len() && *budget > 0 {
                let id = a.drone;
                a.drone += 1;
                *budget -= 1;
                let d = &self.drones[id];
                if !d.alive {
                    continue;
                }
                let leg = self.leg_of(d, speed);
                if leg.state == Leg::RESTING {
                    continue;
                }
                let (_, dist) = a.away(leg.at(now));
                if dist <= a.rep.push_m {
                    a.hits.push(Reverse(Hit { due: a.due(dist), kind: 0, id: id as u32, sub: 0, kpa: (a.rep.kpa(dist) as f32).to_bits() }));
                    *budget = budget.saturating_sub(3);
                }
            }
        }
        if !a.walked && *budget > 0 {
            self.air_plants(j, a, budget);
        }
        // (Those found already reached go at once.)
        if !hold {
            self.air_hits(a, all);
        }
        a.units_done && a.drone >= self.drones.len() && a.walked && a.hits.is_empty()
    }

    /// What an air blast's front has reached by now (or all of it) dealt
    /// with, soonest first.
    fn air_hits(&mut self, a: &mut AirBlast, all: bool) {
        while let Some(&Reverse(h)) = a.hits.peek() {
            if !all && h.due > self.tick {
                break;
            }
            a.hits.pop();
            self.air_hit(a, h);
        }
    }

    /// An air blast's front reaches a machine or an animal (`h`). Machines
    /// are blown away from it (the screen draws them thrown, slowing and
    /// flying back to where the simulation has them: see `Push`), a little
    /// damaged, the more the stronger it is (Benjamin, 27 Nov): a cutter may
    /// be wrecked by a strong one, a hauler loses some of its working life,
    /// a walker some of its health. An animal is thrown along the ground
    /// and gets up and runs, or (from KILL_KPA, by chance) is killed by what
    /// flies with it, as the ground's jump kills them (gore, its herd
    /// alarmed, counted as lost).
    fn air_hit(&mut self, a: &mut AirBlast, h: Hit) {
        let kpa = f32::from_bits(h.kpa) as f64;
        let wind = wind_mps(kpa);
        let v = wind.min(PUSH_MAX_MPS);
        let throw = v * PUSH_S;
        let roll = crate::noise::unit(hash(a.blast, h.kind as i64, h.id as i64, 0xA1B5));
        let push = |s: &mut Self, a: &mut AirBlast, kind: u8, id: u32, p: (f64, f64), back: f64| {
            let (u, d) = a.away(p);
            a.rep.pushed += 1;
            // When the front reaches it where it is now; or, if it has moved
            // well off where it was when the front was due (a cutter given a
            // new leg meanwhile), then. (Timed only by where it is now, one
            // that had turned off away was told it was thrown seconds ahead.)
            // One found only after the front had passed it (the walk for
            // machines runs on a budget) is thrown now.
            let due = a.born + (h.due - a.born_tick) as f64 * a.tick_s;
            let t = a.born + a.rep.t_at(d);
            let t = if (t - due).abs() > a.tick_s { due.min(s.time()) } else { t };
            let t = t.max(s.time() - a.tick_s);
            if s.sandbox.sees(cell_of(p)) && s.pushes.len() < PUSHES_MAX {
                s.pushes.push(crate::swarm::Push { kind, id, t, dx: (u.0 * throw) as f32, dy: (u.1 * throw) as f32, speed: v as f32, back: back as f32 });
            }
        };
        match h.kind {
            0 => {
                let id = h.id as usize;
                if id >= self.drones.len() || !self.drones[id].alive {
                    return;
                }
                let speed = self.leg_speed();
                let leg = self.leg_of(&self.drones[id], speed);
                let p = leg.at(self.time());
                let chance = CUTTER_WRECK_MAX * ((kpa - CUTTER_WRECK_KPA) / (CUTTER_WRECK_FULL - CUTTER_WRECK_KPA)).clamp(0.0, 1.0);
                if roll < chance {
                    self.wreck_drone(id as u32, p, (0.0, 0.0));
                    self.units.blast_kills += 1;
                    a.rep.wrecked += 1;
                    return;
                }
                push(self, a, 0, h.id, p, leg.speed.max(10.0));
            }
            // A slot cutter on a trip (stage 4): wrecked by the same chance
            // as a flown cutter, where it is when the front gets there.
            4 => {
                let (fl, i) = (h.id as usize, h.sub);
                let Some(trip) = self.slot_flocks.get(fl).and_then(|f| f.trips.get(&i)) else { return };
                let p = self.slot_pos(trip, self.tick);
                let chance = CUTTER_WRECK_MAX * ((kpa - CUTTER_WRECK_KPA) / (CUTTER_WRECK_FULL - CUTTER_WRECK_KPA)).clamp(0.0, 1.0);
                // (Each slot its own roll: one a flock, a whole flock lived
                // or died together; performance critic, 13 Dec.)
                let roll = crate::noise::unit(hash(a.blast, 4 + ((fl as i64) << 8), i as i64, 0xA1B5));
                if roll < chance {
                    self.slot_lose(fl, i, p);
                    self.units.blast_kills += 1;
                    a.rep.wrecked += 1;
                    return;
                }
                // The rest thrown as flown cutters are (critics, 13 Dec:
                // survivors flew on into the fireball untouched).
                let speed = self.cutter_speed().max(10.0);
                push(self, a, 4, crate::swarm::slot_id(fl as u32, i), p, speed);
            }
            // A flock's cloud of slots: that chance's share of it wrecked.
            5 => {
                let fl = h.id as usize;
                if fl >= self.slot_flocks.len() {
                    return;
                }
                let at = self.dock_pos(fl, self.pick_dock(fl, self.site_pos(fl)));
                let chance = CUTTER_WRECK_MAX * ((kpa - CUTTER_WRECK_KPA) / (CUTTER_WRECK_FULL - CUTTER_WRECK_KPA)).clamp(0.0, 1.0);
                let n = self.slot_cloud_lose(fl, chance, at);
                self.units.blast_kills += n;
                a.rep.wrecked += n;
                // The rest of the cloud thrown together.
                push(self, a, 5, fl as u32, at, HAULER_BACK_MPS);
            }
            1 => {
                let Some(k) = self.haulers.iter().position(|hl| hl.id == h.id && hl.alive) else { return };
                let p = self.hauler_pos(k);
                // (Its life gone, it breaks down and goes up where it is.)
                self.haulers[k].life_left -= self.eco.hauler.life_s * (kpa / HAULER_LIFE_KPA).min(1.0);
                self.units.blast_hurt_haulers += 1;
                a.rep.hurt += 1;
                push(self, a, 1, h.id, p, HAULER_BACK_MPS);
            }
            2 => {
                let Some(w) = self.units.walkers.iter_mut().find(|w| w.id == h.id && w.life > 0.0) else { return };
                w.hp -= kpa * WALKER_HP_PER_KPA;
                let u = unit_of(w.pos);
                let p = (w.pos.0 + u.0 * w.lift, w.pos.1 + u.1 * w.lift);
                a.rep.hurt += 1;
                push(self, a, 2, h.id, p, HAULER_BACK_MPS);
            }
            _ => {
                let Some(k) = self.fauna.animals.iter().position(|an| an.id == h.id) else { return };
                let pos = self.fauna.animals[k].pos;
                let (u, _) = a.away(pos);
                // Thrown along the ground, away from the blast.
                let up = unit_of(pos);
                let along = u.0 * -up.1 + u.1 * up.0;
                let fly = (wind * PUSH_S).min(40.0) * if along >= 0.0 { 1.0 } else { -1.0 };
                let ang = pos.1.atan2(pos.0) + fly / len(pos).max(1.0);
                let land = self.dry_ground(ang).map(|g| (ang.cos() * g, ang.sin() * g));
                let killed = kpa >= KILL_ALL_KPA || (kpa >= KILL_KPA && roll < ANIMAL_KILL_LOW + (1.0 - ANIMAL_KILL_LOW) * (kpa - KILL_KPA) / (KILL_ALL_KPA - KILL_KPA));
                let herd = self.fauna.animals[k].herd;
                self.fauna.alarms.push((herd, pos));
                match land {
                    Some(to) if !killed => {
                        let tick = self.tick;
                        let an = &mut self.fauna.animals[k];
                        an.prev = an.pos;
                        an.pos = to;
                        an.moved_at = tick;
                        an.state = AnimalState::Flee;
                        an.panic_s = PANIC_S;
                        a.rep.animals_flung += 1;
                    }
                    // (Thrown into water or lava, it is lost too.)
                    _ => {
                        let an = self.fauna.animals.remove(k);
                        self.fauna.lost += 1;
                        a.rep.animals_killed += 1;
                        let at = land.unwrap_or(an.pos);
                        if self.gore.len() < 64 {
                            self.gore.push((at.0, at.1, an.kg as f32));
                        }
                    }
                }
            }
        }
    }

    /// An air blast's walk along the ground for plants, out from the blast,
    /// a step either side at a time, while `budget` lasts. Each plant met
    /// (its cells joined side by side, of one species, not its roots) is
    /// judged once, by the overpressure where it was met: ground cover and
    /// low plants are stripped from STRIP_KPA; taller ones blown down with a
    /// chance, the taller the more easily (see BLOWN_DOWN). In sight, what
    /// goes is thrown downwind in clumps when the front gets there, falls
    /// back and wilts where it lands (and what was left hanging on it falls
    /// after: see `blast_hang`); out of sight, a tree blown down is killed
    /// where it stands (lifted and set down again: cut off, it wilts), and
    /// low plants are left.
    /// Zoomed out: the ground's top torn up along block `bi` (`block` m
    /// along the ground, the side `sign`), as deep as the blast there is
    /// strong enough (see SCOUR_KPA), each block-deep layer of it one clump
    /// thrown downwind. Returns the work done.
    fn scour_block(&mut self, a: &mut AirBlast, j: &mut BlastJob, bi: i64, block: i64, sign: f64, x_at: f64, pieces: &mut Vec<Ejecta>) -> u64 {
        let b = block as f64;
        let mut work = 0u64;
        let x0 = bi as f64 * b;
        let roll = |s: i64| crate::noise::value(a.blast ^ 0x5C0B, (x0 + 0.5 * b) / SCOUR_ROLL_M + 97.0 * sign, s as f64 * 0.61);
        // Its strength at the block's middle.
        let xm = x0 + 0.5 * b;
        let am = a.a0 + sign * xm / a.g0;
        let gm = self.ground_from(am, true, a.near[if sign < 0.0 { 0 } else { 1 }]);
        let (_, dist) = a.away((am.cos() * gm, am.sin() * gm));
        let kpa = a.rep.kpa(dist);
        // How deep: down while the blast is strong enough (as loose ground;
        // each column's own rock checked as it goes).
        let mut layers: Vec<Vec<(i64, i64)>> = Vec::new();
        for sx in 0..block {
            let x = x0 + sx as f64 + 0.5;
            let ang = a.a0 + sign * x / a.g0;
            let (ux, uy) = (ang.cos(), ang.sin());
            let gr = self.ground_from(ang, true, gm);
            work += SPALL_GROUND_WORK;
            for k in 0..SCOUR_DEEP {
                let z = gr - 0.5 - k as f64;
                let c = cell_of((ux * z, uy * z));
                work += WORK_LOOK;
                let m = self.world.material(c.0, c.1);
                let root = a.root.get(m as usize).copied().unwrap_or(false);
                if m == VACUUM || a.grouped.contains(&c) {
                    continue;
                }
                if !root && self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    break;
                }
                let mat = self.world.planet.mats.get(m);
                let hard = if root { 1.0 } else { match mat.state {
                    State::Powder => 1.0,
                    State::Solid => 1.0 + SCOUR_HARD * mat.hardness as f64,
                    State::Liquid => 0.5,
                    State::Gas => break,
                } };
                if !root && kpa < a.rep.scour_kpa * hard * a.rep.scour_down.powi(k as i32) * (0.7 + 0.6 * roll(k as i64)) {
                    break;
                }
                a.grouped.insert(c);
                let layer = (k as i64 / block) as usize;
                if layers.len() <= layer {
                    layers.resize(layer + 1, Vec::new());
                }
                layers[layer].push(c);
            }
        }
        let due = a.due(dist);
        let vh = (wind_mps(kpa) * SCOUR_FLY).min(SCOUR_FLY_MAX) * (0.6 + 0.8 * roll(10));
        let rise = (SCOUR_RISE * vh + SCOUR_LIFT) * (0.5 + roll(11));
        let (ux, uy) = (am.cos(), am.sin());
        let dir = (-uy * sign, ux * sign);
        let vel = (dir.0 * vh + ux * rise, dir.1 * vh + uy * rise);
        for cells in layers {
            for part in cells.chunks(crate::bodies::CLUMP_MAX) {
                let n = part.len() as f64;
                let at = part.iter().fold((0.0, 0.0), |s, &c| {
                    let p = mid(c);
                    (s.0 + p.0, s.1 + p.1)
                });
                let at = (at.0 / n, at.1 / n);
                work += 3 * part.len() as u64;
                a.rep.scoured += part.len() as u64;
                j.lifted_by = j.lifted_by.max(due);
                // (Each clump its own way, as the kicked-up ground's
                // (`spall_scatter`): with the depth smooth along the ground
                // its speed was too, the ground round a 10 kt blast flew
                // as one sheet and came back down as rows of pale posts
                // of its deeper rock; 8 Dec.)
                let sc = self.world.tune.get("spall_scatter", 0.25);
                let r = |k: u64| crate::noise::unit(hash(a.blast, part[0].0, part[0].1, 0x5CA8 + k)) * 2.0 - 1.0;
                let (k, turn) = (1.0 + 1.6 * sc * r(0), 1.4 * sc * r(1));
                let vel = (k * (vel.0 * turn.cos() - vel.1 * turn.sin()), k * (vel.0 * turn.sin() + vel.1 * turn.cos()));
                pieces.push(Ejecta { hop: SPALL_FALL, ..Ejecta::thrown(due, part.to_vec(), at, vel, 0.0) });
            }
        }
        let _ = x_at;
        work
    }

    fn air_plants(&mut self, j: &mut BlastJob, a: &mut AirBlast, budget: &mut u64) {
        let mut pieces: Vec<Ejecta> = Vec::new();
        let mut col = CellSet::default();
        while *budget > 0 {
            // (From right under it when it scours the ground: the ground's
            // jump or the fireball took the plants there, not the ground.)
            // (From right under it always now: see `found` below.)
            let x = 0.35 + 0.7 * (a.step / 2) as f64;
            if x > a.rep.plant_m.max(a.rep.scour_m) {
                a.walked = true;
                break;
            }
            // (No further ahead of its front than AIR_AHEAD_S: what it
            // throws waits for the front anyway, and walked as fast as the
            // budget let it, the walk took the whole budget for many ticks,
            // and a big blast's rock started breaking seconds late.)
            if a.rep.t_at(x) > j.age + AIR_AHEAD_S {
                break;
            }
            let k = (a.step % 2) as usize;
            a.step += 1;
            let sign = if k == 0 { -1.0 } else { 1.0 };
            let ang = a.a0 + sign * x / a.g0;
            let (ux, uy) = (ang.cos(), ang.sin());
            let gr = self.ground_from(ang, true, a.near[k]);
            a.near[k] = gr;
            let p = (ux * gr, uy * gr);
            let (_, dist) = a.away(p);
            let kpa = a.rep.kpa(dist);
            let seen = self.sandbox.sees(cell_of(p));
            col.clear();
            // (Looked for out to where it scours too, to leave the ground
            // under any left standing: inside where the ground's jump or its
            // fireball takes them, not thrown here.)
            let (found, mut work) = if x <= a.rep.plant_m.max(a.rep.scour_m) { self.plants_over((ux, uy), gr, &mut col) } else { (Vec::new(), 0) };
            let found_cells: Vec<(i64, i64)> = found.iter().map(|e| e.0).collect();
            // (Right in to under it: what the fireball didn't take (out of
            // its sphere, standing up the hill beside it) the wind does.
            // From `from_m` only until 7 Dec, trees there were left standing
            // in the air once the ground under them was torn away;
            // Benjamin's review.)
            let found = if x <= a.rep.plant_m { found } else { Vec::new() };
            work += SPALL_GROUND_WORK;
            for (c, _) in found {
                if a.grouped.contains(&c) {
                    continue;
                }
                let (group, si, w) = self.air_plant(a, c);
                work += w;
                if group.is_empty() {
                    continue;
                }
                let tall = group.iter().map(|&q| len(mid(q)) - gr).fold(0.0, f64::max);
                let low = a.cover.get(si as usize).copied().unwrap_or(true) || tall < SMALL_PLANT_M;
                let go = if low {
                    seen && kpa >= STRIP_KPA
                } else {
                    let s = (tall / TREE_REF_M).powf(TREE_POW).clamp(1.0 / TREE_SIZE, TREE_SIZE);
                    crate::noise::unit(hash(a.blast, c.0, c.1, 0xB10D)) < blown_down(kpa * s)
                };
                if !go {
                    continue;
                }
                if low {
                    a.rep.stripped += 1;
                } else {
                    a.rep.blown += 1;
                }
                if !seen {
                    // Out of sight: killed where it stands.
                    a.rep.killed_in_place += 1;
                    for &q in &group {
                        if let Some(m) = self.world.lift_cell(q.0, q.1) {
                            self.world.land_cell(q.0, q.1, m);
                        }
                        work += 2 + WORK_LOOK;
                    }
                    continue;
                }
                // In sight: thrown downwind (away from the blast along the
                // ground) when the front gets there, in clumps.
                let due = a.due(dist);
                let wind = wind_mps(kpa);
                let first = pieces.len();
                let mut open: std::collections::BTreeMap<(i64, i64), usize> = Default::default();
                for &q in &group {
                    let m = self.world.material(q.0, q.1);
                    let pq = mid(q);
                    let u = unit_of(pq);
                    let dir = (-u.1 * sign, u.0 * sign);
                    let share = if a.wood.get(m as usize).copied().unwrap_or(false) { PLANT_FLY_WOOD } else { PLANT_FLY_LEAF };
                    let vh = (wind * share).min(PLANT_FLY_MAX);
                    let rise = 0.25 * vh + 1.0;
                    let vel = (dir.0 * vh + u.0 * rise, dir.1 * vh + u.1 * rise);
                    let fall = SPALL_FALL.max(2.0 * rise / PLANT_HOP_S);
                    work += 3 + WORK_LOOK;
                    match open.get(&(q.0.div_euclid(PLANT_CLUMP), q.1.div_euclid(PLANT_CLUMP))).copied() {
                        Some(i) => {
                            let pc = &mut pieces[i];
                            pc.cells.push(q);
                            pc.at = (pc.at.0 + pq.0, pc.at.1 + pq.1);
                            pc.vel = (pc.vel.0 + vel.0, pc.vel.1 + vel.1);
                            pc.hop += fall;
                        }
                        None => {
                            open.insert((q.0.div_euclid(PLANT_CLUMP), q.1.div_euclid(PLANT_CLUMP)), pieces.len());
                            pieces.push(Ejecta { hop: fall, ..Ejecta::thrown(due, vec![q], pq, vel, 0.0) });
                        }
                    }
                }
                for pc in pieces[first..].iter_mut() {
                    let n = pc.cells.len() as f64;
                    pc.at = (pc.at.0 / n, pc.at.1 / n);
                    pc.from = pc.at;
                    pc.vel = (pc.vel.0 / n, pc.vel.1 / n);
                    pc.hop /= n;
                }
                a.rep.plant_cells += group.len() as u64;
                for &q in &group {
                    a.thrown.insert(q);
                }
                j.lifted_by = j.lifted_by.max(due);
                j.plants.extend(group);
            }
            // The ground's top torn up and thrown downwind (see SCOUR_KPA),
            // a column at a time (in sight only: out of it, as a crater's
            // ground, it is left).
            // (Not under a plant left standing: torn from under it, it hung
            // in the air.)
            // (Nor beside one: its roots and branches reach a few metres
            // either way; roots alone don't count.)
            let mut standing = found_cells.iter().any(|c| !a.thrown.contains(c));
            // Plants it left standing looked at again once the blast's
            // ground has all moved (see `blast_hang`): the ground it kicked
            // up from under them, they hung in the air (Benjamin's review,
            // 7 Dec).
            if standing && seen && j.plants.len() < 200_000 {
                if let Some(&c) = found_cells.iter().find(|c| !a.thrown.contains(*c)) {
                    j.plants.push(c);
                }
            }
            if !standing && seen && x <= a.rep.scour_m && kpa >= a.rep.scour_kpa {
                let t = (-uy, ux);
                'near: for side in -2..=2 {
                    for dz in -3..=6 {
                        let z = gr - 0.5 + dz as f64;
                        let q = cell_of((ux * z + t.0 * side as f64, uy * z + t.1 * side as f64));
                        let m = self.world.material(q.0, q.1);
                        work += WORK_LOOK;
                        if m != VACUUM && !a.root.get(m as usize).copied().unwrap_or(false) && self.units.is_flora.get(m as usize).copied().unwrap_or(false) && !a.thrown.contains(&q) {
                            standing = true;
                            break 'near;
                        }
                    }
                }
            }
            // Zoomed out (on screen, but past the box worked out cell by
            // cell), a block at a time, as a crater's ground is: every
            // column of the block, thrown as one clump a block deep. (Only
            // cell by cell, a big burst seen whole tore up nothing at all:
            // "scoured 0 cells" out to 11 km, 4 Dec.)
            let block = if seen { 1 } else { self.sandbox.detail(cell_of(p)) };
            if !seen && block > 1 && !standing && x <= a.rep.scour_m && kpa >= a.rep.scour_kpa {
                let bi = (x / block as f64).floor() as i64;
                if bi != a.scour_block[k] {
                    a.scour_block[k] = bi;
                    work += self.scour_block(a, j, bi, block, sign, x, &mut pieces);
                }
            }
            if seen && !standing && x <= a.rep.scour_m && kpa >= a.rep.scour_kpa {
                // (Smooth along the ground, over SCOUR_ROLL_M: rolled for
                // each quarter-metre column alone, deep columns stood beside
                // shallow ones and the scoured ground was a comb of spikes,
                // a crater's crown a saw blade; 8 Dec.)
                let roll = |s: i64| crate::noise::value(a.blast ^ 0x5C0B, x / SCOUR_ROLL_M + 97.0 * sign, s as f64 * 0.61);
                let mut cells = Vec::new();
                for k in 0..SCOUR_DEEP {
                    let z = gr - 0.5 - k as f64;
                    let c = cell_of((ux * z, uy * z));
                    work += WORK_LOOK;
                    let m = self.world.material(c.0, c.1);
                    // (Past a gap, or a plant's stem: the plant walk throws
                    // what it throws; roots go with the soil they are in.)
                    let root = a.root.get(m as usize).copied().unwrap_or(false);
                    if m == VACUUM || a.grouped.contains(&c) {
                        continue;
                    }
                    // (Under a plant's buried part, the ground stays: torn up
                    // from under it, it hung in the air.)
                    if !root && self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                        break;
                    }
                    let mat = self.world.planet.mats.get(m);
                    let hard = if root { 1.0 } else { match mat.state {
                        State::Powder => 1.0,
                        State::Solid => 1.0 + SCOUR_HARD * mat.hardness as f64,
                        // (Molten ground the fireball left, or water: blown
                        // off as spray.)
                        State::Liquid => 0.5,
                        State::Gas => break,
                    } };
                    // (Roots go with the soil torn up over them, however deep:
                    // left, the deeper tearing-up laid them bare to the sky.)
                    if !root && kpa < a.rep.scour_kpa * hard * a.rep.scour_down.powi(k as i32) * (0.7 + 0.6 * roll(k as i64)) {
                        break;
                    }
                    a.grouped.insert(c);
                    cells.push(c);
                }
                if !cells.is_empty() {
                    let due = a.due(dist);
                    let vh = (wind_mps(kpa) * SCOUR_FLY).min(SCOUR_FLY_MAX) * (0.6 + 0.8 * roll(10));
                    let rise = (SCOUR_RISE * vh + SCOUR_LIFT) * (0.5 + roll(11));
                    let dir = (-uy * sign, ux * sign);
                    let vel = (dir.0 * vh + ux * rise, dir.1 * vh + uy * rise);
                    let at = mid(cells[cells.len() / 2]);
                    work += 3 * cells.len() as u64;
                    a.rep.scoured += cells.len() as u64;
                    j.lifted_by = j.lifted_by.max(due);
                    pieces.push(Ejecta { hop: SPALL_FALL, ..Ejecta::thrown(due, cells, at, vel, 0.0) });
                }
            }
            *budget = budget.saturating_sub(work);
        }
        if !pieces.is_empty() {
            self.eject.extend(pieces);
        }
    }

    /// The plant the cell `c` is part of, for an air blast's walk (see
    /// `air_plants`): the cells joined to it side by side of its species,
    /// not its roots, nor any within the ground's jump (whose own plants it
    /// throws), up to HANG_MAX of them (a stand bigger than that is judged a
    /// part at a time), each marked as gone through. Returns them, the
    /// species, and the work.
    fn air_plant(&self, a: &mut AirBlast, c: (i64, i64)) -> (Vec<(i64, i64)>, u16, u64) {
        let m = self.world.material(c.0, c.1);
        a.grouped.insert(c);
        let si = a.species.get(m as usize).copied().unwrap_or(u16::MAX);
        if m == VACUUM || si == u16::MAX || a.root[m as usize] {
            return (Vec::new(), si, WORK_LOOK);
        }
        let outside = |q: (i64, i64)| {
            let p = mid(q);
            let d = p.1.atan2(p.0) - a.a0;
            d.sin().atan2(d.cos()).abs() * a.g0 >= a.from_m
        };
        let mut group = vec![c];
        let (mut k, mut work) = (0, WORK_LOOK);
        while k < group.len() && group.len() < HANG_MAX {
            let q = group[k];
            k += 1;
            for e in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let o = (q.0 + e.0, q.1 + e.1);
                work += WORK_LOOK;
                if a.grouped.contains(&o) {
                    continue;
                }
                let mo = self.world.material(o.0, o.1);
                if mo == VACUUM || a.species.get(mo as usize).copied() != Some(si) || a.root[mo as usize] || !outside(o) {
                    continue;
                }
                a.grouped.insert(o);
                group.push(o);
            }
        }
        (group, si, work)
    }

    /// The plant cells standing on the ground `gr` m from the centre along
    /// `u`, each with its height over the ground, of those not in `seen`:
    /// looked at every 0.7 m up to PLANT_TOP_M, but only as far as
    /// PLANT_GAP_M past the highest found (a bare column costs four
    /// looks; a tree's, its height). Returns them and the work.
    /// Which materials are plants' roots, and which their wood (as
    /// `AirBlast::root` and `wood`).
    fn plant_mats(&self) -> (Vec<bool>, Vec<bool>) {
        let n = self.world.planet.mats.len();
        let (mut root, mut wood) = (vec![false; n], vec![false; n]);
        if let Some(f) = self.world.planet.flora.as_ref() {
            for sp in &f.species {
                if sp.root_m != VACUUM && sp.root_m != sp.stem_m && (sp.root_m as usize) < n {
                    root[sp.root_m as usize] = true;
                }
                if sp.stem_m != VACUUM && (sp.stem_m as usize) < n {
                    wood[sp.stem_m as usize] = true;
                }
            }
        }
        (root, wood)
    }

    fn plants_over(&self, u: (f64, f64), gr: f64, seen: &mut CellSet) -> (Vec<((i64, i64), f64)>, u64) {
        let mut out = Vec::new();
        let (mut z, mut last, mut work) = (0.5, 0.0, 0);
        while z < PLANT_TOP_M && z <= last + PLANT_GAP_M {
            let c = cell_of((u.0 * (gr + z), u.1 * (gr + z)));
            let m = self.world.material(c.0, c.1);
            if m != VACUUM && self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                last = z;
                if seen.insert(c) {
                    out.push((c, z));
                }
            }
            z += 0.7;
            work += 1 + WORK_LOOK;
        }
        (out, work)
    }

    /// A nuclear blast in the open's fireball and flash (see `Flash`), as it
    /// goes off, from its timeline and where the charge is; None for any
    /// other blast (buried, the rock takes its heat and radiation; or
    /// conventional, whose flash is too small and short to light anything).
    fn flash_new(&self, time: &BlastTimeline, at: (f64, f64)) -> Option<Flash> {
        if time.thermal_q <= 0.0 {
            return None;
        }
        let kt = time.kt.max(1e-3);
        let a0 = at.1.atan2(at.0);
        let g0 = self.ground_at(a0, true);
        let hb = (len(at) - g0).max(0.0);
        let fireball = time.fireball_m;
        let ground_r = if fireball > hb { (fireball * fireball - hb * hb).sqrt() } else { 0.0 };
        // Its light is seen from the fireball's middle (half way up one on
        // the ground), or with no air from just over the charge.
        let hs = if fireball > 0.0 { hb.max(0.5 * fireball) } else { hb + 2.0 };
        let src = (a0.cos() * (g0 + hs), a0.sin() * (g0 + hs));
        let flora = self.world.planet.flora.as_ref().is_some_and(|f| !f.species.is_empty());
        let q = time.thermal_q * kt;
        let ignite = IGNITE_CAL * kt.powf(IGNITE_POW);
        let at_cal = |cal: f64| (q / cal).sqrt() * 1000.0;
        let (ignite_m, burn_m) = (at_cal(ignite), at_cal(BURN_CAL));
        let rad_m = if time.charge == Charge::Antimatter { ANTI_RAD_M + ANTI_LAMBDA_M * (kt / 10.0).ln() } else { RADIATION_M * (kt / 10.0).powf(RADIATION_POW) }.max(0.0);
        // Walked as far as anything it does reaches (as far along the ground
        // as from where its light comes from: a little further than needed).
        let beasts = !self.fauna.animals.is_empty();
        let reach = ground_r.max(if flora { ignite_m } else { 0.0 }).max(if beasts { burn_m.max(rad_m) } else { 0.0 }).min(FLASH_REACH_MAX);
        // The animals either side, nearest first.
        let mut animals: [Vec<(f64, u32)>; 2] = Default::default();
        for an in &self.fauna.animals {
            let d = an.pos.1.atan2(an.pos.0) - a0;
            let d = d.sin().atan2(d.cos());
            animals[(d >= 0.0) as usize].push((d.abs() * g0, an.id));
        }
        for side in animals.iter_mut() {
            side.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        }
        let rep = FlashReport { fireball_m: fireball, ground_m: ground_r, peak_s: time.thermal_s, q_km: q, ignite_cal: ignite, ignite_m, burn_m, rad_m, reach_m: reach, ..FlashReport::default() };
        Some(Flash {
            at,
            fireball,
            ground_r,
            full_s: time.fireball_s,
            peak_s: time.thermal_s,
            q,
            ignite,
            burn: self.world.planet.spec.oxygen > 0.0,
            rad_m,
            src,
            a0,
            g0,
            reach,
            x: [0.35; 2],
            near: [g0; 2],
            horizon: [-std::f64::consts::PI; 2],
            done: [false; 2],
            animals,
            next: [0; 2],
            unseen: Default::default(),
            flora,
            rep,
        })
    }

    /// A blast's fireball and flash (see `Flash`) worked out while `budget`
    /// lasts, `age` s after it went off: the ground walked out from under it,
    /// each place once the fireball has grown to it or (past the fireball)
    /// once its heat is at its strongest. Plant cells it vaporises are added
    /// to `plants` (looked round for plants left hanging after). Returns
    /// whether it has run its course.
    /// A blast's scar, once its ground has all moved: under where its
    /// fireball touched the ground the top of what is left is glass (the
    /// melt it sucked up and rained down); out to where its flash was
    /// SCORCH_X times what lights a plant, the ground's top is scorched
    /// dark. Only on screen. (Glazed when the flash passed, the glass was
    /// torn away with the ground by its air blast a moment later, and
    /// nothing marked ground zero but a small bowl: Benjamin's review,
    /// 7 Dec.)
    fn blast_scar(&mut self, (a0, g0, glass_m, scorch_m): (f64, f64, f64, f64)) {
        let reach = glass_m.max(scorch_m);
        if reach <= 0.0 {
            return;
        }
        let step = (reach / 6000.0).max(0.7);
        let flora = |s: &Self, m: MatId| s.units.is_flora.get(m as usize).copied().unwrap_or(false);
        let (mut n_glass, mut n_scorch, mut n_seen) = (0u64, 0u64, 0u64);
        for sign in [-1.0, 1.0] {
            let mut near = g0;
            let mut x = 0.35;
            while x <= reach {
                let ang = a0 + sign * x / g0;
                let (ux, uy) = (ang.cos(), ang.sin());
                let gr = self.ground_from(ang, false, near);
                near = gr;
                let top = cell_of((ux * (gr - 0.5), uy * (gr - 0.5)));
                if self.sandbox.sees(top) {
                    n_seen += 1;
                    // (Ragged at the edges, in patches.)
                    let k = crate::noise::value(0x5CA7, top.0 as f64 / 9.0, top.1 as f64 / 9.0);
                    let glass = x < glass_m * (0.85 + 0.3 * k);
                    let scorched = !glass && x < scorch_m * (0.8 + 0.4 * k);
                    // Plants here burn away, standing or fallen (the flash
                    // set them alight at many times what lights them; the
                    // blast's wind out and back fans it): bare black ground.
                    if glass || scorched {
                        let mut burned = Vec::new();
                        for h in -3..40 {
                            let c = cell_of((ux * (gr - 0.5 + h as f64), uy * (gr - 0.5 + h as f64)));
                            let m = self.world.material(c.0, c.1);
                            if m != VACUUM && flora(self, m) {
                                if let Some(gone) = self.world.lift_cell(c.0, c.1) {
                                    self.world.lose_aloft(gone);
                                    self.cell_lifted(c);
                                    burned.push(crate::sandbox::Change { cell: c, from: m, to: VACUUM });
                                }
                            }
                        }
                        if !burned.is_empty() {
                            self.apply_sandbox(burned);
                        }
                    }
                    let gr = self.ground_from(ang, false, gr);
                    let depth = if glass { 4 } else { 3 };
                    for d in 0..depth {
                        let c = cell_of((ux * (gr - 0.5 - d as f64), uy * (gr - 0.5 - d as f64)));
                        let m = self.world.material(c.0, c.1);
                        if m == VACUUM || flora(self, m) || !matches!(self.world.planet.mats.get(m).state, State::Solid | State::Powder) {
                            continue;
                        }
                        let look = self.world.look(c.0, c.1);
                        // (Loose ground is never glazed: glass doesn't settle
                        // and holds up what is over it, and loose rubble
                        // glazed while still to settle froze a crater's rim
                        // in teeth (the second skeptical pass, 8 Dec). It is
                        // charred instead, and settles as rubble does.)
                        let loose = self.loose.contains(&c);
                        if glass && !loose && look != Look::GLASS && look != Look::MELT {
                            self.world.set_look(c.0, c.1, Look::GLASS);
                            n_glass += 1;
                        } else if (scorched || glass) && (look == 0 || look == Look::RUBBLE || look == Look::CRACKED) {
                            self.world.set_look(c.0, c.1, Look::SCORCHED);
                            n_scorch += 1;
                        }
                    }
                }
                x += step;
            }
        }
        if blast_log() {
            eprintln!("blast log: scar: glass out to {glass_m:.0} m, scorched out to {scorch_m:.0} m: {n_seen} places seen, {n_glass} cells glazed, {n_scorch} scorched");
        }
    }

    fn flash_work(&mut self, f: &mut Flash, age: f64, plants: &mut Vec<(i64, i64)>, budget: &mut u64) -> bool {
        let flora = |s: &Self, m: MatId| m != VACUUM && s.units.is_flora.get(m as usize).copied().unwrap_or(false);
        let (src, at, q) = (f.src, f.at, f.q);
        let ball2 = f.fireball * f.fireball;
        let up_s = unit_of(src);
        let mut col = CellSet::default();
        while *budget > 0 {
            // The side it has got less far along first.
            let k = match (f.done[0], f.done[1]) {
                (true, true) => break,
                (true, false) => 1,
                (false, true) => 0,
                _ => (f.x[1] < f.x[0]) as usize,
            };
            let x = f.x[k];
            if x > f.reach {
                f.done[k] = true;
                continue;
            }
            let due = if x < f.ground_r { f.full_s * (x / f.fireball.max(1e-9)).powf(1.0 / FIREBALL_POW) } else { f.peak_s };
            if age < due {
                return false;
            }
            let sign = if k == 0 { -1.0 } else { 1.0 };
            let ang = f.a0 + sign * x / f.g0;
            let (ux, uy) = (ang.cos(), ang.sin());
            let gr = self.ground_from(ang, true, f.near[k]);
            f.near[k] = gr;
            let p = (ux * gr, uy * gr);
            // How high a point is over the line along the ground, as seen from
            // where the light comes from (radians); None for one over a quarter
            // of the way round from it, which it can't see.
            let t = (-up_s.1 * sign, up_s.0 * sign);
            let lift = |w: (f64, f64)| {
                let (dx, dy) = (w.0 - src.0, w.1 - src.1);
                let along = dx * t.0 + dy * t.1;
                (along > 0.0).then(|| (dx * up_s.0 + dy * up_s.1).atan2(along))
            };
            let Some(ground_lift) = lift(p) else {
                f.done[k] = true;
                continue;
            };
            // In sight of it: over the highest the ground has risen so far.
            let horizon = f.horizon[k];
            let sight = |w: (f64, f64)| lift(w).is_some_and(|e| e >= horizon - 1e-9);
            // Its heat there (cal/cm2).
            let cal = |w: (f64, f64)| q / (dist2(w, src).sqrt() / 1000.0).max(1e-3).powi(2);
            let seen = self.sandbox.sees(cell_of(p));
            let mut work = SPALL_GROUND_WORK;
            // The ground under the fireball glazed: melted, cooled to glass.
            if f.fireball > 0.0 && dist2(p, at) < ball2 {
                let c = cell_of((ux * (gr - 0.5), uy * (gr - 0.5)));
                let m = self.world.material(c.0, c.1);
                work += 2 * WORK_LOOK;
                if m != VACUUM && !flora(self, m) && !self.loose.contains(&c) && matches!(self.world.planet.mats.get(m).state, State::Solid | State::Powder) && self.world.look(c.0, c.1) != Look::GLASS {
                    self.world.set_look(c.0, c.1, Look::GLASS);
                    f.rep.glazed += 1;
                }
            }
            if f.flora {
                col.clear();
                let (found, w) = self.plants_over((ux, uy), gr, &mut col);
                work += w;
                // (From the ground up: the highest in sight it reaches is lit.)
                let mut top = None;
                for (c, _) in found {
                    let pc = mid(c);
                    work += 3 + WORK_LOOK;
                    if dist2(pc, at) < ball2 {
                        // In the fireball: vaporised, its mass let out to
                        // the sky.
                        let m = self.world.material(c.0, c.1);
                        if let Some(gone) = self.world.lift_cell(c.0, c.1) {
                            self.world.lose_aloft(gone);
                            self.cell_lifted(c);
                            self.apply_sandbox(vec![crate::sandbox::Change { cell: c, from: m, to: VACUUM }]);
                            plants.push(c);
                            f.rep.vaporised += 1;
                        }
                    } else if sight(pc) && cal(pc) >= f.ignite {
                        if f.burn {
                            top = Some(c);
                        } else if let Some(m) = self.world.lift_cell(c.0, c.1) {
                            // (No oxygen to burn in: scorched dead where it
                            // stands, it wilts.)
                            self.world.land_cell(c.0, c.1, m);
                            f.rep.scorched += 1;
                        }
                    }
                }
                if let Some(c) = top {
                    if !seen {
                        f.unseen[k].push(c);
                        f.rep.lit_unseen += 1;
                    } else if f.rep.lit < FLASH_LIT_MAX {
                        self.sandbox.heat_cell(&self.world, c, FLASH_LIGHT_K);
                        f.rep.lit += 1;
                    } else if let Some(m) = self.world.lift_cell(c.0, c.1) {
                        self.world.land_cell(c.0, c.1, m);
                        f.rep.scorched += 1;
                    }
                }
            }
            // The animals here: vaporised in the fireball; in sight of it,
            // burned to death by its heat, or killed by its radiation.
            let step = if seen || x < f.ground_r { 0.7 } else { FLASH_FAR_STEP };
            while f.next[k] < f.animals[k].len() && f.animals[k][f.next[k]].0 < x + 0.5 * step {
                let id = f.animals[k][f.next[k]].1;
                f.next[k] += 1;
                work += 2 + self.fauna.animals.len() as u64 / WORK_PASS;
                let Some(i) = self.fauna.animals.iter().position(|an| an.id == id) else { continue };
                let pos = self.fauna.animals[i].pos;
                let u = unit_of(pos);
                let head = (pos.0 + u.0, pos.1 + u.1);
                let vapour = dist2(pos, at) < ball2;
                let (burned, rayed) = if !vapour && sight(head) { (cal(head) >= BURN_CAL, dist2(head, src).sqrt() <= f.rad_m) } else { (false, false) };
                if !(vapour || burned || rayed) {
                    continue;
                }
                let an = self.fauna.animals.remove(i);
                self.fauna.alarms.push((an.herd, an.pos));
                self.fauna.lost += 1;
                if vapour {
                    f.rep.animals_vaporised += 1;
                } else if burned {
                    f.rep.animals_burned += 1;
                } else {
                    f.rep.animals_irradiated += 1;
                }
            }
            f.horizon[k] = f.horizon[k].max(ground_lift);
            f.x[k] += step;
            *budget = budget.saturating_sub(work);
        }
        if !(f.done[0] && f.done[1]) {
            return false;
        }
        // The plants it set alight out of sight burn as math (see `Fire`).
        for k in 0..2 {
            let cells = std::mem::take(&mut f.unseen[k]);
            if cells.is_empty() || self.units.fires_out.len() >= 64 {
                continue;
            }
            let mut fire = Fire::default();
            for c in cells {
                fire.seen.insert(c);
                fire.front.push_back(c);
            }
            self.units.fires_out.push(fire);
        }
        f.rep.done = true;
        true
    }

    /// A blast's spall (see `Spall`) worked out while `budget` lasts: along
    /// the ground for what it kicks up, then (in sight) when and how fast
    /// each piece goes.
    fn spall_work(&mut self, sp: &mut Spall, budget: &mut u64) {
        let tick_s = self.eco.tick_s;
        while *budget > 0 {
            match sp.stage {
                SpallStage::Scan => {
                    if sp.x > sp.reach {
                        sp.looked = CellSet::default();
                        sp.stage = if sp.seen { SpallStage::Pieces } else { SpallStage::Ready };
                        continue;
                    }
                    let x = sp.x;
                    sp.x += 0.7;
                    // (The crater's own ground goes as its dome.)
                    if sp.hole.is_some_and(|(wl, wr)| x >= -wl && x <= wr) {
                        *budget -= 1;
                        continue;
                    }
                    let v = if sp.heave > 0.0 { super::fissure::heave_v(sp.v0, sp.heave, x) } else { spall_v(sp.v0, sp.depth, x) };
                    let ang = sp.a0 + x / sp.g0;
                    let (ux, uy) = (ang.cos(), ang.sin());
                    // (One look for the ground, not the crater's three: there
                    // is no shaft out here to look past.)
                    let gr = self.ground_from(ang, true, sp.near);
                    sp.near = gr;
                    let (found, mut work) = self.plants_over((ux, uy), gr, &mut sp.looked);
                    work += SPALL_GROUND_WORK;
                    // Each plant found goes whole, with the ground under its
                    // stem: its crown too, which spreads over ground where
                    // nothing stands straight up from it (taken a column at
                    // a time, the crown hung in the air for seconds and then
                    // sank in a heap where it was; 27 Nov).
                    let mut grow: Vec<(i64, i64)> = found.iter().map(|f| f.0).collect();
                    let mut k = 0;
                    while k < grow.len() && grow.len() < HANG_MAX {
                        let q = grow[k];
                        k += 1;
                        for e in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let o = (q.0 + e.0, q.1 + e.1);
                            work += WORK_LOOK;
                            let m = self.world.material(o.0, o.1);
                            if m == VACUUM || !self.units.is_flora.get(m as usize).copied().unwrap_or(false) || sp.root.get(m as usize).copied().unwrap_or(false) {
                                continue;
                            }
                            // (Not the crater's, nor past the zone's edge.)
                            let po = mid(o);
                            let d = po.1.atan2(po.0) - sp.a0;
                            let xo = d.sin().atan2(d.cos()) * sp.g0;
                            if xo.abs() > sp.reach || sp.hole.is_some_and(|(wl, wr)| xo >= -wl && xo <= wr) {
                                continue;
                            }
                            if sp.looked.insert(o) {
                                grow.push(o);
                            }
                        }
                    }
                    for (n, c) in grow.into_iter().enumerate() {
                        let z = found.get(n).map_or_else(|| len(mid(c)) - gr, |f| f.1);
                        sp.take.push((c, x, -z.max(0.5)));
                        sp.plants.push(c);
                    }
                    // The ground's top layer: its rock, soil and rubble (not
                    // water or magma, which would land as rubble).
                    if sp.seen {
                        let thick = if sp.heave > 0.0 {
                            super::fissure::heave_deep(sp.heave, x)
                        } else if v >= SPALL_DEEP_FROM {
                            SPALL_DEEP_M
                        } else {
                            SPALL_THIN_M
                        };
                        let mut z = 0.0;
                        while z < thick {
                            let c = cell_of((ux * (gr - 0.5 - z), uy * (gr - 0.5 - z)));
                            work += 1;
                            if sp.looked.insert(c) {
                                work += 2 * WORK_LOOK;
                                let m = self.world.material(c.0, c.1);
                                if m != VACUUM && matches!(self.world.planet.mats.get(m).state, State::Solid | State::Powder) {
                                    sp.take.push((c, x, z));
                                    // (As the crater's: see `Crater::plants`.)
                                    if z == 0.0 || self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                                        sp.plants.push(c);
                                    }
                                }
                            }
                            z += 0.7;
                        }
                    }
                    *budget = budget.saturating_sub(work);
                }
                SpallStage::Pieces => {
                    if sp.i == 0 && sp.pieces.is_empty() {
                        // Nearest the charge first (as the shock gets there),
                        // a big one's in clumps.
                        let n = sp.take.len();
                        sp.take.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()).then(a.0.cmp(&b.0)));
                        sp.side = if n > SPALL_PIECES { 2.0 } else { 1.0 };
                        let heave = sp.heave > 0.0;
                        sp.first = sp.take.first().map_or(0.0, |t| if heave { t.1.abs() } else { sp.depth.hypot(t.1) } / sp.shock);
                        *budget = budget.saturating_sub(n as u64);
                    }
                    if sp.i >= sp.take.len() {
                        for p in sp.pieces.iter_mut() {
                            let n = p.cells.len() as f64;
                            p.at = (p.at.0 / n, p.at.1 / n);
                            p.from = p.at;
                            p.vel = (p.vel.0 / n, p.vel.1 / n);
                            p.hop /= n;
                        }
                        sp.pieces.sort_by_key(|p| p.due);
                        sp.take = Vec::new();
                        sp.open = Default::default();
                        sp.stage = SpallStage::Ready;
                        continue;
                    }
                    let k = sp.i;
                    let (c, x, z) = sp.take[k];
                    sp.i += 1;
                    // It goes when the shock gets there, or a little after
                    // (at most SPALL_LIFT_PER_S cells a second).
                    let t = (if sp.heave > 0.0 { x.abs() } else { sp.depth.hypot(x) } / sp.shock).max(sp.first + k as f64 / SPALL_LIFT_PER_S);
                    let due = (t / tick_s).round() as u64;
                    let p = mid(c);
                    let u = unit_of(p);
                    let mut vel = if sp.heave > 0.0 {
                        // A fissure charge's heave swells the ground up a
                        // little, like a blanket, and lets it down: at most
                        // HEAVE_SWELL of how deep it goes, the deeper less
                        // (a sheet two to ten metres thick thrown twenty
                        // metres up floated over the sky: 30 Nov).
                        let thick = super::fissure::heave_deep(sp.heave, x);
                        let v = super::fissure::heave_v(sp.v0, sp.heave, x).min(hop_v(HEAVE_SWELL * thick));
                        super::fissure::heave_vel(p, x, sp.heave, v * (1.0 - 0.7 * (z.max(0.0) / thick).min(1.0)))
                    } else {
                        // (Each piece its own way: a share faster or slower,
                        // turned a few degrees, the deeper a little slower,
                        // so the layer breaks up as it flies. All alike, the
                        // ground's top flew as one thin sheet, drawn as two
                        // ruled lines up to a peak over a buried charge,
                        // a "tent": 8 Dec. `spall_scatter`, tunable.)
                        let sc = self.world.tune.get("spall_scatter", 0.25);
                        let r = |k: u64| crate::noise::unit(hash(0x5CA7, c.0, c.1, k)) * 2.0 - 1.0;
                        let thick = if spall_v(sp.v0, sp.depth, x) >= SPALL_DEEP_FROM { SPALL_DEEP_M } else { SPALL_THIN_M };
                        let k = (1.0 + sc * r(1)) * (1.0 - 0.6 * sc * (z.max(0.0) / thick).min(1.0));
                        let v = spall_vel(p, x, sp.depth, spall_v(sp.v0, sp.depth, x) * k);
                        let turn = 0.7 * sc * r(2);
                        (v.0 * turn.cos() - v.1 * turn.sin(), v.0 * turn.sin() + v.1 * turn.cos())
                    };
                    // A plant on it is torn away downwind too, by the air
                    // blast's wind there (as `air_plants` throws those past
                    // the zone; the front gets there a moment after the
                    // ground jumps, which is not waited for).
                    if let Some(rep) = sp.air.filter(|_| z < 0.0) {
                        let d = (p.0 - rep.src.0).hypot(p.1 - rep.src.1);
                        let m = self.world.material(c.0, c.1);
                        let share = if sp.wood.get(m as usize).copied().unwrap_or(false) { PLANT_FLY_WOOD } else { PLANT_FLY_LEAF };
                        let vh = (wind_mps(rep.kpa(d)) * share).min(PLANT_FLY_MAX) * if x < 0.0 { -1.0 } else { 1.0 };
                        vel = (vel.0 - u.1 * vh, vel.1 + u.0 * vh);
                    }
                    let rise = vel.0 * u.0 + vel.1 * u.1;
                    // Pulled back down so that it is back within about
                    // SPALL_HOP_S, and at least as hard as on Earth.
                    let fall = SPALL_FALL.max(2.0 * rise / SPALL_HOP_S);
                    let fresh = if self.world.generate_leaf(c.0, c.1) { FRESH_LEAF } else { 0 };
                    *budget = budget.saturating_sub(3 + WORK_LOOK + fresh);
                    let key = (due, (x / sp.side).floor() as i64, (z / sp.side).floor() as i64);
                    let most = (sp.side * sp.side) as usize;
                    match sp.open.get(&key).copied() {
                        Some(i) if sp.pieces[i].cells.len() < most => {
                            let pc = &mut sp.pieces[i];
                            pc.cells.push(c);
                            pc.at = (pc.at.0 + p.0, pc.at.1 + p.1);
                            pc.vel = (pc.vel.0 + vel.0, pc.vel.1 + vel.1);
                            pc.hop += fall;
                        }
                        _ => {
                            sp.open.insert(key, sp.pieces.len());
                            sp.pieces.push(Ejecta { hop: fall, ..Ejecta::thrown(due, vec![c], p, vel, 0.0) });
                        }
                    }
                }
                SpallStage::Ready | SpallStage::Kill(_) => return,
            }
        }
    }

    /// Out of sight, the plants on a blast's kicked-up ground killed where
    /// they stand (lifted and set down again in place: cut off, they wilt),
    /// while `budget` lasts. Returns whether that is done.
    fn spall_kill(&mut self, sp: &mut Spall, budget: &mut u64) -> bool {
        let SpallStage::Kill(mut i) = sp.stage else { return true };
        while i < sp.plants.len() {
            if *budget == 0 {
                sp.stage = SpallStage::Kill(i);
                return false;
            }
            let c = sp.plants[i];
            i += 1;
            *budget = budget.saturating_sub(2 + WORK_LOOK);
            let m = self.world.material(c.0, c.1);
            if m == VACUUM || !self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                continue;
            }
            if let Some(m) = self.world.lift_cell(c.0, c.1) {
                self.world.land_cell(c.0, c.1, m);
            }
        }
        true
    }

    /// Plants left hanging once a blast has thrown the ground from under
    /// them (a crown whose trunk went with the crater, a branch over the
    /// kicked-up ground, a vine on a tree its air blast blew down) do not
    /// live on: once all it throws is lifted (and its air blast's walk for
    /// plants is over), the plants round each plant cell it threw are
    /// followed through, cell to cell, while `budget` lasts. Those not joined up to the ground (nor to
    /// a stand bigger than HANG_MAX cells, which holds itself up) fall, as
    /// kicked-up ground does, and wilt where they land. (Finished at once, as
    /// for a save, none are looked for: the bodies' own search for what is
    /// cut free lets them fall in time.)
    fn blast_hang(&mut self, j: &mut BlastJob, budget: &mut u64) {
        loop {
            match std::mem::replace(&mut j.hang, Hang::Done) {
                Hang::Done => return,
                Hang::Wait => {
                    if j.front.is_infinite() {
                        return;
                    }
                    if j.spall.is_some() || !j.crater_done || self.tick <= j.lifted_by || j.air.as_ref().is_some_and(|a| !a.walked) || j.flash.is_some() {
                        j.hang = Hang::Wait;
                        return;
                    }
                    // (Once now, and again as what it threw has come down
                    // over it: see `blast_scar`.)
                    if let Some(scar) = j.scar.take() {
                        let now = self.time();
                        self.blast_scar(scar);
                        self.scars.push((now + 12.0, scar));
                        self.scars.push((now + 30.0, scar));
                    }
                    if j.plants.is_empty() {
                        return;
                    }
                    j.hang = Hang::Look(0, CellSet::default());
                }
                Hang::Look(mut i, mut held) => {
                    if j.front.is_infinite() {
                        return;
                    }
                    // (What falls is looked round too: a leaf may hang on
                    // one that fell.)
                    while i < j.plants.len() {
                        if *budget == 0 {
                            j.hang = Hang::Look(i, held);
                            return;
                        }
                        let c = j.plants[i];
                        i += 1;
                        let (work, fell) = self.hang_round(c, &mut held);
                        j.plants.extend(fell);
                        *budget = budget.saturating_sub(work);
                    }
                    j.plants = Vec::new();
                    return;
                }
            }
        }
    }

    /// The plants round the place `c` a plant was thrown from, looked at
    /// for hanging (see `blast_hang`); `held` the plant cells found joined
    /// up to what holds them. Joined side by side, as the world holds a
    /// piece cut free together (`bodies::Bodies::break_free`): a leaf
    /// touching only the corner of a piece of rock the crater undercut was
    /// left hanging when that piece fell. Returns the work, and the cells
    /// that fell.
    fn hang_round(&mut self, c: (i64, i64), held: &mut CellSet) -> (u64, Vec<(i64, i64)>) {
        const ROUND: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        let flora = |s: &Self, m: MatId| m != VACUUM && s.units.is_flora.get(m as usize).copied().unwrap_or(false);
        let mut work = 8 * WORK_LOOK;
        let mut fell = Vec::new();
        for d in ROUND {
            let n = (c.0 + d.0, c.1 + d.1);
            // (Not a plant cell that has fallen already and lies loose: loose
            // settling takes it on. Out of sight, one set down at once on
            // the plant under it lay where it had hung, was found hanging
            // again, fell again, and so on: after a big blast the search
            // never ended, half a million cells long a minute on and all the
            // blast's budget every tick.)
            if held.contains(&n) || self.loose.contains(&n) || !flora(self, self.world.material(n.0, n.1)) {
                continue;
            }
            // Followed through, cell to cell, until it meets anything that
            // is not a plant (the ground, rock) or a plant already found held,
            // or grows too big to be hanging. (Not loose rubble: it holds
            // nothing up, and as it settles it falls past a leaf a cell a
            // tick.)
            let mut group = vec![n];
            let mut set = CellSet::default();
            set.insert(n);
            let (mut k, mut up) = (0, false);
            'follow: while k < group.len() {
                let q = group[k];
                k += 1;
                for e in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let o = (q.0 + e.0, q.1 + e.1);
                    work += WORK_LOOK;
                    let m = self.world.material(o.0, o.1);
                    if m == VACUUM || set.contains(&o) || self.loose.contains(&o) {
                        continue;
                    }
                    if held.contains(&o) || !flora(self, m) {
                        up = true;
                        break 'follow;
                    }
                    set.insert(o);
                    group.push(o);
                    if group.len() > HANG_MAX {
                        up = true;
                        break 'follow;
                    }
                }
            }
            if up {
                held.extend(group);
                continue;
            }
            let mut landed = Vec::new();
            for q in group {
                let Some(m) = self.world.lift_cell(q.0, q.1) else { continue };
                self.cell_mined(q);
                self.progress.remove(&q);
                self.reserved.remove(&q);
                self.open_cell(q);
                self.bodies.throw_flight(&mut self.world, mid(q), &[m], (0.0, 0.0), crate::bodies::Flight::hop(SPALL_FALL), &mut landed);
                work += 3 + WORK_LOOK;
                fell.push(q);
            }
            self.thrown_landed(landed);
        }
        (work, fell)
    }

    /// Searching on for an open way up from a blast's charge to open sky
    /// over the ground (through open space and the cells in `loose`), within
    /// reach of the blast, while `budget` lasts (it was done all in one
    /// tick, up to 40,000 cells and their ground: 30 to 140 ms). Returns the
    /// cell where it comes out, or None for no way, once the search is
    /// over; or None, the search kept to go on next tick.
    fn way_up(&self, w: &mut WayUp, budget: &mut u64) -> Option<Option<(i64, i64)>> {
        let (from, limit, r0) = (w.from, w.limit, w.r0);
        while *budget > 0 {
            let Some(c) = w.queue.pop_front() else { return Some(None) };
            if w.seen.len() > 40_000 {
                return Some(None);
            }
            let mut work = 1;
            let p = mid(c);
            let a = p.1.atan2(p.0);
            let key = (a * r0).round() as i64;
            // The ground's height by direction, worked out as needed: a walk
            // down through the air, each cell of it worked out from the
            // generator (about half a millisecond from over the highest the
            // ground could be), so started just over the ground found a
            // step or so to the side, where there is one.
            let top = match w.tops.get(&key) {
                Some(&t) => t,
                None => {
                    let near = (1..=3).find_map(|k| w.tops.get(&(key - k)).or_else(|| w.tops.get(&(key + k))).copied());
                    let t = match near {
                        Some(near) => {
                            work += WORK_GROUND_NEAR;
                            self.ground_from(a, true, near)
                        }
                        None => {
                            work += WORK_GROUND;
                            self.ground_at(a, true)
                        }
                    };
                    w.tops.insert(key, t);
                    t
                }
            };
            if len(p) >= top {
                return Some(Some(c));
            }
            // Up, across, down, and up a diagonal (never down one), as the
            // proving ground looks, in the frame of the ground here.
            let pu = unit_of(mid(c));
            let st = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
            let upv = (st(pu.0), st(pu.1));
            let side = (-upv.1, upv.0);
            let dirs = [upv, side, (-side.0, -side.1), (-upv.0, -upv.1), (upv.0 + side.0, upv.1 + side.1), (upv.0 - side.0, upv.1 - side.1)];
            for d in dirs {
                let n = (c.0 + d.0, c.1 + d.1);
                if w.seen.contains(&n) {
                    continue;
                }
                let dx = (n.0 - from.0) as f64;
                let dy = (n.1 - from.1) as f64;
                if dx * dx + dy * dy > limit * limit {
                    continue;
                }
                work += WORK_LOOK;
                let m = self.world.material(n.0, n.1);
                if m != VACUUM && !self.loose.contains(&n) && !self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    continue;
                }
                w.seen.insert(n);
                w.queue.push_back(n);
            }
            *budget = budget.saturating_sub(work);
        }
        None
    }

    /// Kilograms of uranium in one nuclear charge (its strict "fissile"
    /// components).
    pub(super) fn fissile_per_charge(&self) -> f64 {
        let r = &self.eco.recipe;
        let Some(p) = r.index("nuclear-charge") else { return 0.0 };
        r.part[p].make.iter().filter(|c| !c.of.is_empty() && c.of.iter().all(|ch| ch.el == "U")).map(|c| c.kg).sum()
    }

    /// Whether a sapper can have a nuclear charge: one in stock, the
    /// stockpile can make one, or the fuser can make the uranium for one.
    pub(super) fn nuclear_ok(&self) -> bool {
        let r = &self.eco.recipe;
        let Some(p) = r.index("nuclear-charge") else { return true };
        if self.parts.n[p] > 0 {
            return true;
        }
        let els = &self.world.planet.mats.elements;
        let comps: Vec<(&crate::recipes::Component, f64)> = r.part[p].make.iter().map(|c| (c, c.kg)).collect();
        if self.stock.plan_refined(els, &comps).is_some() {
            return true;
        }
        let f = &self.eco.fuser;
        let Some(u) = els.index("U") else { return false };
        if f.fuse.is_empty() {
            return false;
        }
        let need = self.fissile_per_charge();
        let can = self.stock.refined[u] + f.makeable(els, &self.stock.refined, u, crate::fuser::DEPTH).0;
        // (Three steps of fusing at most, for every kilogram.)
        let energy = self.energy - self.energy_floor() - f.spare_energy;
        can >= need && energy >= 3.0 * need * f.energy_per_kg
    }

    /// The conventional charge a sapper would be built with now: none while
    /// a nuclear one can be had, else the first the stockpile can cast (with
    /// `charge_keep_back` as much again left over). None too when none can be.
    pub(super) fn sapper_charge(&self) -> Option<usize> {
        if self.nuclear_ok() {
            return None;
        }
        let sp = &self.eco.units.sapper;
        let els = &self.world.planet.mats.elements;
        sp.charge.iter().position(|ch| {
            let kg = ch.kg_for(sp.yield_kt) * (1.0 + sp.charge_keep_back.max(0.0));
            let comps: Vec<(&crate::recipes::Component, f64)> = ch.make.iter().map(|c| (c, c.kg * kg)).collect();
            self.stock.plan_refined(els, &comps).is_some()
        })
    }

    /// A sapper's bay starts it: cast its conventional charge straight from
    /// the stockpile, or note its nuclear one. False (nothing taken) if the
    /// charge can't be cast after all.
    pub(super) fn cast_charge(&mut self) -> bool {
        match self.sapper_charge() {
            None => {
                let f = self.fissile_per_charge();
                self.units.charges.push_back(f);
                true
            }
            Some(i) => {
                let sp = &self.eco.units.sapper;
                let ch = &sp.charge[i];
                let kg = ch.kg_for(sp.yield_kt);
                let comps: Vec<(&crate::recipes::Component, f64)> = ch.make.iter().map(|c| (c, c.kg * kg)).collect();
                let Some(take) = self.stock.plan_refined(&self.world.planet.mats.elements, &comps) else { return false };
                let name = ch.name.clone();
                let spent = self.stock.take(&take);
                self.stock_spent += spent;
                self.units.conventional += 1;
                self.units.explosive_kg += spent;
                self.units.charges.push_back(0.0);
                self.director_log_push(format!("no uranium: a sapper gets a {:.0} t {name} charge", spent / 1000.0));
                true
            }
        }
    }

    /// A cell is taken whole: unreacted uranium left in it goes with it
    /// (`carried`: into the cutter's load, else lost).
    pub(super) fn undope(&mut self, c: (i64, i64), carried: bool) {
        if self.units.dope.is_empty() {
            return;
        }
        let Some(u) = self.units.dope.remove(&c) else { return };
        if !carried {
            return;
        }
        if let Some(i) = self.world.planet.mats.elements.index("U") {
            self.transit.kg[i] += u;
            self.transit.total += u;
            self.units.undoped_kg += u;
        }
    }

    /// Sappers' charges so far: conventional charges cast, kg of explosive
    /// in them, kg of unreacted uranium left in rubble, kg of it brought back.
    pub fn charge_totals(&self) -> (u64, f64, f64, f64) {
        let u = &self.units;
        (u.conventional, u.explosive_kg, u.doped_kg, u.undoped_kg)
    }

    /// Charges and the fuser, for the F1 panel.
    pub fn charge_lines(&self) -> Vec<String> {
        let u = &self.units;
        let mut v = Vec::new();
        if self.prod.bays_of(Unit::Sapper) > 0 {
            let now = match self.sapper_charge() {
                Some(i) => {
                    let sp = &self.eco.units.sapper;
                    let ch = &sp.charge[i];
                    format!("conventional ({}, {:.0} t)", ch.name, ch.kg_for(sp.yield_kt) / 1000.0)
                }
                None if self.nuclear_ok() => "nuclear".to_string(),
                None => "none yet (no uranium, not enough for a conventional one)".to_string(),
            };
            v.push(format!(
                "  sapper charges now: {now} · conventional cast {} ({:.0} t of explosive) · uranium left in rubble {:.1} kg, brought back {:.1} kg",
                u.conventional,
                u.explosive_kg / 1000.0,
                u.doped_kg,
                u.undoped_kg
            ));
        }
        v.extend(self.fuser.lines(&self.eco.fuser));
        v
    }

    /// Saves (version 13): the fuser, sappers' charges, uranium in rubble.
    pub(super) fn write_charges(&self, o: &mut crate::save::W) {
        o.f64s(&self.fuser.made);
        o.f64(self.fuser.energy);
        let u = &self.units;
        o.f64s(&u.sappers.iter().map(|s| s.fissile).collect::<Vec<_>>());
        o.f64s(&u.charges.iter().copied().collect::<Vec<_>>());
        o.u64(u.conventional);
        o.f64(u.explosive_kg);
        o.f64(u.doped_kg);
        o.f64(u.undoped_kg);
        let mut dope: Vec<((i64, i64), f64)> = u.dope.iter().map(|(c, k)| (*c, *k)).collect();
        dope.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        o.u32(dope.len() as u32);
        for (c, k) in dope {
            put_cell(o, c);
            o.f64(k);
        }
    }

    pub(super) fn read_charges(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        self.fuser.made = r.f64s()?;
        self.fuser.energy = r.f64()?;
        let fissile = r.f64s()?;
        for (s, f) in self.units.sappers.iter_mut().zip(fissile) {
            s.fissile = f;
        }
        self.units.charges = r.f64s()?.into_iter().collect();
        self.units.conventional = r.u64()?;
        self.units.explosive_kg = r.f64()?;
        self.units.doped_kg = r.f64()?;
        self.units.undoped_kg = r.f64()?;
        for _ in 0..r.u32()? {
            let c = get_cell(r)?;
            let k = r.f64()?;
            self.units.dope.insert(c, k);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sim() -> Sim {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let base = crate::load_body(&data, "barren-world").unwrap();
        let mut spec = base.spec.clone();
        spec.radius_m = 3000.0;
        let p = crate::planet::Planet::new(spec, base.mats.clone()).unwrap();
        let eco = crate::economy::Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
        Sim::new(crate::world::World::new(p), eco)
    }

    /// A blast's timeline follows the research (docs/explosion-sequence.md):
    /// the shock reaches the surface over a sapper's 10 kt charge in a
    /// fiftieth of a second at granite's speed, the dome bursts at 0.85
    /// W^1/3 s (about half that for a conventional charge), sooner when
    /// shallow and at once on the surface; and the hole it leaves goes from
    /// a crater to a subsidence crater, a mound and nothing as it goes deeper
    /// (a conventional charge's about 1.3 times as deep).
    #[test]
    fn a_blast_times_its_events_by_its_kind_yield_and_depth() {
        let close = |a: f64, b: f64| (a - b).abs() < 1e-3 * b.abs().max(1e-3);
        let t = BlastTimeline::new(true, 10.0, 79.0, 5_500.0, false);
        assert!(close(t.t_surface, 79.0 / 5_500.0), "the shock at the surface at {} s", t.t_surface);
        assert!(close(t.t_vent, 0.85 * 10f64.cbrt()), "the dome bursts at {} s", t.t_vent);
        assert_eq!(t.kind, CraterKind::Crater);
        // Conventional: sooner (its dome's full time needs it a little
        // deeper than 79 m, at 1.3 x 30 m/kt^1/3).
        let c = BlastTimeline::new(false, 10.0, 79.0, 5_500.0, false);
        assert!(close(c.t_vent, 0.45 * 10f64.cbrt() * (79.0 / 10f64.cbrt() / 39.0)), "conventional: {} s", c.t_vent);
        assert!(c.t_vent < 0.6 * t.t_vent);
        // The same scaled depth at 10,000 kt: all of it 10 times later; the
        // kind of hole scales as W^0.294, so it is a little deeper for it.
        let big = BlastTimeline::new(true, 10_000.0, 790.0, 5_500.0, false);
        assert!(close(big.t_vent, 10.0 * t.t_vent) && close(big.t_surface, 10.0 * t.t_surface));
        assert_eq!(big.kind, CraterKind::Crater);
        // Shallow: sooner, in proportion; on the surface, at once.
        let shallow = BlastTimeline::new(true, 10.0, 32.3, 5_500.0, false);
        assert!(close(shallow.t_vent, 0.5 * t.t_vent), "shallow: {} s", shallow.t_vent);
        let surface = BlastTimeline::new(true, 10.0, 0.0, 5_500.0, false);
        assert_eq!((surface.t_surface, surface.t_vent, surface.kind), (0.0, 0.0, CraterKind::Crater));
        // In the air: its shock reaches the ground at the speed of sound
        // with air, at once without (its flash); too high for its fireball
        // (221 m at 10 kt), no hole.
        let low = BlastTimeline::new(true, 10.0, -100.0, 5_500.0, true);
        assert!(close(low.t_surface, 100.0 / 340.0) && low.t_vent == low.t_surface && low.kind == CraterKind::Crater);
        assert_eq!(BlastTimeline::new(true, 10.0, -100.0, 5_500.0, false).t_surface, 0.0);
        assert_eq!(BlastTimeline::new(true, 10.0, -300.0, 5_500.0, true).kind, CraterKind::Air);
        // Deeper and deeper (10 kt: depth / W^0.294 = 76, 102, 152).
        let kind = |nuclear: bool, d: f64| BlastTimeline::new(nuclear, 10.0, d, 5_500.0, false).kind;
        assert_eq!([kind(true, 150.0), kind(true, 200.0), kind(true, 300.0)], [CraterKind::Subsidence, CraterKind::Mound, CraterKind::Contained]);
        assert_eq!([kind(false, 150.0), kind(false, 200.0), kind(false, 300.0)], [CraterKind::Crater, CraterKind::Subsidence, CraterKind::Mound]);
    }

    /// The ground over a buried charge jumps when its shock gets there:
    /// about as fast as Sedan's (32 m/s at 41 m/kt^1/3), the same at the
    /// same scaled depth at any yield, faster shallower (at most 100 m/s),
    /// falling off away from over it out to where it jumps at 3 m/s, mostly
    /// up; nothing for a charge on or over the ground. Its crater's ground
    /// rises as a dome only where the dome bursts a tick or more after.
    #[test]
    fn the_ground_over_a_blast_jumps_by_its_depth() {
        let sedan = spall_v0(104.0, 194.0);
        assert!((28.0..40.0).contains(&sedan), "Sedan's ground jumps at {sedan} m/s");
        let t = BlastTimeline::new(true, 10.0, 79.0, 5_500.0, false);
        let big = BlastTimeline::new(true, 10_000.0, 790.0, 5_500.0, false);
        assert!((t.spall_v0 - big.spall_v0).abs() < 1e-9 && (35.0..50.0).contains(&t.spall_v0), "{} m/s at 10 kt", t.spall_v0);
        assert!((big.spall_m - 10.0 * t.spall_m).abs() < 1e-6, "the zone scales with the depth");
        assert!(t.spall_m > 2.0 * 79.0 && t.spall_m <= 3.0 * 79.0 + 1e-9, "out to {} m", t.spall_m);
        assert!((spall_v(t.spall_v0, 79.0, t.spall_m) - SPALL_MIN_MPS).abs() < 1e-6, "it ends where the ground jumps at the least");
        let k = spall_v(t.spall_v0, 79.0, 79.0) / t.spall_v0;
        assert!((0.3..0.4).contains(&k), "one depth out, about a third as fast ({k})");
        assert_eq!(spall_v0(10.0, 2.0), SPALL_V_MAX);
        assert!(spall_v0(10.0, 300.0) < 10.0, "deep down, gently");
        let surface = BlastTimeline::new(true, 10.0, 0.0, 5_500.0, false);
        let air = BlastTimeline::new(true, 10.0, -50.0, 5_500.0, true);
        assert_eq!((surface.spall_v0, surface.spall_m, air.spall_v0, air.spall_m), (0.0, 0.0, 0.0, 0.0));
        assert!(t.domed(0.1) && !surface.domed(0.1) && !air.domed(0.1));
        // Mostly up: straight up over the charge, at about 50 degrees at the
        // zone's edge, away from the charge.
        let p = (0.0, 3_000.0);
        let v = spall_vel(p, 0.0, 79.0, 10.0);
        assert!(v.0.abs() < 1e-9 && (v.1 - 10.0).abs() < 1e-9);
        let v = spall_vel(p, t.spall_m, 79.0, 10.0);
        let up = v.1.atan2(-v.0).to_degrees();
        assert!(v.0 < 0.0 && (40.0..65.0).contains(&up), "at the edge {up} degrees over the ground");
    }

    /// The air blast follows the research (docs/explosion-sequence.md): in
    /// the open it is the Kinney-Graham fit for half a nuclear yield's worth
    /// of TNT, doubled back by the ground (1.8 times), so a 10 kt surface
    /// burst knocks down 90% of trees (35 kPa) about a kilometre out; buried
    /// at a sapper's depth (about 40 m / W^0.294) it lets out 5 to 10% of
    /// that, so trees go down only a few hundred metres out, past the
    /// ground's jump; contained, next to nothing gets out but the push of
    /// the ground's jump (0.41 kPa a m/s of it). A conventional charge of the
    /// same yield is all blast. It runs at the speed of sound from the
    /// ground over a buried charge when its shock gets there.
    #[test]
    fn an_air_blast_is_as_strong_as_its_burial_lets_it_be() {
        assert!((transmit(0.0) - 1.0).abs() < 1e-12 && (transmit(45.0) - 0.075).abs() < 1e-9 && (transmit(11.25) - 0.3).abs() < 1e-9);
        assert!(transmit(40.0) > 0.05 && transmit(40.0) < 0.1 && transmit(130.0) < 0.015, "{} at a sapper's depth", transmit(40.0));
        let w = wind_mps(35.0);
        assert!((65.0..85.0).contains(&w), "the wind behind 35 kPa is {w} m/s");
        assert!((blown_down(24.0) - 0.3).abs() < 1e-9 && (blown_down(37.5) - 0.9).abs() < 1e-9 && blown_down(15.0) == 0.0 && blown_down(45.0) == 1.0);
        let s = sim();
        let at = (0.0, 2_000.0);
        let up = (0.0, 1.0);
        let rep = |nuclear: bool, depth: f64| s.air_blast(&BlastTimeline::new(nuclear, 10.0, depth, 3_000.0, true), at, up, 1, 0.0).rep;
        let surface = rep(true, 0.0);
        let d = surface.reach(35.0);
        assert!((800.0..1_100.0).contains(&d), "10 kt on the surface: 35 kPa {d} m out");
        assert_eq!((surface.src, surface.t0), (at, 0.0));
        // Each further out weaker.
        assert!((1..40).all(|k| surface.kpa(50.0 * k as f64) > surface.kpa(50.0 * (k + 1) as f64)));
        let sapper = rep(true, 79.0);
        let d = sapper.reach(35.0);
        let spall = BlastTimeline::new(true, 10.0, 79.0, 3_000.0, true).spall_m;
        assert!(d > spall && d < 450.0, "at a sapper's depth: 35 kPa {d} m out (the ground jumps out to {spall} m)");
        assert!((sapper.src.1 - 2_079.0).abs() < 1e-9 && (sapper.t0 - 79.0 / 3_000.0).abs() < 1e-9, "from the ground over it as its shock gets there");
        assert!((sapper.piston_kpa - 0.41 * spall_v0(10.0, 79.0)).abs() < 1e-9 && (14.0..20.0).contains(&sapper.piston_kpa), "the ground's push {} kPa", sapper.piston_kpa);
        // Contained: the ground's push is what there is.
        let deep = rep(true, 400.0);
        assert!(deep.trans < 0.005 && deep.reach(35.0) < 1.0, "contained: let out {}, 35 kPa {} m out", deep.trans, deep.reach(35.0));
        assert!((deep.kpa(400.0) - deep.piston_kpa).abs() < 1e-6 * deep.piston_kpa.max(1.0) && deep.kpa(800.0) < 0.6 * deep.kpa(400.0));
        // A conventional charge's is stronger at the same depth.
        let conv = rep(false, 79.0);
        assert!(conv.reach(35.0) > 1.3 * d, "conventional: 35 kPa {} m out", conv.reach(35.0));
        // In the air, from the charge at once (20 m up).
        let air = s.air_blast(&BlastTimeline::new(true, 10.0, -20.0, 3_000.0, true), at, up, 1, 0.0).rep;
        assert_eq!((air.src, air.t0, air.trans), (at, 0.0, 1.0));
        // Its front runs out faster than sound close in, at the speed of
        // sound once weak.
        assert!(air.t_at(340.0) < 0.9, "340 m out at {} s", air.t_at(340.0));
        let far = air.t_at(20_000.0) - air.t_at(19_000.0);
        assert!((far * SOUND_MPS / 1_000.0 - 1.0).abs() < 0.02, "far out it runs 1 km in {far} s");
        // 10 kt of TNT on the ground: stepped through Rankine-Hugoniot by
        // hand from the Kinney-Graham pressures (the accuracy critics, 8
        // Dec): about 226 m at 0.1 s, 403 m at 0.3 s and 681 m at 0.8 s.
        let tnt = s.air_blast(&BlastTimeline::new(false, 10.0, 0.0, 3_000.0, true), at, up, 1, 0.0).rep;
        for (t, want) in [(0.1, 226.0), (0.3, 403.0), (0.8, 681.0)] {
            let got = tnt.front.reach(t);
            eprintln!("10 kt of TNT on the ground: front {got:.0} m out at {t} s (the sum: {want} m)");
            assert!((got / want - 1.0).abs() < 0.15, "10 kt of TNT's front at {t} s: {got:.0} m, where the sum gives {want} m");
            assert!((tnt.front.secs(got) - t).abs() < 1e-3 * t.max(1.0), "secs and reach agree");
        }
    }

    /// A blast in the open follows the research (docs/explosion-sequence.md,
    /// "A blast in the open"): a nuclear 10 kt on the ground on a body with
    /// air has a fireball 221 m round, full size in about three quarters of a
    /// second; its heat peaks at about 0.12 s, 8.6 cal/cm2 a km out, enough
    /// to light leaves (3.9) out to about 1.5 km and to burn animals to death
    /// (8) out to about 1 km; its radiation kills out to 1.2 km; and it
    /// leaves a bowl 26 m each way and 12 m deep. Over the ground it is
    /// smaller and its heat goes further; too high, it leaves no hole. A
    /// conventional charge's fireball is small and short and gives no heat
    /// pulse; with no air there is no fireball, only the flash. Buried, none
    /// of it; and a buried conventional charge's gas comes out as a second
    /// air pulse when its dome bursts.
    #[test]
    fn a_blast_in_the_open_has_a_fireball_a_flash_and_a_shallow_bowl() {
        let close = |a: f64, b: f64, k: f64| (a - b).abs() <= k * b.abs();
        let t = BlastTimeline::new(true, 10.0, 0.0, 3_000.0, true);
        assert!(close(t.fireball_m, 221.0, 0.01) && close(t.fireball_s, 0.758, 0.01), "fireball {} m, full at {} s", t.fireball_m, t.fireball_s);
        assert!(close(t.thermal_s, 0.115, 0.02) && close(t.thermal_q * 10.0, 8.6, 1e-9), "heat peaks at {} s, {} cal/cm2 a km out", t.thermal_s, t.thermal_q * 10.0);
        assert!(close(t.bowl_m, 25.6, 0.01) && close(t.bowl_d, 11.8, 0.01), "a bowl {} m each way, {} m deep", t.bowl_m, t.bowl_d);
        assert_eq!((t.spall_v0, t.spall_m), (0.0, 0.0));
        let s = sim();
        let f = s.flash_new(&t, (0.0, 3_000.0)).expect("a nuclear blast in the open flashes").rep;
        assert!(close(f.ignite_cal, 3.86, 0.01) && close(f.ignite_m, 1_492.0, 0.01) && close(f.burn_m, 1_037.0, 0.01) && close(f.rad_m, 1_200.0, 1e-9), "{f:?}");
        // 100 m up: a smaller fireball, more of its heat out, a smaller bowl.
        let up = BlastTimeline::new(true, 10.0, -100.0, 3_000.0, true);
        assert!(up.fireball_m < t.fireball_m && up.thermal_q > t.thermal_q && up.thermal_q < THERMAL_AIR, "{up:?}");
        assert!(up.kind == CraterKind::Crater && up.bowl_m > 1.0 && up.bowl_m < t.bowl_m);
        let high = BlastTimeline::new(true, 10.0, -300.0, 3_000.0, true);
        assert!(high.kind == CraterKind::Air && high.bowl_m == 0.0 && close(high.thermal_q, THERMAL_AIR, 1e-9));
        // Conventional: a small, short fireball and no heat pulse.
        let conv = BlastTimeline::new(false, 10.0, 0.0, 3_000.0, true);
        assert!(conv.fireball_m < 0.3 * t.fireball_m && conv.fireball_s < 0.1 && conv.thermal_q == 0.0 && s.flash_new(&conv, (0.0, 3_000.0)).is_none(), "{conv:?}");
        assert!(close(conv.bowl_m, t.bowl_m, 1e-9));
        // No air: no fireball, the flash alone.
        let bare = BlastTimeline::new(true, 10.0, 0.0, 3_000.0, false);
        assert!(bare.fireball_m == 0.0 && bare.thermal_q == THERMAL_BARE);
        // Buried: none of it.
        let buried = BlastTimeline::new(true, 10.0, 79.0, 3_000.0, true);
        assert!(buried.fireball_m == 0.0 && buried.thermal_q == 0.0 && buried.bowl_m == 0.0 && s.flash_new(&buried, (0.0, 3_000.0)).is_none());
        // A buried conventional charge's gas comes out when its dome bursts.
        let at = (0.0, 2_000.0);
        let cb = BlastTimeline::new(false, 10.0, 79.0, 3_000.0, true);
        let rep = s.air_blast(&cb, at, (0.0, 1.0), 1, 0.0).rep;
        assert!((rep.t_gas - cb.t_vent).abs() < 1e-12 && rep.t_gas > rep.t0 + 0.5, "{rep:?}");
        assert!((rep.t_at(300.0) - (cb.t_vent + rep.front.secs(300.0))).abs() < 1e-9, "its blast 300 m out comes with its gas");
        let nb = s.air_blast(&buried, at, (0.0, 1.0), 1, 0.0).rep;
        assert_eq!(nb.t_gas, nb.t0);
    }

    /// The crater's ground, walked across from one look to the next, is
    /// the ground found walking down from the sky every time, also beside
    /// a sapper's shaft with a bore along its bottom, and a shaft that
    /// opens into a chamber (where a look that kept the hole's floor would
    /// take the bore's or chamber's floor for the ground).
    #[test]
    fn a_crater_finds_the_ground_beside_shafts_bores_and_chambers() {
        for case in 0..2 {
            let mut s = sim();
            let top = |s: &Sim, x: i64| {
                let mut y = -(s.world.planet.max_radius as i64 + 5);
                while s.world.material(x, y) == VACUUM {
                    y += 1;
                }
                y
            };
            let dig = |s: &mut Sim, xs: std::ops::RangeInclusive<i64>, from: Option<i64>, to: i64| {
                for x in xs {
                    for y in from.unwrap_or_else(|| top(s, x))..=to {
                        s.world.lift_cell(x, y);
                    }
                }
            };
            let y0 = top(&s, 0);
            if case == 0 {
                // A 7 m shaft 20 m off, 80 m down, and a bore along to the charge.
                dig(&mut s, -23..=-17, None, y0 + 83);
                dig(&mut s, -23..=-1, Some(y0 + 77), y0 + 83);
            } else {
                // A 7 m shaft 30 m down into a 25 m by 8 m chamber beyond it.
                dig(&mut s, -8..=-2, None, y0 + 30);
                dig(&mut s, -8..=17, Some(y0 + 30), y0 + 38);
            }
            let g0 = -(y0 as f64) + 1.0;
            let a0 = (-1.0f64).atan2(0.0);
            let mut near = g0;
            let mut x = -60.0;
            while x <= 60.0 {
                let (a, side) = (a0 + x / g0, 5.0 / g0);
                let got = s.crater_ground(a, side, &mut near);
                // (With no hint each look walks down from the sky.)
                let mut sky = f64::INFINITY;
                let want = s.crater_ground(a, side, &mut sky);
                assert_eq!(got, want, "case {case}: the ground {x} m along");
                x += 0.7;
            }
        }
    }
}
