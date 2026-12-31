//! Economy numbers, loaded from data/economy.toml.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SeedSwarm {
    pub start_harvesters: u32,
    pub start_energy: f64,
    pub base_power: f64,
    pub free_build_every_s: f64,
    pub processing_energy_per_tonne: f64,
    pub hover_m: f64,
    pub hub_ring: u32,
    /// Seconds for the seed swarm to orbit the body once.
    pub orbit_period_s: f64,
    /// Metres of flight a drone will accept to take a cell one metre higher up,
    /// so the swarm peels the body from the outside in.
    pub peel: f64,
    /// Bodies whose circumference is at most this are surveyed whole from
    /// orbit at the start; bigger ones are opened up one landing zone at a time.
    #[serde(default = "full_survey")]
    pub full_survey_m: f64,
    /// Half-width (along the surface) of the ground opened at each landing point.
    #[serde(default = "zone")]
    pub zone_m: f64,
    /// The mother swarm: its length on arrival (metres), the mass it takes
    /// to grow a metre longer, and the share of delivered mass put into it.
    #[serde(default = "mother_start")]
    pub mother_start_m: f64,
    #[serde(default = "mother_kg_per_m")]
    pub mother_kg_per_m: f64,
    #[serde(default = "mother_share")]
    pub mother_growth_share: f64,
    /// The mother swarm arrives over the highest ground on the body (the
    /// most to eat, the shortest climb); false: over the top of the map.
    #[serde(default = "yes")]
    pub highest_start: bool,
    /// Cutters fly their own loads up to the mother swarm, with no hauler (the small start:
    /// Benjamin, 28 Dec, "only cutters returning material back to the swarm"). Slot cutters only.
    #[serde(default)]
    pub cutters_home: bool,
    /// Whether haulers are built at all (off on the small start, till the hauler unlock).
    #[serde(default = "yes")]
    pub haulers: bool,
    /// The longest the mother swarm grows along its arc (m; 0: no cap). Benjamin, 29 Dec: the
    /// first swarms "sit over the entry point and not grow much in width. we'll star surrounding
    /// a body when haulers come into play."
    #[serde(default)]
    pub mother_max_m: f64,
    /// The mother swarm stays where it arrived, never lowered as the top is eaten (Benjamin,
    /// 29 Dec: "make the swarm sit stationary where it arrives").
    #[serde(default)]
    pub mother_holds: bool,
    /// What the swarm can carry home in its own body when it leaves (kg; 0: no limit). Cargo ships
    /// add their holds (Benjamin, 29 Dec: the storage ship comes "so we can take more home").
    #[serde(default)]
    pub carry_kg: f64,
}

fn yes() -> bool {
    true
}

fn mother_start() -> f64 {
    400.0
}

fn mother_kg_per_m() -> f64 {
    20_000.0
}

fn mother_share() -> f64 {
    0.25
}

fn full_survey() -> f64 {
    25_000.0
}

fn zone() -> f64 {
    500.0
}

fn loose_s() -> f64 {
    1.0
}

/// The cutters' levers: one multiplier for each thing about a cutter that an
/// upgrade can change (Benjamin, 14 Dec 2026: "a set of levers is available
/// for cutters as they will be upgraded consistently as we perform each
/// run. things like speed, health, cutting speed, cargo capacity, etc.").
/// All 1 is the cutter as `[harvester]` has it. Set them for a run in
/// economy.toml's `[cutter_levers]` (or on the `Economy` before the
/// simulation is made); each also has a live number in data/tune.toml
/// (`cutter_speed`, `cutter_cut_speed`, ...: sliders under F1 > tuning,
/// kept in recordings) that multiplies it while the game runs. They act on
/// both kinds of cutter, flown and statistical, and on the far field's
/// counts, because the simulation applies them to its own copy of
/// `[harvester]` (`Sim::apply_cutter_levers`). The bought upgrades
/// (`[[upgrade]]`: dig speed, flight speed, drone lifespan, cargo pods) and
/// perks multiply on top as before.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct CutterLevers {
    /// How fast it flies (`speed`).
    pub speed: f64,
    /// How fast it cuts rock (divides `dig_s`) and picks up loose rock
    /// (divides `loose_s`).
    pub cut_speed: f64,
    /// How much it carries: a trip's load and its hold (`cargo_kg`, `hold_kg`).
    pub cargo: f64,
    /// How much it takes: the heat it can soak up (`heat_capacity_kg`) and
    /// how slowly heat wears it (divides `heat_wear`), and its chance of
    /// living through falling rock beside it (1 - 1/health).
    pub health: f64,
    /// How long it works before it is spent (`life_s`).
    pub lifespan: f64,
    /// How far it looks for work, from its hauler and from the cell it
    /// just cut (`search_m`, `chain_m`).
    pub reach: f64,
    /// How little energy it burns (divides `upkeep`; its tank, `tank_e`,
    /// as much bigger).
    pub thrift: f64,
    /// What it costs to build (`energy_cost`, `mass_cost`): under 1 cheaper.
    pub cost: f64,
}

impl Default for CutterLevers {
    fn default() -> Self {
        CutterLevers { speed: 1.0, cut_speed: 1.0, cargo: 1.0, health: 1.0, lifespan: 1.0, reach: 1.0, thrift: 1.0, cost: 1.0 }
    }
}

