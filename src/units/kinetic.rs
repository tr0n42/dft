//! Kinetic strikes (Benjamin, 3 Dec): a projectile dropped from orbit, its
//! mass, shape and speed set by whoever calls it in (spotter drones, to
//! come; the test-blast panel now). It hits at an angle, going one way
//! along the ground; all it does it does with its speed:
//!
//! - Its energy is its motion's, half its mass times its speed squared
//!   (4.184e12 J a kiloton).
//! - It really goes into the ground (Benjamin, 3 Dec: "an actual
//!   projectile that buries itself and displaces material before melting
//!   and breaking up"): as deep as its length times the square root of how
//!   much denser it is than the ground (hydrodynamic penetration,
//!   Alekseevskii-Tate: a long rod goes deep, a ball stays near the top),
//!   less below HYDRO_MPS (it stays whole and slows), boring in at the
//!   Tate penetration speed v / (1 + sqrt(ground / it)). As it goes it cuts
//!   a channel CHANNEL_K of its widths across, the rock it displaces
//!   blasted back out of the hole it went in by (a jet), the channel's walls
//!   melted. Where it stops, ground down and burnt through, it breaks up and
//!   its energy goes off there: a rod's deep, as a buried charge (a dome, a
//!   vent), a ball's near the surface (a crater). (`KineticJob`.)
//! - Its crater is an impact crater, not a blast's (Benjamin, 3 Dec: "more
//!   of a pushing out and down kind of thing emanating from the impact
//!   point and along the shaft"; asteroid impact cross-sections): the
//!   transient crater sized by the pi-scaling of Collins, Melosh and Marcus
//!   (2005), carved along the shaft, widest where it went in; its top
//!   third (the excavation zone) thrown out along the flow at 45 degrees,
//!   faster nearer the middle; the rest (the displacement zone) not thrown
//!   but pushed out and down into the ground round it, which is lifted to
//!   make room: a raised rim, its layers bent up (`kinetic_crater`). What
//!   energy is left past the crater goes off where it stops: most of a long
//!   rod's, little of a slug's.
//! - The blast's crater, where it goes off, runs along the shaft too
//!   (`BlastTimeline::run_m`).
//! - What it throws goes mostly downrange, faster and flatter that way;
//!   little uprange from a shallow strike (the "forbidden zone"), and its
//!   crater reaches further downrange than up (`Impactor::lean`, carried on
//!   its blast's `BlastTimeline::lean` to its crater's throw).
//! - No radiation and no uranium. Fast enough (VAPOUR_MPS), it vaporises
//!   itself and some of the rock: a fireball of glowing vapour, as a
//!   conventional charge's hot gas is sized.
//!
//! Called in with a lead (`kinetic_incoming`), the screen is told where it
//! comes from and when it hits, to draw it coming in; its crater is worked
//! out meanwhile (`prime_kinetic`), as a test charge's is.
use super::*;
use crate::charge::Charge;
use crate::world::Look;

/// Energy of a kiloton of TNT (J).
pub const KT_J: f64 = 4.184e12;
/// Below this speed (m/s) a projectile stays whole as it goes in and gets
/// less far than the hydrodynamic depth (by the share of this its speed
/// is, to the KINETIC_SLOW_POW).
pub const HYDRO_MPS: f64 = 3_000.0;
const KINETIC_SLOW_POW: f64 = 0.7;
/// From this speed (m/s) it vaporises itself and the rock it hits, and its
/// blast glows (a fireball of rock vapour).
pub const VAPOUR_MPS: f64 = 12_000.0;
/// The ground's density if none is found where it hits (kg/m3).
const GROUND_KG_M3: f64 = 2_700.0;
/// Its channel's width, in its own widths (a hypervelocity rod's hole is
/// about twice its width), at least a metre.
pub const CHANNEL_K: f64 = 2.0;
/// The rock displaced from its channel is blasted back out of the hole at
/// JET_SHARE of the speed it bores in at, at most JET_MAX_MPS, at most
/// JET_CELLS cells of it (the rest crushed where it is: loose rubble).
const JET_SHARE: f64 = 0.08;
const JET_MAX_MPS: f64 = 450.0;
const JET_CELLS: usize = 40_000;
/// The rock round its channel out to HALO_K of the channel's half-width
/// is crushed and loosened as it bores through (at most HALO_CELLS cells):
/// ground disturbed along its line of attack, that its blast breaks up and
/// throws more easily when it goes off (Benjamin, 3 Dec: the explosion at
/// the end of its path "acts on the currently disturbed material from the
/// entry point"). Near the top (within SPLASH_K half-widths of the ground)
/// it is thrown forward along its way, at SPLASH_SHARE of the jet's speed:
/// the splash where it went in.
const HALO_K: f64 = 3.0;
const HALO_CELLS: usize = 200_000;
/// The crushed ground's edge: narrowing by HALO_TAPER of it from where it
/// went in to where it stops, wandering in and out by HALO_WANDER of it
/// over HALO_KNOT_M along the way, ragged by HALO_FUZZ_M cell by cell.
const HALO_TAPER: f64 = 0.45;
const HALO_WANDER: f64 = 0.3;
const HALO_KNOT_M: f64 = 4.0;
const HALO_FUZZ_M: f64 = 1.2;
const SPLASH_K: f64 = 2.0;
const SPLASH_SHARE: f64 = 0.6;
/// The transient crater (Collins, Melosh and Marcus 2005, eq. 21, for a
/// projectile of diameter L, density rho_p, speed v, at angle theta, into
/// ground of density rho_t under pull g): D = 1.161 (rho_p / rho_t)^(1/3)
/// L^0.78 v^0.44 g^-0.22 sin(theta)^(1/3), its depth D / 2 sqrt 2. What it
/// throws out leaves at EJECT_RIM sqrt(g R) at its rim, faster towards the
/// middle (as the distance to the -EJECT_POW: ejecta scaling, Housen and
/// Holsapple), at 45 degrees.
/// With more than about IMPACT_CELLS cells to move, it is left to its blast
/// (too much to move cell by cell).
const COLLINS_K: f64 = 1.161;
/// And, on a small body (or in strong rock), the strength regime, which
/// takes over where it gives a smaller crater (Holsapple 1993): the
/// crater's volume STRENGTH_K (Y / rho_t v^2)^(-3 mu / 2) times the
/// projectile's, mu STRENGTH_MU (hard rock), Y the rock's strength:
/// STRENGTH_LOOSE_PA for loose ground, STRENGTH_PA_PER_HARDNESS a step of
/// hardness for rock (basalt about 8 MPa). (In the gravity regime alone,
/// on the Dev planet's pull of 0.01 m/s2, a 6 m ball made a crater 1.4 km
/// across.)
const STRENGTH_K: f64 = 0.2;
const STRENGTH_MU: f64 = 0.55;
const STRENGTH_LOOSE_PA: f64 = 3.0e5;
const STRENGTH_PA_PER_HARDNESS: f64 = 1.9e6;
const EJECT_RIM: f64 = 0.8;
const EJECT_POW: f64 = 1.5;
const EJECT_MAX_MPS: f64 = 2_000.0;
/// How it grows (Benjamin, 3 Dec: made at once, it was a hole with straight
/// up-and-down seams round it, and what it threw could not be told from
/// the ground it deformed): its half-width R t^GROW_POW of its full over
/// its growth time (the time to fall its own size under the pull, 0.8
/// sqrt(D / g), or where strength stops it GROW_STRENGTH D / sqrt(Y /
/// rho), at least GROW_LEAST_S); its flow centre FLOW_DEPTH radii under
/// where it went in, FLOW_ALONG radii along its way times the cosine of its
/// angle; the ground moved out to FLOW_OUT radii.
const GROW_POW: f64 = 0.4;
const GROW_STRENGTH: f64 = 2.0;
const GROW_LEAST_S: f64 = 0.5;
/// And at most this long (s): on a small body the time to fall its own depth
/// runs to a minute (a 280 m crater under 0.024 m/s² took 53 s), and the
/// ground went on deforming long after everything round it had moved on
/// (Benjamin, 17 Dec: "the ground deforms from the landing a full minute
/// after impact almost. it should be settled by the time the thing even comes
/// to life"). What is seen counts over the strict growth time.
const GROW_MOST_S: f64 = 12.0;
const FLOW_DEPTH: f64 = 0.25;
const FLOW_ALONG: f64 = 0.3;
/// A gap left in the ground an impact crater moved is closed by moving the
/// ground over it down a cell, at most this many cells of it (see
/// `impact_flows_step`).
const CLOSE_RUN_MAX: usize = 200;
const FLOW_OUT: f64 = 3.0;
const IMPACT_CELLS: f64 = 300_000.0;
/// At most about this many of an impact crater's cells moved a tick (see
/// `impact_flows_step`).
const FLOW_CELLS_A_TICK: u64 = 30_000;
/// The least share of its energy that goes off where it stops (its flash,
/// fireball and air blast), however much of its path its crater takes.
const BLAST_LEAST: f64 = 0.2;

