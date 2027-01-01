//! The simulation, on a thread of its own. It runs the swarm at the speed the
//! player asked for, in short batches so the renderer can read the world in
//! between, and after each batch publishes what the screen needs: where the
//! drones are flying, which blocks changed, and the numbers for the dev panel.
use dft_sim::swarm::{Leg, LegChanges, Sim};
use parking_lot::{Mutex, MutexGuard};
use std::sync::atomic::{AtomicUsize, Ordering};
use bevy::platform::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Game seconds per real second for each speed key; the last one is "as fast
/// as the machine can go".
pub const SPEEDS: [f64; 8] = [1.0, 2.0, 5.0, 10.0, 30.0, 100.0, 300.0, f64::INFINITY];

/// Slow motion now (a share of the speed picked, 1 for none), set by the
/// screen every frame from the big blasts in view (drones.rs, the lever's
/// `slow_motion`), as f64 bits. Only how fast the world's steps come.
pub static SLOW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x3FF0_0000_0000_0000);

/// How long the simulation holds the world in one go.
const BATCH: Duration = Duration::from_millis(4);
/// How often it publishes for the screen.
const PUBLISH: Duration = Duration::from_millis(15);

/// Frame-locked running (tape.rs): the game time to run to and stop at,
/// however long that takes on the clock (bits of an f64; `LOCK_OFF`: not
/// locked, the clock paces the game as ever), and the time the thread last
/// published at having got there. The screen waits for the second before
/// drawing each frame, so a film's frames are whole steps of game time
/// whatever the machine is doing.
pub static LOCK_TO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(LOCK_OFF);
pub static LOCK_DONE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub const LOCK_OFF: u64 = u64::MAX;

fn lock_to() -> Option<f64> {
    let b = LOCK_TO.load(Ordering::Relaxed);
    (b != LOCK_OFF).then(|| f64::from_bits(b))
}

#[derive(Clone, Copy, Debug)]
pub struct Control {
    /// Index into SPEEDS.
    pub speed: usize,
    pub paused: bool,
    /// Run until this game time, then pause (screenshots and tests).
    pub pause_at: Option<f64>,
    /// Economy off: the swarm grows to this many drones for free (see
    /// `Sim::free_drones`). None plays the real economy.
    pub free_drones: Option<u64>,
    /// Where loose matter moves (see `Sandbox::set_attention`): None
    /// everywhere; the game sets it to what's on screen.
    pub attention: Option<Option<[i64; 4]>>,
    /// Where cutters are worked cell by cell (see `Sim::set_focus`): about
    /// twice the screen; elsewhere their trips are worked out at once.
    pub focus: Option<Option<[i64; 4]>>,
    /// What the camera shows: the screen's rectangle (cells) and its zoom
    /// (m per pixel), for the swarm's far field (see Sim::set_view).
    pub view: Option<([i64; 4], f64)>,
    /// Ignore the screen and move everything everywhere (dev panel).
    pub full_detail: bool,
    /// Make one of these now, free, to watch it (the Watch panel); the
    /// answer comes back in `Out::summoned`.
    pub summon: Option<dft_sim::production::Unit>,
    /// A sapper with a charge of this yield (kt), sent to the ground under
    /// this point (the Watch panel's yield box); answered in
    /// `Out::summoned` too.
    pub sapper: Option<(f64, (f64, f64))>,
    /// An Accumulator with this device (0 the furnace .. 4 the black hole)
    /// dropped over this point (the Watch panel); answered in Out::acc_dropped.
    pub drop_acc: Option<(u8, (f64, f64))>,
    /// Rigs to make (free, to watch): kind, tier, over a point or the busiest flock (rigs.rs).
    pub rigs: [Option<(dft_sim::swarm::RigKind, dft_sim::swarm::Tier, Option<(f64, f64)>)>; 8],
    /// Built kinds' tiers to set (units/tiers.rs).
    pub tiers: [Option<(dft_sim::swarm::Hull, dft_sim::swarm::Tier)>; 8],
    /// The player's weights for the run tree's branches (the run tree panel), to send.
    pub weights: Option<([f64; 8], usize)>,
    /// The in-run AI module on or off, to send (the run tree page's AUTO; cruise).
    pub auto_research: Option<bool>,
    /// A test blast under the middle of the view (--test-blast).
    pub blast: Option<TestBlast>,
    /// A test blast that `blast` will be in a few seconds (the panel's
    /// countdown has begun), and the zoom (m a pixel) the view is flying to:
    /// its crater is worked out meanwhile, so it starts on time.
    pub prime: Option<(TestBlast, f64)>,
    /// A test collapse under the middle of the view (--test-collapse): the
    /// cavity's width, height and depth (m), and whether what falls in is
    /// sand rather than rubble.
    pub collapse: Option<(f64, f64, f64, bool)>,
    pub quit: bool,
}

/// A test charge (--test-blast): how big (kt), how deep (m under the
/// ground; 0 on the surface, less than 0 in the air; None, as deep as a
/// sapper buries one), and what kind of charge it is.
#[derive(Clone, Copy, Debug)]
pub struct TestBlast {
    pub kt: f64,
    pub depth_m: Option<f64>,
    pub charge: dft_sim::charge::Charge,
    /// Over this point (metres; only its direction from the centre
    /// matters), or None: under the middle of the view.
    pub at: Option<(f64, f64)>,
    /// A kinetic strike's projectile, and how long before it hits it is
    /// called in (game s; see `Sim::kinetic_call`).
    pub impact: Option<dft_sim::swarm::Impactor>,
    pub lead_s: f64,
    /// Sent as a salvo (a MIRV: see `Sim::salvo_call`), or one alone.
    pub salvo: Option<dft_sim::swarm::Salvo>,
    /// An ion cannon's beam (see `Sim::ion_call`), called in as a kinetic
    /// strike is.
    pub ion: Option<dft_sim::swarm::IonBeam>,
}

/// A kinetic strike's projectile when none is given: a tungsten rod ten
/// times as long as wide at 10 km/s, coming down at 45 degrees, as heavy as
/// gives `kt`.
pub fn default_impactor(kt: f64) -> dft_sim::swarm::Impactor {
    let v = 10_000.0;
    dft_sim::swarm::Impactor { mass_kg: 2.0 * kt * dft_sim::swarm::KT_J / (v * v), speed_mps: v, aspect: 10.0, density: 19_300.0, angle_deg: 45.0, heading: 1.0 }
}

impl TestBlast {
    /// From the option's text: `<kt>[,<depth_m>[,<kind>[,<mass_kg>,<km/s>,
    /// <length over width>,<degrees>[,<kg/m3>]]]]` (the last for a kinetic
    /// strike: its kt then follows from its mass and speed).
    pub fn parse(s: &str) -> Result<TestBlast, String> {
        let bad = || format!("--test-blast takes kt[,depth_m[,kind[,mass_kg,km_s,aspect,angle_deg[,density]]]], not {s}");
        let mut parts = s.split(',').map(str::trim);
        let kt: f64 = parts.next().and_then(|p| p.parse().ok()).filter(|k: &f64| *k > 0.0).ok_or_else(bad)?;
        let depth_m = match parts.next() {
            None | Some("") => None,
            Some(p) => Some(p.parse::<f64>().map_err(|_| bad())?),
        };
        let charge = match parts.next() {
            None => dft_sim::charge::Charge::Nuclear,
            Some(p) => dft_sim::charge::Charge::parse(p).ok_or_else(bad)?,
        };
        let rest: Vec<f64> = parts.map(|p| p.parse::<f64>().map_err(|_| bad())).collect::<Result<_, _>>()?;
        // An ion cannon: ion,<GW>,<width m>,<seconds>,<angle deg>,<pulse s>,
        // <duty>,<sweep m/s>, each optional.
        if charge == dft_sim::charge::Charge::Ion {
            let mut beam = dft_sim::swarm::IonBeam::default();
            let set: [&mut f64; 7] = [&mut beam.power_gw, &mut beam.width_m, &mut beam.dur_s, &mut beam.angle_deg, &mut beam.period_s, &mut beam.duty, &mut beam.sweep_mps];
            if rest.len() > set.len() {
                return Err(bad());
            }
            for (v, x) in rest.iter().zip(set) {
                *x = *v;
            }
            return Ok(TestBlast { kt, depth_m: Some(0.0), charge, at: None, impact: None, lead_s: 0.0, salvo: None, ion: Some(beam) });
        }
        let (kt, impact) = if charge == dft_sim::charge::Charge::Kinetic {
            let mut imp = default_impactor(kt);
            match rest.as_slice() {
                [] => {}
                [m, v, a, deg] | [m, v, a, deg, _] => {
                    imp.mass_kg = *m;
                    imp.speed_mps = v * 1000.0;
                    imp.aspect = *a;
                    imp.angle_deg = *deg;
                    if let Some(d) = rest.get(4) {
                        imp.density = *d;
                    }
                }
                _ => return Err(bad()),
            }
            (imp.kt(), Some(imp))
        } else {
            if !rest.is_empty() {
                return Err(bad());
            }
            (kt, None)
        };
        Ok(TestBlast { kt, depth_m, charge, at: None, impact, lead_s: 0.0, salvo: None, ion: None })
    }
}