impl CutterLevers {
    /// The levers' names, as data/tune.toml has their live numbers
    /// (`cutter_<name>`), with each one's value here.
    pub fn named(&self) -> [(&'static str, f64); 8] {
        [("cutter_speed", self.speed), ("cutter_cut_speed", self.cut_speed), ("cutter_cargo", self.cargo), ("cutter_health", self.health), ("cutter_lifespan", self.lifespan), ("cutter_reach", self.reach), ("cutter_thrift", self.thrift), ("cutter_cost", self.cost)]
    }

    /// These times the live numbers (`get`: a tuning lookup), each kept
    /// between a twentieth and a hundred.
    pub fn live(&self, get: impl Fn(&str, f64) -> f64) -> CutterLevers {
        let n = self.named();
        let v = |i: usize| (n[i].1 * get(n[i].0, 1.0)).clamp(0.05, 100.0);
        CutterLevers { speed: v(0), cut_speed: v(1), cargo: v(2), health: v(3), lifespan: v(4), reach: v(5), thrift: v(6), cost: v(7) }
    }

    /// The cutter as loaded (`base`) with these levers, into `out`.
    pub fn apply(&self, base: &Harvester, out: &mut Harvester) {
        *out = base.clone();
        out.speed = base.speed * self.speed;
        out.dig_s = base.dig_s / self.cut_speed;
        out.loose_s = base.loose_s / self.cut_speed;
        out.cargo_kg = base.cargo_kg * self.cargo;
        out.hold_kg = base.hold_kg * self.cargo;
        out.heat_capacity_kg = base.heat_capacity_kg * self.health;
        out.heat_wear = base.heat_wear / self.health;
        out.life_s = base.life_s * self.lifespan;
        out.search_m = base.search_m * self.reach;
        out.chain_m = base.chain_m * self.reach;
        out.upkeep = base.upkeep / self.thrift;
        out.tank_e = base.tank_e * self.thrift;
        out.energy_cost = base.energy_cost * self.cost;
        out.mass_cost = base.mass_cost * self.cost;
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Harvester {
    pub mass_cost: f64,
    pub energy_cost: f64,
    pub energy_cost_growth: f64,
    /// kg carried home per trip; a cell takes several trips.
    pub cargo_kg: f64,
    pub upkeep: f64,
    pub speed: f64,
    /// Seconds to cut one load of hardness-3 rock.
    pub dig_s: f64,
    /// Each point of hardness above (or below) 3 multiplies the dig time by this.
    pub hardness_step: f64,
    pub life_s: f64,
    pub search_m: f64,
    /// kg a cutter's hold takes before it turns back to its hauler (denser
    /// rock fills it in fewer cells).
    #[serde(default = "hold")]
    pub hold_kg: f64,
    /// Seconds a cutter takes to pick up a cell of loose debris (blast
    /// rubble, fallen rock, dead plant matter), whatever it is.
    #[serde(default = "loose_s")]
    pub loose_s: f64,
    /// Energy a cutter carries for itself (E). It burns part of its cargo to
    /// keep this topped up, and is lost if it runs dry.
    #[serde(default = "tank")]
    pub tank_e: f64,
    /// How far a cutter looks from the cell it just cut for its next one
    /// before it turns back with a part-full hold (metres).
    #[serde(default = "chain")]
    pub chain_m: f64,
    /// Heat: what a cutter can soak up (kg of rock it is worth, warming
    /// alike), how fast its heat sink sheds heat (kg-worth per second, per
    /// kelvin of difference; faster pressed against hot or cold ground),
    /// where heat starts to wear it, and where it melts (kelvin).
    #[serde(default = "heat_capacity")]
    pub heat_capacity_kg: f64,
    #[serde(default = "heat_sink")]
    pub heat_sink: f64,
    #[serde(default = "contact_sink")]
    pub contact_sink: f64,
    #[serde(default = "damage_k")]
    pub damage_k: f64,
    #[serde(default = "melt_k")]
    pub melt_k: f64,
    /// Seconds of life lost per second, per 100 K over damage_k.
    #[serde(default = "heat_wear")]
    pub heat_wear: f64,
    /// Most of a molten cell (hotter than damage_k) taken in one sip (kg).
    #[serde(default = "sip")]
    pub sip_kg: f64,
    /// Cold: below cold_ref_k a cutter cuts faster and wears quicker, by up
    /// to cold_gain more at absolute zero.
    #[serde(default = "cold_ref")]
    pub cold_ref_k: f64,
    #[serde(default = "cold_gain")]
    pub cold_gain: f64,
}

fn heat_capacity() -> f64 {
    500.0
}

fn heat_sink() -> f64 {
    25.0
}

fn contact_sink() -> f64 {
    20.0
}

fn damage_k() -> f64 {
    500.0
}

fn melt_k() -> f64 {
    1300.0
}

fn heat_wear() -> f64 {
    1.0
}

fn sip() -> f64 {
    300.0
}

fn cold_ref() -> f64 {
    250.0
}

fn cold_gain() -> f64 {
    0.6
}

fn hold() -> f64 {
    10_000.0
}

fn tank() -> f64 {
    10.0
}

fn chain() -> f64 {
    24.0
}

/// Haulers: big drones that hover over a working flock, fill up with what
/// the cutters bring them, and carry it up to the mother swarm.
#[derive(Debug, Clone, Deserialize)]
pub struct HaulerSpec {
    /// kg it takes before it lifts off.
    pub capacity_kg: f64,
    /// Energy each hauler draws while it lives (E/s): its drives and clamps (0 but in the
    /// tutorials, where it makes a lean fleet worth researching).
    #[serde(default)]
    pub upkeep: f64,
    /// It lifts off part-full after this long at its flock (seconds).
    pub max_stay_s: f64,
    /// ...or at once when the stockpile holds less than this to build from (kg) and the
    /// hauler holds at least this much (0: never). A small swarm's few cutters left its first
    /// hauler waiting out `max_stay_s` while nothing could be built (the ladder, 31 Dec: ten
    /// minutes of every run after HAULERS).
    #[serde(default)]
    pub hungry_kg: f64,
    pub speed: f64,
    /// Seconds to unload a full tier-0 hold at the mother swarm (a bigger
    /// load takes longer; the handling lever shortens it).
    pub unload_s: f64,
    /// A full tier-0 hold is taken in no faster than this (seconds):
    /// loading is a rate, so a bigger hold takes longer to fill unless the
    /// handling lever keeps up (Benjamin, 15 Dec).
    #[serde(default = "load_s")]
    pub load_s: f64,
    /// Seconds of service before it breaks down.
    pub life_s: f64,
    pub mass_cost: f64,
    pub energy_cost: f64,
    /// No more cutters are sent to a flock while this many of its cutters
    /// wait with nowhere to unload.
    pub wait_trigger: u32,
    /// The mother swarm's height above the highest ground on the body (metres).
    pub mother_alt_m: f64,
    /// Long trips: a hauler speeds up the further it has to go, so no trip
    /// takes much more than this many times a trip over a flat body (up
    /// from its drop-off point to the mother swarm overhead).
    #[serde(default = "trip_cap")]
    pub trip_cap: f64,
    /// The share of a trip (at tier 0, half full) drawn speeding up and
    /// slowing down. Only drawn: a trip takes distance / top speed
    /// (Benjamin, 15 Dec: "Speed is a max velocity and acceleration is just a
    /// visual cue"); the share grows with the hauler's mass, so a bigger,
    /// fuller hauler is drawn more unwieldy.
    #[serde(default = "accel_share")]
    pub accel_share: f64,
}

fn trip_cap() -> f64 {
    1.5
}

fn accel_share() -> f64 {
    0.3
}

fn load_s() -> f64 {
    60.0
}

impl Default for HaulerSpec {
    fn default() -> Self {
        HaulerSpec { capacity_kg: 5_000_000.0, upkeep: 0.0, max_stay_s: 600.0, hungry_kg: 0.0, speed: 40.0, unload_s: 30.0, load_s: 60.0, life_s: 3600.0, mass_cost: 2000.0, energy_cost: 1000.0, wait_trigger: 6, mother_alt_m: 400.0, trip_cap: 1.5, accel_share: 0.3 }
    }
}

/// The fleet commander (air traffic control for haulers; see
/// units/fleet.rs): where each flock's drop-off points hang, and when
/// haulers are called, sent, built and recycled.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct FleetSpec {
    /// Drop-off points hang this high over the ground below them (m), in
    /// clear air over the flock's ground traffic...
    pub dock_hover_m: f64,
    /// ...at least this far apart, middle to middle (m: a hauler's length
    /// clear between two)...
    pub dock_gap_m: f64,
    /// ...stacked higher where there's no room, up to this high (m)...
    pub dock_stack_max_m: f64,
    /// ...and a flock's several points this far apart along its face (m).
    pub dock_spread_m: f64,
    /// A flock gets another drop-off point while one hauler would fill
    /// faster than this (seconds)...
    pub fill_min_s: f64,
    /// ...up to this many.
    pub max_docks: usize,
    /// A relief is called this many seconds before the hauler at a point
    /// would be full by the time it gets there.
    pub call_margin_s: f64,
    /// A hauler idle at the mother swarm this long is recycled (seconds).
    pub idle_recycle_s: f64,
    /// Waiting cutters gather this far around their drop-off point (m).
    pub wait_cloud_m: f64,
    /// A hauler takes loads at least this long before it lifts, however
    /// fast it fills (seconds)...
    pub load_min_s: f64,
    /// ...and follows its drop-off point at this speed when it moves (m/s).
    pub drift_m_s: f64,
    /// The most haulers alive at once (0: no limit). The director's order, for the economy sweeps
    /// (src/bin/tutsweep.rs, 23 Dec).
    pub max_haulers: usize,
    /// Cutters are built for this share of the room the flocks have (1: all of it).
    pub room_share: f64,
    /// The most cutters alive at once (0: no limit).
    pub max_cutters: u64,
}

impl Default for FleetSpec {
    fn default() -> Self {
        FleetSpec { dock_hover_m: 60.0, dock_gap_m: 24.0, dock_stack_max_m: 300.0, dock_spread_m: 60.0, fill_min_s: 180.0, max_docks: 4, call_margin_s: 20.0, idle_recycle_s: 600.0, wait_cloud_m: 30.0, load_min_s: 5.0, drift_m_s: 6.0, max_haulers: 0, room_share: 1.0, max_cutters: 0 }
    }
}

/// How flocks decide among themselves (see Sim::flock_work).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct FlockSpec {
    /// How long a flock remembers what it did (seconds).
    pub memory_s: f64,
    /// Share of the way its hauler drifts toward the work each 5 s.
    pub follow: f64,
    /// How far out from the face the hauler hovers (metres).
    pub hover_m: f64,
    /// A flock this big splits; the new one goes this far along the surface.
    pub split_cutters: u32,
    pub split_m: f64,
    /// Flocks this close merge; flocks talk to others this close.
    pub merge_m: f64,
    pub comm_m: f64,
    /// Searches coming up empty (decaying count) for a flock to give up and merge.
    pub dry_merge: f64,
    /// Hard going: this many times slower per tonne than a neighbour.
    pub hard_factor: f64,
    /// Share of a neighbour's cutters sent to help.
    pub help_share: f64,
    /// A flock waits this long after a split, merge or help before the next.
    pub calm_s: f64,
}

impl Default for FlockSpec {
    fn default() -> Self {
        FlockSpec { memory_s: 60.0, follow: 0.3, hover_m: 8.0, split_cutters: 300, split_m: 200.0, merge_m: 40.0, comm_m: 500.0, dry_merge: 3.0, hard_factor: 2.0, help_share: 0.2, calm_s: 60.0 }
    }
}

impl Harvester {
    /// Seconds to cut one load of rock of this hardness (liquids count as 1).
    pub fn dig_s_for<H: Into<f64>>(&self, hardness: H) -> f64 {
        let h: f64 = hardness.into();
        self.dig_s * crate::noise::powi(self.hardness_step, (h.max(1.0) - 3.0).round() as i32)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scout {
    pub unlock_cost: f64,
    pub mass_cost: f64,
    pub energy_cost: f64,
    pub upkeep: f64,
    pub per_harvesters: f64,
    pub search_bonus_m: f64,
}

/// Tunnelers: big, wide boring machines that sink shafts straight down, opening
/// the way for Harvesters. Their drill is strong but hungry, and most of what
/// it cuts is crushed to fines, so they cost far more than they earn.
#[derive(Debug, Clone, Deserialize)]
pub struct Tunneler {
    pub unlock_cost: f64,
    pub mass_cost: f64,
    pub energy_cost: f64,
    /// E per second while boring.
    pub upkeep: f64,
    /// The swarm keeps about one Tunneler per this many Harvesters...
    pub per_harvesters: f64,
    /// ...and never more than this many.
    pub max_count: u32,
    /// Width of the shaft, in metres.
    pub bore_m: f64,
    /// Cuts rock this many times faster than a Harvester.
    pub drill_power: f64,
    /// E burned per tonne cut (processing only gives back seed_swarm.processing_energy_per_tonne).
    pub energy_per_tonne: f64,
    /// Share of the cut rock recovered as Mass; the rest is crushed to waste.
    pub spoil_recovery: f64,
    /// Rock this close to the shaft wall is cracked by the boring...
    pub fracture_m: f64,
    /// ...and Harvesters cut it in this share of the usual time.
    pub fracture_dig: f64,
    /// Longest shaft, in metres.
    pub max_length_m: f64,
    /// Never bores deeper than this share of the body's radius.
    pub min_radius: f64,
    /// Furthest the shaft may lean from straight down, in degrees.
    pub max_deviation_deg: f64,
    /// How fast it can turn, in degrees per metre bored: unwieldy.
    pub turn_deg_per_m: f64,
    /// How far ahead it looks when choosing where to aim, in metres.
    pub aim_depth_m: f64,
    /// A staging point for Harvesters every this many metres down a shaft.
    pub hub_every_m: f64,
    /// Seconds to pull out and move to a new spot after a shaft is done.
    pub relocate_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Refiner {
    pub unlock_cost: f64,
    pub mass_cost: f64,
    pub energy_cost: f64,
    pub upkeep: f64,
    pub energy_bonus: f64,
    pub min_haul_m: f64,
    pub spacing_m: f64,
    /// Kilograms of raw stockpile the mother swarm refines into pure
    /// elements each second (until refiner ships take over).
    #[serde(default = "swarm_refine")]
    pub swarm_kg_per_s: f64,
    /// How much faster refining gets each hour (1: twice as fast after an
    /// hour, three times after two).
    #[serde(default)]
    pub refine_growth_per_h: f64,
}

fn swarm_refine() -> f64 {
    50000.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct Launch {
    pub threshold: f64,
    pub seed_mass_k: f64,
    /// Launch once the body's core is harvested, and not before (the tutorials; src/cores.rs).
    #[serde(default)]
    pub at_core: bool,
}

/// The exit (src/units/exit.rs): the swarm calls its cutters and haulers home, breaks down its
/// ships and leaves orbit, once the core is harvested (with `launch.at_core`).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ExitSpec {
    /// The longest the recall may take (s), how long breaking down the ships takes (s), and the
    /// departure (s): the swarm drawn in to an arc `arc` radians either side, then climbing `out_m`.
    pub recall_s: f64,
    pub scrap_s: f64,
    pub depart_s: f64,
    pub arc: f64,
    pub out_m: f64,
    /// Seconds each ship takes to be taken apart on screen (game-flow critic, 23 Dec: a code
    /// constant before, so no upgrade could shorten it).
    pub scrap_each_s: f64,
}

impl Default for ExitSpec {
    fn default() -> Self {
        ExitSpec { recall_s: 90.0, scrap_s: 20.0, depart_s: 30.0, arc: 0.12, out_m: 1500.0, scrap_each_s: 6.0 }
    }
}

/// The furnace ship (Benjamin, 22 Dec: "I don't think the asteroid is large enough for an
/// accumulator ... Build a furnace module that will sit on top of a small fuel storage ship
/// that can burn the fuel it has to create enough power to feed the swarm"): it burns the fuel
/// bunker (the ship's hold) as the Accumulator does, with no Accumulator. src/units/furnace.rs.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct FurnaceSpec {
    pub enabled: bool,
    /// Fuel and its oxygen burnt a second at full draw (kg/s).
    pub burn_kg_per_s: f64,
    /// Which of the Accumulator's devices it is (0: the furnace).
    pub tier: u8,
}

/// Cargo ships as the swarm's storage (src/units/cargo.rs): what the swarm holds can't
/// pass what its cargo ships hold; full, haulers wait to unload. A new ship is built when
/// they near full, from what they hold. Off: no limit (every body but the tutorials, today).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct StorageSpec {
    pub enabled: bool,
    /// What one ship holds (kg) and what a new one's hull costs (kg, and E to build it).
    pub ship_kg: f64,
    pub hull_kg: f64,
    pub hull_e: f64,
    /// Ships at the start (the arrival's first among them).
    pub start_ships: u32,
    /// A new ship is begun when the holds are this full (a share).
    pub build_at: f64,
    /// The most ships.
    pub max_ships: u32,
}

/// The run tree (Benjamin, 15 Dec, docs/design/upgrade-flow.md): branches researched all at
/// once, each a line of upgrades paid in mass and energy, the player's only choice the weight
/// each branch gets. src/units/research.rs.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct ResearchSpec {
    /// The most research draws a second, in mass (kg/s) and energy (E/s), shared out by weight.
    pub kg_per_s: f64,
    pub e_per_s: f64,
    /// Or, when more, these shares of what the swarm mines (kg/s, the last ten seconds) and of
    /// the energy it makes (E/s, the last second): research that grows with the swarm. At a
    /// flat 12 E/s the ladder's swarms researched 1 to 4 levels a run all the way up (30 Dec).
    pub kg_share: f64,
    pub e_share: f64,
    /// It leaves this share of the reserve's size untouched (cutters and haulers first).
    pub keep_e: f64,
    pub branch: Vec<ResearchBranch>,
    /// The player's weights over time: each step from `at_min` on.
    pub plan: Vec<ResearchStep>,
    /// How many research paths (branches, in order) the swarm can take (0: all): the meta
    /// tree raises it.
    pub paths: usize,
    /// The steps research is shared out in (10: tenths; Benjamin, 22 Dec: "for now, it's in 10
    /// percent chunks. we can later upgrade later to finer control"). 0 means 10.
    pub steps: u32,
}

/// A branch: a kind of drone or research (Cutters, Haulers, ...), its sub-branches each a line
/// of levels. Benjamin, 22 Dec: "under the cutter, we'd have sub branches for cutting power,
/// matter compression, etc. Each of these nodes would have it's associate levels underneath."
#[derive(Debug, Clone, Deserialize)]
pub struct ResearchBranch {
    pub name: String,
    pub line: Vec<ResearchLine>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResearchLine {
    pub name: String,
    /// Hidden until another line of its branch has this many levels: "Cutting power:2".
    #[serde(default)]
    pub after: Option<String>,
    pub level: Vec<ResearchNode>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResearchNode {
    pub name: String,
    pub kg: f64,
    pub e: f64,
    /// What it does, in words, for the panel.
    #[serde(default)]
    pub does: String,
    /// Factors on named numbers ("cutter.cut_speed" = 1.25), and upgrades it gives a level of
    /// ("hauler hold": its lever's tier, fitted by refit).
    #[serde(default)]
    pub mult: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub upgrade: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResearchStep {
    pub at_min: f64,
    pub weights: std::collections::BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Upgrade {
    pub name: String,
    pub base_cost: f64,
    pub cost_growth: f64,
    /// Each level multiplies the ability by this.
    pub effect: f64,
    /// A machine lever it raises a tier a level ("hauler.cargo": unit and
    /// key in data/levers.toml); its units take the tier when couriers
    /// refit them (`[refit]`).
    #[serde(default)]
    pub lever: Option<String>,
    /// The most levels it has (none: no most).
    #[serde(default)]
    pub max_level: Option<u32>,
    /// Not for sale until this upgrade has a level (the game-flow critic, 20 Dec: the
    /// density multiplier was bought first and did nothing before a denser cell).
    #[serde(default)]
    pub after: Option<String>,
}

/// A machine lever (data/levers.toml): what an upgrade can change about a
/// unit, a tier at a time.
#[derive(Debug, Clone, Deserialize)]
pub struct Lever {
    pub unit: String,
    pub key: String,
    /// Each tier multiplies its number by this.
    pub per_tier: f64,
    pub max_tier: u8,
}

#[derive(Debug, Clone, Deserialize)]
struct LeverFile {
    #[serde(default)]
    lever: Vec<Lever>,
}

/// Refits in place (Benjamin, 15 Dec 2026: "have couriers descend, envelop a
/// unit, and upgrade it in situ. Queue these upgrades to happen over time and
/// within sim budget"): how many at once, how long, what they cost.
#[derive(Debug, Clone, Deserialize)]
pub struct RefitSpec {
    /// Refits under way at once: at least `at_once_min`, and one for every
    /// `per_fleet` units, so a tier reaches a big fleet in good time (the
    /// performance critic, 15 Dec).
    pub at_once_min: u32,
    pub per_fleet: u32,
    /// The couriers' speed down from the mother swarm (m/s), and how long
    /// their work takes once there (s).
    pub descend_mps: f64,
    pub work_s: f64,
    /// What a refit costs: this share of the unit's own mass and energy
    /// cost for every tier it gains (the parts are made, carried down and
    /// fitted; the accuracy critic: no matter from nowhere).
    pub part_share: f64,
    /// Units with less service left than this aren't refitted.
    pub min_life_s: f64,
}

impl Default for RefitSpec {
    fn default() -> Self {
        RefitSpec { at_once_min: 4, per_fleet: 20, descend_mps: 28.0, work_s: 20.0, part_share: 0.25, min_life_s: 300.0 }
    }
}

/// The arrival on a body (src/units/arrival.rs; Benjamin, 21 Dec: "An arrival, as we'll call it,
/// goes in this order"): the Accumulator lands first, prefilled with fuel, and starts making
/// power; the swarm streams in; it builds its first cargo ship and loads it with the seed
/// material it brought; it builds its first energy storage ship (empty: the swarm holds
/// `cache_e` itself, full) while it builds its first hauler and sends its first flock of cutters
/// down. Off unless switched on: the game switches it on (an economy change, recorded with each
/// game for replays), the simulation's tests keep the old instant start.
#[derive(Debug, Clone, Deserialize)]
pub struct ArrivalSpec {
    #[serde(default)]
    pub enabled: bool,
    /// The seed material the swarm brings from the master swarm (kg), as the refined elements
    /// in `production.start_refined`'s proportions ("just assume 100kt of material necessary to
    /// build cutters, haulers, and cargo ships").
    #[serde(default = "arrival_seed_kg")]
    pub seed_kg: f64,
    /// The energy the swarm holds itself, arriving full (E): energy storage ships add to it.
    #[serde(default = "arrival_cache_e")]
    pub cache_e: f64,
    /// How long the swarm takes to stream in, its first cargo ship to be built and then loaded,
    /// and its first energy storage ship to be built (s).
    #[serde(default = "arrival_swarm_in_s")]
    pub swarm_in_s: f64,
    #[serde(default = "arrival_cargo_build_s")]
    pub cargo_build_s: f64,
    #[serde(default = "arrival_cargo_load_s")]
    pub cargo_load_s: f64,
    #[serde(default = "arrival_eship_build_s")]
    pub eship_build_s: f64,
    /// What the first cargo ship's hull costs (kg of the seed material).
    #[serde(default = "arrival_cargo_kg")]
    pub cargo_kg: f64,
}

fn arrival_seed_kg() -> f64 {
    100_000_000.0
}
fn arrival_cache_e() -> f64 {
    50_000.0
}
fn arrival_swarm_in_s() -> f64 {
    20.0
}
fn arrival_cargo_build_s() -> f64 {
    20.0
}
fn arrival_cargo_load_s() -> f64 {
    25.0
}
fn arrival_eship_build_s() -> f64 {
    // (The game's own build of a new ship lasts this long: game/src/eships.rs BIRTH_S.)
    40.0
}
fn arrival_cargo_kg() -> f64 {
    1_000_000.0
}

impl Default for ArrivalSpec {
    fn default() -> Self {
        ArrivalSpec { enabled: false, seed_kg: arrival_seed_kg(), cache_e: arrival_cache_e(), swarm_in_s: arrival_swarm_in_s(), cargo_build_s: arrival_cargo_build_s(), cargo_load_s: arrival_cargo_load_s(), eship_build_s: arrival_eship_build_s(), cargo_kg: arrival_cargo_kg() }
    }
}

/// The energy grid (src/energy.rs; Benjamin, 15 Dec: "an economy of deltas
/// with a usable reserve pool").
#[derive(Debug, Clone, Deserialize)]
pub struct EnergySpec {
    /// (Unused since the energy storage ships: the reserve is theirs.)
    #[serde(default)]
    pub reserve_e: f64,
    /// The energy storage ships (src/cells.rs; Benjamin, 20 Dec): a tank
    /// segment holds `seg_e` of combustible fluid (E), each kind up
    /// `density_mult` times the last (the "density multiplier" upgrade raises
    /// it). The swarm arrives with `start_ships` ships of `start_segs`
    /// segments, `start_fill` full (their charge is the starting pool:
    /// Benjamin, 15 Dec, "a starting pool included in said ships to bring to
    /// the planet at landfall").
    #[serde(default = "seg_e")]
    pub seg_e: f64,
    #[serde(default = "density_mult")]
    pub density_mult: f64,
    #[serde(default = "start_ships")]
    pub start_ships: u32,
    #[serde(default = "start_segs")]
    pub start_segs: u32,
    #[serde(default = "start_fill")]
    pub start_fill: f64,
    /// When the store has been full this long with power waiting below (s),
    /// a ship grows a segment (at `seg_mass` kg); one at its most, a new ship
    /// of `new_segs` is started, up to `max_ships`. Each grows to a most of
    /// its own in `segs`.
    #[serde(default = "build_when_full_s")]
    pub build_when_full_s: f64,
    #[serde(default = "seg_mass")]
    pub seg_mass: f64,
    #[serde(default = "new_segs")]
    pub new_segs: u32,
    #[serde(default = "segs")]
    pub segs: [u32; 2],
    #[serde(default = "max_ships")]
    pub max_ships: u32,
    /// Delivered mass is digested into energy over about this long (s).
    #[serde(default = "digest_s")]
    pub digest_s: f64,
    /// Making parts draws this much energy per kg as the fabricator works.
    #[serde(default)]
    pub fab_e_per_kg: f64,
}

fn digest_s() -> f64 {
    120.0
}
fn seg_e() -> f64 {
    5_000.0
}
fn density_mult() -> f64 {
    2.0
}
fn start_segs() -> u32 {
    5
}
fn new_segs() -> u32 {
    2
}
fn segs() -> [u32; 2] {
    [4, 9]
}
fn start_ships() -> u32 {
    2
}
fn start_fill() -> f64 {
    0.8
}
fn build_when_full_s() -> f64 {
    30.0
}
fn seg_mass() -> f64 {
    80_000.0
}
fn max_ships() -> u32 {
    48
}

impl Default for EnergySpec {
    fn default() -> Self {
        EnergySpec { reserve_e: 0.0, seg_e: seg_e(), density_mult: density_mult(), start_ships: start_ships(), start_segs: start_segs(), start_fill: start_fill(), build_when_full_s: build_when_full_s(), seg_mass: seg_mass(), new_segs: new_segs(), segs: segs(), max_ships: max_ships(), digest_s: 120.0, fab_e_per_kg: 0.0 }
    }
}

impl EnergySpec {
    /// The reserve's cap and its charge at landfall.
    pub fn start(&self) -> (f64, f64) {
        let cap = (self.start_ships * self.start_segs) as f64 * self.seg_e;
        (cap, cap * self.start_fill)
    }
}

/// The Accumulator (src/units/accumulator.rs): the swarm's energy converter.
#[derive(Debug, Clone, Deserialize)]
pub struct AccumulatorSpec {
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Whether the swarm lets one go at landfall (off on the tutorial asteroid, too small for
    /// one: its furnace ship powers it; `enabled` keeps the energy economy itself on).
    #[serde(default = "yes")]
    pub drop: bool,
    /// Its length (m), walking speed (m/s), a foot's stride (m), the
    /// steepest step it takes (degrees), how far a goal may be (m), and how
    /// long it grazes at each (s, least and most).
    pub length_m: f64,
    pub walk_mps: f64,
    #[serde(default = "step_m")]
    pub step_m: f64,
    #[serde(default = "slope_deg")]
    pub slope_deg: f64,
    /// Its feet planted this far out from its middle, as a share of its length.
    #[serde(default = "splay")]
    pub splay: f64,
    /// The farthest a foot steps down (m): its legs' reach.
    #[serde(default = "reach_down_m")]
    pub reach_down_m: f64,
    pub roam_m: f64,
    /// How far past the mother swarm's edge it wanders (m).
    #[serde(default = "roam_out_m")]
    pub roam_out_m: f64,
    pub graze_s: [f64; 2],
    /// Set down this far from the mother swarm's middle (m), landing this
    /// long after it is let go at landfall (s).
    #[serde(default = "start_off_m")]
    pub start_off_m: f64,
    /// Each footfall's stamp: up to this many exposed cells within `stomp_r_m` of the foot thrown
    /// up and aside at about `stomp_mps` (0: none). No blast.
    #[serde(default)]
    pub stomp_cells: u32,
    #[serde(default)]
    pub stomp_r_m: f64,
    #[serde(default)]
    pub stomp_mps: f64,
    /// How many land at the start (1; more for the performance bench: a herd side by side, their
    /// devices in turn).
    #[serde(default = "one_u")]
    pub herd: u32,
    #[serde(default = "land_s")]
    pub land_s: f64,
    /// Its delivery (Benjamin, 17 Dec): a package from beyond orbit, `land_s`
    /// falling, hitting at `impact_mps` with `pod_kg` (a kinetic strike,
    /// units/kinetic.rs); `wake_s` after it hits it has unfurled, lit up,
    /// dropped its reactor and starts walking; for `climb_s` after that a
    /// step may be as steep as `climb_deg` (crawling out of its crater).
    #[serde(default = "pod_kg")]
    pub pod_kg: f64,
    #[serde(default = "impact_mps")]
    pub impact_mps: f64,
    #[serde(default = "impact_density")]
    pub impact_density: f64,
    /// The crater its package should dig (m across, the transient crater):
    /// its mass chosen for it on the ground it hits, up to `pod_kg`.
    #[serde(default = "crater_m")]
    pub crater_m: f64,
    #[serde(default = "impact_aspect")]
    pub impact_aspect: f64,
    #[serde(default = "wake_s")]
    pub wake_s: f64,
    #[serde(default = "climb_s")]
    pub climb_s: f64,
    #[serde(default = "climb_deg")]
    pub climb_deg: f64,
    /// Fuel it burns a second at most (kg), its own buffer (E), its hopper
    /// (kg).
    pub burn_kg_per_s: f64,
    pub buffer_e: f64,
    pub hopper_kg: f64,
    /// A courier's load of fuel down (kg), a charged cell up (E), how often
    /// one leaves each way (s), and how fast couriers fly (m/s).
    pub courier_kg: f64,
    pub cell_e: f64,
    pub courier_every_s: f64,
    pub courier_mps: f64,
    /// Its device tier (0: the furnace only).
    pub tier: u8,
    /// How much abundance counts in choosing fuel: score = E per kg ×
    /// stock^this (0: the best fuel always; 1: the most plentiful).
    #[serde(default = "half")]
    pub abundance_exp: f64,
    /// Elements the factory builds with are never burnt below this (kg).
    #[serde(default)]
    pub build_keep_kg: f64,
    /// The share of every delivery set aside as fuel while the bunker holds
    /// less than `bunker_kg`.
    #[serde(default = "fuel_share")]
    pub fuel_share: f64,
    #[serde(default = "bunker_kg")]
    pub bunker_kg: f64,
    /// The fuel it lands with in its bunker (element symbol -> kg).
    #[serde(default)]
    pub start_fuel: std::collections::BTreeMap<String, f64>,
    /// Its heart's middle over the ground (m), standing: where the devices
    /// act from (game/src/energy_art.rs draws it there: the collar's ride,
    /// less the heart's hang and radius).
    #[serde(default = "heart_up_m")]
    pub heart_up_m: f64,
    /// Its devices, in tier order.
    pub device: Vec<AccDevice>,
}

fn half() -> f64 {
    0.5
}
fn fuel_share() -> f64 {
    0.25
}
fn bunker_kg() -> f64 {
    200_000.0
}
fn step_m() -> f64 {
    10.0
}
fn slope_deg() -> f64 {
    30.0
}
fn splay() -> f64 {
    0.6
}
fn reach_down_m() -> f64 {
    25.0
}
fn one_u() -> u32 {
    1
}

fn start_off_m() -> f64 {
    600.0
}
fn pod_kg() -> f64 {
    4.0e6
}

fn impact_mps() -> f64 {
    2000.0
}

fn crater_m() -> f64 {
    280.0
}

fn impact_density() -> f64 {
    300.0
}

fn impact_aspect() -> f64 {
    0.6
}

fn wake_s() -> f64 {
    22.0
}

fn climb_s() -> f64 {
    150.0
}

fn climb_deg() -> f64 {
    65.0
}

fn land_s() -> f64 {
    15.0
}
fn roam_out_m() -> f64 {
    100.0
}

fn two() -> f64 {
    2.0
}

fn heart_up_m() -> f64 {
    64.0
}

fn one_f() -> f64 {
    1.0
}

/// One of the accumulator's devices: the fuels it takes (element symbol ->
/// E per kg) and what it makes of any other element.
#[derive(Debug, Clone, Deserialize)]
pub struct AccDevice {
    pub name: String,
    /// Fuels it takes at a set yield (element symbol -> E per kg).
    #[serde(default)]
    pub fuels: std::collections::BTreeMap<String, f64>,
    /// Burning: E for each MJ an element's oxide formation gives a kg (the
    /// element table's chemistry); 0 for devices that don't burn.
    #[serde(default)]
    pub per_mj: f64,
    /// What it makes of any other element (E per kg).
    #[serde(default)]
    pub any: f64,
    /// Elements it never takes (uranium kept for charges, say).
    #[serde(default)]
    pub never: Vec<String>,
    /// Its throughput: burn rate and cell size as multiples of the
    /// accumulator's (the game-flow critic, 15 Dec: throughput per device).
    #[serde(default = "one_f")]
    pub burn_mul: f64,
    #[serde(default = "one_f")]
    pub cell_mul: f64,
    /// Antimatter: a stray annihilation blasts the ground round it, about
    /// once every `flare_every_s` (s; 0 never) as it walks and every
    /// `flare_idle_s` standing, of `flare_kt` (kt) at the surface within
    /// `flare_m` of its heart's plumb line.
    #[serde(default)]
    pub flare_every_s: f64,
    #[serde(default)]
    pub flare_idle_s: f64,
    #[serde(default)]
    pub flare_kt: f64,
    #[serde(default)]
    pub flare_m: f64,
    /// Fusion: its star's lash, about once every `lash_every_s` walking (on a stamp) and every
    /// `lash_idle_s` standing, reaching `lash_m` toward the ground, burning up to `lash_kill`
    /// cutters within `lash_w` of its line.
    #[serde(default)]
    pub lash_every_s: f64,
    #[serde(default)]
    pub lash_idle_s: f64,
    #[serde(default)]
    pub lash_m: f64,
    #[serde(default)]
    pub lash_kill: f64,
    #[serde(default)]
    pub lash_w: f64,
    /// The energy a lash takes from the charge (E).
    #[serde(default)]
    pub lash_e: f64,
    /// Fusion's dose: while it burns, a cutter within `dose_m` of its heart wears `dose_s`
    /// seconds of life a second at 10 m, falling as the square of its distance.
    #[serde(default)]
    pub dose_s: f64,
    #[serde(default)]
    pub dose_m: f64,
    /// The black hole's jets: full strength once it has pulled in `jet_full_kg` lately (fading
    /// over about 6 s); its lower jet loosening the ground (a fissure charge of `jet_kt` x its
    /// strength) at most every `jet_dislodge_every_s` once over a third strong, and drilling (a
    /// shaped charge) at most every `jet_drill_every_s` once over three quarters.
    #[serde(default)]
    pub jet_full_kg: f64,
    #[serde(default)]
    pub jet_kt: f64,
    #[serde(default)]
    pub jet_dislodge_every_s: f64,
    #[serde(default)]
    pub jet_drill_every_s: f64,
    /// Antimatter: a cutter within `zap_m` of its heart is zapped
    /// (annihilated, nothing left) about once every `zap_every_s` (s; 0
    /// never) that cutters are there, never sooner than `zap_gap_s` after
    /// the last.
    #[serde(default)]
    pub zap_every_s: f64,
    #[serde(default)]
    pub zap_m: f64,
    #[serde(default)]
    pub zap_gap_s: f64,
    /// The energy a zap takes from the charge (E: vaporising a cutter).
    #[serde(default)]
    pub zap_e: f64,
    /// The black hole: a cutter within `pull_m` of its heart is swallowed,
    /// one at most every `eat_gap_s` (s); loose ground and flying rubble
    /// within `ground_m` of the ground under it rise into it, at most
    /// `eat_cells_s` cells a second; each kg gives `eat_e_per_kg` (E) into
    /// its buffer.
    #[serde(default)]
    pub pull_m: f64,
    #[serde(default)]
    pub eat_gap_s: f64,
    #[serde(default)]
    pub ground_m: f64,
    #[serde(default)]
    pub eat_cells_s: f64,
    /// Flying rubble it takes in a second, at most.
    #[serde(default = "two")]
    pub eat_rubble_s: f64,
    #[serde(default)]
    pub eat_e_per_kg: f64,
}

impl Default for AccumulatorSpec {
    fn default() -> Self {
        AccumulatorSpec { enabled: false, drop: true, length_m: 200.0, walk_mps: 0.3, step_m: 10.0, slope_deg: 30.0, reach_down_m: 25.0, splay: 0.6, start_off_m: 600.0, herd: 1, stomp_cells: 0, stomp_r_m: 0.0, stomp_mps: 0.0, land_s: 15.0, pod_kg: 4.0e6, impact_mps: 2000.0, impact_density: 300.0, crater_m: 280.0, impact_aspect: 0.6, wake_s: 22.0, climb_s: 150.0, climb_deg: 65.0, roam_m: 300.0, roam_out_m: 100.0, graze_s: [60.0, 180.0], burn_kg_per_s: 500.0, buffer_e: 20_000.0, hopper_kg: 40_000.0, courier_kg: 5_000.0, cell_e: 5_000.0, courier_every_s: 5.0, courier_mps: 25.0, tier: 0, abundance_exp: 0.5, build_keep_kg: 0.0, fuel_share: 0.25, bunker_kg: 200_000.0, start_fuel: Default::default(), heart_up_m: 64.0, device: Vec::new() }
    }
}

/// The scripted idle player: checks in now and then and buys a little.
#[derive(Debug, Clone, Deserialize)]
pub struct Player {
    pub check_in_every_s: f64,
    pub buys_per_check_in: u32,
}

/// A permanent starting advantage bought with Seed Mass between bodies.
#[derive(Debug, Clone, Deserialize)]
pub struct Perk {
    pub name: String,
    pub cost: f64,
    #[serde(default = "one")]
    pub cargo: f64,
    #[serde(default = "one")]
    pub speed: f64,
    #[serde(default = "one")]
    pub dig: f64,
    #[serde(default = "one")]
    pub energy_cost: f64,
    #[serde(default)]
    pub start_extra: u32,
}

fn one() -> f64 {
    1.0
}

/// How well drones judge what to dig. Each level of the "swarm intelligence"
/// upgrade reads the next entry: 0 = blind (every cell looks average, so
/// drones take the nearest), 1 = sees the truth exactly.
#[derive(Debug, Clone, Deserialize)]
pub struct Intelligence {
    /// How well drones see the effort a cell takes (hardness, kg per load), by level.
    pub effort: Vec<f64>,
    /// How well drones see what a cell is worth (its processing multiplier), by level.
    pub value: Vec<f64>,
    /// With Scouts out, the swarm chooses as if this many levels smarter.
    pub scout_bonus_levels: u32,
    /// A drone that judges effort turns down cells paying less than this share
    /// of what ordinary rock would (scaled by how well it judges).
    pub patience: f64,
    /// How much the smell of richer rock behind a cell adds to its worth.
    pub scent_weight: f64,
    /// What a blind drone assumes every cell is like.
    pub typical_hardness: f64,
    pub typical_load_kg: f64,
}

/// Liquids: never dug like rock. An exposed face cools into solid over time
/// (see each material's cools_to and cool_s).
#[derive(Debug, Clone, Deserialize)]
pub struct Lava {
    /// A drone may swallow a lava cell only at the tip of a pocket: at most this
    /// many of its four neighbours are also liquid.
    pub max_liquid_neighbours: u32,
    /// Seconds of drone life burned by swallowing one load of lava.
    pub life_cost_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Economy {
    pub tick_s: f64,
    pub individual_cap: u32,
    pub seed_swarm: SeedSwarm,
    pub harvester: Harvester,
    /// The cutters' levers for this run (see `CutterLevers`).
    #[serde(default)]
    pub cutter_levers: CutterLevers,
    #[serde(default)]
    pub hauler: HaulerSpec,
    #[serde(default)]
    pub fleet: FleetSpec,
    #[serde(default)]
    pub flock: FlockSpec,
    pub scout: Scout,
    pub refiner: Refiner,
    pub tunneler: Tunneler,
    pub launch: Launch,
    pub player: Player,
    pub upgrade: Vec<Upgrade>,
    /// The machine levers (data/levers.toml, beside economy.toml).
    #[serde(skip)]
    pub levers: Vec<Lever>,
    #[serde(default)]
    pub refit: RefitSpec,
    #[serde(default)]
    pub energy: EnergySpec,
    #[serde(default)]
    pub accumulator: AccumulatorSpec,
    #[serde(default)]
    pub arrival: ArrivalSpec,
    #[serde(default)]
    pub furnace: FurnaceSpec,
    #[serde(default)]
    pub exit: ExitSpec,
    #[serde(default)]
    pub storage: StorageSpec,
    #[serde(default)]
    pub research: ResearchSpec,
    #[serde(default)]
    pub perk: Vec<Perk>,
    pub intelligence: Intelligence,
    pub lava: Lava,
    /// The parts catalogue, and what cutters and haulers are made of (with
    /// the economy on).
    #[serde(default)]
    pub recipe: crate::recipes::Recipes,
    /// The fleet's starting allowance, the fabricator and the factory.
    #[serde(default)]
    pub production: crate::production::ProductionSpec,
    /// The Universal Drone Replicator and the specialists it builds.
    #[serde(default)]
    pub units: UnitsSpec,
    /// The refinery's fuser: two atoms into one heavier (uranium for
    /// sappers' charges).
    #[serde(default)]
    pub fuser: crate::fuser::FuserSpec,
    /// Every hull's own sheet (data/hulls/<kind>.toml, merged in before a scenario and the
    /// master swarm's upgrades): whether the swarm builds it in a run, what one costs, how many,
    /// and its run-tree branch (units/hulls.rs).
    #[serde(default)]
    pub hulls: std::collections::BTreeMap<String, HullSpec>,
}

/// A hull's sheet (data/hulls/<kind>.toml; Benjamin, 30 Dec 2026: "make them all usable in your
/// sims and allow a full set of upgrades to be applied to each"). The meta tree switches
/// `enabled`, `elite` and `research` on; the swarm then builds the hull in a run itself, paying
/// `kg` and `e` and waiting `build_s` for each, while there is work for it (units/hulls.rs).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct HullSpec {
    /// The name on screen and what it does, in a line.
    pub title: String,
    pub does: String,
    /// The swarm builds it (a meta unlock).
    pub enabled: bool,
    /// Built in its Elite tier (the meta tree's elite).
    pub elite: bool,
    /// Its run-tree branch is open (a meta unlock).
    pub research: bool,
    /// What one costs (kg of the swarm's mass, E) and how long it takes to make (s).
    pub kg: f64,
    pub e: f64,
    pub build_s: f64,
    /// The most out at once, and one more for each this many cutters (0: `keep` at once).
    pub keep: u32,
    pub per_cutters: f64,
    /// Not before this many minutes into a run.
    pub after_min: f64,
    /// Its run-tree branch: lines of levels, as `[research]`'s (factors on its own numbers).
    pub line: Vec<ResearchLine>,
}

/// `[units]`: the Universal Drone Replicator, a testing stand-in for the
/// meta tree: bays that build every specialist this body has a use for
/// (sappers and tunnelers anywhere, heat-sink bots where there is magma,
/// foresters where there are plants, abductors where there are animals).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct UnitsSpec {
    pub universal_replicator: bool,
    /// Its bays, one kind of specialist each (bays for a kind the body has
    /// no use for are left out).
    pub bay: Vec<crate::production::BaySpec>,
    /// The specialists the game builds for now (None: all with a bay).
    /// Only the game reads this (into `Sim::deploy_only`); tests and tools
    /// build them all.
    pub game_deploys: Option<Vec<crate::production::Unit>>,
    /// New cutters join their flock as slots, not one by one (units/slots.rs;
    /// stage 1 of the statistical cutters, 13 Dec).
    pub slot_cutters: bool,
    pub sapper: SapperSpec,
    pub tunneler: TunnelerUnitSpec,
    pub heatsink: HeatSinkSpec,
    pub forester: ForesterSpec,
    pub abductor: AbductorSpec,
}

/// A sapper: small and sacrificial, carrying a small nuclear charge. It
/// drops to where the going is hard, crawls down cracks and caves (or drills
/// where there are none), arms and goes off deep in the rock.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct SapperSpec {
    pub energy_cost: f64,
    /// Sappers out at once.
    pub keep: u32,
    /// Its yield (kilotonnes), and the blast's radius for 1 kt (m; it grows
    /// with the cube root of the yield).
    pub yield_kt: f64,
    pub radius_m_per_cbrt_kt: f64,
    /// It wants to go off this far under the ground beyond its blast radius
    /// (only when `depth_m_per_cbrt_kt` is 0, the old rule).
    pub bury_m: f64,
    /// Benjamin, 25 Nov: depth comes from the yield. It goes off this far
    /// under the ground for 1 kt (m; it grows with the cube root of the
    /// yield): deep enough that the blast loosens the whole column of
    /// ground over it into rubble the cutters just scoop up.
    pub depth_m_per_cbrt_kt: f64,
    /// The loosened column: as wide as the blast at the charge (its radius
    /// each side), widening to this many radii each side at the surface.
    pub loosen_top: f64,
    /// Ordered only where the cutters struggle: a flock cutting at least
    /// this many times slower per kg than in hardness-3 rock. (0: the old
    /// fixed `keep` count.) At most `keep` out at once, and a new one at
    /// most every `order_gap_s` (fewer, bigger booms).
    pub stall_ratio: f64,
    pub order_gap_s: f64,
    /// A blast's harm: cutters in the loosened column (and this many metres
    /// round it) are killed; haulers within `hauler_harm_r` radii of where
    /// it breaks the surface are damaged, the nearer the worse (killed
    /// within the first third).
    pub kill_margin_m: f64,
    pub hauler_harm_r: f64,
    /// Farthest it crawls through cracks and caves (m of path), and drills
    /// down where there is no way deep enough (m).
    pub crawl_m: f64,
    pub drill_m: f64,
    /// Speeds (m/s): dropping, crawling, drilling.
    pub fly_speed: f64,
    pub crawl_speed: f64,
    pub drill_speed: f64,
    /// Seconds armed before it goes off.
    pub arm_s: f64,
    /// Share of what it drills through that is kept (the rest is spoil).
    pub spoil_recovery: f64,
    /// Kilotonnes from each kilogram of uranium that fissions: most of a
    /// charge's uranium doesn't react.
    #[serde(default = "kt_per_kg")]
    pub kt_per_kg_fissioned: f64,
    /// Share of the unreacted uranium left in the rubble (the rest is lost).
    #[serde(default)]
    pub unreacted_doped: f64,
    /// Conventional charges, best first: with no uranium to be had or
    /// fused, a sapper is built with the first the stockpile can make, as
    /// much of it as gives the same yield.
    #[serde(default)]
    pub charge: Vec<ConventionalCharge>,
    /// A conventional charge is cast only while the stockpile would still
    /// hold this many more of it after.
    #[serde(default)]
    pub charge_keep_back: f64,
}

fn kt_per_kg() -> f64 {
    17.0
}

/// A conventional explosive for a sapper's charge.
#[derive(Debug, Clone, Deserialize)]
pub struct ConventionalCharge {
    pub name: String,
    /// Kilograms of TNT one kilogram of it is worth (relative effectiveness).
    pub re: f64,
    /// What one kilogram of it is made of.
    pub make: Vec<crate::recipes::Component>,
}

impl ConventionalCharge {
    /// Kilograms of it for a yield of `kt` kilotonnes.
    pub fn kg_for(&self, kt: f64) -> f64 {
        kt * 1e6 / self.re.max(1e-9)
    }
}

/// A tunneler as a ground unit: the arthropod drill, much wider than the
/// old Tunneler's shaft. Its other numbers are the old Tunneler's.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct TunnelerUnitSpec {
    pub energy_cost: f64,
    /// About one per this many cutters, at least one, at most `keep`.
    pub per_cutters: f64,
    pub keep: u32,
    pub upkeep: f64,
    pub bore_m: f64,
    pub drill_power: f64,
    pub energy_per_tonne: f64,
    pub spoil_recovery: f64,
    pub max_length_m: f64,
    pub hub_every_m: f64,
    /// The opener (Benjamin, 25 Nov). Its shaft leans at most this far off
    /// straight down (an upgrade widens it), turning at most this many
    /// degrees a metre (a gradient: tunnels curve).
    pub max_lean_deg: f64,
    pub turn_deg_per_m: f64,
    /// Flying down to its shaft (m/s); backing up and down shafts at half.
    pub fly_speed: f64,
    /// What it weighs: value to the space-bound swarm (a material's worth
    /// past plain rock) and to the swarm now (elements its recipes need that
    /// the stockpile is short of), per cell; a target's score is its worth
    /// over (1 + depth / depth_scale_m). Targets under min_score aren't
    /// worth opening. A magma layer to break, and hard rock under
    /// struggling flocks, score as this much worth.
    pub space_weight: f64,
    pub need_weight: f64,
    pub depth_scale_m: f64,
    pub min_score: f64,
    pub magma_score: f64,
    pub hard_score: f64,
    /// Where it looks: past the mother swarm's reach by ahead_m, columns
    /// every scan_step_m, down to max_depth_m (and never under min_radius of
    /// the body's radius); from its head, reach_m on down.
    pub ahead_m: f64,
    pub scan_step_m: f64,
    pub max_depth_m: f64,
    pub min_radius: f64,
    pub reach_m: f64,
    /// Its crew: cutters built with it, clearing kg a second each; it waits
    /// while more than crew_backlog_t tonnes of spoil is waiting.
    pub crew: u32,
    pub crew_kg_per_s: f64,
    pub crew_backlog_t: f64,
    /// Capping magma: frozen this far past its drill; then it backs up
    /// this far before seeking another deposit.
    pub cap_m: f64,
    pub back_m: f64,
    /// Its nuclear drill heats the rock round its head to this (K).
    pub drill_heat_k: f64,
    /// Its end: its drill's charge (kt) and the uranium in it (kg).
    pub yield_kt: f64,
    pub fissile_kg: f64,
}

/// A heat-sink bot: hovers over magma, growing cooling tentacles down
/// through it, freezing it to stone; the heat becomes power for the swarm.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct HeatSinkSpec {
    pub energy_cost: f64,
    /// At most this many at once (no more than there are pools of magma).
    pub keep: u32,
    pub speed: f64,
    /// Seconds over magma before it burns out.
    pub life_s: f64,
    /// Its tentacles' reach (m): growing this fast, up to this far.
    pub grow_m_per_s: f64,
    pub reach_m: f64,
    /// Cells it freezes a second (at their freezing point: hotter ones take
    /// longer).
    pub freeze_per_s: u32,
    /// Deep jobs (Benjamin, 25 Nov): the passage's frozen walls (m each side
    /// of a tunneler's width), and the longest passage it freezes.
    pub wall_m: f64,
    pub passage_max_m: f64,
    /// Its crew: cutters built with it, digging out the passage's middle,
    /// kg a second each.
    pub crew: u32,
    pub crew_kg_per_s: f64,
    /// Energy it makes per tonne frozen for every 1,000 K of heat it takes
    /// out (cooling to 300 K, plus the latent heat): E.
    pub power_per_tonne: f64,
    /// Only liquids that freeze at or above this are worth it (magma, molten
    /// metal and sulfur; not water or methane).
    pub min_freeze_k: f64,
}

/// A forester: a crab on three legs. It strides to the thickest plant life,
/// shears trees into its clippings bag and burns the ground cover with its
/// laser for the cutters to collect.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct ForesterSpec {
    pub energy_cost: f64,
    pub keep: u32,
    pub life_s: f64,
    /// Speeds (m/s): striding to the next stand of plants, creeping while it works.
    pub stride_speed: f64,
    pub work_speed: f64,
    /// Its claws' reach (m), and seconds per cell cut.
    pub reach_m: f64,
    pub cut_s: f64,
    /// It sets the ground cover alight this often (s), this far out (m).
    pub burn_every_s: f64,
    pub laser_m: f64,
    /// Its bag holds this much (kg); full, it is dropped for couriers to
    /// carry up.
    pub bag_kg: f64,
    /// Couriers reach a dropped bag after this (s), plus its distance from
    /// the mother swarm at this speed (m/s).
    pub pickup_s: f64,
    pub courier_speed: f64,
    /// Benjamin, 25 Nov: harvester bodies fly (folded, a bit like a UFO)
    /// past the swarm's edge, at this speed (m/s) and this height over the
    /// ground (m), then drop. Its health.
    pub fly_speed: f64,
    pub fly_alt_m: f64,
    pub hp: f64,
}

/// An abductor: a spider on three legs that snatches live animals (only
/// the Dev planet has any yet: placeholder herds, src/fauna.rs). It walks
/// on the forester's machinery (its life, stride and couriers).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct AbductorSpec {
    pub energy_cost: f64,
    pub keep: u32,
    /// Snatches an animal this close along the ground (m); runs down ones
    /// within `chase_m` at `chase_speed` (m/s), strides to farther ones.
    pub reach_m: f64,
    pub chase_m: f64,
    pub chase_speed: f64,
    /// Kg of live animals in its sacs before it drops them for couriers.
    pub bag_kg: f64,
    /// Live animals are worth this many times their mass.
    pub live_multiplier: f64,
    /// Its laser's reach (m), for animals that spit or run; its health (a
    /// huge pool: nearly invulnerable).
    pub laser_m: f64,
    pub hp: f64,
    /// Seconds its laser takes to recharge (half as long again for runners).
    pub laser_every_s: f64,
}