/// A projectile called in from orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impactor {
    /// Its mass (kg) and speed as it hits (m/s).
    pub mass_kg: f64,
    pub speed_mps: f64,
    /// Its shape: length over width (1 a stubby slug, about a ball; 20 a
    /// long rod), and what it is made of (kg/m3: tungsten 19,300, iron
    /// 7,800, rock 3,000, ice 900).
    pub aspect: f64,
    pub density: f64,
    /// How steeply it comes down (degrees over the level: 90 straight
    /// down), and which way it goes along the ground (+1 the way the angle
    /// round the body grows, -1 the other).
    pub angle_deg: f64,
    pub heading: f64,
}

impl Impactor {
    /// Its energy (kt of TNT).
    pub fn kt(&self) -> f64 {
        0.5 * self.mass_kg.max(0.0) * self.speed_mps * self.speed_mps / KT_J
    }

    /// Its width and length (m): a cylinder `aspect` times as long as wide.
    pub fn size_m(&self) -> (f64, f64) {
        let vol = self.mass_kg.max(1e-6) / self.density.max(1.0);
        let a = self.aspect.max(0.2);
        let d = (4.0 * vol / (std::f64::consts::PI * a)).cbrt();
        (d, a * d)
    }

    /// How far along its path it gets into ground `ground_kg_m3` dense (m).
    pub fn penetration_m(&self, ground_kg_m3: f64) -> f64 {
        let (_, l) = self.size_m();
        let hydro = l * (self.density / ground_kg_m3.max(100.0)).sqrt();
        hydro * (self.speed_mps / HYDRO_MPS).clamp(0.0, 1.0).powf(KINETIC_SLOW_POW)
    }

    /// Its way down (a unit vector) at `ground`, a point on the ground: down
    /// at its angle, along the ground its heading's way.
    pub fn way(&self, ground: (f64, f64)) -> (f64, f64) {
        let u = unit_of(ground);
        let t = (-u.1 * self.heading.signum(), u.0 * self.heading.signum());
        let a = self.angle_deg.clamp(5.0, 90.0).to_radians();
        (-u.0 * a.sin() + t.0 * a.cos(), -u.1 * a.sin() + t.1 * a.cos())
    }

    /// How much it throws downrange: signed the way of its heading, 0
    /// straight down, up to 1 grazing (the cosine of its angle).
    pub fn lean(&self) -> f64 {
        self.angle_deg.clamp(5.0, 90.0).to_radians().cos() * self.heading.signum()
    }

    /// Whether its blast glows (see VAPOUR_MPS).
    pub fn vapour(&self) -> bool {
        self.speed_mps >= VAPOUR_MPS
    }

    /// How fast it bores into ground `ground_kg_m3` dense (m/s): the Tate
    /// penetration speed, the share of its speed the ground lets it keep.
    pub fn bore_mps(&self, ground_kg_m3: f64) -> f64 {
        self.speed_mps / (1.0 + (ground_kg_m3.max(100.0) / self.density.max(1.0)).sqrt())
    }
}

/// An impact crater growing (see `Sim::impact_flows_step`): its flow
/// centre, up and its heading's way there, its full half-width, depth over
/// width, how far out it moves the ground, when it began and how long it
/// grows, the pull, how slanting the strike, the ground where it hit, its
/// roll of the dice, and the cells it moves.
pub(super) struct ImpactFlow {
    centre: (f64, f64),
    up: (f64, f64),
    fwd: (f64, f64),
    r_t: f64,
    rc: f64,
    aspect: f64,
    out: f64,
    t0: f64,
    t_grow: f64,
    g: f64,
    lean: f64,
    g0: f64,
    a0: f64,
    blast: u64,
    cells: Vec<FlowCell>,
    thrown: usize,
    /// The source's strength summed over its steps (see `impact_flows_step`).
    pushed: f64,
    /// The tick it finished growing on (its last slices then go round once
    /// more before its walls are loosened).
    grown_at: Option<u64>,
    /// The ground it moves, gathered a few rows a tick from its middle out
    /// (the box's half-width in cells, its middle cell, and the next row's
    /// turn: 0, +1, -1, +2, ...); None once all gathered. (All at once, half
    /// a million cells for a 280 m crater, the hit's frame took 240 ms.)
    gather: Option<(i64, (i64, i64), i64)>,
    /// Its finishing, once grown (see `finish_step`).
    fin: Option<Finish>,
}