/// The numbers the dev panel shows.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub time: f64,
    pub drones: usize,
    /// Cutters as slots, every flock (none with the flown cutters).
    pub slots: u64,
    pub packet: u64,
    pub consumed: f64,
    pub energy: f64,
    /// The energy grid's books (src/energy.rs): rates per source and use,
    /// the cap, the stall.
    pub grid: Option<dft_sim::energy::Grid>,
    /// The accumulators, the energy store (its ships and cell kinds:
    /// src/cells.rs), and fuel taken down to the accumulators (kg: not the
    /// factory's spending).
    pub accs: Vec<dft_sim::swarm::AccView>,
    /// The arrival on this body (dft-sim units/arrival.rs): what is there yet, for drawing.
    pub arrival: dft_sim::swarm::ArrivalView,
    /// The run tree, the core (the prize), the furnace ship (draw 0..1, the element it burns,
    /// whether there is one) and the cargo ships (their holds, kg; empty with storage off).
    pub research: Vec<dft_sim::swarm::BranchView>,
    /// The steps research is shared out in (10: tenths).
    pub research_steps: u32,
    pub prize: Option<dft_sim::swarm::PrizeView>,
    pub furnace: Option<(f32, u16)>,
    /// The exit, once the core is harvested (dft-sim units/exit.rs).
    pub exit: dft_sim::swarm::ExitView,
    /// The run's report, once the swarm is gone (dft-sim src/master.rs).
    pub report: Option<std::sync::Arc<dft_sim::master::RunReport>>,
    pub cargo_caps: Vec<f64>,
    /// No cargo ship at all: the small start (an arrival with no cargo hull, no storage).
    pub no_cargo: bool,
    pub storage_cap: f64,
    pub store: dft_sim::swarm::StoreView,
    pub acc_fuel_kg: f64,
    pub mass: f64,
    pub awake: usize,
    pub loose: usize,
    pub deaths: u64,
    pub hubs: usize,
    pub launched_at: Option<f64>,
    /// Game seconds run per real second over the last second.
    pub speed: f64,
    /// Real milliseconds of computing per game second over the last second.
    pub cost_ms: f64,
    /// Where that computing went: drone behaviour, falling sand and heat,
    /// loose rock bodies, and the once-a-second work (shares, summing to 1).
    pub split: [f64; 4],
    /// Running totals from the simulation's own profiling (see
    /// dft_sim::swarm::PROF_NAMES and COUNT_NAMES), for the log.
    pub prof: [f64; 8],
    pub counts: [u64; 6],
    /// Cells the swarm could dig right now.
    pub frontier: usize,
    /// Loose cells waiting, out of sight, to move.
    pub dormant: usize,
    /// Logic steps run so far.
    pub tick: u64,
    /// Haulers, and how many are away (lifting, unloading or coming back).
    pub haulers: usize,
    /// The mother swarm's numbers (its drawing follows them): cutters
    /// resting in it, and cutters built so far (the screen takes the rate).
    pub mother_resting: u64,
    /// The share of the mother swarm burnt off by blasts and not yet regrown.
    pub mother_burnt: f64,
    pub cutters_built: u64,
    /// What a hauler carries when full (kg): its hold is drawn at the swarm's compression.
    pub hauler_capacity_kg: f64,
    /// The hauler cargo lever's multiplier a tier (data/levers.toml).
    pub hauler_cargo_per_tier: f64,
    pub haulers_away: usize,
    /// Cutters lost when their energy ran out; cutters waiting for a hauler.
    pub starved: u64,
    pub waiting: usize,
    /// Flocks working, and what they've done: splits, merges, cutters sent
    /// to help; explosions; how far round the mother swarm reaches (0 to 1).
    pub flocks: usize,
    pub splits: u64,
    pub merges: u64,
    pub helpers: u64,
    pub explosions: u64,
    /// Blasts still going off (their shock fronts running out).
    pub blasts: usize,
    /// A sapper is armed (about to go off).
    pub sapper_armed: bool,
    pub mother_share: f64,
    /// Cells burned away so far, and cutters lost to heat.
    pub burned_cells: u64,
    pub melted: u64,
    /// Times a flock moved its hauler away from lava.
    pub site_moves: u64,
    /// Cells of liquid blasted out of vents, and drops of it in the air.
    pub erupted: u64,
    pub drops: usize,
    /// The swarm director's last few calls, and haulers it has built.
    pub director: Vec<String>,
    /// What production is doing: the fabricator, the factory's bays and
    /// the orders waiting (counted once a second).
    pub production: Vec<String>,
    /// A plant growing back, to look at (dev panel: "show regrowth").
    pub regrowth: Option<(f64, f64)>,
    pub haulers_built: u64,
    /// Drones out of work, resting in the mother swarm (counted once a second).
    pub resting: usize,
    /// The element stockpile (kg, by place in the element table), the parts
    /// stock, cutters built for work waiting, and room for more.
    pub stock: Vec<f64>,
    /// What is on its way up, by element (kg).
    pub transit_els: Vec<f64>,
    /// The part of `stock` already refined to pure element.
    pub refined: Vec<f64>,
    /// Raw stockpile refined each second.
    pub refine_rate: f64,
    /// All the swarm's matter (see Sim::matter): the round's score.
    pub matter: [f64; 6],
    /// The body's mass as it began (kg): what a run can take in all.
    pub body_kg: f64,
    /// What has been brought up lately: (colour, kg), most first.
    pub recent_mix: Vec<([u8; 3], f64)>,
    /// The elements held in the fuel bunker now (by element number, as the Accumulators' fuel
    /// trips name them): what a storage drone built now carries for them.
    pub fuel_els: Vec<u16>,
    /// Every material collected, ever (kg, by material id).
    pub collected: Vec<f64>,
    /// kg taken out of the stockpile to build with, all told.
    pub stock_spent: f64,
    pub parts: Vec<PartRow>,
    pub built_for_room: u64,
    pub room: u64,
}

/// One kind of part, for the stockpile window's Parts tab.
#[derive(Clone, Debug, Default)]
pub struct PartRow {
    pub name: String,
    pub lore: String,
    /// Kilograms in one.
    pub kg: f64,
    /// On hand, and made all told.
    pub have: u64,
    pub made: u64,
    /// How many a cutter and a hauler take.
    pub per_cutter: u64,
    pub per_hauler: u64,
    /// Each component, and the element most of it is made of now ("-":
    /// it can't be made).
    pub from: Vec<(String, String)>,
}

/// How the simulation thread itself is doing, summed since the log last took it.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThreadPerf {
    /// Batches run, and logic steps in them.
    pub batches: u64,
    pub steps: u64,
    /// Seconds waiting to take the world (the tile builders had it).
    pub wait_s: f64,
    /// Seconds holding it.
    pub hold_s: f64,
    /// Publishing for the screen: how many, seconds in all, the longest.
    pub publishes: u64,
    pub publish_s: f64,
    pub publish_max_s: f64,
    /// Seconds asleep (caught up with the speed asked for).
    pub sleep_s: f64,
}

/// What the simulation has published.
#[derive(Default)]
pub struct Out {
    /// Drone flight legs that changed since the screen last took them: a
    /// whole new set, then changed slots (applied in order).
    pub leg_full: Option<Vec<Leg>>,
    pub leg_changes: Vec<(u32, Leg)>,
    /// Cutters as slots (dft_sim units/slots.rs): trips set off or changed
    /// since the screen last took them, and the flocks' clouds when changed.
    pub slot_trips: Vec<dft_sim::swarm::SlotTripView>,
    pub slot_clouds: Option<Vec<dft_sim::swarm::SlotCloud>>,
    /// Slots moved between flocks, retired or lost out of a cloud (see
    /// `Sim::take_slot_moves`).
    pub slot_moves: Vec<(u32, u32, u32)>,
    /// Blasts that reached the mother swarm (storage.rs tears its storage
    /// drones apart there).
    pub mother_strikes: Vec<dft_sim::swarm::MotherStrike>,
    /// Landing points and other hubs: x, y, kind (0 landing, 1 refiner, 2
    /// shaft, 3 a far sector's swarm as a count), and how many drones call
    /// it home.
    pub hubs: Vec<(f64, f64, u8, u32)>,
    /// The haulers, each on its flight (or hovering over its flock).
    pub haulers: Vec<dft_sim::swarm::HaulerView>,
    /// The specialists (sappers, tunnelers, heat-sink bots, foresters).
    pub units: Vec<dft_sim::swarm::UnitView>,
    /// Placeholder animals (the Dev planet).
    pub animals: Vec<dft_sim::swarm::AnimalView>,
    /// The mother swarm: its middle and reach either side (radians), and
    /// its distance from the body's centre (metres).
    pub mother: (f64, f64, f64),
    /// Explosions not yet shown.
    pub booms: Vec<dft_sim::swarm::Boom>,
    /// Sapper plumes (where, how hard), for the dust columns.
    pub plumes: Vec<(f64, f64, f32)>,
    /// Slopes that slid (where they came down, cells, drop m), for dust.
    pub slides: Vec<(f64, f64, f32, f32)>,
    /// Animals burst by abductors' lasers or flung by a blast (where, kg),
    /// for the red bursts.
    pub gore: Vec<(f64, f64, f32)>,
    /// Blasts' domes bursting, not yet shown (drawn by the game's clock).
    pub vents: Vec<dft_sim::swarm::Vent>,
    /// Blasts' craters beginning to be lifted out (see `Lift`).
    pub lifts: Vec<dft_sim::swarm::Lift>,
    /// Machines blasts' air blasts throw, and blasts' base surges, not yet
    /// shown (drawn by the game's clock).
    pub pushes: Vec<dft_sim::swarm::Push>,
    pub surges: Vec<dft_sim::swarm::Surge>,
    /// Kinetic strikes called in, not yet shown coming in.
    pub strikes: Vec<dft_sim::swarm::Incoming>,
    /// Ion cannon beams: called in, each one's foot now, what they did.
    pub ion_shows: Vec<dft_sim::swarm::IonShow>,
    pub ion_now: Vec<dft_sim::swarm::IonNow>,
    pub ion_events: Vec<dft_sim::swarm::IonEvent>,
    /// The ground's height round the body (see Sim::ground_heights), and
    /// which sweep it is from.
    pub heights: Option<(u64, Arc<Vec<f32>>)>,
    /// The longest simulation step in the last second (milliseconds), and
    /// where its time went (see dft_sim::swarm::PROF_NAMES, first four).
    pub step_max: (f64, [f64; 4]),
    /// Happenings the camera director hasn't seen yet.
    pub happenings: Vec<(dft_sim::swarm::Happening, f64, f64)>,
    /// Cells of rock in the air (chunks cut free), and their materials.
    /// (Shared, not copied: the game reads them every frame, and a big
    /// blast's dome is hundreds of thousands of cells; copied, they took
    /// 17 ms a frame. 27 Nov.)
    pub chunks: std::sync::Arc<Vec<dft_sim::bodies::AirCell>>,
    /// The big falling columns of pouring ground, each as one (not in
    /// `chunks`: see dft_sim::pour::RunDraw and air.rs), published with it.
    pub runs: std::sync::Arc<Vec<dft_sim::pour::RunDraw>>,
    /// The flocks' flow fields (drones on screen fly along them), with the
    /// simulation's count of rebuilds when they were taken.
    /// (By flock: a drone's leg names its flock's.)
    pub fields: Vec<Option<Arc<dft_sim::flow::FlowField>>>,
    pub fields_version: u64,
    pub stats: Stats,
    /// When it was published (the screen moves drones on from here).
    pub at: Option<Instant>,
    /// The answer to `Control::summon`: the new unit's id, or why none.
    pub summoned: Option<(dft_sim::production::Unit, Result<u32, String>)>,
    /// The answer to Control::drop_acc: the new Accumulator's id, or why none.
    pub acc_dropped: Option<Result<u32, String>>,
    /// The rigs (units/rigs.rs), for drawing.
    pub rigs: Vec<dft_sim::swarm::RigView>,
    /// Each built kind's tier, and the LEECH's steam bursts lately (game s, where).
    pub tiers: [dft_sim::swarm::Tier; dft_sim::swarm::HULL_N],
    pub steam: Vec<(f64, (f64, f64))>,
    /// How hot the molten rock on screen is (see `HeatGrid`), when new.
    pub heat: Option<HeatGrid>,
    /// Changed places since the screen last took them.
    pub blocks: HashSet<(i64, i64)>,
    /// The 8 x 8-cell squares whose cells changed in the screen's copy of the
    /// ground since last taken (what zoomed-in tiles redraw for).
    pub fine: HashSet<(i64, i64)>,
    /// The same for live.rs, publish by publish, with the cells moved (from,
    /// to) and the game time the copy is of.
    pub live: Vec<LiveNews>,
    pub rects: Vec<[i64; 4]>,
    pub perf: ThreadPerf,
}

