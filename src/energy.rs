//! The energy grid: an economy of deltas with a reserve pool.
//!
//! Benjamin, 15 Dec 2026: "Energy is not a cumulative economy like mass is.
//! It's an economy of deltas with a usable reserve pool ... As long as you
//! produce more energy than you consume, you are good ... if enough damage is
//! done to your energy production, you go into the negative and everything
//! you produce starts eating the energy debt from your reserve pool. I want
//! energy to work like that, with producers and consumers."
//!
//! Every E the simulation makes goes through `Grid::make` with its source,
//! and every E it spends goes through `Grid::spend` with its use, so the
//! books say who makes and who spends. Each second the grid publishes
//! production and consumption per source and per use (E/s), and their
//! difference, the delta. The reserve (`Sim::energy`) is capped at `cap`.
//! What is made over a full reserve is wasted, and counted.
//!
//! Consumers that run by the second (upkeep, the fabricator, the factory's
//! bays, whose builds draw their cost over their build time as in Total
//! Annihilation) ask for energy and are paid what the reserve has
//! (`Grid::draw`). `stall` (0 to 1) is what they were paid over what they
//! asked in the last second (lump purchases left out), and each such
//! consumer works only the share it was paid for. (The accuracy critic, 15
//! Dec: a stall must bring spending into line with supply.)

/// Where energy comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The mother swarm's own trickle, always on (`seed_swarm.base_power`).
    Mother = 0,
    /// Processing what is delivered (`processing_energy_per_tonne`; off
    /// since the Accumulator, 15 Dec: "the swarm only consumes energy").
    Processing,
    /// Accumulators: matter burnt into energy, carried up in cells.
    Accumulator,
    /// Heat sinks: heat taken out of magma (`units.heatsink.power_per_tonne`).
    HeatSink,
    /// Cutters burning their own cargo to keep running (booked on both
    /// sides: made here, spent as upkeep).
    Cargo,
    /// Anything else (start-up grants, tools).
    Other,
    /// The furnace ship: the fuel bunker burnt with no Accumulator (src/units/furnace.rs).
    Furnace,
}
pub const SOURCES: usize = 7;
pub const SOURCE_NAMES: [&str; SOURCES] = ["mother swarm", "processing", "accumulators", "heat sinks", "cutters' cargo", "other", "furnace ship"];

/// What energy is spent on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Running costs, every second (`Sim::upkeep`).
    Upkeep = 0,
    /// Building cutters.
    Cutters,
    /// Building haulers.
    Haulers,
    /// Making parts.
    Parts,
    /// Refits in place.
    Refits,
    /// Ground units: tunnelers, openers, heat sinks, scouts, refiners.
    Units,
    /// The fuser (charges for sappers).
    Fuser,
    /// Research (the run tree, still to come).
    Research,
    /// Anything else.
    Other,
}
pub const USES: usize = 9;
pub const USE_NAMES: [&str; USES] = ["upkeep", "cutters", "haulers", "parts", "refits", "ground units", "fuser", "research", "other"];

/// The grid's books.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    /// The reserve's size (E): what is made beyond it is wasted.
    pub cap: f64,
    /// Energy still being digested from delivered mass (E): it comes in as
    /// processing over the next couple of minutes.
    pub digesting: f64,
    /// Made and spent so far this second, per source and per use (E).
    made: [f64; SOURCES],
    spent: [f64; USES],
    /// Asked for this second and not met (E): demand that found the reserve
    /// empty.
    short: f64,
    /// Asked and paid this second by the consumers that run by the second.
    asked: f64,
    paid: f64,
    wasted_now: f64,
    /// The last whole second's rates (E/s), per source and per use.
    pub made_rate: [f64; SOURCES],
    pub spent_rate: [f64; USES],
    /// Wasted over a full reserve in the last second (E/s).
    pub wasted_rate: f64,
    /// The share of demand that supply met in the last second (1: all of it).
    pub stall: f64,
    /// Since the start: made, spent, wasted, short (E).
    pub made_total: f64,
    pub spent_total: f64,
    pub wasted_total: f64,
    pub short_total: f64,
    /// Since the start, per source and per use (E). (Not saved: a run's books for the tools.)
    pub made_by: [f64; SOURCES],
    pub spent_by: [f64; USES],
}

impl Grid {
    pub fn new(cap: f64) -> Self {
        Grid { cap, digesting: 0.0, made: [0.0; SOURCES], spent: [0.0; USES], short: 0.0, asked: 0.0, paid: 0.0, wasted_now: 0.0, made_rate: [0.0; SOURCES], spent_rate: [0.0; USES], wasted_rate: 0.0, stall: 1.0, made_total: 0.0, spent_total: 0.0, wasted_total: 0.0, short_total: 0.0, made_by: [0.0; SOURCES], spent_by: [0.0; USES] }
    }

