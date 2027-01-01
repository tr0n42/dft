//! The master swarm, between runs: one book (Benjamin, 22 Dec 2026: "we will store the materials
//! collected and add it to our total swarm mass in the meta game. energy is just lost"; 23 Dec:
//! "after the swarm leaves it's planet, it uses all its energy and a portion of it's mass to create
//! a pulse that sends it into lightspeed ... The swarm then returns in fast forward back home, with
//! the stardate (starting on a year and day randomly chosen by the playthrough seed)").
//!
//! The book is saves/master-swarm.toml. Every movement of mass is booked with its cause (the
//! accuracy critic, 23 Dec: "Keep one book, and make every screen a view of it"):
//! - a run's haul comes home, less its core (kept whole in the vault, `cores`) and less the
//!   pulse's share, burnt to throw it to light speed; what is left is held by material (`hold`),
//!   in the proportions the run gathered them;
//! - a new expedition takes its starter load (seed, cutters, fuel) and its own outward pulse out
//!   of the hold (`sent_kg`);
//! - the Forge's upgrades build mass from the hold into the city (`built_kg`) and spend core value.
//!
//! So hold + built + sent + pulsed = everything brought home (cores aside), and the city is what
//! is held and built. The campaign's numbers (pulse, warp, upgrades, survey, the kinds of body on
//! offer) are data/campaign.toml.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Days in a year: the Julian year, so light-years and days agree (the accuracy critic, 23 Dec).
pub const YEAR_DAYS: f64 = 365.25;

// ---- The campaign's data (data/campaign.toml) ----

#[derive(Debug, Clone, Deserialize)]
pub struct Campaign {
    pub stardate: StardateSpec,
    pub first_ly: f64,
    pub pulse: PulseSpec,
    pub warp: WarpSpec,
    pub trip_s: f64,
    pub starter: StarterSpec,
    #[serde(default)]
    pub upgrade: Vec<UpgradeSpec>,
    pub survey: SurveySpec,
    pub offer: OfferSpec,
    pub eta: EtaSpec,
    pub grades: Vec<(String, f64)>,
    pub kind: Vec<KindSpec>,
    /// Whose galaxy the playthrough is in: "shared" (one galaxy for every player) or "seeded" (each
    /// playthrough its own, from its seed). Benjamin, 23 Dec: "I think galaxies need to be seated
    /// generation versus a single galaxy for every player. I still haven't decided, but we may as
    /// well build that in so we can leverage it later if we want to".
    #[serde(default = "shared")]
    pub galaxy: String,
    /// The pebbles: the first bodies of a playthrough, before the offers (Benjamin, 28 Dec).
    #[serde(default)]
    pub pebble: PebbleSpec,
}

/// The pebble class (Benjamin, 28 Dec 2026: "start out with something as little as a 50 meter
/// wide asteroid with only cutters returning material back to the swarm"): rung n of the ladder is
/// a body about `diameters_m[n]` across, give or take `spread`, with one small core, played on its
/// own scenario.
#[derive(Debug, Clone, Deserialize)]
pub struct PebbleSpec {
    pub diameters_m: Vec<f64>,
    pub spread: f64,
    /// The core's radius (m): from, to.
    pub core_m: (f64, f64),
    pub scenario: String,
}

impl Default for PebbleSpec {
    fn default() -> Self {
        PebbleSpec { diameters_m: vec![50.0, 100.0, 150.0], spread: 0.15, core_m: (1.5, 3.0), scenario: "pebble".into() }
    }
}

impl PebbleSpec {
    /// The largest radius a pebble may have (m).
    pub fn radius_max_m(&self) -> f64 {
        self.diameters_m.iter().cloned().fold(0.0, f64::max) * 0.5 * (1.0 + self.spread)
    }
}

fn shared() -> String {
    "shared".into()
}

/// The galaxy every player shares when the campaign says "shared".
pub const SHARED_GALAXY: u64 = 0xDA4C_F0E5_7000;