/// An impact crater's finishing under way: the gaps its flow left looked
/// for (phase 0), closed (1), its walls loosened (2), a row at a time
/// (`row`, from its box's middle row less its half-width).
pub(super) struct Finish {
    phase: u8,
    row: i64,
    gaps: Vec<((i64, i64), f64)>,
    gi: usize,
    closed: usize,
}

/// A cell an impact crater moves: where it is exactly (in the crater's
/// frame: see `impact_flows_step`), the cell it began in and the one it is
/// in, whether it began over the flow centre (the excavation zone), and
/// whether it has been thrown out.
pub(super) struct FlowCell {
    at: (f64, f64),
    start: (i64, i64),
    now: (i64, i64),
    above: bool,
    gone: bool,
    loose: bool,
    /// The flow's push-out summed (`ImpactFlow::pushed`) when it was last
    /// moved: stepped a slice at a time, each cell is moved by all the
    /// push-out since its last turn.
    seen: f64,
}

/// A projectile boring into the ground (see `Sim::kinetic_work`).
pub(super) struct KineticJob {
    imp: Impactor,
    /// Where it went in, its way, how far it goes (m), how fast (m/s), when
    /// it went in (game s), how far it has got, and its channel's width.
    entry: (f64, f64),
    way: (f64, f64),
    len: f64,
    bore: f64,
    t0: f64,
    done: f64,
    wide: f64,
    /// Whether it is in sight (out of it, no channel is cut: as a crater's
    /// ground, it is left), how many cells it has blasted out, and those
    /// already gone through.
    seen: bool,
    thrown: usize,
    crushed: usize,
    looked: CellSet,
    /// The share of its energy that goes off where it stops (the rest made
    /// its impact crater: see `kinetic_crater`).
    blast_share: f64,
    /// How far down its channel it lets its energy go (m: `len`, or its
    /// energy's middle; see `goes_off_share`).
    stop: f64,
}

/// A projectile's transient crater (see `Sim::transient`): across (m), as
/// the gravity and strength regimes give it, the ground's density, the
/// pull, the rock's strength, the projectile's size as a ball and its angle.
#[derive(Clone, Copy)]
pub(super) struct Transient {
    pub(super) dt: f64,
    d_gravity: f64,
    d_strength: f64,
    rho_t: f64,
    g: f64,
    y: f64,
    l: f64,
    theta: f64,
}

impl Transient {
    /// Too much ground round it to move cell by cell (see IMPACT_CELLS).
    pub(super) fn too_big(&self) -> bool {
        let out = FLOW_OUT * 0.5 * self.dt;
        0.5 * self.dt >= 1.5 && std::f64::consts::PI * out * out > 2.0 * IMPACT_CELLS
    }
}

/// Where along its channel a projectile too big for its impact crater to be
/// moved lets its energy go: half way, its energy's middle (it wears away at
/// about the same rate all the way down).
const CENTROID: f64 = 0.5;

/// A kinetic strike on its way (for the screen): where it hits, its way
/// down, and when it hits (game s).
#[derive(Clone, Copy, Debug)]
pub struct Incoming {
    pub ground: (f64, f64),
    pub way: (f64, f64),
    pub t_hit: f64,
    pub imp: Impactor,
    /// Whether the body has air (a glowing trail through it).
    pub air: bool,
    /// The rim of the crater it will dig (m from the middle; 0 unknown):
    /// 1.25 of its transient crater's half width, for the spotter's mark
    /// (the accuracy critic, 10 Dec).
    pub rim_m: f64,
}

impl Sim {
    /// The density of the ground under where a projectile hits `ground`
    /// (kg/m3).
    fn ground_density(&self, ground: (f64, f64)) -> f64 {
        let u = unit_of(ground);
        let l = len(ground);
        let c = cell_of((u.0 * (l - 1.5), u.1 * (l - 1.5)));
        let m = self.world.material(c.0, c.1);
        if m == VACUUM { GROUND_KG_M3 } else { self.world.planet.mats.get(m).density.max(100.0) }
    }

    /// Where a projectile hitting the ground under `over` stops and lets
    /// its energy go, how deep that is under the ground (m), and where it
    /// hits.
    pub fn kinetic_point(&self, over: (f64, f64), imp: &Impactor) -> ((f64, f64), f64, (f64, f64)) {
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        let ground = (a.cos() * g, a.sin() * g);
        let p = imp.penetration_m(self.ground_density(ground)) * self.goes_off_share(imp, ground);
        let w = imp.way(ground);
        let at = (ground.0 + w.0 * p, ground.1 + w.1 * p);
        let depth = p * imp.angle_deg.clamp(5.0, 90.0).to_radians().sin();
        (at, depth, ground)
    }

    /// How far along its channel a projectile hitting the ground at `entry`
    /// lets its energy go (a share of the way): where it stops, or, too big
    /// for its impact crater to be moved cell by cell (see IMPACT_CELLS), at
    /// its energy's middle, CENTROID of the way. (A long rod spends its
    /// energy all along its channel as it wears away; let go all at its far
    /// end, a 54 Mt rod's was one charge 611 m down, its crater a pit with
    /// walls 400 m tall at 70 to 80 degrees; the accuracy critic's
    /// challenge, 8 Dec: release it along the channel, or at its centroid.)
    pub(super) fn goes_off_share(&self, imp: &Impactor, entry: (f64, f64)) -> f64 {
        if self.transient(imp, entry).too_big() { CENTROID } else { 1.0 }
    }

    /// A projectile's transient crater hitting the ground at `entry` (see
    /// COLLINS_K and STRENGTH_K).
    pub(super) fn transient(&self, imp: &Impactor, entry: (f64, f64)) -> Transient {
        let rho_t = self.ground_density(entry);
        let g = {
            let p = crate::bodies::pull(&self.world.planet, entry.0, entry.1);
            p.0.hypot(p.1).max(0.01)
        };
        // Its diameter as a ball of its mass.
        let l = (6.0 * imp.mass_kg.max(1e-3) / (std::f64::consts::PI * imp.density.max(1.0))).cbrt();
        let theta = imp.angle_deg.clamp(5.0, 90.0).to_radians();
        let d_gravity = COLLINS_K * (imp.density / rho_t).cbrt() * l.powf(0.78) * imp.speed_mps.powf(0.44) * g.powf(-0.22) * theta.sin().cbrt();
        // (The rock's strength under where it went in.)
        let y = {
            let u = unit_of(entry);
            let c = cell_of((entry.0 - u.0 * 1.5, entry.1 - u.1 * 1.5));
            let m = self.world.material(c.0, c.1);
            let mat = self.world.planet.mats.get(m);
            match mat.state {
                State::Solid => STRENGTH_PA_PER_HARDNESS * (mat.hardness as f64).max(0.5),
                _ => STRENGTH_LOOSE_PA,
            }
        };
        let v_n = imp.speed_mps * theta.sin().cbrt().powf(1.5);
        let vol = STRENGTH_K * (y / (rho_t * v_n * v_n)).powf(-1.5 * STRENGTH_MU) * imp.mass_kg / imp.density.max(1.0);
        // (A bowl D / 2 sqrt 2 deep: V = pi D^3 / (16 sqrt 2).)
        let d_strength = (16.0 * std::f64::consts::SQRT_2 * vol / std::f64::consts::PI).cbrt();
        Transient { dt: d_gravity.min(d_strength), d_gravity, d_strength, rho_t, g, y, l, theta }
    }

