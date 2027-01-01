//! Recording a game's simulation, and replaying it exactly without the game
//! (8 Dec, Benjamin: iterate faster). Until then a test could not see what
//! the game had shown: the game builds its body its own way, sets the
//! simulation's view, zoom and budgets as the camera moves, and calls in
//! blasts at whatever tick its frames fall on; and a few kinds of work (a
//! countdown's crater worked out ahead, a blast's front, ground made ahead)
//! do as much a tick as the machine's clock allows, so the same blast came
//! out differently from run to run. A recording keeps:
//!
//! - what the body was built from (its file's text as used, seed, glamour);
//! - every input the game gave the simulation (`Input`), with the tick it
//!   came before;
//! - every answer the clock gave a paced piece of work (`Sim::paced`: "still
//!   time for more this tick?"), in order;
//! - the simulation's state hash every HASH_EVERY ticks.
//!
//! Replayed, the same body is built, each input given before the same tick,
//! and the clock's answers given back in the same order, so the simulation
//! goes exactly as it did in the game; the hashes say if it ever doesn't.
//! What the screen took from it (booms, happenings, drawn lists) is left
//! out: none of it feeds back into the simulation.
use crate::charge::Charge;
use crate::materials::MatId;
use crate::production::Unit;
use crate::sandbox::Attention;
use crate::swarm::{Impactor, Pattern, Salvo, Sim};
use std::fmt::Write as _;
use std::path::Path;

/// The state hash is kept every this many ticks.
pub const HASH_EVERY: u64 = 10;

/// What the body was built from.
#[derive(Clone, Debug)]
pub struct BodySource {
    pub name: String,
    pub text: String,
    pub seed: u64,
    pub glamour: f64,
    /// The launcher's changes to the economy (`apply_economy`), kept so a
    /// replay simulates what the game did: the cutter model, the
    /// Accumulator's device (the performance critic, 17 Dec).
    pub economy: Vec<(String, String)>,
}

/// A launcher's change to the economy, by name: `slot_cutters` (0 or 1),
/// `acc_tier` (0 the furnace .. 4 the black hole). Unknown names are
/// skipped.
pub fn apply_economy(eco: &mut crate::economy::Economy, changes: &[(String, String)]) {
    for (k, v) in changes {
        match k.as_str() {
            "slot_cutters" => eco.units.slot_cutters = v.trim() == "1",
            // (The mother swarm over the top of the map, not the highest
            // ground: the machine viewer's films, upright.)
            "top_start" => eco.seed_swarm.highest_start = v.trim() != "1",
            // (The arrival sequence, src/units/arrival.rs: the game's own start since 21 Dec.)
            "arrival" => eco.arrival.enabled = v.trim() == "1",
            // (A herd of Accumulators landing side by side: the performance bench.)
            "acc_herd" => {
                if let Ok(n) = v.trim().parse::<u32>() {
                    eco.accumulator.herd = n.clamp(1, 64);
                }
            }
            "acc_tier" => {
                if let Ok(t) = v.trim().parse::<u8>() {
                    eco.accumulator.tier = t.min(eco.accumulator.device.len().saturating_sub(1) as u8);
                }
            }
            _ => {}
        }
    }
}

/// The body and economy from a body file's text (resized already if it
/// is to be), as the game builds them: its seed and glamour set, and life
/// on wherever the body's chemistry allows it. One function for the game
/// and its replays, so the two can't drift apart.
pub fn build_planet(data: &Path, src: &BodySource) -> Result<(crate::planet::Planet, crate::economy::Economy), String> {
    let mats = crate::materials::MaterialTable::load(&data.join("materials.toml").to_string_lossy())?;
    let mut spec = crate::spec::BodySpec::parse(&src.text)?;
    spec.seed = src.seed;
    spec.glamour = Some(src.glamour);
    if spec.life.is_none() {
        spec.life = Some(1.0);
    }
    // (A scenario's economy over economy.toml: the body's own (`scenario` in its spec), or the
    // launcher's ("scenario", with "options" its stored options to apply, comma separated).)
    let get = |k: &str| src.economy.iter().rev().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let scenario = get("scenario").or_else(|| spec.scenario.clone()).filter(|s| !s.is_empty());
    let planet = crate::planet::Planet::new(spec, mats)?;
    let base = data.join("economy.toml");
    let mut eco = match scenario {
        Some(sc) => {
            let opts = get("options").unwrap_or_default();
            let opts: Vec<&str> = opts.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            // (And the master swarm's upgrades, "meta": src/master.rs economy_overlay.)
            crate::economy::Economy::load_scenario_over(&base.to_string_lossy(), &data.join("scenarios").join(format!("{sc}.toml")).to_string_lossy(), &opts, &get("meta").unwrap_or_default())?
        }
        None => crate::economy::Economy::load(&base.to_string_lossy())?,
    };
    apply_economy(&mut eco, &src.economy);
    Ok((planet, eco))
}