/// The screen's own copy of the ground as dug: every leaf (64 x 64 cells)
/// that isn't as generated, kept up to date by the simulation thread a few
/// hundred leaves a batch, nearest the view first. Tiles are drawn from
/// this and the generator, never from the running world, so drawing never
/// waits on the simulation however busy it is.
// (How it is kept: as a value nobody writes in place. A reader takes hold
// of the whole copy as it stands (`MirrorCell::read`: a count going up) and
// reads it for as long as it likes with no lock held; the simulation's
// publish makes the next copy beside it, sharing every part it did not
// change (leaves are grouped in chunks of 16 x 16, and only the chunks it
// touches are made anew), and swaps it in. Until 14 Dec 2026 it was one map
// under a read-write lock: with a dozen threads reading, one of them put
// off the processor while it held the lock kept the publish waiting to
// write for up to a whole time slice (4 ms a publish on average and 15 ms
// at worst, 175 to 318 ms of every second, measured), with the simulation's
// own lock held all the while, and every other reader queued behind it.)
pub struct Mirror {
    origin: (i64, i64),
    /// The leaves that aren't as generated and cells' looks beyond their
    /// material (a blast's marks), by chunk of CHUNK x CHUNK leaves.
    chunks: bevy::platform::collections::HashMap<(i64, i64), Arc<Chunk>>,
    /// Leaves with looks, in all.
    n_looks: usize,
    /// Ground eaten out of sight (see dft_sim::world::FarCut).
    far: Arc<dft_sim::world::FarCut>,
}

/// Leaves along a chunk's side.
const CHUNK: i64 = 16;

#[derive(Clone)]
struct Chunk {
    leaves: Vec<Option<dft_sim::world::LeafSnap>>,
    looks: Vec<Option<Arc<dft_sim::world::LeafLooks>>>,
    /// How many of either it holds (dropped when none).
    n: u32,
}

impl Default for Chunk {
    fn default() -> Self {
        Chunk { leaves: vec![None; (CHUNK * CHUNK) as usize], looks: vec![None; (CHUNK * CHUNK) as usize], n: 0 }
    }
}

impl Clone for Mirror {
    fn clone(&self) -> Self {
        Mirror { origin: self.origin, chunks: self.chunks.clone(), n_looks: self.n_looks, far: self.far.clone() }
    }
}

/// The screen's copy of the ground, held so that it can be read with no
/// lock (see `Mirror`): `read` hands out the copy as it stands.
pub struct MirrorCell(parking_lot::RwLock<Arc<Mirror>>);

impl MirrorCell {
    /// The copy as it stands, to read at leisure.
    #[inline]
    pub fn read(&self) -> Arc<Mirror> {
        self.0.read_recursive().clone()
    }
    /// (As `read`: kept for the places that asked not to wait behind a
    /// writer, which no reader does now.)
    #[inline]
    pub fn read_recursive(&self) -> Arc<Mirror> {
        self.read()
    }
    /// Puts the next copy in its place.
    fn swap(&self, next: Mirror) {
        *self.0.write() = Arc::new(next);
    }
}

impl Mirror {
    #[inline]
    fn slot(k: (i64, i64)) -> ((i64, i64), usize) {
        let c = (k.0.div_euclid(CHUNK), k.1.div_euclid(CHUNK));
        (c, ((k.1 - c.1 * CHUNK) * CHUNK + (k.0 - c.0 * CHUNK)) as usize)
    }

    /// Leaf `k` as stored, if it isn't as generated.
    #[inline]
    fn leaf(&self, k: (i64, i64)) -> Option<&dft_sim::world::LeafSnap> {
        let (c, i) = Self::slot(k);
        self.chunks.get(&c).and_then(|ch| ch.leaves[i].as_ref())
    }

    /// Leaf `k`'s looks, if it has any.
    #[inline]
    fn leaf_looks(&self, k: (i64, i64)) -> Option<&Arc<dft_sim::world::LeafLooks>> {
        let (c, i) = Self::slot(k);
        self.chunks.get(&c).and_then(|ch| ch.looks[i].as_ref())
    }

    /// Sets leaf `k` and its looks (None: as generated, no looks). Only the
    /// chunk it is in is made anew, if anyone else still reads the old one.
    fn set(&mut self, k: (i64, i64), snap: Option<dft_sim::world::LeafSnap>, looks: Option<Arc<dft_sim::world::LeafLooks>>) {
        let (c, i) = Self::slot(k);
        if snap.is_none() && looks.is_none() && !self.chunks.contains_key(&c) {
            return;
        }
        let ch = Arc::make_mut(self.chunks.entry(c).or_default());
        let had = ch.leaves[i].is_some() as i64 + ch.looks[i].is_some() as i64;
        self.n_looks = self.n_looks + looks.is_some() as usize - ch.looks[i].is_some() as usize;
        let has = snap.is_some() as i64 + looks.is_some() as i64;
        ch.leaves[i] = snap;
        ch.looks[i] = looks;
        ch.n = (ch.n as i64 + has - had) as u32;
        if ch.n == 0 {
            self.chunks.remove(&c);
        }
    }

    /// What cell (x, y) holds, if it isn't as generated.
    pub fn get(&self, x: i64, y: i64) -> Option<dft_sim::materials::MatId> {
        const L: i64 = dft_sim::totals::LEAF;
        let (lx, ly) = ((x - self.origin.0).div_euclid(L), (y - self.origin.1).div_euclid(L));
        match self.leaf((lx, ly)) {
            Some(snap) => Some(snap.at(x - self.origin.0 - lx * L, y - self.origin.1 - ly * L)),
            // (As generated, unless eaten out of sight.)
            None => self.far.cut(x, y).then_some(dft_sim::materials::VACUUM),
        }
    }

    /// Cell (x, y)'s look (0: none; see dft_sim::world::Look).
    pub fn look(&self, x: i64, y: i64) -> u8 {
        if self.n_looks == 0 {
            return 0;
        }
        const L: i64 = dft_sim::totals::LEAF;
        let k = ((x - self.origin.0).div_euclid(L), (y - self.origin.1).div_euclid(L));
        self.leaf_looks(k).map_or(0, |l| l.get(x, y))
    }

    /// Every cell with a look in leaves overlapping the rectangle (cells).
    pub fn looks_in(&self, x0: i64, x1: i64, y0: i64, y1: i64, mut f: impl FnMut((i64, i64), u8)) {
        const L: i64 = dft_sim::totals::LEAF;
        let (a, b) = (((x0 - self.origin.0).div_euclid(L), (y0 - self.origin.1).div_euclid(L)), ((x1 - self.origin.0).div_euclid(L), (y1 - self.origin.1).div_euclid(L)));
        if (b.0 - a.0 + 1) * (b.1 - a.1 + 1) > 4096 {
            return;
        }
        for ly in a.1..=b.1 {
            for lx in a.0..=b.0 {
                if let Some(l) = self.leaf_looks((lx, ly)) {
                    for (c, k) in l.iter() {
                        if c.0 >= x0 && c.0 <= x1 && c.1 >= y0 && c.1 <= y1 {
                            f(c, k);
                        }
                    }
                }
            }
        }
    }
}

/// How hot the molten rock round the view is, for drawing it (lava.rs): a
/// square of n x n texels `g` metres across from (x0, y0), each 0 (nothing
/// known: drawn as ordinary) or 1 + 254 x heat, heat 0 at its freezing
/// point to 1 at HEAT_SPAN_K over it. Only cells the simulation follows
/// have a temperature (lava that has flowed, melt cooling), which is where
/// the differences show.
#[derive(Clone, Debug)]
pub struct HeatGrid {
    pub x0: f64,
    pub y0: f64,
    pub g: f64,
    pub n: usize,
    pub data: Vec<u8>,
    /// Fires round the view: each 8 x 8-cell patch with cells burning (at
    /// or over their material's ignition point), its middle (m) and how
    /// many cells; at most FIRES_MOST, the biggest. For the smoke module:
    /// fire's soot and heat (12 Dec, the lessons plan's F2).
    pub fires: Vec<(f64, f64, f32)>,
}

const FIRES_MOST: usize = 256;

/// Heat 1 is this far over the freezing point (K); the grid's side, at
/// most (texels); how often it is taken (real seconds).
const HEAT_SPAN_K: f64 = 400.0;
const HEAT_N: usize = 256;
const HEAT_EVERY_S: f64 = 0.25;

