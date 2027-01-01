//! The campaign: the game loop around the runs (Benjamin, 23 Dec 2026: "after the swarm leaves it's
//! planet, it uses all its energy and a portion of it's mass to create a pulse that sends it into
//! lightspeed ... The swarm then returns in fast forward back home ... The swarm arrivs back home
//! and joins the master swarm. From this swarm, we can click on various buildings ... WHen we
//! choose a plaanet and confirm, a new starter swarm is sent out, time passes, and we arrive on the
//! planet to consume it. Work on all this so we get a full game loop available.").
//!
//! The legs: Play (a run) -> the swarm Gone -> the trip home (travel.rs, 8 s) -> Home (home.rs:
//! the city and its pages) -> a target chosen, the starter swarm launched -> the trip out (the
//! body built meanwhile) -> Play on the new body, its arrival first. The master swarm's book is
//! dft-sim src/master.rs (saves/master-swarm.toml); the offers are dft-sim src/targets.rs.
//! On with `--campaign` (play.bat); `--home` opens the home base at once (home-base.bat).
use crate::Run;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use dft_sim::master::{Campaign as Spec, Master, RunReport, Target, Trip};
use dft_sim::targets::Offer;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, flow).add_systems(EguiPrimaryContextPass, draw);
    }
}

/// A new body is held paused when it starts (saves.rs finish_switch reads it): the trip out is
/// still on screen; its arrival plays once the trip ends.
pub static HOLD: AtomicBool = AtomicBool::new(false);
/// The campaign's screens cover the world (the tree page and the world's keys stand aside).
pub static COVER: AtomicBool = AtomicBool::new(false);

/// Whether the campaign's screens cover the world now (the run's panels stand aside).
pub fn covering() -> bool {
    COVER.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Play,
    Trip,
    Home,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    City,
    Archive,
    Hoard,
    Forge,
    Wheel,
    Survey,
}

/// A trip on screen.
#[derive(Clone, Debug)]
pub struct TripShow {
    /// When it began (real s).
    pub t0: f64,
    pub trip: Trip,
    /// Homeward (the pulse first, the city at the end) or outward (the target at the end).
    pub home: bool,
    pub from: String,
    pub to: String,
    /// The body's seed (the trip's heading) and the haul's colours (the arc wears a little of them).
    pub trip_salt: u64,
    pub mix: Vec<[u8; 3]>,
}

#[derive(Resource)]
pub struct Campaign {
    pub on: bool,
    pub spec: Option<Arc<Spec>>,
    pub master: Master,
    pub path: PathBuf,
    pub leg: Leg,
    pub page: Page,
    pub trip: Option<TripShow>,
    /// The offer for the next expedition, made on a thread: (its seed and survey levels, it).
    pub offers: Arc<Mutex<Option<(u64, Result<Vec<Offer>, String>)>>>,
    pub offers_asked: Option<u64>,
    pub pick: Option<usize>,
    pub msg: Option<String>,
    /// The run booked already (its body's seed and game time), and when the swarm was seen gone.
    booked: Option<(u64, u64)>,
    gone_at: Option<f64>,
    /// The sky's panorama (galaxy.rs), for the trips and the city, made on a thread.
    pub sky: Arc<Mutex<Option<Arc<Vec<u8>>>>>,
    /// A sample book, not the player's (home-base.bat with no runs yet): never written.
    pub sample: bool,
    /// The new body is built (the trip out holds short of its landing until it is).
    pub body_ready: bool,
    /// The starter swarm's weight (kg), and the upgrade levels it was worked out for (reading the
    /// economy files every frame cost 3 ms: the performance critic, 23 Dec).
    starter: Option<(u64, f64)>,
    /// The offer changed: the pages' thumbnails are let go.
    pub thumbs_stale: bool,
    /// The home rock's cells for the city (RGB), made on the sky's thread, off the frame.
    pub rock: Arc<Mutex<Option<Vec<u8>>>>,
    /// The home AI modules on (Benjamin, 31 Dec 2026: "a "self play" AI that lets the player just
    /// cruise and enjoy watching the game happen while the CPU plays the game itself"): at home
    /// the Forge's (dft-sim Master::auto_shop) buys and the survey's (targets::auto_pick) sends for
    /// a body. With the run tree's (treepage::AUTO) it is cruise: DFT_CRUISE=1, cruise.bat.
    pub auto: bool,
}