/// Something the game gives the simulation.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Attention(Attention),
    Focus(Attention),
    View(Option<([i64; 4], f64)>),
    FreeDrones(Option<u64>),
    DeployOnly(Option<Vec<Unit>>),
    FreeUnits(Vec<(Unit, u32)>),
    InstantBuild(bool),
    PrimeTime(Option<f64>),
    FrontTime(Option<f64>),
    Summon(Unit),
    SendSapper { over: (f64, f64), kt: f64 },
    /// An Accumulator dropped from the mother swarm over a point, with its device (0 the furnace ..
    /// 4 the black hole): the Watch panel's testbed (Benjamin, 20 Dec).
    DropAccumulator { over: (f64, f64), tier: u8 },
    /// The player's weights for the run tree's branches, in its order (units/research.rs).
    ResearchWeights(Vec<f64>),
    /// The in-run AI module on or off: it sets the run tree's weights (Benjamin, 31 Dec).
    AutoResearch(bool),
    SalvoCall { over: (f64, f64), charge: Charge, kt: f64, depth_m: Option<f64>, imp: Option<Impactor>, salvo: Salvo, lead_s: f64, mpp: f64, prime: bool },
    KineticCall { over: (f64, f64), imp: Impactor, lead_s: f64, mpp: f64, prime: bool },
    /// An ion cannon's beam called in (see `Sim::ion_call`).
    IonCall { over: (f64, f64), beam: crate::swarm::IonBeam, lead_s: f64 },
    PrimeTestBlast { over: (f64, f64), kt: f64, depth_m: f64, charge: Charge, mpp: f64 },
    TestCollapse { a: f64, w: f64, h: f64, depth: f64, powder: Option<MatId> },
    KineticStrike { over: (f64, f64), imp: Impactor },
    TestBlastOf { over: (f64, f64), kt: f64, depth_m: f64, charge: Charge },
    BigBoom { at: (f64, f64), size_m: f32, scrap: u32 },
    FinishBlasts,
    /// The attention given again unchanged before every tick from this one
    /// to `until`. (Given, it also wakes rubble that waited out of sight to
    /// settle, so each time counts: kept only when it changed, a replay
    /// woke it less often than the game, and parted from it at the first
    /// blast's rubble.)
    AttentionAgain { until: u64 },
    /// A number tuned live (src/tune.rs).
    Tune { key: String, value: f64 },
    /// A rig (units/rigs.rs) made free to watch, in a tier, over a point or the busiest flock.
    Rig { kind: crate::swarm::RigKind, tier: crate::swarm::Tier, over: Option<(f64, f64)> },
    /// A built kind's tier (units/tiers.rs): the meta tree's elite, the Accelerator's overclock.
    HullTier { hull: crate::swarm::Hull, tier: crate::swarm::Tier },
}

impl Input {
    /// Inputs that set something the game sets again every batch: kept only
    /// when they change.
    fn is_setting(&self) -> bool {
        matches!(self, Input::Attention(_) | Input::Focus(_) | Input::View(_) | Input::FreeDrones(_) | Input::DeployOnly(_) | Input::FreeUnits(_) | Input::InstantBuild(_) | Input::PrimeTime(_) | Input::FrontTime(_))
    }
}

/// The answers the clock gave paced work, kept as runs of the same answer.
#[derive(Clone, Debug, Default)]
pub struct PaceLog {
    pub runs: Vec<(bool, u32)>,
}

impl PaceLog {
    fn push(&mut self, v: bool) {
        match self.runs.last_mut() {
            Some((b, n)) if *b == v && *n < u32::MAX => *n += 1,
            _ => self.runs.push((v, 1)),
        }
    }
}

/// How paced work asks the clock (see `Sim::paced`).
#[derive(Debug, Default)]
pub enum Pace {
    /// The clock itself.
    #[default]
    Clock,
    /// The clock, each answer kept.
    Record(PaceLog),
    /// The answers kept, given back in order (`at`: the run and how far
    /// into it); once they run out, the clock again, and `out` set.
    Replay { log: PaceLog, at: (usize, u32), out: bool },
}

/// A recording under way (`Sim::recording`).
#[derive(Debug)]
pub struct Recorder {
    pub source: BodySource,
    pub inputs: Vec<(u64, Input)>,
    pub hashes: Vec<(u64, u64)>,
    /// The state's parts at every tick (`Sim::state_parts`), if asked for
    /// (DFT_RECORD_PARTS=1: slower), to find where a replay parts.
    pub parts: Option<Vec<(u64, [u64; 6], u64)>>,
    /// The last value of each setting kept (see `Input::is_setting`).
    last: Vec<Input>,
}

impl Recorder {
    pub fn new(source: BodySource) -> Recorder {
        let parts = std::env::var_os("DFT_RECORD_PARTS").map(|_| Vec::new());
        Recorder { source, inputs: Vec::new(), hashes: Vec::new(), parts, last: Vec::new() }
    }
}