    /// Book `e` made by `s` (the caller adds it to the reserve).
    pub fn make(&mut self, s: Source, e: f64) {
        if e > 0.0 {
            self.made[s as usize] += e;
            self.made_by[s as usize] += e;
            self.made_total += e;
        }
    }

    /// Book `e` spent on `u` (the caller takes it from the reserve).
    pub fn spend(&mut self, u: Use, e: f64) {
        if e > 0.0 {
            self.spent[u as usize] += e;
            self.spent_by[u as usize] += e;
            self.spent_total += e;
        }
    }

    /// A consumer that runs by the second asked `asked` and was paid `paid`
    /// (taken from the reserve by the caller): booked as spent on `u`, and
    /// the rest as demand unmet.
    pub fn draw(&mut self, u: Use, asked: f64, paid: f64) {
        let paid = paid.max(0.0).min(asked.max(0.0));
        self.spend(u, paid);
        self.asked += asked.max(0.0);
        self.paid += paid;
        self.short(asked - paid);
    }

    /// Book demand that found the reserve empty.
    fn short(&mut self, e: f64) {
        if e > 0.0 {
            self.short += e;
            self.short_total += e;
        }
    }

    /// Book what was made over a full reserve.
    pub fn waste(&mut self, e: f64) {
        if e > 0.0 {
            self.wasted_now += e;
            self.wasted_total += e;
        }
    }

    /// Close a second: publish its rates, and the stall (the share of what
    /// was asked that was met).
    pub fn close_second(&mut self, secs: f64) {
        let k = 1.0 / secs.max(1e-9);
        for i in 0..SOURCES {
            self.made_rate[i] = self.made[i] * k;
        }
        for i in 0..USES {
            self.spent_rate[i] = self.spent[i] * k;
        }
        self.wasted_rate = self.wasted_now * k;
        self.stall = if self.asked > 0.0 { (self.paid / self.asked).clamp(0.0, 1.0) } else { 1.0 };
        self.asked = 0.0;
        self.paid = 0.0;
        self.made = [0.0; SOURCES];
        self.spent = [0.0; USES];
        self.short = 0.0;
        self.wasted_now = 0.0;
    }

    /// Production less consumption over the last second (E/s).
    pub fn delta(&self) -> f64 {
        self.made_rate.iter().sum::<f64>() - self.spent_rate.iter().sum::<f64>()
    }

    /// Everything that changes the simulation's course, for the state hash.
    pub fn hash_parts(&self) -> [u64; 4] {
        [self.cap.to_bits(), self.stall.to_bits(), self.short_total.to_bits(), self.digesting.to_bits()]
    }

    /// For saves: every number, in a fixed order.
    pub fn numbers(&self) -> Vec<f64> {
        let mut v = vec![self.cap, self.digesting, self.asked, self.paid, self.short, self.wasted_now, self.wasted_rate, self.stall, self.made_total, self.spent_total, self.wasted_total, self.short_total];
        v.extend_from_slice(&self.made);
        v.extend_from_slice(&self.spent);
        v.extend_from_slice(&self.made_rate);
        v.extend_from_slice(&self.spent_rate);
        v.extend_from_slice(&self.made_by);
        v.extend_from_slice(&self.spent_by);
        v
    }

    pub fn from_numbers(v: &[f64]) -> Option<Self> {
        // (Older saves lack the per-source and per-use totals: they start at nothing.)
        let short = 12 + 2 * SOURCES + 2 * USES;
        if v.len() != short && v.len() != short + SOURCES + USES {
            return None;
        }
        let mut g = Grid::new(v[0]);
        g.digesting = v[1];
        g.asked = v[2];
        g.paid = v[3];
        g.short = v[4];
        g.wasted_now = v[5];
        g.wasted_rate = v[6];
        g.stall = v[7];
        g.made_total = v[8];
        g.spent_total = v[9];
        g.wasted_total = v[10];
        g.short_total = v[11];
        let mut i = 12;
        g.made.copy_from_slice(&v[i..i + SOURCES]);
        i += SOURCES;
        g.spent.copy_from_slice(&v[i..i + USES]);
        i += USES;
        g.made_rate.copy_from_slice(&v[i..i + SOURCES]);
        i += SOURCES;
        g.spent_rate.copy_from_slice(&v[i..i + USES]);
        i += USES;
        if v.len() > i {
            g.made_by.copy_from_slice(&v[i..i + SOURCES]);
            i += SOURCES;
            g.spent_by.copy_from_slice(&v[i..i + USES]);
        }
        Some(g)
    }
}

/// The use a unit's build is booked to.
pub fn use_for_unit(u: crate::production::Unit) -> Use {
    match u {
        crate::production::Unit::Cutter => Use::Cutters,
        crate::production::Unit::Hauler => Use::Haulers,
        _ => Use::Units,
    }
}