impl Default for Campaign {
    fn default() -> Self {
        Campaign { on: false, spec: None, master: Master::default(), path: PathBuf::new(), leg: Leg::Play, page: Page::City, trip: None, offers: Default::default(), offers_asked: None, pick: None, msg: None, booked: None, gone_at: None, sky: Default::default(), sample: false, body_ready: true, starter: None, thumbs_stale: false, rock: Default::default(), auto: false }
    }
}

/// Where the book lives.
pub fn book_path() -> PathBuf {
    // (DFT_BOOK=path: another book, for tests, the player's left alone.)
    if let Ok(p) = std::env::var("DFT_BOOK") {
        return PathBuf::from(p);
    }
    crate::saves::save_dir().join("master-swarm.toml")
}

/// What the campaign decides before the game starts: its resource, and the body to start on
/// (a recipe to build instead of the command line's), and whether that body is held paused.
pub struct Start {
    pub campaign: Campaign,
    pub recipe: Option<crate::Recipe>,
}

/// The tutorial body every playthrough starts with.
pub const FIRST_BODY: &str = "tutorial-0-1km";

pub fn startup(on: bool, home: bool, glamour: f64) -> Start {
    if !on && !home {
        return Start { campaign: Campaign::default(), recipe: None };
    }
    let data = crate::data_dir();
    let spec = match Spec::load(&data) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("campaign: {e}");
            return Start { campaign: Campaign::default(), recipe: None };
        }
    };
    let path = book_path();
    let mut master = Master::load_or_new(&path, &spec);
    let mut sample = false;
    if home && master.run.is_empty() {
        master = sample_book(&spec);
        sample = true;
    }
    crate::galaxy::HOME.store(master.seed, Ordering::Relaxed);
    crate::galaxy::GALAXY.store(master.galaxy, Ordering::Relaxed);
    let mut c = Campaign { on: true, spec: Some(spec.clone()), master, path, sample, ..Default::default() };
    // (Cruise: every AI module on from the start, cruise.bat.)
    if std::env::var_os("DFT_CRUISE").is_some() {
        c.auto = true;
        crate::treepage::AUTO.store(true, Ordering::Relaxed);
    }
    let first = crate::Recipe { body: FIRST_BODY.into(), seed: None, radius_km: None, glamour, text: None };
    let recipe = if home || (c.master.away.is_none() && !c.master.run.is_empty()) {
        // Home: the last body stands behind the city, held (never seen).
        c.leg = Leg::Home;
        HOLD.store(true, Ordering::Relaxed);
        Some(first)
    } else if let Some(a) = c.master.away.clone() {
        // An expedition under way: its body, from the start (a save of it: F9).
        *crate::META.lock().unwrap() = c.master.economy_overlay(&spec);
        match dft_sim::targets::body_text(&spec, &a.target) {
            Ok(text) => Some(crate::Recipe { body: a.target.name.clone(), seed: Some(a.target.seed), radius_km: None, glamour, text: Some(text) }),
            Err(_) => Some(first),
        }
    } else {
        Some(first)
    };
    c.start_sky();
    // (For filming: DFT_HOME_PAGE=survey|archive|hoard|forge|wheel opens a page; DFT_TRIP=home|out
    // starts a trip at once, from the book's last run.)
    if let Ok(p) = std::env::var("DFT_HOME_PAGE") {
        c.page = match p.as_str() {
            "survey" => Page::Survey,
            "archive" => Page::Archive,
            "hoard" => Page::Hoard,
            "forge" => Page::Forge,
            "wheel" => Page::Wheel,
            _ => Page::City,
        };
    }
    if let Ok(k) = std::env::var("DFT_TRIP") {
        let last = c.master.run.last().cloned().unwrap_or_default();
        let days = c.master.trip_days(&spec, 0.1);
        let trip = Trip { from_day: c.master.days - days, to_day: c.master.days, ly: 0.1, warp: c.master.warp(&spec), pulse_share: last.pulse_share.max(0.1), pulse_kg: last.pulse_kg, arrive_kg: last.home_kg };
        let t0 = std::env::var("DFT_TRIP_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5);
        c.trip = Some(TripShow { t0, trip, home: k != "out", from: last.report.body.to_uppercase(), to: "HOME".into(), trip_salt: last.report.seed, mix: Vec::new() });
        c.leg = Leg::Trip;
    }
    Start { campaign: c, recipe }
}