impl Sim {
    /// Starts recording (see the module's notes): from now, every input
    /// given through `apply`, the clock's answers to paced work, and the
    /// state hash every HASH_EVERY ticks are kept. Start it on a fresh
    /// simulation, before its first tick, to replay it.
    pub fn start_recording(&mut self, source: BodySource) {
        self.recording = Some(Recorder::new(source));
        *self.pace.lock().unwrap() = Pace::Record(PaceLog::default());
    }

    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Asks whether there is still time for more of a paced piece of work
    /// this tick (`timed`: the clock's answer). Recording, the answer is
    /// kept; replaying, the kept answer is given instead.
    pub(crate) fn paced(&self, timed: impl FnOnce() -> bool) -> bool {
        let mut p = self.pace.lock().unwrap();
        match &mut *p {
            Pace::Clock => timed(),
            Pace::Record(log) => {
                let v = timed();
                log.push(v);
                v
            }
            Pace::Replay { log, at, out } => {
                if *out || at.0 >= log.runs.len() {
                    *out = true;
                    return timed();
                }
                let (v, n) = log.runs[at.0];
                at.1 += 1;
                if at.1 >= n {
                    *at = (at.0 + 1, 0);
                }
                v
            }
        }
    }

    /// How many times paced work has asked the clock so far.
    pub fn pace_count(&self) -> u64 {
        match &*self.pace.lock().unwrap() {
            Pace::Clock => 0,
            Pace::Record(log) => log.runs.iter().map(|r| r.1 as u64).sum(),
            Pace::Replay { log, at, .. } => log.runs[..at.0.min(log.runs.len())].iter().map(|r| r.1 as u64).sum::<u64>() + at.1 as u64,
        }
    }

    /// Whether a replay has used up the clock's kept answers (it then went
    /// on by the clock, and from there may not match).
    pub fn pace_ran_out(&self) -> bool {
        matches!(&*self.pace.lock().unwrap(), Pace::Replay { out: true, .. })
    }

    /// Gives the simulation an input from the game (kept, when recording).
    /// What a summons or a sapper sent returns comes back.
    pub fn apply(&mut self, i: Input) -> Option<Result<u32, String>> {
        if let Some(r) = self.recording.as_mut() {
            // (The attention again, unchanged: the run of ticks it came
            // before kept, see `Input::AttentionAgain`.)
            let again = matches!(&i, Input::Attention(_)) && r.last.iter().any(|l| *l == i);
            if again {
                let t = self.tick;
                match r.inputs.last_mut() {
                    Some((_, Input::AttentionAgain { until })) if *until == t || *until + 1 == t => *until = t,
                    _ => r.inputs.push((t, Input::AttentionAgain { until: t })),
                }
            }
            let keep = if again {
                false
            } else if i.is_setting() {
                let k = std::mem::discriminant(&i);
                match r.last.iter_mut().find(|l| std::mem::discriminant(*l) == k) {
                    Some(l) if *l == i => false,
                    Some(l) => {
                        *l = i.clone();
                        true
                    }
                    None => {
                        r.last.push(i.clone());
                        true
                    }
                }
            } else {
                true
            };
            if keep {
                r.inputs.push((self.tick, i.clone()));
            }
        }
        match i {
            Input::Attention(a) => self.set_attention(a),
            Input::Focus(f) => self.set_focus(f),
            Input::View(v) => self.set_view(v),
            Input::FreeDrones(f) => {
                if self.free_drones.is_some() && f.is_none() {
                    // Back to the real economy: drop the free energy.
                    self.energy = self.eco.seed_swarm.start_energy;
                }
                self.free_drones = f;
            }
            Input::DeployOnly(d) => self.deploy_only = d,
            Input::FreeUnits(u) => self.free_units = u,
            Input::InstantBuild(b) => self.instant_build = b,
            Input::PrimeTime(t) => self.prime_time_s = t,
            Input::FrontTime(t) => self.front_time_s = t,
            Input::Summon(u) => return Some(self.summon(u)),
            Input::Rig { kind, tier, over } => return Some(self.spawn_rig(kind, tier, over)),
            Input::HullTier { hull, tier } => self.set_hull_tier(hull, tier),
            Input::SendSapper { over, kt } => return Some(self.send_sapper(over, kt)),
            Input::DropAccumulator { over, tier } => return Some(self.drop_accumulator(over, tier)),
            Input::ResearchWeights(w) => self.set_research_weights(&w),
            Input::AutoResearch(on) => self.set_auto_research(on),
            Input::SalvoCall { over, charge, kt, depth_m, imp, salvo, lead_s, mpp, prime } => self.salvo_call(over, charge, kt, depth_m, imp, &salvo, lead_s, mpp, prime),
            Input::KineticCall { over, imp, lead_s, mpp, prime } => self.kinetic_call(over, imp, lead_s, mpp, prime),
            Input::IonCall { over, beam, lead_s } => self.ion_call(over, beam, lead_s),
            Input::PrimeTestBlast { over, kt, depth_m, charge, mpp } => self.prime_test_blast(over, kt, depth_m, charge, mpp),
            Input::TestCollapse { a, w, h, depth, powder } => {
                self.test_collapse_of(a, w, h, depth, powder);
            }
            Input::KineticStrike { over, imp } => self.kinetic_strike(over, imp),
            Input::TestBlastOf { over, kt, depth_m, charge } => self.test_blast_of(over, kt, depth_m, charge),
            Input::BigBoom { at, size_m, scrap } => self.big_boom(at, size_m, scrap),
            Input::FinishBlasts => self.finish_blasts(),
            Input::Tune { key, value } => self.world.tune.set(&key, value),
            Input::AttentionAgain { .. } => {
                let a = self.sandbox.attention_now();
                self.set_attention(a);
            }
        }
        None
    }