    /// A projectile called in to hit the ground under `over` at game time
    /// `t_hit`: the screen is told, to draw it coming in.
    pub fn kinetic_incoming(&mut self, over: (f64, f64), imp: Impactor, t_hit: f64) {
        let (_, _, ground) = self.kinetic_point(over, &imp);
        let way = imp.way(ground);
        if self.strikes.len() < 64 {
            let air = self.has_air();
            let rim_m = 1.25 * self.transient(&imp, ground).dt / 2.0;
            self.strikes.push(Incoming { ground, way, t_hit, imp, air, rim_m });
        }
    }

    /// Its crater worked out ahead, as a test charge's is (see
    /// `prime_test_blast`), with the view on its way to `mpp` m a pixel.
    pub fn prime_kinetic(&mut self, over: (f64, f64), imp: Impactor, mpp: f64) {
        let (at, depth, entry) = self.kinetic_point(over, &imp);
        let share = self.goes_off_share(&imp, entry);
        self.impact_note(at, imp, share);
        let block = if mpp <= 2.0 { 1 } else { crate::sandbox::block_for_mpp(mpp) };
        self.prime_blast(at, imp.kt(), Charge::Kinetic, depth, block);
    }

    /// A projectile called in on the ground under `over`, to hit `lead_s`
    /// game seconds from now (a spotter's call; the test panel's
    /// countdown): the screen is told, its crater is worked out meanwhile
    /// for a view at `mpp` m a pixel (`prime`), and it goes off on time
    /// (`kinetic_due`).
    pub fn kinetic_call(&mut self, over: (f64, f64), imp: Impactor, lead_s: f64, mpp: f64, prime: bool) {
        let t_hit = self.time() + lead_s.max(0.0);
        self.kinetic_incoming(over, imp, t_hit);
        if prime {
            self.prime_kinetic(over, imp, mpp);
        }
        self.kinetic_calls.push((t_hit, over, imp));
    }

    /// The strikes called in that are due, set off (each tick).
    pub(super) fn kinetic_due(&mut self) {
        if self.kinetic_calls.is_empty() {
            return;
        }
        let now = self.time() + 0.5 * self.eco.tick_s;
        let mut k = 0;
        while k < self.kinetic_calls.len() {
            if self.kinetic_calls[k].0 <= now {
                let (_, over, imp) = self.kinetic_calls.remove(k);
                self.kinetic_strike(over, imp);
            } else {
                k += 1;
            }
        }
    }

    /// A projectile hits the ground under `over` now: it starts boring in
    /// (`kinetic_work`), and goes off where it stops.
    pub fn kinetic_strike(&mut self, over: (f64, f64), imp: Impactor) {
        let (at, _, entry) = self.kinetic_point(over, &imp);
        let share = self.goes_off_share(&imp, entry);
        self.impact_note(at, imp, share);
        let rho = self.ground_density(entry);
        let len = imp.penetration_m(rho);
        // (Where it lets its energy go: see `goes_off_share`.)
        let stop = len * share;
        let (w, _) = imp.size_m();
        // (In sight if any of it is: round where it went in, as far as its
        // crater could reach, and where it stops.)
        let seen = {
            let c = cell_of(entry);
            let k = (0.5 * len).max(20.0) as i64;
            [(0, 0), (k, 0), (-k, 0), (0, k), (0, -k)].iter().any(|d| self.sandbox.shows((c.0 + d.0, c.1 + d.1))) || self.sandbox.shows(cell_of(at))
        };
        self.kinetic_jobs.push(KineticJob {
            imp,
            entry,
            way: imp.way(entry),
            len,
            bore: imp.bore_mps(rho).max(1.0),
            t0: self.time(),
            done: 0.0,
            wide: (CHANNEL_K * w).max(1.0),
            seen,
            thrown: 0,
            crushed: 0,
            looked: CellSet::default(),
            blast_share: 1.0,
            stop,
        });
        // Its impact crater, pushed out and down at once (it forms in a
        // fraction of the time it takes to bore down).
        let k = self.kinetic_jobs.len() - 1;
        let mut j = self.kinetic_jobs.swap_remove(k);
        if j.seen {
            j.blast_share = self.kinetic_crater(&j);
        }
        self.kinetic_jobs.push(j);
        self.kinetic_work();
    }

    /// The projectiles boring in (each tick): the channel cut as far as
    /// each has got, its rock blasted back out of the hole, its walls
    /// melted; where one stops, it goes off.
    pub(super) fn kinetic_work(&mut self) {
        if self.kinetic_jobs.is_empty() {
            return;
        }
        let now = self.time() + 0.5 * self.eco.tick_s;
        let mut jobs = std::mem::take(&mut self.kinetic_jobs);
        let mut keep = Vec::new();
        let mut pieces: Vec<Ejecta> = Vec::new();
        for mut j in jobs.drain(..) {
            let to = (j.bore * (now - j.t0)).clamp(0.0, j.stop);
            if j.seen && to > j.done {
                self.kinetic_cut(&mut j, to, &mut pieces);
            }
            j.done = to;
            if to >= j.stop {
                // Stopped (or at its energy's middle: see `goes_off_share`):
                // broken up, its energy let go here.
                let at = (j.entry.0 + j.way.0 * j.stop, j.entry.1 + j.way.1 * j.stop);
                let depth = j.stop * j.imp.angle_deg.clamp(5.0, 90.0).to_radians().sin();
                self.blast_start(at, j.imp.kt() * j.blast_share, 0.0, Charge::Kinetic, &[], 0.0, Some(depth));
                let c0 = cell_of(at);
                self.impacts.retain(|e| e.0 != c0);
            } else {
                keep.push(j);
            }
        }
        self.kinetic_jobs = keep;
        if !pieces.is_empty() {
            self.eject.extend(pieces);
        }
    }