/// A book for looking at the home base before any run is done (home-base.bat): three made-up
/// runs. Never saved.
fn sample_book(spec: &Spec) -> Master {
    let mut m = Master::new(0x5A3B1E, spec);
    let kinds = [("Tutorial 0 (1 km)", "chondrite", 1.8e9, 98.0, 1900.0), ("2611 KD7", "basalt", 2.6e9, 140.0, 2400.0), ("2611 RX3", "serpentinite", 1.3e9, 210.0, 1500.0)];
    for (i, (body, mat, haul, value, t)) in kinds.into_iter().enumerate() {
        let mut mats = std::collections::BTreeMap::new();
        mats.insert(mat.to_string(), haul * 0.7);
        mats.insert("impact breccia".to_string(), haul * 0.2);
        mats.insert("troilite".to_string(), haul * 0.05);
        mats.insert("iron-nickel".to_string(), haul * 0.05);
        let mut els = std::collections::BTreeMap::new();
        for (e, f) in [("O", 0.36), ("Fe", 0.22), ("Si", 0.18), ("Mg", 0.14), ("S", 0.04), ("Ca", 0.025), ("Al", 0.02), ("Ni", 0.015), ("Cr", 0.0026), ("Co", 0.0005), ("Ir", 5e-7)] {
            els.insert(e.to_string(), haul * f);
        }
        let r = RunReport {
            body: body.into(),
            seed: 3007 + i as u64,
            radius_m: 500.0,
            game_s: t + 300.0,
            core_s: t,
            core: if i == 2 { "Nickel core".into() } else { "Iron core".into() },
            core_material: if i == 2 { "taenite".into() } else { "iron-nickel".into() },
            core_tier: (i == 2) as u32,
            core_kg: 9.8e6,
            core_value: value,
            haul_kg: haul,
            energy_lost: 30000.0,
            eaten: 0.97,
            cutters_built: 4000 + 900 * i as u64,
            haulers_built: 9,
            crushed: 40,
            burned: 0,
            starved: 12,
            worn_out: 300,
            peak_cutters: 3800,
            peak_cargo: 24,
            peak_barges: 6,
            research_kg: 2.4e6,
            research_e: 9.0e5,
            energy_made: 1.4e6,
            fuel_kg: 3.9e5,
            brownout_s: 90.0,
            materials: mats,
            elements: els,
            units: [("CUTTERS", 3600 + 400 * i as u64), ("HAULERS", 9), ("CARGO SHIPS", 24), ("ENERGY BARGES", 6), ("FURNACE SHIPS", 1)].into_iter().map(|(k, n)| (k.to_string(), n)).collect(),
            parts: [("Cutting head", 40), ("Servo", 120), ("Power cell", 60), ("Frame strut", 200), ("Armour plate", 80), ("Neural core", 20)].into_iter().map(|(k, n)| (k.to_string(), n + 10 * i as u64)).collect(),
            missed: [["olivine", "magnetite"], ["chromite", "graphite"], ["kamacite", "olivine"]][i % 3].iter().map(|k| k.to_string()).collect(),
            ..Default::default()
        };
        m.finish_run(spec, r);
    }
    m
}

impl Campaign {
    pub fn spec(&self) -> &Spec {
        self.spec.as_ref().expect("campaign data")
    }

    pub(crate) fn save(&mut self) {
        if self.sample {
            return;
        }
        if let Err(e) = self.master.save(&self.path) {
            self.msg = Some(format!("BOOK NOT SAVED: {e}"));
            eprintln!("campaign: {e}");
        }
    }

    /// The home sky's panorama, on a thread (the same one every trip and the city use).
    fn start_sky(&mut self) {
        let (slot, rock) = (self.sky.clone(), self.rock.clone());
        let seed = self.master.seed;
        let spec = self.spec.clone();
        std::thread::spawn(move || {
            let _ = (spec, rock);
            let px = crate::galaxy::sky(crate::galaxy::current(), seed, 1.0);
            *slot.lock().unwrap() = Some(Arc::new(px));
        });
    }

    /// The offer for the next expedition, asked for on a thread (once per offer and survey levels).
    pub fn ask_offers(&mut self) {
        let key = self.master.offer_seed() ^ ((self.master.level("survey") as u64) << 56) ^ ((self.master.level("breadth") as u64) << 48);
        if self.offers_asked == Some(key) {
            return;
        }
        self.offers_asked = Some(key);
        self.pick = None;
        self.thumbs_stale = true;
        let (spec, master, slot) = (self.spec.clone().unwrap(), self.master.clone(), self.offers.clone());
        std::thread::spawn(move || {
            let data = crate::data_dir();
            let r = (|| {
                let eco = dft_sim::targets::starter_economy(&data, &spec, &master)?;
                let mats = dft_sim::materials::MaterialTable::load(&data.join("materials.toml").to_string_lossy())?;
                dft_sim::targets::offer(&spec, &eco, &mats, &master)
            })();
            *slot.lock().unwrap() = Some((key, r));
        });
    }