    /// After a tick: the state hash kept, every HASH_EVERY ticks.
    pub(crate) fn record_tick(&mut self) {
        if self.recording.as_ref().is_some_and(|r| r.parts.is_some()) {
            let p = self.state_parts();
            let (t, n) = (self.tick, self.pace_count());
            if let Some(v) = self.recording.as_mut().and_then(|r| r.parts.as_mut()) {
                v.push((t, p, n));
            }
        }
        if self.recording.is_some() && self.tick % HASH_EVERY == 0 {
            let t0 = std::time::Instant::now();
            let h = self.state_hash();
            // (DFT_HASHPROF=1: what the hash took, the world's part apart.)
            if crate::flag!("DFT_HASHPROF") {
                let all = t0.elapsed().as_secs_f64() * 1000.0;
                let t1 = std::time::Instant::now();
                let _ = self.world.state_hash();
                let w = t1.elapsed().as_secs_f64() * 1000.0;
                let t2 = std::time::Instant::now();
                let _ = self.bodies.hash();
                let b = t2.elapsed().as_secs_f64() * 1000.0;
                eprintln!("hashprof t {:.0}: all {all:.1} ms, the world {w:.1} ({} nodes), thrown rock {b:.1}", self.time(), self.world.nodes.len());
            }
            if let Some(r) = self.recording.as_mut() {
                r.hashes.push((self.tick, h));
            }
        }
    }

    /// The recording so far, as text (see `Replay::parse`).
    pub fn recording_text(&self) -> Option<String> {
        let r = self.recording.as_ref()?;
        let mut o = String::new();
        // (2: the world's hash made side by side, 14 Dec 2026: a recording
        // of 1 holds hashes of the old kind, which no longer match.)
        let _ = writeln!(o, "dft-recording 2");
        let _ = writeln!(o, "body {}", r.source.name);
        let _ = writeln!(o, "seed {}", r.source.seed);
        let _ = writeln!(o, "glamour {:?}", r.source.glamour);
        for (k, v) in &r.source.economy {
            let _ = writeln!(o, "economy {k} {v}");
        }
        let _ = writeln!(o, "until {}", self.tick);
        for (t, i) in &r.inputs {
            let _ = writeln!(o, "i {t} {}", write_input(i));
        }
        for (t, h) in &r.hashes {
            let _ = writeln!(o, "h {t} {h}");
        }
        for (t, p, n) in r.parts.iter().flatten() {
            let _ = writeln!(o, "q {t} {} {} {} {} {} {} {n}", p[0], p[1], p[2], p[3], p[4], p[5]);
        }
        if let Pace::Record(log) = &*self.pace.lock().unwrap() {
            for (v, n) in &log.runs {
                let _ = writeln!(o, "p {} {n}", *v as u8);
            }
        }
        let _ = writeln!(o, "text {}", r.source.text.len());
        o.push_str(&r.source.text);
        Some(o)
    }