/// The heat grid over the view `v` (cells: left, right, bottom, top).
fn heat_grid(s: &dft_sim::swarm::Sim, v: [i64; 4]) -> HeatGrid {
    let m = 32;
    let (x0, x1, y0, y1) = (v[0] - m, v[1] + m, v[2] - m, v[3] + m);
    let side = (x1 - x0).max(y1 - y0).max(1) as f64;
    let g = (side / HEAT_N as f64).ceil().max(1.0);
    let n = ((side / g).ceil() as usize).min(HEAT_N);
    let mut data = vec![0u8; n * n];
    let mats = &s.world.planet.mats;
    let mut fires: std::collections::HashMap<(i64, i64), f32> = std::collections::HashMap::new();
    for (&(cx, cy), &k) in s.sandbox.temps.iter() {
        if cx < x0 || cx >= x1 || cy < y0 || cy >= y1 {
            continue;
        }
        let m = s.world.material(cx, cy);
        if let Some(b) = mats.burns.get(m as usize).copied().flatten() {
            // (Burning as the simulation has it, sandbox.rs: hot enough
            // and with air that holds oxygen, or an oxidizer, beside it.
            // By its heat alone, rock that could burn smoked for minutes
            // on a body with no air at all, wherever a blast had heated it;
            // Benjamin, 14 Dec: "smoke emerges from the ground after the
            // main explosion... like three minutes after".)
            if k >= b.ignite_k {
                let o2 = s.world.planet.spec.oxygen > 0.0;
                let lit = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| {
                    let nm = s.world.material(cx + d.0, cy + d.1);
                    (nm == dft_sim::materials::VACUUM && o2) || mats.oxidizer.get(nm as usize).copied().unwrap_or(false)
                });
                if lit {
                    *fires.entry((cx.div_euclid(8), cy.div_euclid(8))).or_insert(0.0) += 1.0;
                }
            }
            continue;
        }
        let mat = mats.get(m);
        let Some(freeze) = mat.freezes_at_k else { continue };
        if mat.state != dft_sim::materials::State::Liquid || freeze < 500.0 {
            continue;
        }
        let i = ((cx - x0) as f64 / g) as usize;
        let j = ((cy - y0) as f64 / g) as usize;
        if i >= n || j >= n {
            continue;
        }
        let h = ((k - freeze) / HEAT_SPAN_K).clamp(0.0, 1.0);
        let v = 1 + (h * 254.0) as u8;
        let o = j * n + i;
        data[o] = data[o].max(v);
    }
    let mut fires: Vec<(f64, f64, f32)> = fires.into_iter().map(|((i, j), n)| (i as f64 * 8.0 + 4.0, j as f64 * 8.0 + 4.0, n)).collect();
    fires.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.total_cmp(&b.0)).then(a.1.total_cmp(&b.1)));
    fires.truncate(FIRES_MOST);
    HeatGrid { x0: x0 as f64, y0: y0 as f64, g, n, data, fires }
}

/// What changed in the screen's copy of the ground in one publish (see
/// live.rs): the game time the copy is of, the 8 x 8-cell squares that
/// changed, and the cells moved from one place to another (from, to).
#[derive(Clone, Debug, Default)]
pub struct LiveNews {
    pub t: f64,
    pub fine: Vec<(i64, i64)>,
    pub moves: Vec<((i64, i64), (i64, i64))>,
}

/// Leaves copied into the mirror per batch, at most.
const MIRROR_PER_BATCH: usize = 384;

pub struct Shared {
    sim: Mutex<Sim>,
    pub mirror: MirrorCell,
    /// Readers (tile builders, saves) waiting for the world: between batches
    /// the simulation lets them all through before it carries on, so a busy
    /// simulation doesn't make them queue one at a time behind its steps.
    readers: AtomicUsize,
    pub out: Mutex<Out>,
    pub control: Mutex<Control>,
    /// Blasts the screen sets off in the world (a storage drone crashing):
    /// where, how big across (m), and how many cells of wreckage.
    pub blasts: Mutex<Vec<((f64, f64), f32, u32)>>,
    /// The simulation's numbers tuned live (data/tune.toml, the F1 panel's
    /// sliders: see tune.rs), to give it before its next tick.
    pub tune: Mutex<Vec<(String, f64)>>,
}

impl Shared {
    /// The running world if it is free this instant (for things that can
    /// wait for the next frame rather than hold up drawing).
    pub fn try_world(&self) -> Option<MutexGuard<'_, Sim>> {
        self.sim.try_lock()
    }

    /// The running world, for reading. Hold it briefly: the simulation waits.
    pub fn world(&self) -> MutexGuard<'_, Sim> {
        self.readers.fetch_add(1, Ordering::SeqCst);
        let g = self.sim.lock();
        self.readers.fetch_sub(1, Ordering::SeqCst);
        g
    }
}

/// The simulation's own helper threads, at most.
const SIM_HELPERS: usize = 8;

/// Start the simulation thread.
/// The simulation's thread runs above normal priority (Windows): the game's
/// speed is the simulation's, and zoomed out the tile builders and drawing
/// keep most of the other cores busy, which slowed it by a third.
fn above_normal() {
    thread_priority(1);
}

/// The drawing's threads (the game's own pool, which runs each frame's
/// systems side by side, and the pool for the flying rock) run above the
/// simulation: their work comes in short bursts each frame and must be done
/// in time for it, and under a big blast the simulation's helpers, above
/// them, kept them waiting (frames of 13 to 15 ms at 10 Mt; 28 Nov). The
/// simulation still has every core between the bursts.
pub fn drawing_priority() {
    thread_priority(2);
}

/// Windows thread priority (1 above normal, 2 highest).
fn thread_priority(p: i32) {
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        unsafe {
            SetThreadPriority(GetCurrentThread(), p);
        }
    }
    #[cfg(not(windows))]
    let _ = p;
}

/// Work done off the frame (a fluid plume's step, light and picture: see
/// plume.rs), on threads of its own at normal priority: on the drawing
/// pool, its parallel loops filled every drawing thread, and the frame's
/// own parallel work waited behind it, frames of 50 ms (performance
/// sub-milestone, 10 Dec).
pub fn job_pool() -> &'static rayon::ThreadPool {
    static POOL: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(2, 6);
        rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("background helper {i}")).build().expect("job pool")
    })
}

/// Runs `f` on the drawing pool from the frame, or where it is if already on
/// a pool's thread (a background job's work stays on the job pool).
pub fn on_draw_pool<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    if rayon::current_thread_index().is_some() {
        f()
    } else {
        draw_pool().install(f)
    }
}

/// The flying rock's helper threads (see drawing_priority).
pub fn draw_pool() -> &'static rayon::ThreadPool {
    static POOL: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(2, 8);
        rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("drawing helper {i}")).start_handler(|_| drawing_priority()).build().expect("drawing pool")
    })
}

pub fn start(mut sim: Sim, control: Control) -> Arc<Shared> {
    sim.world.track = Some(Default::default());
    sim.leg_track = Some(Default::default());
    let mirror = Mirror { origin: sim.world.leaf_corner(0, 0), chunks: Default::default(), n_looks: 0, far: Arc::new(sim.world.far.clone()) };
    let shared = Arc::new(Shared { sim: Mutex::new(sim), mirror: MirrorCell(parking_lot::RwLock::new(Arc::new(mirror))), readers: AtomicUsize::new(0), out: Mutex::new(Out::default()), control: Mutex::new(control), blasts: Mutex::new(Vec::new()), tune: Mutex::new(Vec::new()) });
    let s = shared.clone();
    std::thread::Builder::new()
        .name("simulation".into())
        .spawn(move || {
            above_normal();
            // Its own helper threads for the work it does side by side
            // (heat, flow fields, searches), above normal too: on the
            // shared ones it queued behind the drawing, and zoomed out
            // (drawing busiest) the waits slowed it by a third.
            let n = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, SIM_HELPERS);
            // (A fault in the simulation ends this thread. Unnoticed, the
            // window went on drawing a world that no longer moved, with
            // only a line in the log, and the next autosave wrote that
            // half-stepped world over the newest save: the code review of
            // 14 Dec. Now it is caught and said: `dead`.)
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match rayon::ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("simulation helper {i}")).start_handler(|_| above_normal()).build() {
                Ok(pool) => pool.install(|| run(&s)),
                Err(_) => run(&s),
            }));
            if let Err(e) = ended {
                let msg = e.downcast_ref::<&str>().map(|m| m.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "a fault with no message".into());
                eprintln!("the simulation stopped: {msg}");
                *DEAD.lock() = Some(msg);
            }
        })
        .expect("start the simulation thread");
    shared
}

/// Whether the world's far-cut record has moved on from the copy's.
fn m_far_changed(m: &Mirror, far: &dft_sim::world::FarCut) -> bool {
    m.far.version != far.version || m.far.levels.len() != far.levels.len()
}

/// DFT_PUBPROF=1: where a publish's time goes, printed each second (ms a
/// second in all): its gathering of the swarm's news, copying changed
/// ground, comparing it with the screen's copy, waiting to write that copy,
/// writing it, the rest before `out`, waiting for `out`, filling `out`.
static PUB_NS: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];
static PUB_LAST: [std::sync::atomic::AtomicU64; 1] = [const { std::sync::atomic::AtomicU64::new(0) }; 1];

#[inline]
fn pub_mark(i: usize, from: Instant) {
    if !dft_sim::flag!("DFT_PUBPROF") {
        return;
    }
    let now = from.elapsed().as_nanos() as u64;
    let last = if i == 0 { 0 } else { PUB_LAST[0].load(Ordering::Relaxed) };
    PUB_NS[i].fetch_add(now.saturating_sub(last), Ordering::Relaxed);
    PUB_LAST[0].store(now, Ordering::Relaxed);
}

/// What stopped the simulation's thread, if a fault did (see `start`).
static DEAD: Mutex<Option<String>> = Mutex::new(None);

/// The fault that stopped the simulation, if one did: the game cannot go
/// on, must not save, and says so on the screen (watch.rs).
pub fn dead() -> Option<String> {
    DEAD.lock().clone()
}

/// Ask the thread to stop (it finishes its batch and ends).
pub fn stop(shared: &Shared) {
    shared.control.lock().quit = true;
}