    /// The offer, if it is ready and current.
    pub fn offer(&self) -> Option<Result<Vec<Offer>, String>> {
        let g = self.offers.lock().unwrap();
        match (&*g, self.offers_asked) {
            (Some((k, r)), Some(a)) if *k == a => Some(r.clone()),
            _ => None,
        }
    }

    /// What a starter swarm weighs (kg) with the master swarm's upgrades (worked out once a set of
    /// levels).
    pub fn starter_kg(&mut self) -> f64 {
        let key = self.master.levels.iter().fold(0u64, |k, (n, l)| dft_sim::noise::hash(k, *l as i64, n.len() as i64, n.bytes().map(|b| b as u64).sum()));
        if let Some((k, kg)) = self.starter
            && k == key
        {
            return kg;
        }
        let kg = dft_sim::targets::starter_economy(&crate::data_dir(), self.spec(), &self.master).map(|e| dft_sim::master::starter_kg(&e)).unwrap_or(0.0);
        self.starter = Some((key, kg));
        kg
    }

    /// Send a starter swarm to an offered body.
    pub fn launch(&mut self, target: Target, saves: &mut crate::saves::Saves, now: f64, glamour: f64) {
        let spec = self.spec.clone().unwrap();
        let kg = self.starter_kg();
        let text = match dft_sim::targets::body_text(&spec, &target) {
            Ok(t) => t,
            Err(e) => {
                self.msg = Some(e);
                return;
            }
        };
        let name = target.name.clone();
        let seed = target.seed;
        match self.master.launch(&spec, target, kg) {
            Ok(trip) => {
                self.save();
                *crate::META.lock().unwrap() = self.master.economy_overlay(&spec);
                HOLD.store(true, Ordering::Relaxed);
                saves.build(crate::Recipe { body: name.clone(), seed: Some(seed), radius_km: None, glamour, text: Some(text) });
                self.trip = Some(TripShow { t0: now, trip, home: false, from: "HOME".into(), to: name, trip_salt: seed, mix: Vec::new() });
                self.body_ready = false;
                self.leg = Leg::Trip;
                self.msg = None;
            }
            Err(e) => self.msg = Some(e.to_uppercase()),
        }
    }

    pub fn buy(&mut self, key: &str) {
        let spec = self.spec.clone().unwrap();
        match self.master.buy(&spec, key) {
            Ok(()) => {
                self.save();
                self.msg = None;
            }
            Err(e) => self.msg = Some(e.to_uppercase()),
        }
    }
}