impl Economy {
    /// The open hulls' run-tree branches added to `[research]` (after its own; one a hull, named
    /// for it, unless a branch of that name is there already), each given a weight of 1 in every
    /// plan step that doesn't name it.
    pub fn adopt_hulls(&mut self) {
        for (kind, h) in &self.hulls {
            if !h.research || h.line.is_empty() || self.research.branch.iter().any(|b| &b.name == kind) {
                continue;
            }
            self.research.branch.push(ResearchBranch { name: kind.clone(), line: h.line.clone() });
            for st in self.research.plan.iter_mut() {
                st.weights.entry(kind.clone()).or_insert(1.0);
            }
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let e: Economy = toml::from_str(text).map_err(|e| e.to_string())?;
        e.recipe.check()?;
        Ok(e)
    }
    /// As `load`, with the cutters flown one by one (`units.slot_cutters`
    /// off): for the tests and tools written on that model. The game's
    /// cutters are statistical (slots) since 14 Dec 2026. Those tests were
    /// also written before the Accumulator's package hit the ground as a
    /// kinetic strike (17 Dec): it lands without one (`pod_kg` 0), so their
    /// counts of blasts, craters and thrown ground are their own. The strike
    /// is tested with `load` (tests/accumulator_devices.rs).
    pub fn load_flown(path: &str) -> Result<Self, String> {
        let mut e = Self::load(path)?;
        e.units.slot_cutters = false;
        e.accumulator.pod_kg = 0.0;
        Ok(e)
    }

    /// As `load`, with a scenario's economy over it (data/scenarios/*.toml; Benjamin, 22 Dec:
    /// "You can adjust any lever you want but store it as a potential option, along with other
    /// lever adjustments"): the scenario's `[economy]` table, then each named option's
    /// `[option.<name>.economy]` in turn, merged key by key over economy.toml.
    pub fn load_scenario(path: &str, scenario: &str, options: &[&str]) -> Result<Self, String> {
        Self::load_scenario_over(path, scenario, options, "")
    }

    /// As `load_scenario`, then the master swarm's upgrades over it (src/master.rs
    /// `economy_overlay`: "path+=value;...").
    pub fn load_scenario_over(path: &str, scenario: &str, options: &[&str], overlay: &str) -> Result<Self, String> {
        let base = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let sc = std::fs::read_to_string(scenario).map_err(|e| format!("{scenario}: {e}"))?;
        let mut v: toml::Value = toml::from_str(&base).map_err(|e| format!("{path}: {e}"))?;
        merge_hulls(&mut v, std::path::Path::new(path))?;
        let s: toml::Value = toml::from_str(&sc).map_err(|e| format!("{scenario}: {e}"))?;
        if let Some(over) = s.get("economy") {
            merge_toml(&mut v, over);
        }
        for o in options {
            let over = s.get("option").and_then(|t| t.get(*o)).ok_or_else(|| format!("{scenario}: no option \"{o}\""))?;
            if let Some(e) = over.get("economy") {
                merge_toml(&mut v, e);
            }
        }
        crate::master::apply_overlay(&mut v, overlay);
        let mut e: Economy = v.try_into().map_err(|e: toml::de::Error| format!("{scenario} over {path}: {e}"))?;
        e.recipe.check()?;
        e.adopt_hulls();
        let levers = std::path::Path::new(path).with_file_name("levers.toml");
        if let Ok(t) = std::fs::read_to_string(&levers) {
            let f: LeverFile = toml::from_str(&t).map_err(|e| format!("{}: {e}", levers.display()))?;
            e.levers = f.lever;
        }
        Ok(e)
    }

    pub fn load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut v: toml::Value = toml::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
        merge_hulls(&mut v, std::path::Path::new(path))?;
        let mut e: Economy = v.try_into().map_err(|e: toml::de::Error| format!("{path}: {e}"))?;
        e.recipe.check()?;
        e.adopt_hulls();
        let levers = std::path::Path::new(path).with_file_name("levers.toml");
        if let Ok(t) = std::fs::read_to_string(&levers) {
            let f: LeverFile = toml::from_str(&t).map_err(|e| format!("{}: {e}", levers.display()))?;
            e.levers = f.lever;
        }
        Ok(e)
    }