    /// A projectile's impact crater (see COLLINS_K), set going: sized, its
    /// flow centre placed, the ground round it to move gathered; it then
    /// grows tick by tick (`impact_flows_step`). Returns the share of its
    /// energy left to go off where it stops.
    fn kinetic_crater(&mut self, j: &KineticJob) -> f64 {
        let imp = j.imp;
        let tr = self.transient(&imp, j.entry);
        let Transient { dt, d_gravity, d_strength, rho_t, g, y, l, theta } = tr;
        let r_t = 0.5 * dt;
        let depth = dt / (2.0 * std::f64::consts::SQRT_2);
        // How long it takes to grow (s): the time to fall its own depth
        // under the pull, or, where strength stops it, the time for the
        // rock to carry its own size at its strength's speed; at least half
        // a second.
        let t_grav = 0.8 * (dt / g).sqrt();
        let t_str = GROW_STRENGTH * dt / (y / rho_t).sqrt();
        let t_grow = t_grav.min(t_str).max(GROW_LEAST_S).min(GROW_MOST_S);
        let out = FLOW_OUT * r_t;
        if super::sapper::blast_log() {
            eprintln!("blast log: kinetic transient crater {dt:.0} m across, {depth:.0} m deep, growing over {t_grow:.1} s (ball {l:.1} m, pull {g:.2}; gravity regime {d_gravity:.0} m, strength {d_strength:.0} m)");
        }
        if r_t < 1.5 || tr.too_big() {
            return 1.0;
        }
        // Its flow centre: a little under where it went in, a little along
        // its way (the flow of a slanting strike starts downrange of it).
        let up = unit_of(j.entry);
        let heading = imp.heading.signum();
        let fwd = (-up.1 * heading, up.0 * heading);
        let lean = theta.cos();
        let (hc, along) = (FLOW_DEPTH * r_t, FLOW_ALONG * r_t * lean);
        let centre = (j.entry.0 - up.0 * hc + fwd.0 * along, j.entry.1 - up.1 * hc + fwd.1 * along);
        // The ground it moves: every solid cell within `out` of the centre,
        // gathered over its first ticks (`gather_rows`).
        let cells = Vec::new();
        let k = out.ceil() as i64 + 1;
        let c0 = cell_of(centre);
        let blast = hash(j.t0.to_bits(), cell_of(j.entry).0, cell_of(j.entry).1, 0x1A9C);
        self.impact_flows.push(ImpactFlow { centre, up, fwd, r_t, rc: 0.0, aspect: depth / r_t, out, t0: self.time(), t_grow, g, lean, g0: len(j.entry), a0: j.entry.1.atan2(j.entry.0), blast, cells, thrown: 0, pushed: 0.0, grown_at: None, gather: Some((k, c0, 0)), fin: None });
        self.impact_flows_step();
        // What is left past its crater goes off where it stops.
        (1.0 - (depth / theta.sin()) / j.len.max(1e-6)).clamp(BLAST_LEAST, 1.0)
    }