/// The loop's legs, each frame.
fn flow(mut c: ResMut<Campaign>, run: Res<Run>, time: Res<Time<Real>>, mut saves: ResMut<crate::saves::Saves>, body: Res<crate::Body>, mut art: ResMut<crate::home::HomeArt>, mut home_since: Local<Option<f64>>) {
    if !c.on {
        COVER.store(false, Ordering::Relaxed);
        return;
    }
    let now = time.elapsed_secs_f64();
    COVER.store(c.leg != Leg::Play, Ordering::Relaxed);
    // (The playthrough's real clock, saved with the book: the Archive's HOURS PLAYED.)
    if !c.sample {
        c.master.played_s += time.delta_secs_f64().min(1.0);
    }
    c.body_ready = !saves.busy();
    if c.leg != Leg::Home {
        *home_since = None;
    }
    match c.leg {
        Leg::Play => {
            let (phase, report) = {
                let out = run.0.out.lock();
                (out.stats.exit.phase, out.stats.report.clone())
            };
            if phase < 4 {
                c.gone_at = None;
                return;
            }
            let Some(report) = report else { return };
            let key = (report.seed, report.game_s.to_bits());
            if c.booked == Some(key) {
                return;
            }
            // (A breath after the swarm is gone, its arc still climbing on screen.)
            let gone = *c.gone_at.get_or_insert(now);
            if now - gone < 1.5 {
                return;
            }
            c.booked = Some(key);
            let spec = c.spec.clone().unwrap();
            let from = body.0.spec.name.to_uppercase();
            let trip = c.master.finish_run(&spec, (*report).clone());
            art.beat_haul = trip.arrive_kg;
            c.save();
            run.0.control.lock().paused = true;
            let mut mats: Vec<(&String, &f64)> = report.materials.iter().collect();
            mats.sort_by(|a, b| b.1.total_cmp(a.1));
            let mix: Vec<[u8; 3]> = mats.iter().take(4).map(|(n, _)| art.colour(n)).collect();
            c.trip = Some(TripShow { t0: now, trip, home: true, from, to: "HOME".into(), trip_salt: report.seed, mix: mix.clone() });
            art.beat_mix = mix;
            c.leg = Leg::Trip;
            c.page = Page::City;
        }
        Leg::Trip => {
            let Some(t) = c.trip.clone() else {
                c.leg = Leg::Play;
                return;
            };
            let dur = c.spec().trip_s;
            if now - t.t0 < dur {
                return;
            }
            if t.home {
                c.leg = Leg::Home;
                c.page = Page::City;
                c.trip = None;
                // (The homecoming: the haul poured into the hoard, the city's newest parts then.)
                art.beat = Some(now);
            } else if !saves.busy() {
                // The body is built and held: its arrival begins now.
                HOLD.store(false, Ordering::Relaxed);
                // (The in-run AI, if on, takes the new run's tree from its first second.)
                if crate::treepage::AUTO.load(Ordering::Relaxed) {
                    run.0.control.lock().auto_research = Some(true);
                }
                {
                    // (At 1x, whatever speed the last run ended at: the arrival is to be seen.)
                    let mut ctl = run.0.control.lock();
                    ctl.paused = false;
                    ctl.speed = 0;
                }
                c.leg = Leg::Play;
                c.trip = None;
                c.gone_at = None;
            }
        }
        Leg::Home => {
            run.0.control.lock().paused = true;
            c.ask_offers();
            // (DFT_AUTOPLAY=1, for testing the loop: a few seconds at home, then the first body
            // offered is sent for.)
            let since = *home_since.get_or_insert(now);
            if std::env::var_os("DFT_AUTOPLAY").is_some() && !c.auto && now - since > 3.0
                && let Some(Ok(o)) = c.offer()
                && let Some(first) = o.first()
            {
                art.set_arrival(&first.planet);
                let glamour = body.1.glamour;
                c.launch(first.target.clone(), &mut saves, now, glamour);
                *home_since = None;
            }
            // The home AI: a few seconds to see the haul land, then the Forge (keeping back two
            // starter swarms and their pulses, as the ladder's player), then the biggest body the
            // survey puts inside 35 minutes.
            if c.auto && now - since > 5.0
                && let Some(Ok(o)) = c.offer()
                && !o.is_empty()
            {
                let spec = c.spec.clone().unwrap();
                let reserve = 2.0 * c.starter_kg() * 1.7;
                let bought = c.master.auto_shop(&spec, reserve);
                if !bought.is_empty() {
                    c.save();
                    c.msg = Some(format!("BOUGHT {}", bought.join(", ").to_uppercase()));
                    // (What was bought may change the offer: asked again, picked next frame.)
                    c.ask_offers();
                } else {
                    // (The lottery's AI: spins with what's spare, a spin under a quarter of the
                    // core value held, as the model's players.)
                    while c.master.spin_cost() <= 0.25 * c.master.core_value {
                        if c.master.spin().is_err() {
                            break;
                        }
                    }
                    let i = dft_sim::targets::auto_pick(&o, 2100.0);
                    c.master.auto_runs += 1;
                    art.set_arrival(&o[i].planet);
                    let glamour = body.1.glamour;
                    c.launch(o[i].target.clone(), &mut saves, now, glamour);
                    *home_since = None;
                }
            }
        }
    }
}

/// The campaign's screens over the world.
#[allow(clippy::too_many_arguments)]
fn draw(mut contexts: EguiContexts, mut c: ResMut<Campaign>, time: Res<Time<Real>>, mut saves: ResMut<crate::saves::Saves>, mut art: ResMut<crate::home::HomeArt>, keys: Res<ButtonInput<KeyCode>>, body: Res<crate::Body>, layout: Res<crate::homeworld::HomeLayout>) -> Result {
    if !c.on || c.leg == Leg::Play {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let now = time.elapsed_secs_f64();
    let glamour = body.1.glamour;
    match c.leg {
        Leg::Trip => crate::travel::draw(ctx, &mut c, &mut art, now),
        Leg::Home => {
            let esc = keys.just_pressed(KeyCode::Escape) || ctx.input(|i| i.key_pressed(egui::Key::Escape));
            if esc && c.page != Page::City {
                c.page = Page::City;
            }
            if c.page == Page::City {
                crate::home::city(ctx, &mut c, &mut art, &layout, now);
            } else {
                let launch = crate::homepages::page(ctx, &mut c, &mut art, now);
                if let Some(t) = launch {
                    c.launch(t, &mut saves, now, glamour);
                }
            }
        }
        Leg::Play => {}
    }
    ctx.request_repaint();
    Ok(())
}