    /// Lever `unit.key`: the unit's own row, or else the row every unit
    /// shares (`unit = "*"` in data/levers.toml).
    pub fn lever(&self, unit: &str, key: &str) -> Option<&Lever> {
        self.levers.iter().find(|l| l.unit == unit && l.key == key).or_else(|| self.levers.iter().find(|l| l.unit == "*" && l.key == key))
    }

    /// Lever `unit.key`'s multiplier at `tier` (1 if there is no such lever).
    pub fn lever_mult(&self, unit: &str, key: &str, tier: u8) -> f64 {
        match self.lever(unit, key) {
            Some(l) => crate::noise::powi(l.per_tier, tier.min(l.max_tier) as i32),
            None => 1.0,
        }
    }

    /// Lever `unit.key`'s highest tier (0 if there is no such lever).
    pub fn lever_max(&self, unit: &str, key: &str) -> u8 {
        self.lever(unit, key).map_or(0, |l| l.max_tier)
    }
}

/// The hulls' sheets (data/hulls/*.toml beside the economy file at `path`) put under `hulls.<kind>`
/// of an economy's tables, under whatever the economy already says of them. A sheet's `[[meta]]`
/// (its meta-tree entries, src/master.rs) is left out.
pub fn merge_hulls(v: &mut toml::Value, path: &std::path::Path) -> Result<(), String> {
    let dir = path.with_file_name("hulls");
    let Ok(rd) = std::fs::read_dir(&dir) else { return Ok(()) };
    let mut files: Vec<std::path::PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    let Some(t) = v.as_table_mut() else { return Ok(()) };
    let hulls = t.entry("hulls".to_string()).or_insert_with(|| toml::Value::Table(Default::default()));
    for f in files {
        let kind = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let mut sheet: toml::Value = toml::from_str(&text).map_err(|e| format!("{}: {e}", f.display()))?;
        if let Some(st) = sheet.as_table_mut() {
            st.remove("meta");
        }
        let Some(h) = hulls.as_table_mut() else { break };
        match h.get_mut(&kind) {
            Some(already) => {
                let mut merged = sheet;
                merge_toml(&mut merged, already);
                *already = merged;
            }
            None => {
                h.insert(kind, sheet);
            }
        }
    }
    Ok(())
}

/// `over` merged into `base`, table by table: its keys replace base's, its tables merge
/// into base's. (Arrays are replaced whole.)
pub fn merge_toml(base: &mut toml::Value, over: &toml::Value) {
    match (base, over) {
        (toml::Value::Table(b), toml::Value::Table(o)) => {
            for (k, ov) in o {
                match b.get_mut(k) {
                    Some(bv) if bv.is_table() && ov.is_table() => merge_toml(bv, ov),
                    _ => {
                        b.insert(k.clone(), ov.clone());
                    }
                }
            }
        }
        (b, o) => *b = o.clone(),
    }
}