impl Campaign {
    /// The galaxy a playthrough of this seed is in.
    pub fn galaxy_for(&self, seed: u64) -> u64 {
        if self.galaxy == "seeded" { crate::noise::hash(seed, 7, 77, 0x6A1A) | 1 } else { SHARED_GALAXY }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct StardateSpec {
    pub year_min: u32,
    pub year_max: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PulseSpec {
    pub share: f64,
    pub ref_ly: f64,
    pub dist_exp: f64,
    pub most: f64,
    pub keep: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WarpSpec {
    pub base: f64,
    pub step: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StarterSpec {
    pub scenario: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct UpgradeSpec {
    pub key: String,
    pub name: String,
    pub does: String,
    pub kg: f64,
    pub cores: f64,
    /// Whole cores it costs (Benjamin, 29 Dec: "It costs two cores, which we have"), beside any
    /// core value.
    pub core_n: f64,
    #[serde(default = "one_f")]
    pub growth: f64,
    #[serde(default = "one_u")]
    pub max: u32,
    /// Added to the starter swarm's economy a level at a time (dotted paths).
    pub economy: BTreeMap<String, f64>,
    /// Set in the starter swarm's economy once it is bought (dotted paths; a switch takes 1 for
    /// on: "hulls.tiller.enabled" = 1).
    pub set: BTreeMap<String, f64>,
    /// Added to the fleet's strength a level (the estimate and grade divide by it).
    pub strength: f64,
    /// The upgrades it waits on (bought at least once).
    pub after: Vec<String>,
    /// Its branch of the meta tree and the hull it belongs to ("" none), for the pages.
    pub branch: String,
    pub hull: String,
    /// Where it sits in the order upgrades are listed (a hull sheet's entries, data/hulls).
    pub order: f64,
}

fn one_f() -> f64 {
    1.0
}

fn one_u() -> u32 {
    1
}

/// A hull sheet's meta-tree entries (data/hulls/<kind>.toml `[[meta]]`).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct HullMeta {
    meta: Vec<UpgradeSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SurveySpec {
    pub samples: Vec<u32>,
    pub band: Vec<f64>,
    pub breadth: u32,
    pub core_at: u32,
    pub purity_at: u32,
    pub hide_top: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OfferSpec {
    pub count: usize,
    pub radius_min_m: f64,
    pub radius_max_m: f64,
    pub cap_min: f64,
    pub tries: u32,
    pub strength: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EtaSpec {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    /// A fixed term (s): the arrival and the ramp up from the seed's cutters, whatever the body.
    #[serde(default)]
    pub d: f64,
}

/// A kind of body the survey can find (data/campaign.toml `[[kind]]`).
#[derive(Debug, Clone, Deserialize)]
pub struct KindSpec {
    pub name: String,
    pub blurb: String,
    pub weight: f64,
    pub ly: (f64, f64),
    pub gap: String,
    pub voids: f64,
    pub boulder: f64,
    pub roughness: f64,
    pub temperature_k: f64,
    /// Odds of each core rung (Iron, Nickel, ...).
    pub cores: Vec<f64>,
    /// Its rocks: material, weight, "small" for ones that never come big ("" otherwise).
    pub rock: Vec<(String, f64, String)>,
}

impl Campaign {
    pub fn load(data: &Path) -> Result<Campaign, String> {
        let p = data.join("campaign.toml");
        let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut c: Campaign = toml::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
        // The hulls' own entries (data/hulls/*.toml `[[meta]]`), in their order after the Forge's.
        if let Ok(rd) = std::fs::read_dir(data.join("hulls")) {
            let mut files: Vec<std::path::PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
            files.sort();
            let mut more = Vec::new();
            for f in files {
                let t = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                let h: HullMeta = toml::from_str(&t).map_err(|e| format!("{}: {e}", f.display()))?;
                let kind = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                for mut u in h.meta {
                    if u.hull.is_empty() {
                        u.hull = kind.clone();
                    }
                    // (A hull's own unlock comes after the haulers, as Benjamin laid the early
                    // steps out on 29 Dec: cutter upgrades, the Forge, the storage ship, haulers,
                    // then the hulls.)
                    if u.after.is_empty() && u.branch == "HULLS" && u.key == kind {
                        u.after = vec!["haulers".to_string()];
                    }
                    more.push(u);
                }
            }
            more.sort_by(|a, b| a.order.total_cmp(&b.order));
            for u in more {
                if c.upgrade.iter().any(|x| x.key == u.key) {
                    return Err(format!("data/hulls: upgrade \"{}\" twice", u.key));
                }
                c.upgrade.push(u);
            }
        }
        Ok(c)
    }

    pub fn upgrade(&self, key: &str) -> Option<&UpgradeSpec> {
        self.upgrade.iter().find(|u| u.key == key)
    }

    /// The grade for an estimated run (s, the fleet's strength already counted): the first bound
    /// it is under.
    pub fn grade(&self, eta_s: f64) -> String {
        let m = eta_s / 60.0;
        self.grades.iter().find(|(_, b)| m < *b).or(self.grades.last()).map(|g| g.0.clone()).unwrap_or_default()
    }
}

// ---- What a run brought home (from the simulation, at its end) ----

/// A run's record, as the simulation knew it when the swarm left (`Sim::run_report`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RunReport {
    pub body: String,
    pub seed: u64,
    pub radius_m: f64,
    /// The run's length to the swarm's going (game s) and when the core was taken.
    pub game_s: f64,
    pub core_s: f64,
    /// The core: "Iron core", its material, rung, mass (kg) and worth.
    pub core: String,
    pub core_material: String,
    pub core_tier: u32,
    pub core_kg: f64,
    pub core_value: f64,
    /// All the swarm's mass as it left (kg, physical), the core in it; the energy it left with (E,
    /// lost). The credit its materials' multipliers added (kg of credited mass, not matter).
    pub haul_kg: f64,
    /// What the swarm had no room to carry home and left behind (kg).
    pub left_kg: f64,
    pub bonus_kg: f64,
    pub energy_lost: f64,
    /// Of the body: the share eaten.
    pub eaten: f64,
    pub cutters_built: u64,
    pub haulers_built: u64,
    pub crushed: u64,
    pub burned: u64,
    pub starved: u64,
    pub worn_out: u64,
    /// The run's highs: cutters at work, cargo ships, energy barges.
    pub peak_cutters: u64,
    pub peak_cargo: u64,
    pub peak_barges: u64,
    /// Upgrades researched, by branch; research spent (kg, E).
    pub research: BTreeMap<String, u32>,
    pub research_kg: f64,
    pub research_e: f64,
    /// The furnace ship: energy made (E) and fuel burnt (kg); seconds browned out.
    pub energy_made: f64,
    pub fuel_kg: f64,
    pub brownout_s: f64,
    /// Everything gathered, by material and by element (kg).
    pub materials: BTreeMap<String, f64>,
    pub elements: BTreeMap<String, f64>,
    /// What the swarm brought home to break down: its machines by kind, and the parts left in
    /// stock by name.
    pub units: BTreeMap<String, u64>,
    pub parts: BTreeMap<String, u64>,
    /// The materials the body could hold that the swarm never gathered (the Hoard's catalogue shows
    /// them dimmed: Benjamin, 23 Dec, "darker entries for materials that got missed during rounds").
    pub missed: Vec<String>,
    /// What the shepherds towed straight home, by material (kg): never in `haul_kg`, never
    /// pulsed (Benjamin, 28 Dec: "cashing in the material 1 for 1 back home").
    pub towed: BTreeMap<String, f64>,
}

/// A run in the book: its report and what became of it.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RunRecord {
    /// The kind of body, the distance (LY), the estimate and grade it was offered with (none for
    /// the first meal).
    pub kind: String,
    pub ly: f64,
    pub eta_s: f64,
    pub grade: String,
    /// The pulse's share and mass (kg), and what reached the hold (kg).
    pub pulse_share: f64,
    pub pulse_kg: f64,
    pub home_kg: f64,
    /// The stardate it came home (days since the epoch) and the real time (s since 1970).
    pub day_home: f64,
    pub ended: u64,
    pub report: RunReport,
}

/// A core kept in the vault (never pulsed, never spent as mass).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CoreHeld {
    pub name: String,
    pub tier: u32,
    pub kg: f64,
    pub value: f64,
    pub body: String,
}

/// A body offered, and once chosen, the expedition's target (src/targets.rs makes them).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Target {
    /// Its designation ("3127 KD7"), kind, seed and size.
    pub name: String,
    pub kind: String,
    pub seed: u64,
    pub radius_m: f64,
    pub core_tier: u32,
    pub core_radius_m: f64,
    /// How far from home (LY).
    pub ly: f64,
    /// As the survey shows it: the estimate (s: low, middle, high) and the grade.
    pub eta_s: (f64, f64, f64),
    pub grade: String,
}

/// An expedition under way.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Away {
    pub target: Target,
    /// When it left home (days since the epoch) and what it took (kg: the starter load and its pulse).
    pub left_day: f64,
    pub took_kg: f64,
}

/// A trip, for the screen: from one stardate to another, so far, with this pulse.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trip {
    pub from_day: f64,
    pub to_day: f64,
    pub ly: f64,
    pub warp: f64,
    pub pulse_share: f64,
    pub pulse_kg: f64,
    /// What arrives (kg): home, what reached the hold; outward, the starter load.
    pub arrive_kg: f64,
}

// ---- The book ----

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Master {
    /// The book's form (2: one book by material, 23 Dec).
    pub version: u32,
    /// The playthrough's seed: its first stardate, its home in the galaxy, its offers.
    pub seed: u64,
    /// The galaxy it plays in (its seed: `Campaign::galaxy_for`).
    pub galaxy: u64,
    /// The first stardate: its year and day of the year (0-based).
    pub epoch_year: u32,
    pub epoch_day: f64,
    /// Days since then (the home frame).
    pub days: f64,
    /// Real seconds of play with the game running (the 100-hour playthrough's clock: Benjamin,
    /// 31 Dec 2026), counted by the game.
    pub played_s: f64,
    /// Runs the home AI chose (cruise).
    pub auto_runs: u32,
    /// The Evolutionary Accelerator's placeholder lottery (Benjamin, 31 Dec 2026: "a placeholder
    /// lottery system that can cut a run by up to 25 percent when fully utilized"; wins permanent
    /// for the galaxy; nothing depends on it): spins taken and mutations that took hold.
    pub spins: u32,
    pub luck: u32,
    /// Held at home, by material (kg): the hoard.
    pub hold: BTreeMap<String, f64>,
    /// Gathered over every run, by material and by element (kg; before the pulse).
    pub gathered: BTreeMap<String, f64>,
    pub elements: BTreeMap<String, f64>,
    /// The machines and parts every run brought home to break down, by name (counted).
    pub parts: BTreeMap<String, u64>,
    pub units: BTreeMap<String, u64>,
    /// Materials a body held that its run never gathered, by name: in how many rounds.
    pub missed: BTreeMap<String, u32>,
    /// Built into the city by the Forge (kg), sent out with expeditions (kg), burnt by pulses (kg).
    pub built_kg: f64,
    pub sent_kg: f64,
    pub pulsed_kg: f64,
    /// Cores in the vault; core value unspent, and spent.
    pub cores: Vec<CoreHeld>,
    pub core_value: f64,
    pub spent_cores: f64,
    /// Whole cores spent (an upgrade's `core_n`): the cores held less these can still pay.
    pub spent_core_n: u32,
    /// The Forge's upgrades bought, by key.
    pub levels: BTreeMap<String, u32>,
    /// Light-years travelled and jumps made.
    pub ly: f64,
    pub jumps: u32,
    pub run: Vec<RunRecord>,
    pub away: Option<Away>,
}

fn take_share(hold: &mut BTreeMap<String, f64>, kg: f64) {
    let total: f64 = hold.values().sum();
    if total <= 0.0 || kg <= 0.0 {
        return;
    }
    let k = (1.0 - kg / total).max(0.0);
    for v in hold.values_mut() {
        *v *= k;
    }
}

impl Master {
    pub const VERSION: u32 = 2;

    /// A new playthrough: its first stardate drawn from its seed.
    pub fn new(seed: u64, camp: &Campaign) -> Master {
        let h = crate::noise::hash(seed, 41, 7, 0xDA7E);
        let span = camp.stardate.year_max.saturating_sub(camp.stardate.year_min).max(1) as u64;
        let year = camp.stardate.year_min + (h % span) as u32;
        let day = (crate::noise::unit(crate::noise::hash(seed, 3, 11, 0xDA7E)) * 365.0).floor();
        Master { version: Self::VERSION, seed, epoch_year: year, epoch_day: day, galaxy: camp.galaxy_for(seed), ..Default::default() }
    }

    /// The book at `path`, or a new playthrough (its seed from the clock) if there is none or it
    /// is an older form (renamed aside, `.old.toml`: saves are rebuilt at the end).
    pub fn load_or_new(path: &Path, camp: &Campaign) -> Master {
        if let Ok(t) = std::fs::read_to_string(path) {
            match toml::from_str::<Master>(&t) {
                Ok(mut m) if m.version == Self::VERSION && m.seed != 0 => {
                    if m.galaxy == 0 {
                        m.galaxy = camp.galaxy_for(m.seed);
                    }
                    return m;
                }
                _ => {
                    let _ = std::fs::rename(path, path.with_extension("old.toml"));
                }
            }
        }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) | 1;
        Master::new(seed, camp)
    }

    pub fn load(path: &Path) -> Option<Master> {
        let t = std::fs::read_to_string(path).ok()?;
        toml::from_str::<Master>(&t).ok().filter(|m| m.version == Self::VERSION && m.seed != 0)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, format!("# The master swarm's book (dft-sim src/master.rs): every run, every kilogram.\n{text}")).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The stardate `days` after the epoch: year, day of the year (1-based) and hour.
    pub fn date_at(&self, days: f64) -> (u32, u32, u32) {
        let t = self.epoch_day + days.max(0.0);
        let years = (t / YEAR_DAYS).floor();
        let rem = t - years * YEAR_DAYS;
        let day = rem.floor();
        let hour = ((rem - day) * 24.0).floor();
        (self.epoch_year + years as u32, day as u32 + 1, hour as u32)
    }

    pub fn date(&self) -> (u32, u32, u32) {
        self.date_at(self.days)
    }

    /// Mass held (kg) and the city's (held and built).
    pub fn mass_kg(&self) -> f64 {
        self.hold.values().sum()
    }

    pub fn city_kg(&self) -> f64 {
        self.mass_kg() + self.built_kg
    }

    /// The fleet's strength: the base and what the upgrades add.
    pub fn strength(&self, camp: &Campaign) -> f64 {
        camp.offer.strength + camp.upgrade.iter().map(|u| u.strength * self.level(&u.key) as f64).sum::<f64>()
    }

    pub fn level(&self, key: &str) -> u32 {
        self.levels.get(key).copied().unwrap_or(0)
    }

    pub fn warp(&self, camp: &Campaign) -> f64 {
        camp.warp.base + camp.warp.step * self.level("warp") as f64
    }

    /// Speed in units of c: warp^3 (warp 1, light speed).
    pub fn speed_c(&self, camp: &Campaign) -> f64 {
        self.warp(camp).powi(3)
    }

    /// The pulse's share of the mass for a trip of `ly`.
    pub fn pulse_share(&self, camp: &Campaign, ly: f64) -> f64 {
        let p = &camp.pulse;
        let d = (ly / p.ref_ly.max(1e-9)).max(0.0).powf(p.dist_exp);
        (p.share * d).min(p.most) * p.keep.powi(self.level("pulse") as i32)
    }

    /// Days in the home frame a trip of `ly` takes.
    pub fn trip_days(&self, camp: &Campaign, ly: f64) -> f64 {
        ly * YEAR_DAYS / self.speed_c(camp).max(1e-9)
    }

    /// A run brought home: the core into the vault, the pulse burnt, the rest held by material.
    pub fn finish_run(&mut self, camp: &Campaign, report: RunReport) -> Trip {
        let away = self.away.take();
        let (ly, kind, eta_s, grade) = match &away {
            Some(a) => (a.target.ly, a.target.kind.clone(), a.target.eta_s.1, a.target.grade.clone()),
            None => (camp.first_ly, String::new(), 0.0, String::new()),
        };
        let from_day = self.days + report.game_s / 86400.0;
        let to_day = from_day + self.trip_days(camp, ly);
        let core_kg = report.core_kg.min(report.haul_kg).max(0.0);
        if report.core_kg > 0.0 {
            self.cores.push(CoreHeld { name: report.core.clone(), tier: report.core_tier, kg: core_kg, value: report.core_value, body: report.body.clone() });
            self.core_value += report.core_value;
        }
        let net = (report.haul_kg - core_kg).max(0.0);
        let share = self.pulse_share(camp, ly);
        let pulse = net * share;
        let mut home = net - pulse;
        // What came home, in the proportions gathered (the core's own matter in the vault).
        let mut mix = report.materials.clone();
        if let Some(v) = mix.get_mut(&report.core_material) {
            *v = (*v - core_kg).max(0.0);
        }
        let total: f64 = mix.values().sum();
        if total > 0.0 {
            for (m, kg) in &mix {
                *self.hold.entry(m.clone()).or_default() += home * kg / total;
            }
        } else if home > 0.0 {
            *self.hold.entry("rubble".to_string()).or_default() += home;
        }
        for (m, kg) in &report.materials {
            *self.gathered.entry(m.clone()).or_default() += kg;
        }
        // The shepherds' spheres: towed home whole, one for one, no pulse.
        for (m, kg) in &report.towed {
            *self.hold.entry(m.clone()).or_default() += kg;
            *self.gathered.entry(m.clone()).or_default() += kg;
            home += kg;
        }
        for (e, kg) in &report.elements {
            *self.elements.entry(e.clone()).or_default() += kg;
        }
        for (k, n) in &report.parts {
            *self.parts.entry(k.clone()).or_default() += n;
        }
        for (k, n) in &report.units {
            *self.units.entry(k.clone()).or_default() += n;
        }
        for k in &report.missed {
            *self.missed.entry(k.clone()).or_default() += 1;
        }
        self.pulsed_kg += pulse;
        self.days = to_day;
        self.ly += ly;
        self.jumps += 1;
        let ended = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        self.run.push(RunRecord { kind, ly, eta_s, grade, pulse_share: share, pulse_kg: pulse, home_kg: home, day_home: to_day, ended, report });
        Trip { from_day, to_day, ly, warp: self.warp(camp), pulse_share: share, pulse_kg: pulse, arrive_kg: home }
    }

    /// What sending a starter swarm of `starter_kg` to `target` takes from the hold: the load and
    /// its outward pulse.
    pub fn launch_cost(&self, camp: &Campaign, target: &Target, starter_kg: f64) -> (f64, f64) {
        let pulse = starter_kg * self.pulse_share(camp, target.ly) / (1.0 - self.pulse_share(camp, target.ly)).max(0.1);
        (starter_kg, pulse)
    }

    /// A new starter swarm sent to `target`: its load and pulse taken from the hold, the clock run on.
    pub fn launch(&mut self, camp: &Campaign, target: Target, starter_kg: f64) -> Result<Trip, String> {
        let (load, pulse) = self.launch_cost(camp, &target, starter_kg);
        let took = load + pulse;
        if took > self.mass_kg() + 1e-6 {
            return Err(format!("the master swarm holds {:.0} t; the starter swarm takes {:.0} t", self.mass_kg() / 1000.0, took / 1000.0));
        }
        take_share(&mut self.hold, took);
        self.sent_kg += load;
        self.pulsed_kg += pulse;
        let from_day = self.days;
        let to_day = from_day + self.trip_days(camp, target.ly);
        self.days = to_day;
        self.ly += target.ly;
        self.jumps += 1;
        let ly = target.ly;
        self.away = Some(Away { target, left_day: from_day, took_kg: took });
        Ok(Trip { from_day, to_day, ly, warp: self.warp(camp), pulse_share: self.pulse_share(camp, ly), pulse_kg: pulse, arrive_kg: load })
    }

    /// The next level of an upgrade: its cost (kg, core value), or None at its most.
    pub fn cost(&self, camp: &Campaign, key: &str) -> Option<(f64, f64)> {
        let u = camp.upgrade(key)?;
        let l = self.level(key);
        if l >= u.max {
            return None;
        }
        let g = u.growth.powi(l as i32);
        Some((u.kg * g, u.cores * g))
    }

    /// Whole cores not yet spent.
    pub fn cores_free(&self) -> u32 {
        (self.cores.len() as u32).saturating_sub(self.spent_core_n)
    }

    /// The whole cores the next level of an upgrade costs.
    pub fn cost_n(&self, camp: &Campaign, key: &str) -> u32 {
        camp.upgrade(key).map_or(0, |u| (u.core_n * u.growth.powi(self.level(key) as i32)).round() as u32)
    }

    /// The Forge's AI module (Benjamin, 31 Dec 2026: "Maybe the player wants you to recommend meta
    /// choices"): the tree's order, first levels before second levels (buying every level of one
    /// before the next saved for Warp coils 3 while the furnace upgrades waited, 30 Dec); the
    /// first in line bought if it can be paid for keeping `reserve_kg` back, again until it can't.
    /// Returns what was bought (names, with levels).
    pub fn auto_shop(&mut self, camp: &Campaign, reserve_kg: f64) -> Vec<String> {
        let mut bought = Vec::new();
        for _ in 0..500 {
            let mut c: Vec<&UpgradeSpec> = camp.upgrade.iter().filter(|u| self.level(&u.key) < u.max && self.can_reach(camp, &u.key)).collect();
            c.sort_by(|x, y| self.level(&x.key).cmp(&self.level(&y.key)).then(x.order.total_cmp(&y.order)));
            let Some(u) = c.first() else { break };
            let Some((kg, cores)) = self.cost(camp, &u.key) else { break };
            if kg > self.mass_kg() - reserve_kg || cores > self.core_value + 1e-9 || self.cost_n(camp, &u.key) > self.cores_free() {
                break;
            }
            let (key, name, max) = (u.key.clone(), u.name.clone(), u.max);
            let lv = self.level(&key) + 1;
            if self.buy(camp, &key).is_err() {
                break;
            }
            bought.push(if max > 1 { format!("{name} {lv}") } else { name });
        }
        bought
    }

    /// Buy an upgrade's next level: its mass built from the hold into the city, its core value spent.
    pub fn buy(&mut self, camp: &Campaign, key: &str) -> Result<(), String> {
        let (kg, cores) = self.cost(camp, key).ok_or("at its most")?;
        if !self.can_reach(camp, key) {
            return Err("not yet".into());
        }
        let n = self.cost_n(camp, key);
        if kg > self.mass_kg() + 1e-6 || cores > self.core_value + 1e-9 || n > self.cores_free() {
            return Err("not enough".into());
        }
        self.spent_core_n += n;
        take_share(&mut self.hold, kg);
        self.built_kg += kg;
        self.core_value -= cores;
        self.spent_cores += cores;
        *self.levels.entry(key.to_string()).or_default() += 1;
        Ok(())
    }

    /// Whether an upgrade's prerequisites are bought.
    pub fn can_reach(&self, camp: &Campaign, key: &str) -> bool {
        camp.upgrade(key).is_some_and(|u| u.after.iter().all(|a| self.level(a) > 0))
    }

    /// The upgrades' changes to the starter swarm's economy, as the economy change "meta"
    /// records it ("path+=value;..."; replay.rs applies it), so replays make the same.
    pub fn economy_overlay(&self, camp: &Campaign) -> String {
        let mut add: BTreeMap<String, f64> = BTreeMap::new();
        for u in &camp.upgrade {
            let l = self.level(&u.key) as f64;
            if l > 0.0 {
                for (path, v) in &u.economy {
                    *add.entry(path.clone()).or_default() += v * l;
                }
            }
        }
        // (The Accelerator's mutations: the cutters fly and cut faster by what takes the cut off a
        // run, their levers' factors raised.)
        if self.luck > 0 {
            let f = 1.0 / (1.0 - self.luck_cut()) - 1.0;
            for p in ["cutter_levers.speed", "cutter_levers.cut_speed"] {
                *add.entry(p.to_string()).or_default() += f;
            }
        }
        let mut set: BTreeMap<String, f64> = BTreeMap::new();
        for u in &camp.upgrade {
            if self.level(&u.key) > 0 {
                for (path, v) in &u.set {
                    set.insert(path.clone(), *v);
                }
            }
        }
        // (Sets first, adds over them: an unlock that turns research on at a rate, then levels
        // that add to the rate.)
        set.iter().map(|(p, v)| format!("{p}={v}")).chain(add.iter().map(|(p, v)| format!("{p}+={v}"))).collect::<Vec<_>>().join(";")
    }

    /// The next spin's price (core value): 20, each next 1.25 times the last. (At the model's 5 and
    /// x1.35, a cruise off screen spun 14 times by its second body, 1 Jan: the game's cores are
    /// worth about ten times the model's early on.)
    pub fn spin_cost(&self) -> f64 {
        20.0 * 1.25f64.powi(self.spins as i32)
    }

    /// Spin the Evolutionary Accelerator: its price paid; seven times in ten a mutation takes
    /// hold (drawn from the book's seed, so the same book spins the same). True if it took.
    pub fn spin(&mut self) -> Result<bool, String> {
        let cost = self.spin_cost();
        if cost > self.core_value + 1e-9 {
            return Err("not enough core value".into());
        }
        self.core_value -= cost;
        self.spent_cores += cost;
        self.spins += 1;
        let took = crate::noise::unit(crate::noise::hash(self.seed, self.spins as i64, 0, 0x5_91A)) < 0.7;
        if took {
            self.luck += 1;
        }
        Ok(took)
    }

    /// What the mutations take off a run's time: up to a quarter, about 63% of it by 12.
    pub fn luck_cut(&self) -> f64 {
        0.25 * (1.0 - (-(self.luck as f64) / 12.0).exp())
    }

    /// The seed the next offer is drawn from.
    pub fn offer_seed(&self) -> u64 {
        crate::noise::hash(self.seed, self.run.len() as i64, 0, 0x0FFE)
    }
}

/// The starter swarm's load (kg) in an economy: its seed, its cutters, the furnace ship's fuel.
pub fn starter_kg(eco: &crate::economy::Economy) -> f64 {
    // (Fuel only for a furnace ship or an Accumulator that burns it.)
    let fuel = if eco.furnace.enabled || eco.accumulator.drop && eco.accumulator.enabled { eco.accumulator.start_fuel.values().sum::<f64>() } else { 0.0 };
    eco.arrival.seed_kg + eco.seed_swarm.start_harvesters as f64 * eco.harvester.mass_cost + fuel
}

/// Apply a "meta" economy change ("path+=value;...") to an economy file's tables before it is read.
pub fn apply_overlay(v: &mut toml::Value, overlay: &str) {
    for part in overlay.split(';') {
        // ("path += x" adds, the master swarm's upgrades; "path *= x" multiplies and "path = x"
        // sets, for the economy sweeps.)
        let (path, val, op) = if let Some((p, v)) = part.split_once("+=") {
            (p, v, '+')
        } else if let Some((p, v)) = part.split_once("*=") {
            (p, v, '*')
        } else if let Some((p, v)) = part.split_once('=') {
            (p, v, '=')
        } else {
            continue;
        };
        let Ok(add) = val.trim().parse::<f64>() else { continue };
        let mut at = &mut *v;
        let keys: Vec<&str> = path.trim().split('.').collect();
        for (i, k) in keys.iter().enumerate() {
            let Some(t) = at.as_table_mut() else { break };
            if i + 1 == keys.len() {
                // (A switch: any non-zero value turns it on ("hulls.tiller.enabled = 1"); the meta
                // tree's unlocks.)
                if let Some(toml::Value::Boolean(b)) = t.get(*k) {
                    let on = match op {
                        '+' => *b || add != 0.0,
                        '*' => *b && add != 0.0,
                        _ => add != 0.0,
                    };
                    t.insert(k.to_string(), toml::Value::Boolean(on));
                    break;
                }
                let now = t.get(*k).and_then(|x| x.as_float().or(x.as_integer().map(|n| n as f64))).unwrap_or(0.0);
                // (A new key with a whole value goes in as an integer, so counts deserialize.)
                let was_int = t.get(*k).map_or(op == '=' && add.fract() == 0.0, |x| x.is_integer());
                let x = match op {
                    '*' => now * add,
                    '=' => add,
                    _ => now + add,
                };
                t.insert(k.to_string(), if was_int { toml::Value::Integer(x.round() as i64) } else { toml::Value::Float(x) });
                break;
            }
            at = t.entry(k.to_string()).or_insert_with(|| toml::Value::Table(Default::default()));
        }
    }
}

// ---- The run's report, from the simulation ----

impl crate::swarm::Sim {
    /// What the run did, for the master swarm's book: taken as the swarm leaves.
    pub fn run_report(&self) -> RunReport {
        let p = &self.world.planet;
        let mats = &p.mats;
        let mut materials = BTreeMap::new();
        let mut elements: BTreeMap<String, f64> = BTreeMap::new();
        for (m, &kg) in self.collected_mats.iter().enumerate() {
            if kg <= 0.0 {
                continue;
            }
            let mat = mats.get(m as crate::materials::MatId);
            *materials.entry(mat.name.clone()).or_default() += kg;
            for (s, f) in &mat.composition {
                *elements.entry(s.clone()).or_default() += kg * f;
            }
        }
        let mut research: BTreeMap<String, u32> = BTreeMap::new();
        for &(_, b, _, _) in &self.research.done {
            if let Some(br) = self.eco.research.branch.get(b) {
                *research.entry(br.name.clone()).or_default() += 1;
            }
        }
        let core = p.core.as_ref();
        let prize = self.prize.as_ref();
        let ex = &self.exit;
        // The haul in kilograms: the swarm's mass is credited (kg times each material's
        // multiplier); the ledger's bonus share is taken off (the accuracy critic, 23 Dec: "The
        // book takes credited value home as matter").
        let l = &self.world.ledger;
        let physical = if l.credited > 0.0 { (1.0 - l.bonus / l.credited).clamp(0.05, 1.0) } else { 1.0 };
        let mut credited = if ex.haul_kg > 0.0 { ex.haul_kg } else { self.mass.max(0.0) };
        let had = credited;
        // (What the swarm can carry home: its own body's share and its cargo ships' holds; the
        // rest is left behind.)
        if self.eco.seed_swarm.carry_kg > 0.0 {
            // (The holds as they were before the exit broke the ships down.)
            let holds = if self.eco.storage.enabled { self.storage_cap().max(ex.home_units[2] as f64 * self.eco.storage.ship_kg * self.rmult("cargo.hold")) } else { 0.0 };
            credited = credited.min(self.eco.seed_swarm.carry_kg + holds);
        }
        let names = ["CUTTERS", "HAULERS", "CARGO SHIPS", "ENERGY BARGES", "FURNACE SHIPS"];
        let units: BTreeMap<String, u64> = names.iter().zip(ex.home_units).filter(|(_, n)| *n > 0).map(|(k, n)| (k.to_string(), n as u64)).collect();
        let parts: BTreeMap<String, u64> = self.eco.recipe.part.iter().zip(&self.parts.n).filter(|(_, n)| **n > 0).map(|(k, n)| (k.name.clone(), *n)).collect();
        RunReport {
            body: p.spec.name.clone(),
            seed: p.spec.seed,
            radius_m: p.radius,
            game_s: self.time(),
            core_s: prize.and_then(|x| x.harvested_at).unwrap_or(0.0),
            core: prize.map_or(String::new(), |x| x.name.clone()),
            core_material: core.map_or(String::new(), |c| c.material.clone()),
            core_tier: core.map_or(0, |c| c.tier as u32),
            core_kg: prize.map_or(0.0, |x| x.mass_kg),
            core_value: prize.map_or(0.0, |x| x.value),
            haul_kg: credited * physical,
            left_kg: (had - credited).max(0.0) * physical,
            bonus_kg: credited * (1.0 - physical),
            energy_lost: ex.energy_lost,
            eaten: self.consumed_share(),
            cutters_built: self.harvesters_built,
            haulers_built: self.haulers_built,
            crushed: self.crushed,
            burned: self.burned,
            starved: self.starved,
            worn_out: self.recycled,
            peak_cutters: prize.map_or(0, |x| x.peak[0]),
            peak_cargo: prize.map_or(0, |x| x.peak[1]),
            peak_barges: prize.map_or(0, |x| x.peak[2]),
            research,
            research_kg: self.research.spent.0,
            research_e: self.research.spent.1,
            energy_made: self.furnace.made_e,
            fuel_kg: self.furnace.burnt_kg,
            brownout_s: self.brownout_ticks as f64 * self.eco.tick_s,
            missed: {
                // (What the body could hold, less what was gathered of it: open space aside.)
                let can = p.possible_materials();
                (0..mats.len())
                    .filter(|&m| can.get(m).copied().unwrap_or(false) && m as crate::materials::MatId != crate::materials::VACUUM)
                    .map(|m| mats.get(m as crate::materials::MatId).name.clone())
                    .filter(|n| materials.get(n).copied().unwrap_or(0.0) < 1.0)
                    .collect()
            },
            materials,
            elements,
            units,
            parts,
            towed: self.towed_home(),
        }
    }
}

// ---- The Archive: the statistics, from the book ----

fn t(kg: f64) -> String {
    if kg >= 1e9 {
        format!("{:.2} MT", kg / 1e9)
    } else if kg >= 1e6 {
        format!("{:.1} KT", kg / 1e6)
    } else {
        format!("{:.0} T", kg / 1e3)
    }
}

fn clock(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

fn num(n: f64) -> String {
    let n = n.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

impl Master {
    /// The statistics the Archive shows, by section: (label, value) in the game's terse voice.
    pub fn stats(&self) -> Vec<(String, Vec<(String, String)>)> {
        let r = &self.run;
        let sum = |f: &dyn Fn(&RunReport) -> f64| -> f64 { r.iter().map(|x| f(&x.report)).sum() };
        let most = |f: &dyn Fn(&RunReport) -> f64| -> f64 { r.iter().map(|x| f(&x.report)).fold(0.0, f64::max) };
        let (y, d, h) = self.date();
        let (y0, d0, _) = self.date_at(0.0);
        let mut out = Vec::new();
        out.push((
            "THE LONG WAY".to_string(),
            vec![
                ("STARDATE".into(), format!("{y}.{d:03}  {h:02}H")),
                ("FIRST MEAL".into(), format!("{y0}.{d0:03}")),
                ("YEARS PASSED".into(), format!("{:.2}", self.days / YEAR_DAYS)),
                ("LIGHT-YEARS".into(), format!("{:.2}", self.ly)),
                ("JUMPS".into(), num(self.jumps as f64)),
                ("EXPEDITIONS".into(), num(r.len() as f64)),
                ("TIME FEEDING".into(), clock(sum(&|x| x.game_s))),
                ("HOURS PLAYED".into(), format!("{:.1}", self.played_s / 3600.0)),
                ("UPGRADES BOUGHT".into(), num(self.levels.values().map(|&l| l as f64).sum())),
                ("RUNS THE SWARM CHOSE".into(), num(self.auto_runs as f64)),
            ],
        ));
        let fastest = r.iter().filter(|x| x.report.core_s > 0.0).map(|x| x.report.core_s).fold(f64::INFINITY, f64::min);
        let slowest = r.iter().map(|x| x.report.core_s).fold(0.0, f64::max);
        let order = ["F", "D", "C", "B", "A", "S", "S+", "S++"];
        let best = r.iter().filter_map(|x| order.iter().position(|g| *g == x.grade)).max().map(|i| order[i].to_string()).unwrap_or("-".into());
        out.push((
            "MASS".to_string(),
            vec![
                ("EATEN".into(), t(sum(&|x| x.haul_kg))),
                ("HELD".into(), t(self.mass_kg())),
                ("BUILT INTO THE CITY".into(), t(self.built_kg)),
                ("SENT OUT".into(), t(self.sent_kg)),
                ("BURNT BY PULSES".into(), t(self.pulsed_kg)),
                ("BIGGEST HAUL".into(), t(most(&|x| x.haul_kg))),
            ],
        ));
        let mut tiers: BTreeMap<String, u32> = BTreeMap::new();
        for c in &self.cores {
            *tiers.entry(c.name.to_uppercase()).or_default() += 1;
        }
        let mut cores = vec![
            ("CORES TAKEN".into(), num(self.cores.len() as f64)),
            ("CORE VALUE HELD".into(), format!("{:.1}", self.core_value)),
            ("CORE VALUE SPENT".into(), format!("{:.1}", self.spent_cores)),
            ("FASTEST CORE".into(), if fastest.is_finite() { clock(fastest) } else { "-".into() }),
            ("SLOWEST CORE".into(), if slowest > 0.0 { clock(slowest) } else { "-".into() }),
            ("BEST GRADE BEATEN".into(), best),
        ];
        for (k, n) in tiers {
            cores.push((k, num(n as f64)));
        }
        out.push(("CORES".to_string(), cores));
        out.push((
            "SWARM".to_string(),
            vec![
                ("CUTTERS BUILT".into(), num(sum(&|x| x.cutters_built as f64))),
                ("MOST AT ONCE".into(), num(most(&|x| x.peak_cutters as f64))),
                ("CRUSHED".into(), num(sum(&|x| x.crushed as f64))),
                ("BURNED".into(), num(sum(&|x| x.burned as f64))),
                ("STARVED".into(), num(sum(&|x| x.starved as f64))),
                ("WORN OUT".into(), num(sum(&|x| x.worn_out as f64))),
                ("HAULERS BUILT".into(), num(sum(&|x| x.haulers_built as f64))),
                ("CARGO SHIPS, MOST".into(), num(most(&|x| x.peak_cargo as f64))),
                ("BARGES, MOST".into(), num(most(&|x| x.peak_barges as f64))),
            ],
        ));
        let mut res: BTreeMap<String, u32> = BTreeMap::new();
        for x in r {
            for (b, n) in &x.report.research {
                *res.entry(b.to_uppercase()).or_default() += n;
            }
        }
        let mut research = vec![
            ("UPGRADES".into(), num(res.values().sum::<u32>() as f64)),
            ("SPENT".into(), format!("{}  {} E", t(sum(&|x| x.research_kg)), num(sum(&|x| x.research_e)))),
        ];
        for (b, n) in res {
            research.push((b, num(n as f64)));
        }
        out.push(("RUN TREES".to_string(), research));
        out.push((
            "POWER".to_string(),
            vec![
                ("ENERGY MADE".into(), format!("{} E", num(sum(&|x| x.energy_made)))),
                ("FUEL BURNT".into(), t(sum(&|x| x.fuel_kg))),
                ("LOST TO THE DARK".into(), format!("{} E", num(sum(&|x| x.energy_lost)))),
                ("BROWNOUTS".into(), clock(sum(&|x| x.brownout_s))),
            ],
        ));
        let common = self.gathered.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(k, _)| k.to_uppercase()).unwrap_or("-".into());
        let rare = self.elements.iter().filter(|(_, kg)| **kg > 0.0).min_by(|a, b| a.1.total_cmp(b.1)).map(|(k, kg)| format!("{} {}", k.to_uppercase(), t(*kg))).unwrap_or("-".into());
        let mut bodies: Vec<String> = r.iter().map(|x| x.report.body.to_uppercase()).collect();
        bodies.dedup();
        out.push((
            "MATTER".to_string(),
            vec![
                ("MATERIALS FOUND".into(), num(self.gathered.len() as f64)),
                ("ELEMENTS FOUND".into(), num(self.elements.values().filter(|&&k| k > 0.0).count() as f64)),
                ("COMMONEST".into(), common),
                ("RAREST ELEMENT".into(), rare),
                ("BODIES EATEN".into(), num(bodies.len() as f64)),
                ("LAST".into(), bodies.last().cloned().unwrap_or("-".into())),
            ],
        ));
        out
    }
}