fn run(shared: &Shared) {
    let mut target = shared.sim.lock().time();
    let mut last = Instant::now();
    let mut last_publish = Instant::now() - PUBLISH;
    let mut lock_told: Option<f64> = None;
    // For the speed and cost readings: (wall start, game start, busy seconds).
    let mut window = (Instant::now(), target, 0.0f64);
    let mut prof0 = shared.sim.lock().prof;
    let mut prof2_0 = shared.sim.lock().prof2;
    let mut settle0 = 0.0;
    let mut stats = Stats::default();
    let mut perf = ThreadPerf::default();
    let mut heights_seen = 0u64;
    // Far sectors' levels as last redrawn, and when (see below).
    let mut far_drawn: Vec<f32> = Vec::new();
    let mut far_drawn_at = Instant::now();
    let mut sizes_at = Instant::now();
    let mut fields_seen = u64::MAX;
    let mut rest_counted = Instant::now() - Duration::from_secs(5);
    // Leaves the screen's copy (see `Mirror`) doesn't have up to date yet:
    // all that aren't as generated to start with (after loading a save,
    // that is all of the dug ground).
    let mut pending: HashSet<(i64, i64)> = shared.sim.lock().world.stored_leaves().into_iter().collect();
    // The longest step this second, and the one shown.
    let mut step_max = (0.0f64, [0.0f64; 4]);
    // The flying cells last listed for the screen, and the moment (and
    // counts) they were listed at: listed again only once the world has
    // moved on, not at every publish (a big blast's dome is some 100,000
    // cells, 3 ms to list, and publishing comes every 15 ms while a step
    // comes every 100 at 1x; 28 Nov).
    let mut chunks_prev: Arc<Vec<dft_sim::bodies::AirCell>> = Arc::new(Vec::new());
    let mut runs_prev: Arc<Vec<dft_sim::pour::RunDraw>> = Arc::new(Vec::new());
    let mut chunks_key = (f64::NAN, 0usize, 0usize);
    let mut step_max_shown = (0.0f64, [0.0f64; 4]);
    let mut heat_taken = Instant::now();
    loop {
        let c = *shared.control.lock();
        if c.quit {
            return;
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f64();
        last = now;
        let speed = SPEEDS[c.speed.min(SPEEDS.len() - 1)];
        let locked = lock_to();
        let running = !c.paused || locked.is_some();
        let mut caught_up = true;
        let mut lock_reached: Option<f64> = None;
        {
            let tw = Instant::now();
            let mut s = shared.sim.lock();
            let held = Instant::now();
            perf.wait_s += (held - tw).as_secs_f64();
            // (Everything the game gives the simulation goes through
            // `apply`, so a recording has it: see dft_sim::replay.)
            use dft_sim::replay::Input;
            s.apply(Input::FreeDrones(c.free_drones));
            s.apply(Input::Attention(if c.full_detail { None } else { c.attention }));
            s.apply(Input::Focus(if c.full_detail { None } else { c.focus }));
            s.apply(Input::View(if c.full_detail { None } else { c.view }));
            // Only the specialists being worked on (economy.toml
            // `game_deploys`), in a loaded save too.
            if s.deploy_only.is_none() {
                let d = s.eco.units.game_deploys.clone();
                s.apply(Input::DeployOnly(d));
            }
            // (--units: these instead; with free drones, kept out for free
            // as the director would want them.)
            if let Some(list) = crate::UNITS.get() {
                s.apply(Input::DeployOnly(Some(list.clone())));
                if s.free_drones.is_some() && s.free_units.is_empty() {
                    let u = &s.eco.units;
                    let free = list
                        .iter()
                        .map(|&k| {
                            use dft_sim::production::Unit;
                            let n = match k {
                                Unit::Sapper => u.sapper.keep,
                                Unit::Tunneler => u.tunneler.keep,
                                Unit::HeatSink => u.heatsink.keep,
                                Unit::Forester => u.forester.keep,
                                _ => u.abductor.keep,
                            };
                            (k, n)
                        })
                        .collect();
                    s.apply(Input::FreeUnits(free));
                }
            }
            // No fabricator or bays yet: units are built the moment they're ordered.
            s.apply(Input::InstantBuild(true));
            // (Charges counting down worked out at most 30 ms a tick: the
            // shock field's looks at fresh ground cost far more than their
            // count says.)
            s.apply(Input::PrimeTime(Some(0.03)));
            // (Blasts' fronts at most 25 ms a tick between them: a 10 Mt
            // front is done in about a second at that, a 10 Gt one's would
            // put the game far behind real time.)
            s.apply(Input::FrontTime(Some(0.025)));
            let tuned = std::mem::take(&mut *shared.tune.lock());
            for (key, value) in tuned {
                s.apply(Input::Tune { key, value });
            }
            // (The control is let go before the screen's copy is taken: the
            // screen takes them the other way round.)
            let summon = shared.control.lock().summon.take();
            if let Some(u) = summon {
                let r = s.apply(Input::Summon(u)).unwrap_or_else(|| Err("no answer".into()));
                shared.out.lock().summoned = Some((u, r));
            }
            let sapper = shared.control.lock().sapper.take();
            if let Some((kt, over)) = sapper {
                let r = s.apply(Input::SendSapper { over, kt }).unwrap_or_else(|| Err("no answer".into()));
                shared.out.lock().summoned = Some((dft_sim::production::Unit::Sapper, r));
            }
            let weights = shared.control.lock().weights.take();
            if let Some((w, n)) = weights {
                s.apply(Input::ResearchWeights(w[..n.min(8)].to_vec()));
            }
            let auto = shared.control.lock().auto_research.take();
            if let Some(on) = auto {
                s.apply(Input::AutoResearch(on));
            }
            let tiers = std::mem::take(&mut shared.control.lock().tiers);
            for (hull, tier) in tiers.into_iter().flatten() {
                s.apply(Input::HullTier { hull, tier });
            }
            let rigs = std::mem::take(&mut shared.control.lock().rigs);
            for (kind, tier, over) in rigs.into_iter().flatten() {
                if let Some(Err(e)) = s.apply(Input::Rig { kind, tier, over }) {
                    eprintln!("rig {}: {e}", kind.name());
                }
            }
            let drop_acc = shared.control.lock().drop_acc.take();
            if let Some((tier, over)) = drop_acc {
                let r = s.apply(Input::DropAccumulator { over, tier }).unwrap_or_else(|| Err("no answer".into()));
                shared.out.lock().acc_dropped = Some(r);
            }
            let blast = {
                let mut c = shared.control.lock();
                // (Zoomed out past 2 m a pixel there is no attention box: the
                // middle of the view then. Until 30 Nov a big test charge
                // filmed from far out never went off.)
                let view = c.view.map(|(v, _)| v);
                c.blast.take().map(|b| (b, c.attention.flatten().or(view)))
            };
            // (DFT_NO_PRIME: not worked out ahead, to measure the difference.)
            let no_prime = dft_sim::flag!("DFT_NO_PRIME");
            let prime = {
                let mut c = shared.control.lock();
                let view = c.view.map(|(v, _)| v);
                c.prime.take().map(|b| (b, c.attention.flatten().or(view)))
            };
            if let Some(((b, mpp), att)) = prime {
                // (DFT_TEST_SHIFT=dx,dy: a test blast that far off the view's
                // middle (m), to film it with something else in frame.)
                let shift = dft_sim::flag_text!("DFT_TEST_SHIFT").and_then(|x| {
                    let v: Vec<f64> = x.split(',').filter_map(|p| p.trim().parse().ok()).collect();
                    (v.len() == 2).then(|| (v[0], v[1]))
                });
                let over = b.at.or(match att {
                    Some([x0, x1, y0, y1]) => Some((((x0 + x1) / 2) as f64, ((y0 + y1) / 2) as f64)),
                    _ => None,
                }).map(|o| if b.at.is_none() { let (dx, dy) = shift.unwrap_or((0.0, 0.0)); (o.0 + dx, o.1 + dy) } else { o });
                if let Some(over) = over {
                    // (A kinetic strike is called in: the simulation sets it
                    // off when it arrives, and tells the screen it is coming.)
                    if let Some(salvo) = b.salvo {
                        // (A salvo: all its charges called in at once.)
                        s.apply(Input::SalvoCall { over, charge: b.charge, kt: b.kt, depth_m: b.depth_m, imp: b.impact, salvo, lead_s: b.lead_s, mpp, prime: !no_prime });
                    } else if let Some(beam) = b.ion {
                        s.apply(Input::IonCall { over, beam, lead_s: b.lead_s });
                    } else if let Some(imp) = b.impact.filter(|_| b.charge == dft_sim::charge::Charge::Kinetic) {
                        s.apply(Input::KineticCall { over, imp, lead_s: b.lead_s, mpp, prime: !no_prime });
                    } else if !no_prime {
                        let depth = b.depth_m.unwrap_or_else(|| s.test_blast_depth(b.kt));
                        s.apply(Input::PrimeTestBlast { over, kt: b.kt, depth_m: depth, charge: b.charge, mpp });
                    }
                }
            }
            // (DFT_TEST_BURN=x,y,r,t: at game second t every burnable cell within r m of (x, y)
            // is set at 900 K, so it catches where it has air: a fire to film the smoke and its
            // flames by. A test switch, outside the recording: run it with DFT_NO_RECORD=1.)
            {
                static BURNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                static SPEC: std::sync::OnceLock<Option<Vec<f64>>> = std::sync::OnceLock::new();
                let spec = SPEC.get_or_init(|| std::env::var("DFT_TEST_BURN").ok().map(|t| t.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).collect::<Vec<f64>>()).filter(|v| v.len() == 4));
                if let Some(v) = spec {
                    if s.time() >= v[3] && !BURNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                        let (cx, cy, r) = (v[0], v[1], v[2]);
                        let n = r.ceil() as i64;
                        let mut lit = 0;
                        for dy in -n..=n {
                            for dx in -n..=n {
                                if ((dx * dx + dy * dy) as f64) > r * r {
                                    continue;
                                }
                                let c = (cx.floor() as i64 + dx, cy.floor() as i64 + dy);
                                let m = s.world.material(c.0, c.1);
                                if s.world.planet.mats.burns.get(m as usize).copied().flatten().is_some() {
                                    let sm = &mut *s;
                                    sm.sandbox.heat_cell(&sm.world, c, 900.0);
                                    lit += 1;
                                }
                            }
                        }
                        eprintln!("test burn: {lit} burnable cells set at 900 K round ({cx:.0}, {cy:.0})");
                    }
                }
            }
            let collapse = {
                let mut c = shared.control.lock();
                c.collapse.take().map(|k| (k, c.attention))
            };
            if let Some(((w, h, d, sand), Some(Some([x0, x1, y0, y1])))) = collapse {
                let a = ((y0 + y1) as f64 / 2.0).atan2((x0 + x1) as f64 / 2.0);
                let powder = if sand { s.world.planet.mats.id("regolith").ok() } else { None };
                s.apply(Input::TestCollapse { a, w, h, depth: d, powder });
            }
            if let Some((b, att)) = blast {
                let over = b.at.or(match att {
                    Some([x0, x1, y0, y1]) => Some((((x0 + x1) / 2) as f64, ((y0 + y1) / 2) as f64)),
                    _ => None,
                });
                if let Some(over) = over {
                    if let Some(imp) = b.impact.filter(|_| b.charge == dft_sim::charge::Charge::Kinetic) {
                        s.apply(Input::KineticStrike { over, imp });
                    } else {
                        let depth = b.depth_m.unwrap_or_else(|| s.test_blast_depth(b.kt));
                        s.apply(Input::TestBlastOf { over, kt: b.kt, depth_m: depth, charge: b.charge });
                    }
                }
            }
            // The molten rock's heat round the view, a few times a second,
            // close enough in to see it.
            if let Some((v, mpp)) = c.view {
                if mpp < 4.0 && heat_taken.elapsed().as_secs_f64() >= HEAT_EVERY_S {
                    heat_taken = Instant::now();
                    let h = heat_grid(&s, v);
                    shared.out.lock().heat = Some(h);
                }
            }
            for (at, size, scrap) in std::mem::take(&mut *shared.blasts.lock()) {
                s.apply(Input::BigBoom { at, size_m: size, scrap });
            }
            let t_now = s.time();
            if running {
                // Never let a backlog build up: if the machine can't keep up,
                // the game simply runs slower.
                // (Slowed in a big blast's first seconds, at 1x and 2x only:
                // the lever's `slow_motion`, set by the screen.)
                let speed = if speed <= 2.0 { speed * f64::from_bits(SLOW.load(std::sync::atomic::Ordering::Relaxed)).clamp(0.05, 1.0) } else { speed };
                target = if speed.is_finite() { (target + dt * speed).min(t_now + 0.25 * speed) } else { f64::INFINITY };
            } else {
                target = t_now;
            }
            if let Some(p) = c.pause_at {
                target = target.min(p);
            }
            // (Frame-locked: to the time asked and no further.)
            if let Some(t) = locked {
                target = t;
            }
            let start = Instant::now();
            perf.batches += 1;
            while s.time() < target && s.launched_at.is_none() && start.elapsed() < BATCH {
                let t0 = Instant::now();
                let p0 = s.prof;
                let slow0 = (s.prof2, s.prof3, s.prof4, s.prof5, s.unit_prof, s.sandbox.stats.prof, s.bodies.prof);
                s.step();
                debug_dump(&s);
                // (DFT_BUY=name,name and DFT_BUY_AT=<game s>: buy those
                // upgrades then, for filming refits. A dev switch: not in the
                // recording, so such a run won't replay.)
                {
                    static BOUGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                    if let (Some(list), Some(at)) = (dft_sim::flag_text!("DFT_BUY"), dft_sim::flag_text!("DFT_BUY_AT").and_then(|v| v.parse::<f64>().ok())) {
                        if s.time() >= at && !BOUGHT.swap(true, std::sync::atomic::Ordering::Relaxed) {
                            for name in list.split(',') {
                                let ok = s.test_buy(name.trim());
                                eprintln!("DFT_BUY: {} at {:.1} s: {}", name.trim(), s.time(), if ok { "bought" } else { "no such upgrade" });
                            }
                        }
                    }
                }
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                if ms > dft_sim::flag_text!("DFT_SLOW_MS").and_then(|v| v.parse::<f64>().ok()).unwrap_or(100.0) && dft_sim::flag!("DFT_SLOW") {
                    let d = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| format!("{:.0}", (x - y) * 1000.0)).collect::<Vec<_>>().join("/");
                    eprintln!("slow step {ms:.0} ms at t {:.1}: prof {} prof2 {} prof3 {} prof4 {} prof5 {} units {} sandbox {} bodies {}", s.time(), d(&s.prof, &p0), d(&s.prof2, &slow0.0), d(&s.prof3, &slow0.1), d(&s.prof4, &slow0.2), d(&s.prof5, &slow0.3), d(&s.unit_prof, &slow0.4), d(&s.sandbox.stats.prof, &slow0.5), d(&s.bodies.prof, &slow0.6));
                }
                if ms > step_max.0 {
                    step_max = (ms, [0, 1, 2, 3].map(|i| (s.prof[i] - p0[i]) * 1000.0));
                }
                perf.steps += 1;
            }
            caught_up = caught_up && (s.time() >= target || s.launched_at.is_some());
            window.2 += start.elapsed().as_secs_f64();
            if locked.is_none() && c.pause_at.is_some_and(|p| s.time() >= p) {
                let mut ctl = shared.control.lock();
                ctl.paused = true;
                ctl.pause_at = None;
            }
            // (Frame-locked and there, or unable to go on: published at
            // once, and the screen told.)
            if let Some(t) = locked {
                if (s.time() >= t || s.launched_at.is_some()) && lock_told != Some(t) {
                    lock_reached = Some(t);
                }
            }
            // Readings, once a second.
            let w = window.0.elapsed().as_secs_f64();
            if w >= 1.0 {
                let game = s.time() - window.1;
                stats.speed = game / w;
                if game > 0.0 {
                    stats.cost_ms = window.2 * 1000.0 / game;
                    let d: Vec<f64> = (0..4).map(|i| s.prof[i] - prof0[i]).collect();
                    let total: f64 = d.iter().sum::<f64>().max(1e-12);
                    stats.split = [d[0] / total, d[1] / total, d[2] / total, d[3] / total];
                }
                prof0 = s.prof;
                if dft_sim::flag!("DFT_PROF2") {
                    // (Profiling) the finer timings, ms a game second.
                    let d: Vec<String> = (0..12).map(|i| format!("{:.1}", (s.prof2[i] - prof2_0[i]) * 1000.0 / game.max(1e-9))).collect();
                    println!("prof2 t {:.1}: {} | settle {:.1} | sandbox awake {} {}", s.time(), d.join(" "), (s.settle_prof[0] - settle0) * 1000.0 / game.max(1e-9), s.sandbox.awake(), s.blasts_state());
                    prof2_0 = s.prof2;
                    settle0 = s.settle_prof[0];
                }
                if dft_sim::flag!("DFT_PUBPROF") {
                    let v: Vec<String> = PUB_NS.iter().map(|a| format!("{:.1}", a.swap(0, Ordering::Relaxed) as f64 / 1e6)).collect();
                    eprintln!("pubprof ms a second: gather {} | copy ground {} | compare {} | wait to write {} | write {} | to out {} | wait for out {} | fill out {}", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]);
                }
                window = (Instant::now(), s.time(), 0.0);
                step_max_shown = step_max;
                step_max = (0.0, [0.0; 4]);
            }
            if last_publish.elapsed() >= PUBLISH || lock_reached.is_some() {
                last_publish = Instant::now();
                let tp = Instant::now();
                let changes = s.take_leg_changes();
                use dft_sim::swarm::HubKind;
                // (Landing points with cutters, and the other hubs: flocks
                // gone long since are left out.)
                let mut hubs: Vec<(f64, f64, u8, u32)> = s.hubs.iter().zip(s.hub_loads()).map(|(h, &n)| (h.x, h.y, match h.kind { HubKind::Seed => 0, HubKind::Refiner => 1, HubKind::Shaft => 2 }, n)).filter(|h| h.2 != 0 || h.3 > 0).collect();
                // Far sectors (the swarm far from the camera, as a count):
                // one mark each, over its ground.
                for (a, lvl, n) in s.far_sectors() {
                    let r = lvl.min(s.world.planet.max_radius) + 20.0;
                    hubs.push((a.cos() * r, a.sin() * r, 3, n.min(u32::MAX as u64) as u32));
                }
                stats.time = s.time();
                stats.drones = s.drone_count();
                stats.slots = s.slot_count();
                // DFT_SLOTDBG: what the slots are doing, every 30 game s.
                if stats.slots > 0 && (s.time() / 30.0).floor() != ((s.time() - 1.0) / 30.0).floor() && dft_sim::flag!("DFT_SLOTDBG") {
                    let z = s.slot_summary();
                    eprintln!("slotdbg t {:.0}: slots {} idle {} cutting {} flying {} waiting {} in dry flocks {}; {} flocks; haulers {}; consumed {:.4}%", s.time(), z[0], z[1], z[2], z[3], z[4], z[5], z[6], s.hauler_views().len(), 100.0 * s.consumed_share());
                }
                // (Cutters in far sectors count with the packet.)
                stats.packet = s.packet + s.far_cutters();
                stats.consumed = s.consumed_share();
                stats.energy = s.energy;
                stats.grid = Some(s.grid.clone());
                stats.accs = s.accumulator_views();
                stats.arrival = s.arrival_view();
                stats.research = s.research_view();
                stats.research_steps = s.research_steps();
                stats.prize = s.prize_view();
                stats.exit = s.exit_view();
                // (The run's report for the master swarm's book (dft-sim src/master.rs), once the
                // swarm is gone: taken once.)
                if stats.exit.phase >= 4 && stats.report.is_none() {
                    stats.report = Some(std::sync::Arc::new(s.run_report()));
                }
                stats.furnace = (s.eco.furnace.enabled && s.eco.accumulator.enabled).then_some((s.furnace.draw as f32, s.furnace.el));
                stats.no_cargo = s.eco.arrival.enabled && s.eco.arrival.cargo_kg <= 0.0 && !s.eco.storage.enabled;
                stats.cargo_caps = if s.eco.storage.enabled { s.cargo_ships.iter().map(|c| c.cap_kg * s.rmult("cargo.hold")).collect() } else { Vec::new() };
                stats.storage_cap = s.storage_cap();
                stats.store = s.store_view();
                stats.acc_fuel_kg = s.acc_fuel_kg;
                stats.mass = s.mass;
                stats.awake = s.sandbox.awake();
                stats.loose = s.bodies.count();
                stats.deaths = s.deaths;
                stats.hubs = s.hubs.len();
                stats.launched_at = s.launched_at;
                stats.prof = s.prof;
                stats.counts = s.counts;
                stats.frontier = s.frontier_len();
                stats.dormant = s.sandbox.dormant();
                stats.tick = s.tick;
                stats.blasts = s.blasts_pending();
                let haulers = s.hauler_views();
                let units = s.unit_views();
                let rigs = s.rig_views();
                let tiers = s.hull_tiers();
                let steam: Vec<(f64, (f64, f64))> = s.ground_steam();
                stats.sapper_armed = units.iter().any(|u| u.kind == dft_sim::production::Unit::Sapper && u.state == 3);
                let animals = s.animal_views();
                stats.haulers = haulers.len();
                stats.haulers_away = haulers.iter().filter(|h| h.state != dft_sim::swarm::HaulerState::Working).count();
                stats.starved = s.starved;
                stats.waiting = s.waiting_count();
                stats.flocks = s.flock_count();
                stats.splits = s.splits;
                stats.merges = s.merges;
                stats.helpers = s.helpers_sent;
                stats.explosions = s.explosions;
                stats.mother_share = s.mother.half / std::f64::consts::PI;
                stats.burned_cells = s.sandbox.stats.burned;
                stats.melted = s.burned;
                stats.site_moves = s.site_moves;
                stats.erupted = s.sandbox.stats.erupted;
                stats.drops = s.bodies.drops();
                stats.haulers_built = s.haulers_built;
                stats.mother_resting = s.parked_count() as u64;
                // (The share of itself burnt off, not yet regrown.)
                stats.mother_burnt = { let m = &s.mother; if m.lost_kg > 0.0 { m.lost_kg / (m.grown_kg + m.lost_kg) } else { 0.0 } };
                stats.cutters_built = s.harvesters_built;
                stats.hauler_capacity_kg = s.eco.hauler.capacity_kg;
                stats.hauler_cargo_per_tier = s.eco.lever_mult("hauler", "cargo", 1);
                if rest_counted.elapsed() >= Duration::from_secs(1) {
                    rest_counted = Instant::now();
                    stats.resting = s.resting_count();
                    let els = &s.world.planet.mats.elements;
                    stats.stock = s.stock.kg.clone();
                    stats.transit_els = s.transit.kg.clone();
                    stats.refined = s.stock.refined.clone();
                    stats.refine_rate = s.eco.refiner.swarm_kg_per_s;
                    stats.matter = s.matter();
                    stats.body_kg = s.world.ledger.initial.iter().sum();
                    stats.stock_spent = s.stock_spent;
                    stats.collected = s.collected_mats.clone();
                    stats.recent_mix = s.recent_mix(12).into_iter().map(|(m, kg)| (s.world.planet.mats.get(m).colour, kg)).collect();
                    stats.fuel_els = s.fuel_bunker.iter().enumerate().filter(|(_, kg)| **kg > 1.0).map(|(i, _)| i as u16).collect();
                    let r = &s.eco.recipe;
                    let (per_c, per_h) = (r.counts(&r.harvester), r.counts(&r.hauler));
                    stats.parts = r
                        .part
                        .iter()
                        .enumerate()
                        .map(|(i, p)| PartRow {
                            name: p.name.clone(),
                            lore: p.lore.clone(),
                            kg: p.kg(),
                            have: s.parts.n.get(i).copied().unwrap_or(0),
                            made: s.parts.made.get(i).copied().unwrap_or(0),
                            per_cutter: per_c[i],
                            per_hauler: per_h[i],
                            from: s.stock.sources(els, p).into_iter().map(|(c, e)| (c, e.unwrap_or_else(|| "-".into()))).collect(),
                        })
                        .collect();
                    stats.built_for_room = s.cutters_built_for_room;
                    stats.production = s.production_lines();
                    stats.production.extend(s.fleet_lines());
                    stats.regrowth = s.life.as_ref().and_then(|l| l.showcase());
                    stats.room = s.last_room;
                }
                if stats.director.len() != s.director_log.len() || stats.director.last() != s.director_log.back() {
                    stats.director = s.director_log.iter().cloned().collect();
                }
                // (Drops too: a blast's crater flies as drops, and with no
                // rigid body in the air it was not drawn at all.)
                // (And the ground pouring: see dft_sim::pour.)
                let key = (s.time(), s.bodies.count(), s.bodies.drops());
                if key != chunks_key {
                    chunks_key = key;
                    let q = Instant::now();
                    let mut list = if s.bodies.count() > 0 || s.bodies.drops() > 0 { s.bodies.drawn() } else { Vec::new() };
                    if dft_sim::flag!("DFT_SLOW") && q.elapsed().as_secs_f64() > 0.01 {
                        eprintln!("slow drawn list {:.0} ms at t {:.1}: {} squares from {} bodies, {} drops", q.elapsed().as_secs_f64() * 1e3, s.time(), list.len(), s.bodies.count(), s.bodies.drops());
                    }
                    // (The big falling columns as one each, not cell by
                    // cell: a big collapse was 700,000 cells listed every
                    // tick, 30 ms of the simulation's, and on the screen
                    // every sixth frame 30 ms; 30 Nov.)
                    let block = s.sandbox.shown_now().map_or(1, |(_, b)| b);
                    list.extend(s.pour.drawn_but_at(s.eco.tick_s, true, block));
                    chunks_prev = Arc::new(list);
                    runs_prev = Arc::new(s.pour.drawn_runs());
                }
                let chunks = chunks_prev.clone();
                let runs = runs_prev.clone();
                let mother = (s.mother.centre, s.mother.half, s.mother.radius);
                let fields = if s.fields_version != fields_seen {
                    fields_seen = s.fields_version;
                    Some(s.fields.clone())
                } else {
                    None
                };
                let heights = if s.peaks_version != heights_seen {
                    heights_seen = s.peaks_version;
                    Some((s.peaks_version, Arc::new(s.ground_heights().iter().map(|&h| h as f32).collect::<Vec<f32>>())))
                } else {
                    None
                };
                let mut booms = s.take_booms();
                let mut plumes = std::mem::take(&mut s.plumes);
                let mut slides = std::mem::take(&mut s.slides);
                let mut gore = std::mem::take(&mut s.gore);
                let mut vents = std::mem::take(&mut s.vents);
                let mut lifts = std::mem::take(&mut s.lifts);
                let mut pushes = std::mem::take(&mut s.pushes);
                let mut surges = std::mem::take(&mut s.surges);
                let mut strikes = std::mem::take(&mut s.strikes);
                let (mut ion_shows, ion_now, mut ion_events) = s.take_ion();
                let mut happenings = s.take_happenings();
                pub_mark(0, tp);
                // The screen's copy of the ground: the leaves changed since,
                // then a few hundred of those waiting, nearest the view first.
                let mut fine: Vec<(i64, i64)> = Vec::new();
                let mirrored = {
                    const L: i64 = dft_sim::totals::LEAF;
                    let o = s.world.leaf_corner(0, 0);
                    let leaf = |x: i64, y: i64| ((x - o.0).div_euclid(L), (y - o.1).div_euclid(L));
                    let tr = s.world.track.as_ref().unwrap();
                    for &(bx, by) in &tr.blocks {
                        let (x0, y0) = (bx << 6, by << 6);
                        for (dx, dy) in [(0, 0), (63, 0), (0, 63), (63, 63)] {
                            pending.insert(leaf(x0 + dx, y0 + dy));
                        }
                    }
                    for r in &tr.rects {
                        let (a, b) = (leaf(r[0], r[2]), leaf(r[1] - 1, r[3] - 1));
                        for ly in a.1..=b.1 {
                            for lx in a.0..=b.0 {
                                pending.insert((lx, ly));
                            }
                        }
                    }
                    let mut chosen: Vec<(i64, i64)> = pending.iter().copied().collect();
                    if chosen.len() > MIRROR_PER_BATCH {
                        let centre = match c.attention {
                            Some(Some([x0, x1, y0, y1])) => leaf((x0 + x1) / 2, (y0 + y1) / 2),
                            _ => (0, 0),
                        };
                        let d = |k: &(i64, i64)| ((k.0 - centre.0).pow(2) + (k.1 - centre.1).pow(2), *k);
                        chosen.select_nth_unstable_by_key(MIRROR_PER_BATCH, d);
                        chosen.truncate(MIRROR_PER_BATCH);
                    }
                    let snaps: Vec<((i64, i64), Option<dft_sim::world::LeafSnap>)> = chosen.iter().map(|&(lx, ly)| ((lx, ly), s.world.leaf_snapshot(lx, ly))).collect();
                    let looks: Vec<Option<Arc<dft_sim::world::LeafLooks>>> = chosen.iter().map(|k| s.world.looks.get(k).map(|l| Arc::new(l.clone()))).collect();
                    let mut blocks = Vec::with_capacity(snaps.len() * 4);
                    pub_mark(1, tp);
                    // Which 8 x 8 squares changed, worked out against the
                    // screen's copy while the drawing may still read it (only
                    // this thread writes it); then the copy written, quickly.
                    // (Compared square by square, cell by cell, under the
                    // write lock, a big blast's few hundred leaves a publish
                    // held both threads; 28 Nov.)
                    {
                        let m = shared.mirror.read();
                        for ((k, snap), look) in snaps.iter().zip(&looks) {
                            let (x0, y0) = (o.0 + k.0 * L, o.1 + k.1 * L);
                            let all = |fine: &mut Vec<(i64, i64)>| {
                                for sy in 0..L / 8 {
                                    for sx in 0..L / 8 {
                                        fine.push(((x0 >> 3) + sx, (y0 >> 3) + sy));
                                    }
                                }
                            };
                            // Its looks changed: every square of it is drawn again.
                            let same = match (m.leaf_looks(*k), look) {
                                (None, None) => true,
                                (Some(a), Some(b)) => **a == **b,
                                _ => false,
                            };
                            if !same {
                                all(&mut fine);
                            }
                            // Which 8 x 8 squares of it changed (all of it,
                            // where it was as generated before or is now).
                            use dft_sim::world::LeafSnap;
                            match (m.leaf(*k), snap) {
                                (Some(LeafSnap::Uniform(p)), Some(LeafSnap::Uniform(q))) => {
                                    if p != q {
                                        all(&mut fine);
                                    }
                                }
                                (Some(LeafSnap::Dense(a)), Some(LeafSnap::Dense(b))) => {
                                    if a[..] != b[..] {
                                        for sy in 0..L / 8 {
                                            for sx in 0..L / 8 {
                                                let differs = (0..8).any(|j| {
                                                    let r = ((sy * 8 + j) * L + sx * 8) as usize;
                                                    a[r..r + 8] != b[r..r + 8]
                                                });
                                                if differs {
                                                    fine.push(((x0 >> 3) + sx, (y0 >> 3) + sy));
                                                }
                                            }
                                        }
                                    }
                                }
                                (Some(a), Some(b)) => {
                                    for sy in 0..L / 8 {
                                        for sx in 0..L / 8 {
                                            if (0..8).any(|j| (0..8).any(|i| a.at(sx * 8 + i, sy * 8 + j) != b.at(sx * 8 + i, sy * 8 + j))) {
                                                fine.push(((x0 >> 3) + sx, (y0 >> 3) + sy));
                                            }
                                        }
                                    }
                                }
                                (None, None) => {}
                                _ => all(&mut fine),
                            }
                        }
                    }
                    pub_mark(2, tp);
                    {
                        // (The next copy, made beside the one being read:
                        // its chunks shared but for those written here.)
                        let far_new = m_far_changed(&shared.mirror.read(), &s.world.far);
                        if !snaps.is_empty() || far_new {
                            let mut m: Mirror = (*shared.mirror.read()).clone();
                            pub_mark(3, tp);
                            if far_new {
                                let mut far = s.world.far.clone();
                                far.asleep = Vec::new();
                                m.far = Arc::new(far);
                            }
                            for ((k, snap), look) in snaps.into_iter().zip(looks) {
                                pending.remove(&k);
                                m.set(k, snap, look);
                                let (x0, y0) = (o.0 + k.0 * L, o.1 + k.1 * L);
                                for (dx, dy) in [(0, 0), (L - 1, 0), (0, L - 1), (L - 1, L - 1)] {
                                    blocks.push(((x0 + dx) >> 6, (y0 + dy) >> 6));
                                }
                            }
                            shared.mirror.swap(m);
                        }
                    }
                    blocks
                };
                let (slot_trips, slot_clouds, slot_moves) = (s.take_slot_trips(), s.take_slot_clouds(), s.take_slot_moves());
                let mother_hits = s.take_mother_strikes();
                let t_now = s.time();
                // (Worked out before the hand-off's lock, not under it: the
                // screen waits on that lock; the code review of 14 Dec 2026.)
                let stats_now = stats.clone();
                let mut far_rect: Option<[i64; 4]> = None;
                // Ground eaten far off (whole sectors, see dft_sim::world::
                // FarCut): every 2 s at most, one area to redraw, round the
                // sectors whose level came down, as far as the view goes.
                if far_drawn_at.elapsed() >= Duration::from_secs(2) && far_drawn != s.world.far.levels {
                    far_drawn_at = Instant::now();
                    let lv = &s.world.far.levels;
                    let n = lv.len();
                    let tau = std::f64::consts::TAU;
                    let (mut bx0, mut bx1, mut by0, mut by1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                    let vr = c.view.map(|(r, _)| (r[0] as f64, r[1] as f64, r[2] as f64, r[3] as f64));
                    for k in 0..n {
                        let was = far_drawn.get(k).copied().unwrap_or(f32::INFINITY);
                        if lv[k] == was {
                            continue;
                        }
                        let top = if was.is_finite() { was as f64 } else { s.world.planet.max_radius };
                        let (r0, r1) = (lv[k] as f64 - dft_sim::world::FAR_PIT_M, top + dft_sim::world::FAR_RAMP_M);
                        let (mut sx0, mut sx1, mut sy0, mut sy1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                        for a in [tau * (k as f64 - 0.5) / n as f64, tau * (k as f64 + 0.5) / n as f64, tau * (k as f64 + 1.5) / n as f64] {
                            for r in [r0, r1] {
                                let (x, y) = (a.cos() * r, a.sin() * r);
                                sx0 = sx0.min(x);
                                sx1 = sx1.max(x);
                                sy0 = sy0.min(y);
                                sy1 = sy1.max(y);
                            }
                        }
                        // (Only sectors the view shows.)
                        if let Some((vx0, vx1, vy0, vy1)) = vr {
                            if sx1 < vx0 || sx0 > vx1 || sy1 < vy0 || sy0 > vy1 {
                                continue;
                            }
                        }
                        bx0 = bx0.min(sx0);
                        bx1 = bx1.max(sx1);
                        by0 = by0.min(sy0);
                        by1 = by1.max(sy1);
                    }
                    far_drawn = lv.clone();
                    if let Some(([vx0, vx1, vy0, vy1], _)) = c.view {
                        let (x0, x1, y0, y1) = (bx0.max(vx0 as f64), bx1.min(vx1 as f64), by0.max(vy0 as f64), by1.min(vy1 as f64));
                        if x0 < x1 && y0 < y1 {
                            far_rect = Some([x0.floor() as i64, x1.ceil() as i64 + 1, y0.floor() as i64, y1.ceil() as i64 + 1]);
                        }
                    }
                }
                let track = s.world.track.as_mut().unwrap();
                pub_mark(4, tp);
                let mut out = shared.out.lock();
                pub_mark(5, tp);
                match changes {
                    LegChanges::Full(v) => {
                        out.leg_full = Some(v);
                        out.leg_changes.clear();
                    }
                    LegChanges::Some(mut v) => out.leg_changes.append(&mut v),
                }
                out.slot_trips.extend(slot_trips);
                out.slot_moves.extend(slot_moves);
                out.mother_strikes.extend(mother_hits);
                if let Some(c) = slot_clouds {
                    out.slot_clouds = Some(c);
                }
                out.hubs = hubs;
                out.haulers = haulers;
                out.units = units;
                out.rigs = rigs;
                out.tiers = tiers;
                out.steam = steam;
                out.animals = animals;
                out.mother = mother;
                if heights.is_some() {
                    out.heights = heights;
                }
                out.step_max = step_max_shown;
                if out.happenings.len() < 2000 {
                    out.happenings.append(&mut happenings);
                }
                if out.plumes.len() < 200 {
                    out.plumes.append(&mut plumes);
                }
                if out.slides.len() < 2000 {
                    out.slides.append(&mut slides);
                }
                if out.gore.len() < 200 {
                    out.gore.append(&mut gore);
                }
                if out.vents.len() < 200 {
                    out.vents.append(&mut vents);
                }
                if out.lifts.len() < 200 {
                    out.lifts.append(&mut lifts);
                }
                if out.pushes.len() < 200_000 {
                    out.pushes.append(&mut pushes);
                }
                if out.surges.len() < 200 {
                    out.surges.append(&mut surges);
                }
                if out.strikes.len() < 200 {
                    out.strikes.append(&mut strikes);
                }
                if out.ion_shows.len() < 64 {
                    out.ion_shows.append(&mut ion_shows);
                }
                if !ion_now.is_empty() {
                    out.ion_now = ion_now;
                }
                if out.ion_events.len() < 512 {
                    out.ion_events.append(&mut ion_events);
                }
                if out.booms.len() < 2000 {
                    out.booms.append(&mut booms);
                }
                out.chunks = chunks;
                out.runs = runs;
                if let Some(f) = fields {
                    out.fields = f;
                    out.fields_version = fields_seen;
                }
                out.stats = stats_now;
                out.at = Some(Instant::now());
                out.blocks.extend(track.blocks.drain());
                // (Tiles over leaves just copied are redrawn from the copy.)
                out.blocks.extend(mirrored);
                if out.live.len() < 64 {
                    out.live.push(LiveNews { t: t_now, fine: fine.clone(), moves: std::mem::take(&mut track.moves) });
                } else {
                    track.moves.clear();
                }
                out.fine.extend(fine);
                out.rects.append(&mut track.rects);
                // (DFT_SIZES=1: the simulation's stores' sizes every 30 s, on
                // stderr, for tracking down memory.)
                if dft_sim::flag!("DFT_SIZES") && sizes_at.elapsed() >= Duration::from_secs(30) {
                    sizes_at = Instant::now();
                    eprintln!("t {:.0}: {:?}; out legs {} changes {} hubs {} fields {} blocks {} rects {} fine {}", s.time(), s.sizes(), out.leg_full.as_ref().map_or(0, |v| v.len()), out.leg_changes.len(), out.hubs.len(), out.fields.iter().flatten().count(), out.blocks.len(), out.rects.len(), out.fine.len());
                }
                if let Some(r) = far_rect {
                    out.rects.push(r);
                }
                pub_mark(7, tp);
                let pt = tp.elapsed().as_secs_f64();
                perf.publishes += 1;
                perf.publish_s += pt;
                perf.publish_max_s = perf.publish_max_s.max(pt);
                // Hand the thread's own numbers over, to be summed by the log.
                let o = &mut out.perf;
                o.batches += perf.batches;
                o.steps += perf.steps;
                o.wait_s += perf.wait_s;
                o.hold_s += perf.hold_s + held.elapsed().as_secs_f64();
                o.publishes += perf.publishes;
                o.publish_s += perf.publish_s;
                o.publish_max_s = o.publish_max_s.max(perf.publish_max_s);
                o.sleep_s += perf.sleep_s;
                perf = ThreadPerf::default();
            } else {
                perf.hold_s += held.elapsed().as_secs_f64();
            }
            if let Some(t) = lock_reached {
                lock_told = Some(t);
                LOCK_DONE.store(t.to_bits(), Ordering::SeqCst);
            }
            // Hand the world straight to anyone waiting to read it.
            MutexGuard::unlock_fair(s);
            // Let everyone else waiting read before the next batch (at most
            // a few milliseconds).
            let w0 = Instant::now();
            while shared.readers.load(Ordering::SeqCst) > 0 && w0.elapsed() < Duration::from_millis(6) {
                std::thread::yield_now();
            }
        }
        if caught_up && locked.is_some() {
            // (Frame-locked: the screen asks for the next step within a
            // fraction of a millisecond.)
            std::thread::sleep(Duration::from_micros(100));
        } else if caught_up {
            let z = Instant::now();
            std::thread::sleep(Duration::from_millis(2));
            perf.sleep_s += z.elapsed().as_secs_f64();
        }
    }
}