    /// Impact craters growing (each tick). In the crater's own frame (its
    /// flow centre, across and up, up squeezed by its depth over width: the
    /// cavity a flattened bowl), the cavity's half-width now is R t^0.4 of
    /// its full (the growth of an impact's transient crater). What the
    /// cavity reaches that began over its flow centre (the excavation zone)
    /// is thrown out at the speed its growth gives it there; what began
    /// under it is pushed to the cavity's edge, and the area it takes up
    /// pushes all the ground round it out by the flow of a source at the
    /// flow centre under a free surface (the source and its mirror image
    /// over the ground, a sink: under the ground the flow goes out from the
    /// centre, out and down under it; at the surface straight up, so all it
    /// pushes comes out of the ground as uplift, most at the rim, its layers
    /// bent up; falling off as the distance squared). Each cell follows its
    /// place exactly, moving to a new cell when it gets there and there is
    /// room. Once grown, its walls are loosened to slump in.
    pub(super) fn impact_flows_step(&mut self) {
        if self.impact_flows.is_empty() {
            return;
        }
        let now = self.time() + 0.5 * self.eco.tick_s;
        let mut flows = std::mem::take(&mut self.impact_flows);
        let mut keep = Vec::new();
        let mut pieces: Vec<Ejecta> = Vec::new();
        let mut changes = Vec::new();
        for mut f in flows.drain(..) {
            if f.fin.is_some() {
                if !self.finish_step(&mut f) {
                    keep.push(f);
                }
                continue;
            }
            self.gather_rows(&mut f);
            // (A big crater stepped every few ticks, by how much ground it
            // moves: a 280 m one moves half a million cells, and stepped
            // every tick took 1.2 s a game second, the game slowed under
            // real time (17 Dec, measured). It grows over most of a minute;
            // a few steps a second show it the same. By the tick, so the
            // same on every machine.)
            // (In slices: each tick moves at most about FLOW_CELLS_A_TICK of
            // its cells, every cell in turn, each by all that has happened
            // since its last turn. Stepped whole every few ticks instead, a
            // 280 m crater held the simulation 80 to 160 ms every 0.6 s: the
            // performance critic, 17 Dec.)
            let stride = (f.cells.len() as u64).div_ceil(FLOW_CELLS_A_TICK).max(1);
            let slice = self.tick % stride;
            let mine = |i: usize| (i as u64) % stride == slice;
            let q = ((now - f.t0) / f.t_grow).clamp(0.0, 1.0);
            let rc = f.r_t * q.powf(GROW_POW);
            let e = f.aspect.max(0.2);
            // The ground's surface over the centre, in the frame (scaled).
            let s0 = FLOW_DEPTH * f.r_t / e;
            // To the frame and back.
            let to_frame = |p: (f64, f64)| {
                let d = (p.0 - f.centre.0, p.1 - f.centre.1);
                (d.0 * f.fwd.0 + d.1 * f.fwd.1, (d.0 * f.up.0 + d.1 * f.up.1) / e)
            };
            let to_world = |h: f64, v: f64| (f.centre.0 + f.fwd.0 * h + f.up.0 * v * e, f.centre.1 + f.fwd.1 * h + f.up.1 * v * e);
            // The cavity reached this tick: thrown or pushed to its edge.
            let mut thrown_now = 0usize;
            for i in 0..f.cells.len() {
                if f.cells[i].gone || !mine(i) {
                    continue;
                }
                let (h, v) = f.cells[i].at;
                let r = h.hypot(v);
                if r >= rc {
                    continue;
                }
                if f.cells[i].above {
                    f.cells[i].gone = true;
                    let cur = f.cells[i].now;
                    if self.world.material(cur.0, cur.1) == VACUUM {
                        continue;
                    }
                    f.thrown += 1;
                    thrown_now += 1;
                    let pc = mid(cur);
                    let ang = pc.1.atan2(pc.0) - f.a0;
                    let x = ang.sin().atan2(ang.cos()) * f.g0;
                    let u = |s: i64| crate::noise::unit(hash(f.blast, cur.0, cur.1 ^ s, 0x1A9D));
                    let rr = x.abs().max(0.1 * f.r_t);
                    let mut vv = (EJECT_RIM * (f.g * f.r_t).sqrt() * (rr / f.r_t).powf(-EJECT_POW)).min(EJECT_MAX_MPS) * (0.8 + 0.4 * u(0));
                    // Downrange faster, uprange slower.
                    let down = h * (f.fwd.0 * -f.up.1 + f.fwd.1 * f.up.0).signum();
                    vv *= if down >= 0.0 { 1.0 + 0.5 * f.lean } else { (1.0 - 0.7 * f.lean).max(0.15) };
                    let upn = unit_of(pc);
                    let out = if x >= 0.0 { (-upn.1, upn.0) } else { (upn.1, -upn.0) };
                    let a = (45.0f64 + (u(1) - 0.5) * 15.0).to_radians();
                    let vel = (out.0 * vv * a.cos() + upn.0 * vv * a.sin(), out.1 * vv * a.cos() + upn.1 * vv * a.sin());
                    pieces.push(Ejecta::thrown(self.tick, vec![cur], pc, vel, 0.0));
                    continue;
                }
                // Pushed to the cavity's edge, out along its way from the
                // centre; the area it took up pushes the rest out.
                let k = if r > 1e-6 { rc / r } else { 1.0 };
                f.cells[i].at = if r > 1e-6 { (h * k, v * k) } else { (0.0, -rc) };
            }
            // The rest pushed out by the source under a free surface, as
            // strong as the room the cavity opened under the ground this
            // tick, less what it threw out (each cell a square metre, in
            // the frame 1 / e).
            let below = |r: f64| {
                if r <= s0 {
                    std::f64::consts::PI * r * r
                } else {
                    std::f64::consts::PI * r * r - (r * r * (s0 / r).acos() - s0 * (r * r - s0 * s0).sqrt())
                }
            };
            // (What this slice threw stands for the whole: a slice's share.)
            let grown = (below(rc) - below(f.rc)).max(0.0) - (thrown_now as f64 * stride as f64) / e;
            f.rc = rc;
            f.pushed += grown.max(0.0) / (2.0 * std::f64::consts::PI);
            {
                for i in 0..f.cells.len() {
                    if f.cells[i].gone || !mine(i) {
                        continue;
                    }
                    let strength = f.pushed - f.cells[i].seen;
                    f.cells[i].seen = f.pushed;
                    if strength <= 0.0 {
                        continue;
                    }
                    let (h, v) = f.cells[i].at;
                    let r2 = h * h + v * v;
                    if r2 < rc * rc * 0.999 {
                        continue;
                    }
                    // The source at the centre, its image (a sink) mirrored
                    // over the surface.
                    let (hi, vi) = (h, v - 2.0 * s0);
                    let ri2 = (hi * hi + vi * vi).max(1e-6);
                    let uh = strength * (h / r2 - hi / ri2);
                    let uv = strength * (v / r2 - vi / ri2);
                    f.cells[i].at = (h + uh, v + uv);
                }
            }
            // Each to its cell: all that move lifted at once, then set down
            // outermost first at their places, or where taken, the nearest
            // free cell further out (one at a time, each waiting for the
            // one past it, they jammed and the cavity stayed full).
            let mut movers: Vec<(usize, (i64, i64), f64, MatId)> = Vec::new();
            for i in 0..f.cells.len() {
                if f.cells[i].gone || !mine(i) {
                    continue;
                }
                let (h, v) = f.cells[i].at;
                let to = cell_of(to_world(h, v));
                let cur = f.cells[i].now;
                if to == cur {
                    continue;
                }
                if let Some(m) = self.world.lift_cell(cur.0, cur.1) {
                    changes.push(crate::sandbox::Change { cell: cur, from: m, to: VACUUM });
                    if self.loose.remove(&cur) {
                        f.cells[i].loose = true;
                    }
                    movers.push((i, to, h.hypot(v), m));
                } else {
                    // (Gone already: dug, or thrown by something else.)
                    f.cells[i].gone = true;
                }
            }
            movers.sort_by(|a, b| b.2.total_cmp(&a.2));
            for (i, to, _, m) in movers {
                let c = f.centre;
                let free = |w: &crate::world::World, q: (i64, i64)| w.in_bounds(q.0, q.1) && w.material(q.0, q.1) == VACUUM;
                // Out from the centre, for looking further out.
                let pt = mid(to);
                let d = (pt.0 - c.0, pt.1 - c.1);
                let l = d.0.hypot(d.1).max(1e-6);
                let (ox, oy) = (d.0 / l, d.1 / l);
                let mut spot = None;
                for k in 0..6 {
                    let q = cell_of((pt.0 + ox * k as f64, pt.1 + oy * k as f64));
                    if free(&self.world, q) {
                        spot = Some(q);
                        break;
                    }
                }
                if spot.is_none() {
                    'ring: for r in 1..5i64 {
                        for dy in -r..=r {
                            for dx in -r..=r {
                                if dx.abs() != r && dy.abs() != r {
                                    continue;
                                }
                                let q = (to.0 + dx, to.1 + dy);
                                if free(&self.world, q) {
                                    spot = Some(q);
                                    break 'ring;
                                }
                            }
                        }
                    }
                }
                let q = spot.unwrap_or(f.cells[i].now);
                if self.world.land_cell(q.0, q.1, m) {
                    changes.push(crate::sandbox::Change { cell: q, from: VACUUM, to: m });
                    // (For the screen, to show it going there: see
                    // `world::Track::moves`.)
                    self.world.note_move(f.cells[i].now, q);
                    f.cells[i].now = q;
                    if f.cells[i].loose {
                        self.loose.insert(q);
                    }
                } else {
                    // (Nowhere near: put in the air where it was, to fall.)
                    let at = mid(f.cells[i].now);
                    if let Some(t) = self.bodies.throw(&mut self.world, at, m, (0.0, 0.0)) {
                        self.loose.insert(t);
                    }
                    f.cells[i].gone = true;
                }
            }
            let _ = to_frame;
            if q >= 1.0 && f.grown_at.is_none() {
                f.grown_at = Some(self.tick);
            }
            if f.gather.is_none() && f.grown_at.is_some_and(|t| self.tick >= t + stride) {
                // Grown: its gaps closed and its walls loosened, a few rows a
                // tick (`finish_step`; all at once over its box, 700,000
                // cells for a 280 m crater, it took a 250 ms frame).
                f.fin = Some(Finish { phase: 0, row: -(f.out.ceil() as i64), gaps: Vec::new(), gi: 0, closed: 0 });
                keep.push(f);
            } else {
                keep.push(f);
            }
        }
        self.impact_flows = keep;
        if !changes.is_empty() {
            self.apply_sandbox(changes);
        }
        if !pieces.is_empty() {
            self.eject.extend(pieces);
        }
    }

    /// A grown crater's finishing, about FLOW_CELLS_A_TICK cells' worth a
    /// tick: the gaps its flow left in the ground it moved found and closed
    /// (deepest first, the ground over each moved down a cell into it, so
    /// the ground over it sinks by as much: none lost; moved through the
    /// world, so seen sliding; left, they stood as holes under the floor:
    /// Benjamin, 3 Dec, "empty spaces in the holes"), then its walls
    /// loosened to slump in (the breccia lens). True when done.
    fn finish_step(&mut self, f: &mut ImpactFlow) -> bool {
        let Some(mut fin) = f.fin.take() else { return true };
        let k = f.out.ceil() as i64;
        let c0 = cell_of(f.centre);
        let step = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
        let rows_a_tick = ((FLOW_CELLS_A_TICK as i64) / (2 * k + 1)).max(1);
        match fin.phase {
            0 => {
                for _ in 0..rows_a_tick {
                    if fin.row > k {
                        fin.gaps.sort_by(|a, b| a.1.total_cmp(&b.1));
                        fin.phase = 1;
                        break;
                    }
                    let cy = c0.1 + fin.row;
                    for cx in c0.0 - k..=c0.0 + k {
                        let c = (cx, cy);
                        let p = mid(c);
                        let r = len(p);
                        if r >= f.g0 || self.world.material(c.0, c.1) != VACUUM {
                            continue;
                        }
                        let up = (step(p.0 / r), step(p.1 / r));
                        if self.world.material(c.0 + up.0, c.1 + up.1) != VACUUM {
                            fin.gaps.push((c, r));
                        }
                    }
                    fin.row += 1;
                }
            }
            1 => {
                let mut moved = 0usize;
                while fin.gi < fin.gaps.len() && moved < FLOW_CELLS_A_TICK as usize / 4 {
                    let g = fin.gaps[fin.gi].0;
                    fin.gi += 1;
                    if self.world.material(g.0, g.1) != VACUUM {
                        continue;
                    }
                    let p = mid(g);
                    let r = len(p).max(1.0);
                    let up = (step(p.0 / r), step(p.1 / r));
                    let mut run = Vec::new();
                    let mut q = (g.0 + up.0, g.1 + up.1);
                    while run.len() < CLOSE_RUN_MAX && self.world.material(q.0, q.1) != VACUUM {
                        run.push(q);
                        q = (q.0 + up.0, q.1 + up.1);
                    }
                    moved += run.len().max(1);
                    if !run.is_empty() && self.shift_run(&run, (-up.0, -up.1), 1, None) > 0 {
                        fin.closed += 1;
                    }
                }
                if fin.gi >= fin.gaps.len() {
                    fin.gaps = Vec::new();
                    fin.phase = 2;
                    fin.row = -k;
                }
            }
            _ => {
                for _ in 0..rows_a_tick {
                    if fin.row > k {
                        if super::sapper::blast_log() {
                            let moved = f.cells.iter().filter(|c| !c.gone && c.now != c.start).count();
                            eprintln!("blast log: kinetic crater grown: {} cells thrown out, {moved} of {} within {:.0} m moved, {} gaps closed", f.thrown, f.cells.len(), f.out, fin.closed);
                        }
                        return true;
                    }
                    let cy = c0.1 + fin.row;
                    for cx in c0.0 - k..=c0.0 + k {
                        let c = (cx, cy);
                        if self.world.material(c.0, c.1) == VACUUM || self.loose.contains(&c) {
                            continue;
                        }
                        if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| self.world.material(c.0 + d.0, c.1 + d.1) == VACUUM && len(mid((c.0 + d.0, c.1 + d.1))) < f.g0 + 1.0) {
                            self.loose.insert(c);
                            self.world.set_look(c.0, c.1, Look::RUBBLE);
                            if self.could_settle(c) {
                                self.settling.insert(c);
                            }
                        }
                    }
                    fin.row += 1;
                }
            }
        }
        f.fin = Some(fin);
        false
    }

    /// An impact crater's ground gathered, rows from its middle out, until
    /// about FLOW_CELLS_A_TICK cells have been looked at this tick.
    fn gather_rows(&self, f: &mut ImpactFlow) {
        let Some((k, c0, mut turn)) = f.gather else { return };
        let mut looked = 0u64;
        let e = f.aspect.max(0.2);
        while looked < FLOW_CELLS_A_TICK {
            // (Rows 0, +1, -1, +2, -2, ...)
            let off = if turn % 2 == 0 { turn / 2 } else { -(turn + 1) / 2 };
            if off.abs() > k {
                f.gather = None;
                return;
            }
            let cy = c0.1 + off;
            for cx in c0.0 - k..=c0.0 + k {
                let c = (cx, cy);
                let p = mid(c);
                if (p.0 - f.centre.0).hypot(p.1 - f.centre.1) >= f.out {
                    continue;
                }
                if self.world.material(c.0, c.1) != VACUUM {
                    let d = (p.0 - f.centre.0, p.1 - f.centre.1);
                    let (h, v) = (d.0 * f.fwd.0 + d.1 * f.fwd.1, (d.0 * f.up.0 + d.1 * f.up.1) / e);
                    f.cells.push(FlowCell { at: (h, v), start: c, now: c, above: v > 0.0, gone: false, loose: false, seen: 0.0 });
                }
            }
            looked += (2 * k + 1) as u64;
            turn += 1;
        }
        f.gather = Some((k, c0, turn));
    }

    /// A projectile's channel cut from where it had got to `to` m along its
    /// way: the cells within half its width of its path blasted back out of
    /// the hole (in clumps, at most JET_CELLS; the rest crushed where they
    /// are), the ring round it melted.
    fn kinetic_cut(&mut self, j: &mut KineticJob, to: f64, pieces: &mut Vec<Ejecta>) {
        let r = 0.5 * j.wide;
        let halo = HALO_K * r;
        let (a, b) = (j.done, to);
        let p0 = (j.entry.0 + j.way.0 * a, j.entry.1 + j.way.1 * a);
        let p1 = (j.entry.0 + j.way.0 * b, j.entry.1 + j.way.1 * b);
        let pad = halo * (1.0 + HALO_WANDER) + HALO_FUZZ_M + 2.0;
        let (x0, x1) = ((p0.0.min(p1.0) - pad).floor() as i64, (p0.0.max(p1.0) + pad).ceil() as i64);
        let (y0, y1) = ((p0.1.min(p1.1) - pad).floor() as i64, (p0.1.max(p1.1) + pad).ceil() as i64);
        let up = unit_of(j.entry);
        let jet = (j.bore * JET_SHARE).min(JET_MAX_MPS);
        // The mouth of the hole, a little over the ground: where what is
        // blasted out comes from (it goes out back up the channel, too fast
        // to see on its way).
        let mouth = (j.entry.0 + up.0 * 2.0, j.entry.1 + up.1 * 2.0);
        // In clumps along the way, about a channel's width long.
        let clump = j.wide.max(2.0);
        let mut groups: std::collections::BTreeMap<i64, Vec<(i64, i64)>> = Default::default();
        let mut splash: Vec<(i64, i64)> = Vec::new();
        let blast = hash(j.t0.to_bits(), cell_of(j.entry).0, cell_of(j.entry).1, 0x4B1E);
        // The crushed ground's edge, how far out here: narrowing the
        // further it has gone (slower, it crushes less), wandering in and
        // out along the way, ragged cell by cell. (Out to the same width
        // all the way down, it stood as a column with straight sides.)
        let halo_at = |along: f64, c: (i64, i64)| {
            let s = along / HALO_KNOT_M;
            let k = s.floor();
            let w = |i: f64| crate::noise::unit(hash(blast, i as i64, 0, 0x4B21));
            let wan = w(k) + (w(k + 1.0) - w(k)) * (s - k);
            let taper = 1.0 - HALO_TAPER * (along / j.len.max(1.0)).clamp(0.0, 1.0);
            halo * taper * (1.0 + HALO_WANDER * (2.0 * wan - 1.0)) + HALO_FUZZ_M * (2.0 * crate::noise::unit(hash(blast, c.0, c.1, 0x4B22)) - 1.0)
        };
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let c = (cx, cy);
                let p = mid(c);
                let (dx, dy) = (p.0 - j.entry.0, p.1 - j.entry.1);
                let along = dx * j.way.0 + dy * j.way.1;
                if along < a - 0.5 || along > b + 0.5 {
                    continue;
                }
                let across = (dx * -j.way.1 + dy * j.way.0).abs();
                if (across > r + 1.0 && across > halo_at(along, c)) || j.looked.contains(&c) {
                    continue;
                }
                let m = self.world.material(c.0, c.1);
                if m == VACUUM || self.units.is_flora.get(m as usize).copied().unwrap_or(false) {
                    continue;
                }
                // Over the ground (a slope's lip): left.
                if len(p) > len(j.entry) + 1.0 {
                    continue;
                }
                j.looked.insert(c);
                if across > r + 1.0 {
                    // The ground round it, crushed and loosened (see
                    // HALO_K); near the top, splashed forward along its way.
                    let below = len(j.entry) - len(p);
                    if below < SPLASH_K * r && j.thrown < JET_CELLS {
                        j.thrown += 1;
                        splash.push(c);
                    } else if j.crushed < HALO_CELLS && !self.loose.contains(&c) {
                        j.crushed += 1;
                        self.loose.insert(c);
                        self.world.set_look(c.0, c.1, Look::RUBBLE);
                    }
                    continue;
                }
                if across > r {
                    // Its wall: melted, glowing, cooling to glass.
                    if self.sandbox.detail(c) <= 1 {
                        self.sandbox.heat_cell(&self.world, c, super::sapper::MELT_K);
                    }
                    self.loose.insert(c);
                    self.world.set_look(c.0, c.1, Look::MELT);
                    let cool = self.ticks(super::sapper::MELT_COOL_S * (0.7 + 0.6 * crate::noise::unit(hash(blast, c.0, c.1, 21))));
                    self.melt.push_back((self.tick + cool, c));
                    continue;
                }
                if j.thrown >= JET_CELLS {
                    // Crushed where it is.
                    self.loose.insert(c);
                    self.world.set_look(c.0, c.1, Look::RUBBLE);
                    continue;
                }
                j.thrown += 1;
                groups.entry((along / clump).floor() as i64).or_default().push(c);
            }
        }
        // Each clump blasted out now, back up its way and spreading a
        // little, from the hole's mouth.
        let side = (-j.way.1, j.way.0);
        for (k, cells) in groups {
            let u = |s: i64| crate::noise::unit(hash(blast, k, s, 0x4B1F));
            let v = jet * (0.6 + 0.4 * u(0));
            // (Each way in turn: a few dozen clumps, each spread its own way
            // at random, leaned the jet a long way to one side.)
            let s = if k % 2 == 0 { 1.0 } else { -1.0 } * u(1) * 0.25 * v;
            let vel = (-j.way.0 * v + side.0 * s + up.0 * 0.15 * v, -j.way.1 * v + side.1 * s + up.1 * 0.15 * v);
            pieces.push(Ejecta::thrown(self.tick, cells, mouth, vel, 0.0));
        }
        // The splash where it went in: forward along its way over the
        // ground (its heading) and up, each cell from where it lies.
        let fwd = {
            let t = (-up.1 * j.imp.heading.signum(), up.0 * j.imp.heading.signum());
            t
        };
        // (Forward as much as it was coming in at a slant, the cosine of its
        // angle; the rest either way: straight down, it splashes evenly.)
        let lean = j.imp.angle_deg.clamp(5.0, 90.0).to_radians().cos();
        for c in splash {
            let u = |s: i64| crate::noise::unit(hash(blast, c.0, c.1 ^ s, 0x4B20));
            let v = jet * SPLASH_SHARE * (0.5 + 0.7 * u(0));
            let k = 0.4 + 0.5 * u(1);
            let h = v * (1.0 - k) * (lean + (1.0 - lean) * (2.0 * u(2) - 1.0));
            let vel = (fwd.0 * h + up.0 * v * k, fwd.1 * h + up.1 * v * k);
            pieces.push(Ejecta::thrown(self.tick, vec![c], mid(c), vel, 0.0));
        }
    }

    /// The projectile whose blast goes off at `at` (see `blast_setup`).
    /// A projectile whose blast goes off at `at`, `share` of the way down
    /// its channel (see `goes_off_share`).
    fn impact_note(&mut self, at: (f64, f64), imp: Impactor, share: f64) {
        let c0 = cell_of(at);
        self.impacts.retain(|e| e.0 != c0);
        if self.impacts.len() >= 64 {
            self.impacts.remove(0);
        }
        self.impacts.push((c0, imp, share));
    }

    /// The projectile, if any, whose blast goes off at `at`, and how far
    /// down its channel that is (a share of the way).
    pub(super) fn impact_at(&self, at: (f64, f64)) -> Option<(Impactor, f64)> {
        let c0 = cell_of(at);
        self.impacts.iter().find(|e| e.0 == c0).map(|e| (e.1, e.2))
    }
}