    /// Writes the recording so far to `path`.
    pub fn save_recording(&self, path: &Path) -> Result<(), String> {
        let text = self.recording_text().ok_or("not recording")?;
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// A recording read back (see `Sim::recording_text`).
#[derive(Clone, Debug)]
pub struct Replay {
    pub source: BodySource,
    pub inputs: Vec<(u64, Input)>,
    pub hashes: Vec<(u64, u64)>,
    pub pace: PaceLog,
    /// The state's parts at every tick, if they were kept.
    pub parts: Vec<(u64, [u64; 6], u64)>,
    /// The tick it was saved at.
    pub until: u64,
}

impl Replay {
    pub fn load(path: &Path) -> Result<Replay, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Replay::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Replay, String> {
        let (head, body) = text.split_once("\ntext ").ok_or("no body text")?;
        let (len, rest) = body.split_once('\n').ok_or("no body text")?;
        let len: usize = len.trim().parse().map_err(|_| "bad body text length")?;
        let body_text = rest.get(..len).ok_or("body text cut short")?.to_string();
        let mut lines = head.lines();
        match lines.next() {
            Some("dft-recording 2") => {}
            Some("dft-recording 1") => return Err("a recording made before 14 Dec 2026 (its world hashes are of the old kind): make it again".into()),
            _ => return Err("not a recording (or a newer kind)".into()),
        }
        let (mut name, mut seed, mut glamour, mut until) = (String::new(), 0u64, 0.0f64, 0u64);
        let mut economy = Vec::new();
        let (mut inputs, mut hashes, mut pace, mut parts) = (Vec::new(), Vec::new(), PaceLog::default(), Vec::new());
        for (n, line) in lines.enumerate() {
            let bad = |what: &str| format!("line {}: {what}: {line}", n + 2);
            let (k, v) = line.split_once(' ').unwrap_or((line, ""));
            match k {
                "body" => name = v.to_string(),
                "seed" => seed = v.parse().map_err(|_| bad("seed"))?,
                "glamour" => glamour = v.parse().map_err(|_| bad("glamour"))?,
                "until" => until = v.parse().map_err(|_| bad("until"))?,
                "economy" => {
                    let (a, b) = v.split_once(' ').ok_or_else(|| bad("economy"))?;
                    economy.push((a.to_string(), b.to_string()));
                }
                "i" => {
                    let (t, rest) = v.split_once(' ').ok_or_else(|| bad("input"))?;
                    inputs.push((t.parse().map_err(|_| bad("tick"))?, read_input(rest).map_err(|e| bad(&e))?));
                }
                "h" => {
                    let (t, h) = v.split_once(' ').ok_or_else(|| bad("hash"))?;
                    hashes.push((t.parse().map_err(|_| bad("tick"))?, h.parse().map_err(|_| bad("hash"))?));
                }
                "q" => {
                    let v: Vec<u64> = v.split_whitespace().map(|x| x.parse().map_err(|_| bad("parts"))).collect::<Result<_, _>>()?;
                    if v.len() != 8 {
                        return Err(bad("parts"));
                    }
                    parts.push((v[0], [v[1], v[2], v[3], v[4], v[5], v[6]], v[7]));
                }
                "p" => {
                    let (b, c) = v.split_once(' ').ok_or_else(|| bad("pace"))?;
                    pace.runs.push((b == "1", c.parse().map_err(|_| bad("pace"))?));
                }
                _ => return Err(bad("unknown line")),
            }
        }
        Ok(Replay { source: BodySource { name, text: body_text, seed, glamour, economy }, inputs, hashes, pace, parts, until })
    }

    /// The names of `Sim::state_parts`.
    pub const PART_NAMES: [&'static str; 6] = ["ground", "rock in the air", "units", "animals", "settling", "the rest"];

    /// At tick `t`, the parts of `sim`'s state that differ from the game's
    /// (if the recording kept them for that tick).
    pub fn parts_off(&self, sim: &Sim) -> Option<Vec<String>> {
        let i = self.parts.binary_search_by_key(&sim.tick, |p| p.0).ok()?;
        let now = sim.state_parts();
        let mut off: Vec<String> = (0..6).filter(|&k| now[k] != self.parts[i].1[k]).map(|k| Self::PART_NAMES[k].to_string()).collect();
        let n = sim.pace_count();
        if n != self.parts[i].2 {
            off.push(format!("the clock asked {n} times, not {}", self.parts[i].2));
        }
        Some(off)
    }

    /// A fresh simulation of the recorded body, set to give back the
    /// clock's kept answers. `data`: the data folder (materials, economy).
    pub fn start(&self, data: &Path) -> Result<Sim, String> {
        let (planet, eco) = build_planet(data, &self.source)?;
        let sim = Sim::new(crate::world::World::shared(std::sync::Arc::new(planet)), eco);
        *sim.pace.lock().unwrap() = Pace::Replay { log: self.pace.clone(), at: (0, 0), out: false };
        Ok(sim)
    }

    /// Runs `sim` (from `start`) on to tick `to` (at most where the
    /// recording ends), each input given before the tick it came before in
    /// the game; `each` is called after every tick. Returns the first tick
    /// whose state hash differs from the game's, if any.
    pub fn run_to(&self, sim: &mut Sim, to: u64, mut each: impl FnMut(&mut Sim)) -> Option<u64> {
        let to = to.min(self.until);
        let mut next = self.inputs.partition_point(|(t, _)| *t < sim.tick);
        let mut h = self.hashes.partition_point(|(t, _)| *t <= sim.tick);
        let mut first_off = None;
        // (The attention given again before each tick up to this one: see
        // `Input::AttentionAgain`.)
        let mut again_until: Option<u64> = None;
        loop {
            let mut fresh = false;
            while next < self.inputs.len() && self.inputs[next].0 <= sim.tick {
                if let Input::AttentionAgain { until } = self.inputs[next].1 {
                    again_until = Some(until);
                    fresh = self.inputs[next].0 == sim.tick;
                }
                sim.apply(self.inputs[next].1.clone());
                next += 1;
            }
            if !fresh && again_until.is_some_and(|u| sim.tick <= u) {
                sim.apply(Input::AttentionAgain { until: sim.tick });
            }
            if sim.tick >= to {
                break;
            }
            sim.step();
            each(sim);
            while h < self.hashes.len() && self.hashes[h].0 <= sim.tick {
                if self.hashes[h].0 == sim.tick && first_off.is_none() && sim.state_hash() != self.hashes[h].1 {
                    first_off = Some(sim.tick);
                }
                h += 1;
            }
        }
        first_off
    }
}

// The inputs as text: a word for the kind, then its values, numbers as
// Rust writes them (`{:?}`: read back exactly).

fn f(v: f64) -> String {
    format!("{v:?}")
}

fn opt(v: Option<f64>) -> String {
    v.map_or("-".into(), f)
}

fn att(a: &Attention) -> String {
    match a {
        None => "all".into(),
        Some(None) => "none".into(),
        Some(Some(r)) => format!("{} {} {} {}", r[0], r[1], r[2], r[3]),
    }
}

fn unit_word(u: Unit) -> String {
    u.name().replace(' ', "_")
}

fn imp_text(i: &Impactor) -> String {
    format!("{} {} {} {} {} {}", f(i.mass_kg), f(i.speed_mps), f(i.aspect), f(i.density), f(i.angle_deg), f(i.heading))
}

fn write_input(i: &Input) -> String {
    match i {
        Input::Attention(a) => format!("attention {}", att(a)),
        Input::Focus(a) => format!("focus {}", att(a)),
        Input::View(None) => "view -".into(),
        Input::View(Some((r, m))) => format!("view {} {} {} {} {}", r[0], r[1], r[2], r[3], f(*m)),
        Input::FreeDrones(n) => format!("free {}", n.map_or("-".into(), |n| n.to_string())),
        Input::DeployOnly(None) => "deploy -".into(),
        // (`=`: none at all, as against `-`, no list.)
        Input::DeployOnly(Some(v)) if v.is_empty() => "deploy =".into(),
        Input::DeployOnly(Some(v)) => format!("deploy {}", v.iter().map(|u| unit_word(*u)).collect::<Vec<_>>().join(" ")),
        Input::FreeUnits(v) => format!("freeunits{}", v.iter().map(|(u, n)| format!(" {}:{n}", unit_word(*u))).collect::<String>()),
        Input::InstantBuild(b) => format!("instant {}", *b as u8),
        Input::PrimeTime(t) => format!("primetime {}", opt(*t)),
        Input::FrontTime(t) => format!("fronttime {}", opt(*t)),
        Input::Summon(u) => format!("summon {}", unit_word(*u)),
        Input::SendSapper { over, kt } => format!("sapper {} {} {}", f(over.0), f(over.1), f(*kt)),
        Input::DropAccumulator { over, tier } => format!("acc {} {} {tier}", f(over.0), f(over.1)),
        Input::ResearchWeights(w) => format!("weights{}", w.iter().map(|x| format!(" {}", f(*x))).collect::<String>()),
        Input::AutoResearch(on) => format!("autoresearch {}", *on as u8),
        Input::SalvoCall { over, charge, kt, depth_m, imp, salvo: s, lead_s, mpp, prime } => format!(
            "salvo {} {} {} {} {} {} {} {} {} | {} {} {} {} {} {} {} {} | {}",
            f(over.0),
            f(over.1),
            charge.name().replace(' ', "_"),
            f(*kt),
            opt(*depth_m),
            f(*lead_s),
            f(*mpp),
            *prime as u8,
            s.count,
            f(s.spread_m),
            s.pattern as u8,
            f(s.height_min_m),
            f(s.height_max_m),
            f(s.stagger_s),
            s.waves,
            f(s.interval_s),
            0,
            imp.as_ref().map_or("-".into(), imp_text)
        ),
        Input::KineticCall { over, imp, lead_s, mpp, prime } => format!("kcall {} {} {} {} {} {}", f(over.0), f(over.1), f(*lead_s), f(*mpp), *prime as u8, imp_text(imp)),
        Input::IonCall { over, beam: b, lead_s } => format!("ion {} {} {} {} {} {} {} {} {} {} {}", f(over.0), f(over.1), f(*lead_s), f(b.power_gw), f(b.width_m), f(b.dur_s), f(b.angle_deg), f(b.heading), f(b.period_s), f(b.duty), f(b.sweep_mps)),
        Input::PrimeTestBlast { over, kt, depth_m, charge, mpp } => format!("prime {} {} {} {} {} {}", f(over.0), f(over.1), f(*kt), f(*depth_m), charge.name().replace(' ', "_"), f(*mpp)),
        Input::TestCollapse { a, w, h, depth, powder } => format!("collapse {} {} {} {} {}", f(*a), f(*w), f(*h), f(*depth), powder.map_or("-".into(), |m| m.to_string())),
        Input::KineticStrike { over, imp } => format!("strike {} {} {}", f(over.0), f(over.1), imp_text(imp)),
        Input::TestBlastOf { over, kt, depth_m, charge } => format!("blast {} {} {} {} {}", f(over.0), f(over.1), f(*kt), f(*depth_m), charge.name().replace(' ', "_")),
        Input::BigBoom { at, size_m, scrap } => format!("boom {} {} {} {}", f(at.0), f(at.1), f(*size_m as f64), scrap),
        Input::FinishBlasts => "finish".into(),
        Input::AttentionAgain { until } => format!("again {until}"),
        Input::Tune { key, value } => format!("tune {key} {}", f(*value)),
        Input::HullTier { hull, tier } => format!("tier {} {}", hull.name(), tier.name()),
        Input::Rig { kind, tier, over } => format!("rig {} {} {}", kind.name(), tier.name(), over.map_or("-".into(), |o| format!("{} {}", f(o.0), f(o.1)))),
    }
}

fn read_input(s: &str) -> Result<Input, String> {
    let w: Vec<&str> = s.split_whitespace().collect();
    let num = |i: usize| -> Result<f64, String> { w.get(i).ok_or("too few values")?.parse::<f64>().map_err(|_| format!("bad number {:?}", w.get(i))) };
    let int = |i: usize| -> Result<i64, String> { w.get(i).ok_or("too few values")?.parse::<i64>().map_err(|_| format!("bad whole number {:?}", w.get(i))) };
    let opt_num = |i: usize| -> Result<Option<f64>, String> {
        match w.get(i) {
            Some(&"-") => Ok(None),
            _ => num(i).map(Some),
        }
    };
    let unit = |x: &str| -> Result<Unit, String> { Unit::ALL.into_iter().find(|u| unit_word(*u) == x).ok_or(format!("unknown unit {x}")) };
    let charge = |x: &str| -> Result<Charge, String> { Charge::ALL.into_iter().find(|c| c.name().replace(' ', "_") == x).ok_or(format!("unknown charge {x}")) };
    let attention = |from: usize| -> Result<Attention, String> {
        Ok(match w.get(from) {
            Some(&"all") => None,
            Some(&"none") => Some(None),
            _ => Some(Some([int(from)?, int(from + 1)?, int(from + 2)?, int(from + 3)?])),
        })
    };
    let imp = |from: usize| -> Result<Impactor, String> { Ok(Impactor { mass_kg: num(from)?, speed_mps: num(from + 1)?, aspect: num(from + 2)?, density: num(from + 3)?, angle_deg: num(from + 4)?, heading: num(from + 5)? }) };
    let word = |i: usize| -> Result<&str, String> { w.get(i).copied().ok_or("too few values".into()) };
    Ok(match word(0)? {
        "attention" => Input::Attention(attention(1)?),
        "focus" => Input::Focus(attention(1)?),
        "view" if word(1)? == "-" => Input::View(None),
        "view" => Input::View(Some(([int(1)?, int(2)?, int(3)?, int(4)?], num(5)?))),
        "free" if word(1)? == "-" => Input::FreeDrones(None),
        "free" => Input::FreeDrones(Some(int(1)? as u64)),
        "deploy" if word(1)? == "-" => Input::DeployOnly(None),
        "deploy" if word(1)? == "=" => Input::DeployOnly(Some(Vec::new())),
        "deploy" => Input::DeployOnly(Some(w[1..].iter().map(|x| unit(x)).collect::<Result<_, _>>()?)),
        "freeunits" => Input::FreeUnits(
            w[1..]
                .iter()
                .map(|x| {
                    let (u, n) = x.split_once(':').ok_or("bad unit count")?;
                    Ok((unit(u)?, n.parse().map_err(|_| "bad unit count")?))
                })
                .collect::<Result<_, String>>()?,
        ),
        "instant" => Input::InstantBuild(word(1)? == "1"),
        "primetime" => Input::PrimeTime(opt_num(1)?),
        "fronttime" => Input::FrontTime(opt_num(1)?),
        "summon" => Input::Summon(unit(word(1)?)?),
        "sapper" => Input::SendSapper { over: (num(1)?, num(2)?), kt: num(3)? },
        "acc" => Input::DropAccumulator { over: (num(1)?, num(2)?), tier: int(3)? as u8 },
        "weights" => Input::ResearchWeights((1..w.len()).map(num).collect::<Result<_, _>>()?),
        "autoresearch" => Input::AutoResearch(word(1)? == "1"),
        "salvo" => {
            // over.x over.y charge kt depth lead mpp prime count | spread
            // pattern hmin hmax stagger waves interval 0 | impactor or -
            let pattern = match int(12)? {
                1 => Pattern::Line,
                2 => Pattern::Cluster,
                _ => Pattern::Scatter,
            };
            let salvo = Salvo { count: int(9)? as u32, spread_m: num(11)?, pattern, height_min_m: num(13)?, height_max_m: num(14)?, stagger_s: num(15)?, waves: int(16)? as u32, interval_s: num(17)? };
            let imp = if word(20)? == "-" { None } else { Some(imp(20)?) };
            Input::SalvoCall { over: (num(1)?, num(2)?), charge: charge(word(3)?)?, kt: num(4)?, depth_m: opt_num(5)?, imp, salvo, lead_s: num(6)?, mpp: num(7)?, prime: word(8)? == "1" }
        }
        "ion" => Input::IonCall { over: (num(1)?, num(2)?), lead_s: num(3)?, beam: crate::swarm::IonBeam { power_gw: num(4)?, width_m: num(5)?, dur_s: num(6)?, angle_deg: num(7)?, heading: num(8)?, period_s: num(9)?, duty: num(10)?, sweep_mps: num(11)? } },
        "kcall" => Input::KineticCall { over: (num(1)?, num(2)?), lead_s: num(3)?, mpp: num(4)?, prime: word(5)? == "1", imp: imp(6)? },
        "prime" => Input::PrimeTestBlast { over: (num(1)?, num(2)?), kt: num(3)?, depth_m: num(4)?, charge: charge(word(5)?)?, mpp: num(6)? },
        "collapse" => Input::TestCollapse { a: num(1)?, w: num(2)?, h: num(3)?, depth: num(4)?, powder: if word(5)? == "-" { None } else { Some(int(5)? as MatId) } },
        "strike" => Input::KineticStrike { over: (num(1)?, num(2)?), imp: imp(3)? },
        "blast" => Input::TestBlastOf { over: (num(1)?, num(2)?), kt: num(3)?, depth_m: num(4)?, charge: charge(word(5)?)? },
        "boom" => Input::BigBoom { at: (num(1)?, num(2)?), size_m: num(3)? as f32, scrap: int(4)? as u32 },
        "finish" => Input::FinishBlasts,
        "again" => Input::AttentionAgain { until: int(1)? as u64 },
        "tune" => Input::Tune { key: word(1)?.to_string(), value: num(2)? },
        "tier" => Input::HullTier { hull: crate::swarm::Hull::parse(word(1)?).ok_or("unknown kind")?, tier: crate::swarm::Tier::parse(word(2)?).ok_or("unknown tier")? },
        "rig" => Input::Rig {
            kind: crate::swarm::RigKind::parse(word(1)?).ok_or("unknown rig")?,
            tier: crate::swarm::Tier::parse(word(2)?).ok_or("unknown tier")?,
            over: if word(3)? == "-" { None } else { Some((num(3)?, num(4)?)) },
        },
        k => return Err(format!("unknown input {k}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_read_back_as_written() {
        let imp = Impactor { mass_kg: 2.0e9, speed_mps: 15_000.0, aspect: 20.0, density: 19_300.0, angle_deg: 25.0, heading: 1.0 };
        let salvo = Salvo { count: 5, spread_m: 120.5, pattern: Pattern::Cluster, height_min_m: 0.0, height_max_m: 30.0, stagger_s: 0.4, waves: 2, interval_s: 1.5 };
        let all = vec![
            Input::Attention(None),
            Input::Attention(Some(None)),
            Input::Focus(Some(Some([-3460, -1540, 29790, 30870]))),
            Input::View(Some(([-3460, -1540, 29790, 30870], 1.5))),
            Input::View(None),
            Input::FreeDrones(Some(1000)),
            Input::FreeDrones(None),
            Input::DeployOnly(Some(vec![Unit::Sapper, Unit::HeatSink])),
            Input::DeployOnly(None),
            Input::DeployOnly(Some(vec![])),
            Input::FreeUnits(vec![(Unit::Sapper, 3), (Unit::HeatSink, 1)]),
            Input::FreeUnits(vec![]),
            Input::InstantBuild(true),
            Input::PrimeTime(Some(0.03)),
            Input::FrontTime(None),
            Input::Summon(Unit::HeatSink),
            Input::SendSapper { over: (1.5, -2.25), kt: 10.0 },
            Input::DropAccumulator { over: (1.5, -2.25), tier: 4 },
            Input::ResearchWeights(vec![4.0, 1.0, 0.5, 0.0]),
            Input::SalvoCall { over: (0.1, 0.2), charge: Charge::Kinetic, kt: 100.0, depth_m: None, imp: Some(imp), salvo, lead_s: 3.0, mpp: 0.4, prime: true },
            Input::SalvoCall { over: (0.1, 0.2), charge: Charge::Nuclear, kt: 100.0, depth_m: Some(-20.0), imp: None, salvo, lead_s: 3.0, mpp: 0.4, prime: false },
            Input::KineticCall { over: (-2500.0, 30330.0), imp, lead_s: 0.0, mpp: 1.5, prime: true },
            Input::IonCall { over: (-2500.0, 30330.0), beam: crate::swarm::IonBeam { angle_deg: 35.0, heading: -1.0, sweep_mps: 2.5, ..Default::default() }, lead_s: 1.5 },
            Input::PrimeTestBlast { over: (1.0, 2.0), kt: 10.0, depth_m: 0.0, charge: Charge::Conventional, mpp: 0.5 },
            Input::TestCollapse { a: 1.25, w: 30.0, h: 20.0, depth: 5.0, powder: Some(7) },
            Input::KineticStrike { over: (3.0, 4.0), imp },
            Input::TestBlastOf { over: (3.0, 4.0), kt: 1e-3, depth_m: -300.0, charge: Charge::Antimatter },
            Input::BigBoom { at: (5.0, 6.0), size_m: 12.5, scrap: 40 },
            Input::FinishBlasts,
            Input::AttentionAgain { until: 1234 },
            Input::Tune { key: "landing_slide_s".into(), value: 0.25 },
        ];
        for i in all {
            let t = write_input(&i);
            assert_eq!(read_input(&t).unwrap(), i, "{t}");
        }
    }
}