/// (Debugging, DFT_DUMP=t,t,... and DFT_DUMP_RECT=x0,x1,y0,y1: a picture of
/// the simulation's cells there, a pixel a cell, at each of those game
/// times, flying pieces cyan: logs/dump-<t>.ppm.)
fn debug_dump(s: &dft_sim::swarm::Sim) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let Some(times) = dft_sim::flag_text!("DFT_DUMP") else { return };
    let times: Vec<f64> = times.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let i = NEXT.load(Ordering::Relaxed);
    if i >= times.len() || s.time() < times[i] {
        return;
    }
    NEXT.store(i + 1, Ordering::Relaxed);
    let r: Vec<i64> = std::env::var("DFT_DUMP_RECT").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if r.len() != 4 {
        return;
    }
    let (x0, x1, y0, y1) = (r[0], r[1], r[2], r[3]);
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut img = vec![0u8; w * h * 3];
    for j in 0..h {
        for i in 0..w {
            let c = (x0 + i as i64, y1 - 1 - j as i64);
            let m = s.world.material(c.0, c.1);
            if m == 0 {
                continue;
            }
            let o = (j * w + i) * 3;
            let mut col = s.world.planet.mats.get(m).colour;
            if !s.in_loose(c) {
                col = [col[0] / 3, col[1] / 3, col[2] / 3 + 80];
            }
            img[o..o + 3].copy_from_slice(&col);
        }
    }
    for a in s.bodies.drawn() {
        let (i, j) = (a.x.floor() as i64 - x0, y1 - 1 - a.y.floor() as i64);
        if i >= 0 && j >= 0 && (i as usize) < w && (j as usize) < h {
            let o = (j as usize * w + i as usize) * 3;
            img[o..o + 3].copy_from_slice(&[0, 255, 255]);
        }
    }
    let mut f = format!("P6 {w} {h} 255\n").into_bytes();
    f.extend_from_slice(&img);
    let _ = std::fs::write(format!("../logs/dump-{:.1}.ppm", times[i]), f);
    eprintln!("dump at {:.1}: bodies {} drops {}", s.time(), s.bodies.count(), s.bodies.drops());
}
