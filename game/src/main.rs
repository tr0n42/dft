//! The Dark Forest Theory: the game.
//!
//! A native client over the simulation library (dft-sim). The simulation runs
//! on a thread of its own (sim.rs); this side draws the body as tiles built at
//! the level of detail the zoom needs (tiles.rs), the drones moving smoothly
//! between the simulation's reports (drones.rs), and, for development only, a
//! panel of numbers and pickers on F1 (dev.rs). Everything is drawn relative
//! to the camera, so the picture stays sharp millions of metres from the centre.
//!
//! Options (all optional):
//!   --body <type>         a file in data/bodies (default rubble-asteroid)
//!   --seed <n>            the body's seed (default the file's own)
//!   --radius-km <r>       resize the body
//!   --glamour <g>         the glamour pass, 0 to 1 (default 0.4)
//!   --speed <1-8>         the starting speed key (default 1, real time)
//!   --paused              start paused
//!   --run-s <t>           run to game time t as fast as possible, then pause
//!   --bench-drones <n>    benchmarks only: the economy off, the swarm grows
//!                         to n drones for free (the game always plays the
//!                         real economy: 1,000 cutters to start, no cap)
//!   --dev                 open the F1 panel at the start
//!   --director            start with the action cam on (C toggles it in play;
//!                         off by default: the camera only moves when you move it)
//!   --zoom-limit          limit zooming out until the body is charted (off by default)
//!   --no-fog              start with the fog of war off (F2 toggles it)
//!   --old-look            draw blocks the 5 Nov way (stones, beds, bevels), not the mockup's grain
//!   --full-detail         move loose matter everywhere, not only on screen
//!   --camera [plan]       benchmark: a scripted camera (see bench.rs; the
//!                         default plan without one), closing at its end
//!   --quit-after <s>      close by itself after s seconds of real time (benchmarks)
//!   --screenshot <file>   draw, save a PNG of the window and quit
//!   --frames <n>          with --screenshot: n pictures, 4 frames apart
//!   --film <s>            with --screenshot and --frames: after the first picture
//!                         the game plays on (1x), a picture every s seconds
//!   --view <x>,<y>,<mpp>  where to look (metres, and metres per pixel)
//!   --watch <unit>        keep the view on the first unit of a kind (forester, sapper...)
//!   --summon <unit>       press that unit's Watch button 30 game seconds in (DFT_SUMMON_AT=<s>
//!                         then instead) (sapper, tunneler,
//!                         heatsink, forester, abductor)
//!   --test-blast <kt>[,<depth_m>[,conv]]
//!                         a charge of that yield goes off under the middle of the view
//!                         2 game seconds after --run-s: as deep as a sapper buries one,
//!                         or depth_m under the ground (0 on the surface, less than 0 in
//!                         the air over it); nuclear, or another kind (",conv",
//!                         ",antimatter"...: see dft_sim::charge)
//!                         (--test-blast 100,40,conv); given again, each further
//!                         charge goes off 5 game s after the last, 400 m along
//!   --test-blast 1,0,ion[,GW,width_m,seconds,angle_deg,pulse_s,duty,sweep_m_s]
//!                         an ion cannon's beam on the middle of the view
//!                         (default 20000 GW, 6 m, 20 s, 90 degrees, 0.8 s
//!                         pulses half on, no sweep): see dft_sim units/ion.rs
//!   --test-collapse <w>,<h>,<depth>[,sand]
//!                         the ground under the middle of the view hollowed (w m
//!                         wide, h m tall, depth m down) 2 game seconds after
//!                         --run-s, and all the ground over it made loose rubble
//!                         (or, with ",sand", sand) to fall in: the physics moving
//!                         ground in bulk, nothing going off (--test-collapse 600,100,150)
//!   --blast-panel         a panel to set off test blasts: yield 10 kt to 10 Mt, a
//!                         countdown, the view flown to a random spot nearby
//!   --size <w>x<h>        a window this size (default: maximized)
//!   --windowed            a 1600x900 window rather than maximized
//!   --continue            load the newest save (saves folder)
//!   --load <file>         load a save (a path, or a name in the saves folder)
//!   --no-autosave         don't autosave (benchmarks and screenshots never do)
//!   --background          open without taking focus, behind other windows
//!   --corner              a test window: over the window it was launched from
//!                         (Claude Code's), on its screen, no wider than it, on
//!                         top without taking focus (DFT_HOST_RECT=x,y,w,h to
//!                         place it by hand); with none found, the top right
//!                         corner of the main screen
//!
//! Controls: drag with either mouse button (or the arrow keys / WASD) to
//! pan, the wheel (or Page Up / Page Down) zooms toward the cursor, Home
//! shows the whole body, C turns the action cam on and off. Space pauses, 1 to 8 pick a speed (1x, 2x, 5x, 10x,
//! 30x, 100x, 300x, as fast as possible), + and - step it. F1: dev panel.
//! The Watch panel (bottom left): a button per specialist makes one free at
//! once and the camera follows it; drag or pan to let go (the wheel still
//! zooms, about the unit).
//! F2: fog of war on and off. F5 saves, F9 loads the newest save. The game
//! also autosaves every five minutes and on quitting (the last three kept).
mod air;
mod cine;
mod look;
mod machines;
mod runs;
mod rects;
#[cfg(windows)]
mod sampler;
mod antimatter;
mod bench;
mod blast;
mod fissure;
mod kinetic;
mod ion;
mod live;
mod paint;
mod camera;
mod dev;
mod hud;
mod power;
mod drones;
mod eyedropper;
mod finder;
mod fx;
mod glow;
mod lava;
mod fog;
mod log;
mod farview;
mod builders;
mod incoming;
mod runtree;
mod campaign;
mod home;
mod homeworld;
mod starmap;
mod ideas;
mod homepages;
mod travel;
mod furnace_ship;
mod treepage;
mod blockfont;
mod galaxy;
mod cull;
mod flockflow;
mod flowaudit;
mod pace;
mod saves;
mod sim;
mod smoke;
mod tape;
mod stars;
mod acc_devices;
mod acc_parts;
mod accumulator;
mod energy_art;
mod stockpile;
mod storage;
mod swarmview;
mod sway;
mod lights;
mod cargo;
mod eships;
mod parts;
mod rnd;
mod rig;
mod rigs;
mod tiles;
mod tune;
mod units;
mod view;
mod watch;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use std::path::PathBuf;
use std::sync::Arc;

/// What the command line asked for.
/// The specialists to deploy this run (`--units`), over economy.toml's
/// game_deploys.
pub static UNITS: std::sync::OnceLock<Vec<dft_sim::production::Unit>> = std::sync::OnceLock::new();

#[derive(Resource, Clone, Debug)]
pub struct Options {
    pub body: String,
    pub seed: Option<u64>,
    pub radius_km: Option<f64>,
    pub glamour: f64,
    pub speed: usize,
    pub paused: bool,
    pub run_s: Option<f64>,
    pub dev: bool,
    /// The campaign: the loop between runs (campaign.rs), and the home base at once.
    pub campaign: bool,
    /// `--pebble <rung>[:<n>]`: pebble n (0 first) of that rung (1 first) of the ladder, generated
    /// (dft-sim src/targets.rs `pebble`, the small start; seed from --seed, else 1).
    pub pebble: Option<(usize, usize)>,
    pub home: bool,
    pub free_drones: Option<u64>,
    pub quit_after: Option<f64>,
    pub full_detail: bool,
    pub camera: Option<String>,
    pub no_fog: bool,
    pub no_director: bool,
    pub free_zoom: bool,
    pub screenshot: Option<PathBuf>,
    /// With --screenshot: this many pictures, a few frames apart (name-0.png, ...).
    pub frames: u32,
    /// With --screenshot: the game plays on after the first picture, one
    /// every this many real seconds (--film).
    pub film: Option<f64>,
    pub view: Option<(f64, f64, f64)>,
    /// --pan amp_m,period_s: the view swings side to side along the ground
    /// round --view's point, for the stress bench's moving camera (the
    /// performance critic, 11 Dec: every scene's view stood still).
    pub pan: Option<(f64, f64)>,
    /// Keep the view on the first unit of this kind (--watch forester).
    pub watch: Option<String>,
    /// Press this unit's Watch button 30 game seconds in (--summon sapper).
    pub summon: Option<String>,
    /// Rigs made free to watch (--rig tiller:elite,maw:oc), --rig-at game s in, over the
    /// busiest flock or (--rig-here) --view's point; the view follows the first unless
    /// --rig-still, --rig-up m over it (rigs.rs).
    pub rigs: Vec<(dft_sim::swarm::RigKind, dft_sim::swarm::Tier)>,
    /// Built kinds' tiers from the start (--tier sapper:elite,cutter:oc; units/tiers.rs).
    pub tiers: Vec<(dft_sim::swarm::Hull, dft_sim::swarm::Tier)>,
    /// The view kept over the busiest flock (--follow flock), on where it cuts (--follow cuts),
    /// over it then up with the first hauler to lift off (--follow hauler), on the first
    /// Accumulator (--follow acc) or its feet (--follow feet), --rig-up m over it (rigs.rs): to
    /// film cutters, haulers, Accumulators (tools/film/unitfilm.sh).
    pub follow: Option<String>,
    pub rig_at: f64,
    pub rig_here: bool,
    pub rig_still: bool,
    pub rig_up: f64,
    /// A charge under the middle of the view, 2 game seconds after --run-s
    /// (--test-blast 100, or 100,40,conv: 100 kt, 40 m down, conventional).
    pub test_blast: Option<sim::TestBlast>,
    /// Further --test-blast charges: each 5 game s after the last, 400 m
    /// further along the view (a suite of charges going off together).
    pub more_blasts: Vec<sim::TestBlast>,
    /// --test-collapse: width, height, depth (m), sand.
    pub test_collapse: Option<(f64, f64, f64, bool)>,
    /// The test-blast panel: a yield slider and a Detonate button (--blast-panel).
    pub blast_panel: bool,
    /// --salvo: the test blast sent as a salvo (see dft_sim::swarm::Salvo).
    pub salvo: Option<dft_sim::swarm::Salvo>,
    /// Blocks drawn the 5 Nov way (--old-look), for comparison.
    pub old_look: bool,
    pub size: (u32, u32),
    /// A window of `size` (--size, --windowed) rather than maximized.
    pub windowed: bool,
    /// A save to load at the start: "last" for the newest, or a file.
    pub load: Option<String>,
    /// Autosave every few minutes and on quitting (off for benchmarks).
    pub autosave: bool,
    /// Open without taking focus, behind other windows (benchmarks).
    pub background: bool,
    /// --shots t1,t2,...: pictures of the screen at those game seconds after
    /// the test blast (or collapse) is set off, to logs/shot-<t>.png, then
    /// quit (Claude's filming of explosions: the same moments at any load).
    pub shots: Vec<f64>,
    /// --test-sapper <kt>: a sapper of that yield sent under the middle of
    /// the view 2 game s in, the game run fast until it arms, then at 1x;
    /// --shots then count from its blast (Claude's sapper filming, 7 Dec).
    pub test_sapper: Option<f64>,
    /// A small window in the top right corner of the main screen (tests run
    /// while Benjamin works: opened over his work, it was in the way).
    pub corner: bool,
}

impl Options {
    fn parse() -> Result<Options, String> {
        let mut o = Options {
            body: "rubble-asteroid".into(),
            seed: None,
            radius_km: None,
            glamour: 0.4,
            speed: 0,
            paused: false,
            run_s: None,
            dev: false,
            campaign: false,
            pebble: None,
            home: false,
            free_drones: None,
            quit_after: None,
            full_detail: false,
            camera: None,
            no_fog: false,
            // While the game is being built the player drives: the action
            // cam and the zoom limit are opt-in (--director, --zoom-limit).
            no_director: true,
            free_zoom: true,
            screenshot: None,
            frames: 1,
            film: None,
            view: None,
            pan: None,
            watch: None,
            summon: None,
            rigs: Vec::new(),
            tiers: Vec::new(),
            follow: None,
            rig_at: 20.0,
            rig_here: false,
            rig_still: false,
            rig_up: 6.0,
            test_blast: None,
            more_blasts: Vec::new(),
            test_collapse: None,
            blast_panel: false,
            salvo: None,
            old_look: false,
            size: (1600, 900),
            windowed: false,
            load: None,
            autosave: true,
            background: false,
            corner: false,
            shots: Vec::new(),
            test_sapper: None,
        };
        let a: Vec<String> = std::env::args().skip(1).collect();
        let mut i = 0;
        let val = |i: usize| a.get(i + 1).cloned().ok_or(format!("{} needs a value", a[i]));
        while i < a.len() {
            let mut used = 2;
            match a[i].as_str() {
                "--body" => o.body = val(i)?,
                "--seed" => o.seed = Some(val(i)?.parse().map_err(|_| "--seed takes a number")?),
                "--radius-km" => o.radius_km = Some(val(i)?.parse().map_err(|_| "--radius-km takes a number")?),
                "--glamour" => o.glamour = val(i)?.parse().map_err(|_| "--glamour takes a number")?,
                "--speed" => {
                    let s: usize = val(i)?.parse().map_err(|_| "--speed takes 1 to 8")?;
                    o.speed = s.clamp(1, sim::SPEEDS.len()) - 1;
                }
                "--run-s" => o.run_s = Some(val(i)?.parse().map_err(|_| "--run-s takes seconds")?),
                "--paused" => {
                    o.paused = true;
                    used = 1;
                }
                "--bench-drones" => o.free_drones = Some(val(i)?.parse().map_err(|_| "--bench-drones takes a number")?),
                // The specialists to deploy (testbeds): "all", or a list such
                // as "sapper,tunneler,heatsink,forester,abductor". Overrides
                // economy.toml's game_deploys for this run.
                "--units" => {
                    let v = val(i)?;
                    use dft_sim::production::Unit;
                    let all = [Unit::Sapper, Unit::Tunneler, Unit::HeatSink, Unit::Forester, Unit::Abductor];
                    let list: Vec<Unit> = if v == "all" {
                        all.to_vec()
                    } else {
                        v.split(',')
                            .map(|n| match n.trim() {
                                "sapper" => Ok(Unit::Sapper),
                                "tunneler" => Ok(Unit::Tunneler),
                                "heatsink" => Ok(Unit::HeatSink),
                                "forester" => Ok(Unit::Forester),
                                "abductor" => Ok(Unit::Abductor),
                                o => Err(format!("--units: no unit {o}")),
                            })
                            .collect::<Result<_, _>>()?
                    };
                    let _ = UNITS.set(list);
                }
                "--quit-after" => o.quit_after = Some(val(i)?.parse().map_err(|_| "--quit-after takes seconds")?),
                "--camera" => {
                    // The plan is optional: the next word, unless it's another option.
                    match a.get(i + 1).filter(|v| !v.starts_with("--")) {
                        Some(p) => o.camera = Some(p.clone()),
                        None => {
                            o.camera = Some(bench::DEFAULT_PLAN.into());
                            used = 1;
                        }
                    }
                }
                "--no-director" => {
                    o.no_director = true;
                    used = 1;
                }
                "--director" => {
                    o.no_director = false;
                    used = 1;
                }
                "--free-zoom" => {
                    o.free_zoom = true;
                    used = 1;
                }
                "--zoom-limit" => {
                    o.free_zoom = false;
                    used = 1;
                }
                "--no-fog" => {
                    o.no_fog = true;
                    used = 1;
                }
                "--full-detail" => {
                    o.full_detail = true;
                    used = 1;
                }
                "--continue" => {
                    o.load = Some("last".into());
                    used = 1;
                }
                "--load" => o.load = Some(val(i)?),
                "--background" => {
                    o.background = true;
                    used = 1;
                }
                "--test-sapper" => o.test_sapper = Some(val(i)?.parse().map_err(|_| "--test-sapper takes kt")?),
                "--shots" => {
                    o.shots = val(i)?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                }
                "--corner" => {
                    o.corner = true;
                    o.windowed = true;
                    o.size = (960, 540);
                    used = 1;
                }
                "--no-autosave" => {
                    o.autosave = false;
                    used = 1;
                }
                "--dev" => {
                    o.dev = true;
                    used = 1;
                }
                "--campaign" => {
                    o.campaign = true;
                    used = 1;
                }
                "--pebble" => {
                    let v = val(i)?;
                    let mut p = v.split(':');
                    let rung: usize = p.next().and_then(|x| x.parse().ok()).filter(|&x| x >= 1).ok_or("--pebble takes a rung from 1 (and :n)")?;
                    let n: usize = p.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                    o.pebble = Some((rung - 1, n));
                }
                "--home" => {
                    o.home = true;
                    o.campaign = true;
                    used = 1;
                }
                "--screenshot" => o.screenshot = Some(PathBuf::from(val(i)?)),
                "--frames" => o.frames = val(i)?.parse().map_err(|_| "--frames takes a number")?,
                "--film" => o.film = Some(val(i)?.parse().map_err(|_| "--film takes seconds")?),
                "--watch" => o.watch = Some(val(i)?),
                "--summon" => o.summon = Some(val(i)?),
                "--rig" => {
                    for one in val(i)?.split(',') {
                        let mut p = one.split(':');
                        let k = p.next().and_then(dft_sim::swarm::RigKind::parse).ok_or(format!("--rig: no unit called {one}"))?;
                        let t = dft_sim::swarm::Tier::parse(p.next().unwrap_or("normal")).ok_or(format!("--rig: no tier in {one}"))?;
                        o.rigs.push((k, t));
                    }
                }
                "--tier" => {
                    for one in val(i)?.split(',') {
                        let mut p = one.split(':');
                        let h = p.next().and_then(dft_sim::swarm::Hull::parse).ok_or(format!("--tier: no unit called {one}"))?;
                        let t = dft_sim::swarm::Tier::parse(p.next().unwrap_or("elite")).ok_or(format!("--tier: no tier in {one}"))?;
                        o.tiers.push((h, t));
                    }
                }
                "--follow" => o.follow = Some(val(i)?),
                "--rig-at" => o.rig_at = val(i)?.parse().map_err(|_| "--rig-at takes game seconds")?,
                "--rig-up" => o.rig_up = val(i)?.parse().map_err(|_| "--rig-up takes metres")?,
                "--rig-here" => {
                    o.rig_here = true;
                    used = 1;
                }
                "--rig-still" => {
                    o.rig_still = true;
                    used = 1;
                }
                "--test-collapse" => {
                    let v = val(i)?;
                    let parts: Vec<&str> = v.split(',').map(|x| x.trim()).collect();
                    let num = |k: usize, d: f64| parts.get(k).and_then(|x| x.parse::<f64>().ok()).unwrap_or(d);
                    o.test_collapse = Some((num(0, 600.0), num(1, 100.0), num(2, 150.0), parts.iter().any(|x| *x == "sand")));
                }
                "--test-blast" => {
                    let b = sim::TestBlast::parse(&val(i)?)?;
                    if o.test_blast.is_none() {
                        o.test_blast = Some(b);
                    } else {
                        o.more_blasts.push(b);
                    }
                }
                "--salvo" => {
                    // count,spread_m,height_min_m,height_max_m,stagger_s[,pattern[,waves,interval_s]]
                    let v = val(i)?;
                    let parts: Vec<&str> = v.split(',').map(str::trim).collect();
                    let num = |k: usize| parts.get(k).and_then(|x| x.parse::<f64>().ok());
                    let bad = || format!("--salvo takes count,spread_m,height_min_m,height_max_m,stagger_s[,pattern[,waves,interval_s]], not {v}");
                    let salvo = dft_sim::swarm::Salvo {
                        count: num(0).ok_or_else(bad)? as u32,
                        spread_m: num(1).ok_or_else(bad)?,
                        height_min_m: num(2).unwrap_or(0.0),
                        height_max_m: num(3).unwrap_or(0.0),
                        stagger_s: num(4).unwrap_or(0.0),
                        pattern: parts.get(5).and_then(|p| dft_sim::swarm::Pattern::parse(p)).unwrap_or_default(),
                        waves: num(6).unwrap_or(1.0) as u32,
                        interval_s: num(7).unwrap_or(0.0),
                    };
                    o.salvo = Some(salvo);
                }
                "--blast-panel" => {
                    o.blast_panel = true;
                    used = 1;
                }
                "--old-look" => {
                    o.old_look = true;
                    used = 1;
                }
                "--view" => {
                    let v: Vec<f64> = val(i)?.split(',').filter_map(|x| x.parse().ok()).collect();
                    if v.len() != 3 {
                        return Err("--view takes x,y,mpp".into());
                    }
                    o.view = Some((v[0], v[1], v[2]));
                }
                "--pan" => {
                    let v: Vec<f64> = val(i)?.split(',').filter_map(|x| x.parse().ok()).collect();
                    if v.len() != 2 || v[1] <= 0.0 {
                        return Err("--pan takes amp_m,period_s".into());
                    }
                    o.pan = Some((v[0], v[1]));
                }
                "--size" => {
                    let v: Vec<u32> = val(i)?.split('x').filter_map(|x| x.parse().ok()).collect();
                    if v.len() != 2 {
                        return Err("--size takes WIDTHxHEIGHT".into());
                    }
                    o.size = (v[0], v[1]);
                    o.windowed = true;
                }
                "--windowed" => {
                    o.windowed = true;
                    used = 1;
                }
                other => return Err(format!("unknown option {other}")),
            }
            i += used;
        }
        // A screenshot is of a still picture: paused unless asked to run first.
        if o.screenshot.is_some() && o.run_s.is_none() {
            o.paused = true;
        }
        // Benchmarks and screenshots leave the player's saves alone.
        if o.camera.is_some() || o.screenshot.is_some() || o.quit_after.is_some() {
            o.autosave = false;
        }
        Ok(o)
    }
}

/// The body being played (the generator), shared with the tile workers, and
/// what it was built from (for saves).
#[derive(Resource, Clone)]
pub struct Body(pub Arc<dft_sim::planet::Planet>, pub Arc<Source>);

/// What a body was built from: its type's name and the body file's text as
/// used (resized if asked), with the seed and glamour applied on top.
#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub text: String,
    pub seed: u64,
    pub glamour: f64,
}

/// The running simulation.
#[derive(Resource, Clone)]
pub struct Run(pub Arc<sim::Shared>);

/// Where the game's data lives: next to the executable's crate when run
/// with cargo, or a `data` folder beside the executable.
pub fn data_dir() -> PathBuf {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data");
    if here.exists() {
        return here;
    }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("data"))).unwrap_or_else(|| PathBuf::from("data"))
}

/// What to build: a body type, and optionally its seed, size and glamour.
#[derive(Clone, Debug)]
pub struct Recipe {
    pub body: String,
    pub seed: Option<u64>,
    pub radius_km: Option<f64>,
    pub glamour: f64,
    /// A body file's text to build from instead of data/bodies/<body>.toml (a campaign's target,
    /// generated by dft-sim src/targets.rs).
    pub text: Option<String>,
}

/// A game ready to play: the body, its simulation, what the body was built
/// from, and (when loaded from a save) where things were left.
pub struct Start {
    pub planet: Arc<dft_sim::planet::Planet>,
    pub sim: dft_sim::swarm::Sim,
    pub source: Source,
    pub restore: Option<saves::Restore>,
}

/// The body from its source, and the economy, from the data folder.
/// (Built as its replays build it: `dft_sim::replay::build_planet`. Life is
/// on in the game wherever a body's chemistry allows it.)
/// The cutter model the launcher asked for (DFT_SLOT_CUTTERS: 0 the old
/// flown cutters, 1 slots), over economy.toml's: for a new game and a
/// loaded one alike. (Applied to new games only, DFT_SLOT_CUTTERS=0
/// then F9 or `--continue` loaded the save with the statistical cutters:
/// the code review of 14 Dec 2026.)
pub fn cutter_model(eco: &mut dft_sim::economy::Economy) {
    dft_sim::replay::apply_economy(eco, &economy_changes());
}

/// The launcher's changes to the economy: DFT_SLOT_CUTTERS (0 the old flown
/// cutters, 1 slots) and DFT_ACC_TIER (the Accumulator's device, 0 furnace ..
/// 4 black hole: the testbed drops any of them), over
/// economy.toml's. Recorded with the body, so replays make the same.
pub fn economy_changes() -> Vec<(String, String)> {
    let mut out = Vec::new();
    match std::env::var("DFT_SLOT_CUTTERS").as_deref() {
        Ok("0") => out.push(("slot_cutters".to_string(), "0".to_string())),
        Ok("1") => out.push(("slot_cutters".to_string(), "1".to_string())),
        _ => {}
    }
    // (DFT_ACC_HERD=n: a herd of n Accumulators side by side, devices in turn: the performance
    // bench.)
    if let Some(n) = std::env::var("DFT_ACC_HERD").ok().and_then(|v| v.trim().parse::<u32>().ok()) {
        out.push(("acc_herd".to_string(), n.to_string()));
    }
    if let Some(t) = std::env::var("DFT_ACC_TIER").ok().and_then(|v| v.trim().parse::<u8>().ok()) {
        out.push(("acc_tier".to_string(), t.to_string()));
    }
    // (DFT_TOP_START=1: the mother swarm over the top of the map.)
    if std::env::var("DFT_TOP_START").as_deref() == Ok("1") {
        out.push(("top_start".to_string(), "1".to_string()));
    }
    // (The arrival, the Accumulator first, the swarm streaming in, its first cargo and energy
    // storage ships built before anything else (dft-sim units/arrival.rs; Benjamin, 21 Dec): every
    // new game's start; DFT_ARRIVAL=0 the old instant start.)
    // (Not for the performance bench, `--bench-drones`: its runs measured from the old start.)
    // (DFT_SCENARIO=name: play with data/scenarios/<name>.toml's economy (a tutorial body names
    // its own); DFT_OPTIONS=a,b: its stored options too.)
    if let Ok(s) = std::env::var("DFT_SCENARIO") {
        out.push(("scenario".to_string(), s.trim().to_string()));
    }
    if let Ok(o) = std::env::var("DFT_OPTIONS") {
        out.push(("options".to_string(), o.trim().to_string()));
    }
    // (The master swarm's upgrades over the starter swarm's economy (campaign.rs; dft-sim
    // src/master.rs economy_overlay), for a campaign's expedition.)
    let meta = META.lock().map(|m| m.clone()).unwrap_or_default();
    if !meta.is_empty() {
        out.push(("meta".to_string(), meta));
    }
    let bench = std::env::args().any(|a| a == "--bench-drones");
    out.push(("arrival".to_string(), if bench || std::env::var("DFT_ARRIVAL").as_deref() == Ok("0") { "0" } else { "1" }.to_string()));
    out
}

/// The master swarm's upgrades over the next body's economy ("path+=v;..."), set by the campaign
/// before it builds an expedition's body.
pub static META: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn build_body(src: &Source) -> Result<(Arc<dft_sim::planet::Planet>, dft_sim::economy::Economy), String> {
    let (planet, eco) = dft_sim::replay::build_planet(&data_dir(), &src.body_source())?;
    Ok((Arc::new(planet), eco))
}

impl Source {
    /// As a recording keeps it (src/replay.rs).
    pub fn body_source(&self) -> dft_sim::replay::BodySource {
        dft_sim::replay::BodySource { name: self.name.clone(), text: self.text.clone(), seed: self.seed, glamour: self.glamour, economy: economy_changes() }
    }
}

/// Build the body and a fresh simulation over it.
pub fn make(r: &Recipe) -> Result<Start, String> {
    let data = data_dir();
    let mut text = match &r.text {
        Some(t) => t.clone(),
        None => std::fs::read_to_string(data.join("bodies").join(format!("{}.toml", r.body))).map_err(|e| format!("{}: {e}", r.body))?,
    };
    if let Some(km) = r.radius_km {
        text = dft_sim::spec::resize_text(&text, km * 1000.0)?;
    }
    let seed = match r.seed {
        Some(s) => s,
        None => dft_sim::spec::BodySpec::parse(&text)?.seed,
    };
    let source = Source { name: r.body.clone(), text, seed, glamour: r.glamour };
    let (planet, mut eco) = build_body(&source)?;
    // (Cutters are slots, the statistical cutters: economy.toml's
    // units.slot_cutters, the default since 14 Dec 2026.
    // DFT_SLOT_CUTTERS=0 flies them one by one, the old model
    // (DFT_SLOT_CUTTERS=0); =1 forces slots. A recording replays
    // only with the same choice as it was made with.)
    cutter_model(&mut eco);
    let mut sim = dft_sim::swarm::Sim::new(dft_sim::world::World::shared(planet.clone()), eco);
    // Every fresh game is recorded, to be replayed in a test (F8 saves it:
    // see `save_recording`). DFT_NO_RECORD=1 turns it off.
    if std::env::var_os("DFT_NO_RECORD").is_none() {
        sim.start_recording(source.body_source());
    }
    Ok(Start { planet, sim, source, restore: None })
}

/// The window title's meter (Benjamin, 20 Dec: "an FPS tracker and a 60s 1% highest frame
/// time"): frames in the last second, and the slowest 1% of the last 60 s's frames (the 99th
/// percentile frame time, ms), refreshed twice a second after whatever title the game set.
fn fps_title(time: Res<Time<Real>>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>, mut st: Local<(std::collections::VecDeque<(f64, f32)>, f64)>) {
    const SEP: &str = "   |   ";
    let now = time.elapsed_secs_f64();
    let dt = time.delta_secs() * 1000.0;
    if dt > 0.0 {
        st.0.push_back((now, dt));
    }
    while st.0.front().is_some_and(|f| now - f.0 > 60.0) {
        st.0.pop_front();
    }
    if now - st.1 < 0.5 {
        return;
    }
    st.1 = now;
    let Ok(mut w) = windows.single_mut() else { return };
    let fps = st.0.iter().filter(|f| now - f.0 <= 1.0).count();
    let mut v: Vec<f32> = st.0.iter().map(|f| f.1).collect();
    let p99 = if v.is_empty() {
        0.0
    } else {
        let k = ((v.len() as f64 * 0.99) as usize).min(v.len() - 1);
        *v.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap()).1
    };
    let base = w.title.split(SEP).next().unwrap_or("").to_string();
    let t = format!("{base}{SEP}{fps} fps  ·  1% high {p99:.1} ms (60 s)");
    if w.title != t {
        w.title = t;
    }
}

pub fn title(p: &dft_sim::planet::Planet) -> String {
    format!("The Dark Forest Theory · {} · {:.0} km · seed {}", p.spec.name, p.radius / 1000.0, p.spec.seed)
}

fn main() {
    // (--where-host: which window the test window would go over and the
    // virtual desktop it is on, then quit; no window of its own.)
    if std::env::args().any(|a| a == "--where-host") {
        host_report();
        return;
    }
    // (The frame's own thread above the simulation: see sim::drawing_priority.)
    sim::drawing_priority();
    #[cfg(windows)]
    sampler::start();
    // The simulation's parallel work gets two thirds of the machine.
    let threads = dft_sim::use_sim_threads();
    println!("simulation threads: {threads}");
    let o = match Options::parse() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if o.old_look {
        dft_sim::texture::set_style(dft_sim::texture::Style::Old);
    }
    // (The campaign decides the first body: the tutorial, the expedition under way, or one held
    // behind the home base.)
    let cstart = campaign::startup(o.campaign, o.home, o.glamour);
    let mut recipe = cstart.recipe.clone().unwrap_or(Recipe { body: o.body.clone(), seed: o.seed, radius_km: o.radius_km, glamour: o.glamour, text: None });
    // (A pebble of the ladder, generated: the small start.)
    if let Some((rung, n)) = o.pebble.filter(|_| !o.campaign) {
        let spec = dft_sim::master::Campaign::load(&data_dir()).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2);
        });
        let t = dft_sim::targets::pebble(&spec, o.seed.unwrap_or(1), rung, n);
        match dft_sim::targets::body_text(&spec, &t) {
            Ok(text) => recipe = Recipe { body: t.name.clone(), seed: Some(t.seed), radius_km: None, glamour: o.glamour, text: Some(text) },
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2);
            }
        }
    }
    let started = match &o.load {
        Some(which) => saves::find(which).and_then(|p| saves::read_file(&p)).map_err(|e| format!("couldn't load the save: {e}")),
        None => make(&recipe).map_err(|e| format!("couldn't build the body: {e}")),
    };
    let start = match started {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let Start { planet, sim, source, restore } = start;
    // (With a test blast, --run-s sets only when it goes off (2 game s
    // after): paused there, a swarm bench's blast never came; 10 Dec.)
    // (A filmed test blast starts at 10x: at full speed a small body ran
    // past the blast while the window was still opening, and every shot
    // was taken at once afterwards; 13 Dec. The lead-in runs faster once
    // the window is up: `shots`.)
    let lead = if o.test_blast.is_some() && !o.shots.is_empty() { 3 } else { sim::SPEEDS.len() - 1 };
    let control = sim::Control { weights: None, auto_research: None, drop_acc: None, speed: if o.run_s.is_some() { lead } else { o.speed }, paused: o.paused || campaign::HOLD.load(std::sync::atomic::Ordering::Relaxed), pause_at: if o.test_blast.is_some() { None } else { o.run_s }, free_drones: o.free_drones, attention: None, focus: None, view: None, full_detail: o.full_detail, summon: None, rigs: [None; 8], tiers: [None; 8], sapper: None, blast: None, prime: None, collapse: None, quit: false };
    let script = match o.camera.as_deref().map(bench::parse) {
        Some(Ok(steps)) => Some(bench::Script::new(steps)),
        Some(Err(e)) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
        None => None,
    };
    let run = sim::start(sim, control);
    // An ordinary window, maximized, unless asked for a set size (or opened
    // in the background for a benchmark).
    let mut window = Window {
        title: title(&planet),
        resolution: WindowResolution::new(o.size.0, o.size.1),
        focused: !o.background,
        window_level: if o.background { bevy::window::WindowLevel::AlwaysOnBottom } else { bevy::window::WindowLevel::Normal },
        // (DFT_NOVSYNC=1: frames as fast as they come, for the stress bench
        // to see how far over 60 a scene runs; capped at the screen's rate,
        // every scene that keeps up reads 60.)
        present_mode: if std::env::var("DFT_NOVSYNC").is_ok() || tape::asked() { bevy::window::PresentMode::AutoNoVsync } else { bevy::window::PresentMode::AutoVsync },
        ..default()
    };
    if !o.windowed && !o.background {
        window.set_maximized(true);
    }
    if o.corner {
        // (Shown once it is in the corner: see `to_corner`.)
        window.resolution = WindowResolution::new(o.size.0, o.size.1).with_scale_factor_override(1.0);
        window.visible = false;
    }
    let mut app = App::new();
    if let Some(s) = script {
        app.insert_resource(s);
    }
    if let Some(r) = restore {
        app.insert_resource(saves::Restoring(Some(r)));
    }
    app
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                // Two hardware threads fewer than the machine has for the
                // game's own pools, and at most three building tiles: the
                // simulation (and its helpers) gets a core of its own
                // rather than sharing one with a busy tile builder, which
                // zoomed out had it running a third slower.
                .set(bevy::app::TaskPoolPlugin {
                    task_pool_options: bevy::app::TaskPoolOptions {
                        max_total_threads: std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).max(4),
                        async_compute: bevy::app::TaskPoolThreadAssignmentPolicy { min_threads: 1, max_threads: 3, percent: 0.25, on_thread_spawn: None, on_thread_destroy: None },
                        // (Each frame's systems run here: above the
                        // simulation, see sim::drawing_priority.)
                        compute: bevy::app::TaskPoolThreadAssignmentPolicy { min_threads: 1, max_threads: usize::MAX, percent: 1.0, on_thread_spawn: Some(Arc::new(sim::drawing_priority)), on_thread_destroy: None },
                        ..default()
                    },
                }),
        )
        .insert_resource(ClearColor(Color::srgb_u8(6, 7, 12)))
        .insert_resource(Body(planet, Arc::new(source)))
        .insert_resource(Run(run))
        .insert_resource(cstart.campaign)
        .insert_resource(o)
        .add_plugins((view::ViewPlugin, tiles::TilesPlugin, drones::DronesPlugin, dev::DevPlugin, log::LogPlugin, bench::BenchPlugin, stars::StarsPlugin, fog::FogPlugin, camera::CameraPlugin, saves::SavesPlugin, eyedropper::EyedropperPlugin, stockpile::StockpilePlugin, finder::FinderPlugin, watch::WatchPlugin, blast::BlastPlugin)).add_plugins((live::LivePlugin, tune::TunePlugin, pace::PacePlugin, smoke::SmokePlugin, incoming::IncomingPlugin, runtree::RunTreePlugin, hud::HudPlugin, furnace_ship::FurnaceShipPlugin, treepage::TreePagePlugin))
        .add_plugins((air::AirPlugin, runs::RunsPlugin, rects::RectsPlugin, storage::StoragePlugin, swarmview::SwarmViewPlugin, lights::LightsPlugin, glow::GlowPlugin, lava::LavaPlugin, fx::FxPlugin, farview::FarViewPlugin))
        .add_plugins((tape::TapePlugin, rigs::RigsPlugin))
        .add_plugins((campaign::CampaignPlugin, home::HomePlugin, homeworld::HomeWorldPlugin))
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(Camera2d);
        })
        .add_systems(Update, (speed_keys.run_if(not(bevy_egui::input::egui_wants_any_keyboard_input)), screenshot_when_ready, quit_after, attention, watch_unit, unit_log, to_corner, shots, fps_title))
        .run();
}

/// With --watch: keep the view on the first unit of that kind (its body
/// in the middle of the screen).
fn watch_unit(o: Res<Options>, run: Res<Run>, mut view: ResMut<view::View>) {
    let Some(kind) = &o.watch else { return };
    let now = run.0.out.lock();
    let Some(u) = now.units.iter().find(|u| u.kind.name() == kind.as_str() && u.state != 9) else { return };
    let t = now.stats.time;
    let (x, y) = u.at(t);
    let r = (x * x + y * y).sqrt().max(1.0);
    let up = u.lift.max(10.0) as f64 * 0.6;
    view.x = x + x / r * up;
    view.y = y + y / r * up;
    view.mpp = view.mpp.min(0.25);
}

/// DFT_UNITDBG=1: every 5 game s, each specialist's kind, id, state and place (radius, angle)
/// on stderr, to find where and when they work (tools/film/unitfilm.sh).
fn unit_log(run: Res<Run>, mut last: Local<f64>) {
    if std::env::var_os("DFT_UNITDBG").is_none() {
        return;
    }
    let now = run.0.out.lock();
    let t = now.stats.time;
    if t - *last < 5.0 {
        return;
    }
    *last = t;
    for u in now.units.iter() {
        let (x, y) = u.at(t);
        eprintln!("unit t {t:.0} {} id {} state {} r {:.0} a {:.5} x {x:.0} y {y:.0}", u.kind.name().replace(' ', "_"), u.id, u.state, x.hypot(y), y.atan2(x));
    }
    for (at, p) in now.steam.iter().filter(|s| t - s.0 < 5.0) {
        eprintln!("steam t {t:.0} at {at:.1} x {:.0} y {:.0}", p.0, p.1);
    }
    for a in now.stats.accs.iter() {
        eprintln!("acc t {t:.0} id {} a {:.5} feet {:.0} {:.0} {:.0} {:.0} at {:.5} {:.5} {:.5} {:.5}", a.id, a.a, a.foot_r[0], a.foot_r[1], a.foot_r[2], a.foot_r[3], a.foot_a[0], a.foot_a[1], a.foot_a[2], a.foot_a[3]);
    }
    for h in now.haulers.iter() {
        eprintln!("hauler t {t:.0} id {} {:?} fill {:.2} x {:.0} y {:.0} to {:.0} {:.0} t0 {:.0} t1 {:.0}", h.id, h.state, h.fill, h.from.0, h.from.1, h.to.0, h.to.1, h.t0, h.t1);
    }
    for h in now.hubs.iter().filter(|h| h.3 > 0) {
        eprintln!("hub t {t:.0} x {:.0} y {:.0} state {} n {}", h.0, h.1, h.2, h.3);
    }
}

/// With --quit-after: close once that much real time has passed.
fn quit_after(o: Res<Options>, time: Res<Time<Real>>, mut exit: MessageWriter<AppExit>) {
    if o.quit_after.is_some_and(|s| time.elapsed_secs_f64() >= s) {
        exit.write(AppExit::Success);
    }
}

/// The zoom (m per pixel) closer than which the swarm on screen is flown
/// drone by drone (see dft_sim::swarm::FAR_MPP).
pub const FAR_MPP_GAME: f64 = dft_sim::swarm::FAR_MPP;

/// Loose matter only moves where it can be seen: on screen, and only when
/// cells there are at least half a pixel across. Elsewhere it waits, and
/// moves once the view comes over it.
fn attention(view: Res<view::View>, heading: Res<view::Heading>, run: Res<Run>) {
    const MARGIN: f64 = 128.0;
    let a = if view.mpp <= 2.0 {
        let (l, b, r, t) = view.bounds();
        Some([(l - MARGIN).floor() as i64, (r + MARGIN).ceil() as i64, (b - MARGIN).floor() as i64, (t + MARGIN).ceil() as i64])
    } else {
        None
    };
    // Cutters work cell by cell over twice the screen (half a screen more
    // each side), and only while one is big enough to see.
    let f = if view.mpp <= 2.0 {
        let (l, b, r, t) = view.bounds();
        let (w, h) = (0.5 * (r - l), 0.5 * (t - b));
        Some([(l - w).floor() as i64, (r + w).ceil() as i64, (b - h).floor() as i64, (t + h).ceil() as i64])
    } else {
        None
    };
    // The far field's view: what's on screen and where the view is heading
    // (a zoom's end, a pan a second on), so the swarm there is flown drone
    // by drone before it comes into sight.
    let v = {
        let (mut l, mut b, mut r, mut t) = view.bounds();
        let mut mpp = view.mpp;
        if let Some(((hl, hb, hr, ht), hm)) = heading.0 {
            // (Only where it's heading closer in: zoomed out, the whole
            // rectangle it spans would be huge and is far anyway.)
            if hm < crate::FAR_MPP_GAME {
                (l, b, r, t) = if mpp < crate::FAR_MPP_GAME { (l.min(hl), b.min(hb), r.max(hr), t.max(ht)) } else { (hl, hb, hr, ht) };
                mpp = mpp.min(hm);
            }
        }
        Some(([l.floor() as i64, r.ceil() as i64, b.floor() as i64, t.ceil() as i64], mpp))
    };
    let mut c = run.0.control.lock();
    c.view = v;
    if c.attention != Some(a) {
        c.attention = Some(a);
    }
    if c.focus != Some(f) {
        c.focus = Some(f);
    }
}

/// Space pauses; 1 to 8 pick a speed; + and - step it.
/// Saves the game's recording (see dft_sim::replay) to the logs folder:
/// `name`.dftrec. Prints where, or why not.
pub fn save_recording(run: &Run, name: &str) {
    let path = crate::log::log_dir().join(format!("{name}.dftrec"));
    let s = run.0.world();
    match s.save_recording(&path) {
        Ok(()) => println!("recording saved: {} (tick {})", path.display(), s.tick()),
        Err(e) => eprintln!("recording not saved: {e}"),
    }
}

fn speed_keys(keys: Res<ButtonInput<KeyCode>>, run: Res<Run>) {
    // F8: the game so far saved as a recording, to be replayed in a test.
    if keys.just_pressed(KeyCode::F8) {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        save_recording(&run, &format!("recording-{stamp}"));
    }
    let mut c = run.0.control.lock();
    if keys.just_pressed(KeyCode::Space) {
        c.paused = !c.paused;
    }
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8];
    for (i, k) in digits.iter().enumerate() {
        if keys.just_pressed(*k) {
            c.speed = i;
            c.paused = false;
        }
    }
    if keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) {
        c.speed = (c.speed + 1).min(sim::SPEEDS.len() - 1);
    }
    if keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) {
        c.speed = c.speed.saturating_sub(1);
    }
}

/// In screenshot mode: once the simulation has paused and every tile in view
/// is drawn, save the window and quit.
fn screenshot_when_ready(mut commands: Commands, o: Res<Options>, time: Res<Time>, tiles: Res<tiles::Tiles>, run: Res<Run>, mut state: Local<(u32, bool, u32)>, mut filmed: Local<f64>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = &o.screenshot else { return };
    let shoot = |commands: &mut Commands, n: u32| {
        let p = if o.frames > 1 {
            let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            path.with_file_name(format!("{stem}-{n}.png"))
        } else {
            path.clone()
        };
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(p));
    };
    if state.1 {
        state.0 += 1;
        // Filming: playing on, a picture every so often.
        if let Some(gap) = o.film {
            let now = time.elapsed_secs_f64();
            if state.2 < o.frames && now - *filmed >= gap {
                shoot(&mut commands, state.2);
                state.2 += 1;
                *filmed = now;
            }
            if state.2 >= o.frames && now - *filmed > 1.0 {
                exit.write(AppExit::Success);
            }
            return;
        }
        // More pictures, a few frames apart.
        if state.2 < o.frames && state.0 % 4 == 0 {
            shoot(&mut commands, state.2);
            state.2 += 1;
        }
        if state.2 >= o.frames && state.0 > 20 + 4 * o.frames {
            exit.write(AppExit::Success);
        }
        return;
    }
    // (Wait a moment at the start too: the GPU builds its pipelines in the
    // background and draws nothing until they're ready.)
    let paused = run.0.control.lock().paused;
    if paused && tiles.settled() && time.elapsed_secs() > 2.0 {
        state.0 += 1;
    } else {
        state.0 = 0;
    }
    if state.0 >= 10 {
        shoot(&mut commands, 0);
        state.1 = true;
        if o.film.is_some() {
            let mut c = run.0.control.lock();
            c.paused = false;
            c.speed = 0;
            *filmed = time.elapsed_secs_f64();
        }
        state.0 = 0;
        state.2 = 1;
    }
}

/// --corner: the window put over the window it was launched from (Claude
/// Code's), on that window's screen and no wider than it (Benjamin, 13 Dec:
/// "transpose it over the existing Claude Code Window and on the same
/// monitor ... not exceed the width of the Code window"; tests only), kept
/// on top without taking focus; then shown. With no such window found: the
/// top right corner of the main screen, as before.
fn to_corner(o: Res<Options>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>, mut state: Local<(u8, u32, isize, Option<IVec2>)>) {
    if !o.corner {
        return;
    }
    // On the Claude Code window's own virtual desktop, in its top right
    // corner over it, and nowhere else (Benjamin, 17 Dec: "it needs to be
    // snapped to the top right corner over top of the claude code window and
    // on it's dedicated desktop screen. I'm working on a different desktop
    // and it's just coming up on top of my work over and over"). Shown off
    // screen first, unfocused and out of the taskbar; moved to that desktop;
    // put in the corner only once Windows says it is there. If that is
    // never so (no Claude Code window found, or its desktop unknown), it
    // stays off screen.
    // (Since 21 Dec it stays off screen for good unless DFT_TEST_ON_SCREEN=1: Benjamin, "run the
    // game offscreen. your window is popping up over my full screen application", working on
    // the Claude Code window's own desktop, where the corner put it, always on top.)
    let Ok(mut w) = windows.single_mut() else { return };
    match state.0 {
        0 => {
            w.position = bevy::window::WindowPosition::At(IVec2::new(-32000, -32000));
            w.skip_taskbar = true;
            w.focused = false;
            w.visible = true;
            if std::env::var_os("DFT_TEST_ON_SCREEN").is_none() {
                eprintln!("test window: off screen (DFT_TEST_ON_SCREEN=1 to show it in Claude Code's corner)");
                state.0 = 3;
                return;
            }
            match host_window() {
                Some(((hx, hy, hw, _hh), host)) => {
                    // (No wider than the host; the same shape if it must shrink.)
                    let (ww, wh) = (w.physical_width() as i32, w.physical_height() as i32);
                    if ww > hw && hw > 200 {
                        let k = hw as f32 / ww as f32;
                        w.resolution.set_physical_resolution(hw as u32, (wh as f32 * k) as u32);
                    }
                    let ww = w.physical_width() as i32;
                    state.2 = host;
                    state.3 = Some(IVec2::new(hx + (hw - ww).max(0), hy));
                    eprintln!("test window: Claude Code's window at {hx},{hy} {hw}x{_hh}; off screen until on its desktop");
                    state.0 = 1;
                }
                None => {
                    eprintln!("test window: no Claude Code window found; off screen");
                    state.0 = 3;
                }
            }
        }
        1 => {
            state.1 += 1;
            if host_desktop_reached(state.2) {
                if let Some(p) = state.3 {
                    w.position = bevy::window::WindowPosition::At(p);
                    w.window_level = bevy::window::WindowLevel::AlwaysOnTop;
                    eprintln!("test window: on Claude Code's desktop, in its top right corner at {},{}", p.x, p.y);
                }
                state.0 = 2;
            } else if state.1 > 600 {
                eprintln!("test window: never got onto Claude Code's desktop; left off screen");
                state.0 = 3;
            }
        }
        _ => {}
    }
}

/// This program's window moved to the virtual desktop `host` is on; true
/// only once Windows says it is there (never when the host's desktop can't
/// be told: then it is no desktop's in particular, and stays off screen).
#[cfg(windows)]
fn host_desktop_reached(host: isize) -> bool {
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect, GetWindowThreadProcessId};
    #[repr(C)]
    struct Vtbl {
        query: unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *mut *mut core::ffi::c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        on_current: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut i32) -> i32,
        desktop_of: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut GUID) -> i32,
        move_to: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *const GUID) -> i32,
    }
    const CLSID: GUID = GUID { data1: 0xaa509086, data2: 0x5ca9, data3: 0x4c25, data4: [0x8f, 0x95, 0x58, 0x9d, 0x3c, 0x07, 0xb4, 0x8a] };
    const IID: GUID = GUID { data1: 0xa5cd92ff, data2: 0x29be, data3: 0x454c, data4: [0x8d, 0x04, 0xd8, 0x28, 0x79, 0xfb, 0x3f, 0x1b] };
    unsafe {
        struct Mine(u32, i64, isize);
        unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
            unsafe {
                let m = &mut *(l as *mut Mine);
                let mut pid = 0u32;
                GetWindowThreadProcessId(h, &mut pid);
                if pid != m.0 {
                    return 1;
                }
                let mut r = std::mem::zeroed();
                if GetWindowRect(h, &mut r) != 0 {
                    let a = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
                    if a > m.1 {
                        m.1 = a;
                        m.2 = h as isize;
                    }
                }
                1
            }
        }
        let mut mine = Mine(std::process::id(), 0, 0);
        EnumWindows(Some(each), &mut mine as *mut Mine as LPARAM);
        if mine.2 == 0 || host == 0 {
            return false;
        }
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
        if CoCreateInstance(&CLSID, std::ptr::null_mut(), CLSCTX_ALL, &IID, &mut obj) < 0 || obj.is_null() {
            return false;
        }
        let v = &**(obj as *mut *const Vtbl);
        let zero: GUID = std::mem::zeroed();
        let same = |a: &GUID, b: &GUID| a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4;
        let (mut want, mut have): (GUID, GUID) = (zero, zero);
        let mut ok = false;
        if (v.desktop_of)(obj, host as HWND, &mut want) >= 0 && !same(&want, &zero) {
            if (v.desktop_of)(obj, mine.2 as HWND, &mut have) < 0 || !same(&want, &have) {
                (v.move_to)(obj, mine.2 as HWND, &want);
                have = zero;
                (v.desktop_of)(obj, mine.2 as HWND, &mut have);
            }
            ok = same(&want, &have);
        }
        (v.release)(obj);
        ok
    }
}

#[cfg(not(windows))]
fn host_desktop_reached(_host: isize) -> bool {
    true
}

/// This program's own window marked never to take focus and kept out of the
/// taskbar and the task switcher (WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW); true
/// once done.
#[cfg(windows)]
#[allow(dead_code)]
fn quiet_window() -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowLongPtrW, GetWindowThreadProcessId, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
    unsafe {
        struct Mine(u32, Vec<isize>);
        unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
            unsafe {
                let m = &mut *(l as *mut Mine);
                let mut pid = 0u32;
                GetWindowThreadProcessId(h, &mut pid);
                if pid == m.0 {
                    m.1.push(h as isize);
                }
                1
            }
        }
        let mut mine = Mine(std::process::id(), Vec::new());
        EnumWindows(Some(each), &mut mine as *mut Mine as LPARAM);
        if mine.1.is_empty() {
            return false;
        }
        for h in mine.1 {
            let ex = GetWindowLongPtrW(h as HWND, GWL_EXSTYLE);
            let ex = (ex | WS_EX_NOACTIVATE as isize | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
            SetWindowLongPtrW(h as HWND, GWL_EXSTYLE, ex);
        }
        true
    }
}

#[cfg(not(windows))]
#[allow(dead_code)]
fn quiet_window() -> bool {
    true
}

/// The window of the nearest process above this one that has one (the
/// terminal or app Claude Code runs in): its left, top, width and height
/// in screen pixels. DFT_HOST_RECT=x,y,w,h overrides it.
fn host_window() -> Option<((i32, i32, i32, i32), isize)> {
    if let Ok(v) = std::env::var("DFT_HOST_RECT") {
        let n: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() == 4 {
            return Some(((n[0], n[1], n[2], n[3]), 0));
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
        use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER};
        unsafe {
            // The console it runs in, if that is a window of its own (a
            // classic console; under Windows Terminal it is hidden).
            let con = windows_sys::Win32::System::Console::GetConsoleWindow();
            if !con.is_null() && IsWindowVisible(con) != 0 {
                let mut r: RECT = std::mem::zeroed();
                if GetWindowRect(con, &mut r) != 0 && r.right - r.left > 200 {
                    return Some(((r.left, r.top, r.right - r.left, r.bottom - r.top), con as isize));
                }
            }
            // Each process's parent.
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap as isize == -1 {
                return None;
            }
            let mut parent = std::collections::HashMap::new();
            // (Console hosts, by the process that opened the console: a
            // classic console's window belongs to its conhost.)
            let mut host_of: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
            // (Claude Code's own processes: the chain up from a test can
            // break where a Unix shell's parent has gone, so it is walked
            // from these too.)
            let mut claudes: Vec<u32> = Vec::new();
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut e) != 0 {
                loop {
                    parent.insert(e.th32ProcessID, e.th32ParentProcessID);
                    let n = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                    let name = String::from_utf16_lossy(&e.szExeFile[..n]).to_ascii_lowercase();
                    if name == "claude.exe" {
                        claudes.push(e.th32ProcessID);
                    }
                    if name == "conhost.exe" || name == "openconsole.exe" {
                        host_of.entry(e.th32ParentProcessID).or_default().push(e.th32ProcessID);
                    }
                    if Process32NextW(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
            // Every visible top-level window, by its process, the biggest.
            struct Found(std::collections::HashMap<u32, (i64, RECT, isize)>);
            unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
                unsafe {
                    let f = &mut *(l as *mut Found);
                    if IsWindowVisible(h) == 0 || !GetWindow(h, GW_OWNER).is_null() {
                        return 1;
                    }
                    // (Never the desktop shell's own windows: launched through
                    // `timeout`, the walk up reached Explorer, and its
                    // "Program Manager" (the whole screen, on every desktop)
                    // was taken for Claude Code's window; the test window
                    // came up in the middle of whatever desktop Benjamin was
                    // on: 17 Dec.)
                    {
                        let mut cls = [0u16; 64];
                        let n = windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW(h, cls.as_mut_ptr(), 64);
                        let c = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
                        if matches!(c.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
                            return 1;
                        }
                    }
                    let mut pid = 0u32;
                    GetWindowThreadProcessId(h, &mut pid);
                    let mut r: RECT = std::mem::zeroed();
                    if GetWindowRect(h, &mut r) == 0 {
                        return 1;
                    }
                    let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
                    if area > 200 * 200 && f.0.get(&pid).is_none_or(|(a, _, _)| area > *a) {
                        f.0.insert(pid, (area, r, h as isize));
                    }
                    1
                }
            }
            let mut found = Found(std::collections::HashMap::new());
            EnumWindows(Some(each), &mut found as *mut Found as LPARAM);
            let walk = |start: u32| -> Option<(i64, RECT, isize)> {
                let mut pid = start;
                for _ in 0..32 {
                    let mine = std::iter::once(pid).chain(host_of.get(&pid).into_iter().flatten().copied());
                    if let Some(&(a, r, h)) = mine.filter_map(|q| found.0.get(&q)).max_by_key(|(a, _, _)| *a) {
                        return Some((a, r, h));
                    }
                    let Some(&pp) = parent.get(&pid) else { break };
                    if pp == 0 || pp == pid {
                        break;
                    }
                    pid = pp;
                }
                None
            };
            let hit = walk(std::process::id()).or_else(|| claudes.iter().filter_map(|&c| walk(c)).max_by_key(|(a, _, _)| *a));
            if let Some((_, r, h)) = hit {
                return Some(((r.left, r.top, r.right - r.left, r.bottom - r.top), h));
            }
        }
    }
    None
}

/// --where-host: the host window found, its process and title, and its
/// virtual desktop (and whether that is the one in view).
#[cfg(windows)]
fn host_report() {
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowTextW, GetWindowThreadProcessId};
    let Some((r, h)) = host_window() else {
        println!("no host window found");
        return;
    };
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(h as HWND, &mut pid);
        let mut buf = [0u16; 256];
        let n = GetWindowTextW(h as HWND, buf.as_mut_ptr(), 256);
        println!("host window {h:#x} pid {pid} at {},{} {}x{} title {:?}", r.0, r.1, r.2, r.3, String::from_utf16_lossy(&buf[..n.max(0) as usize]));
        #[repr(C)]
        struct Vtbl {
            query: unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *mut *mut core::ffi::c_void) -> i32,
            add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
            release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
            on_current: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut i32) -> i32,
            desktop_of: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut GUID) -> i32,
            move_to: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *const GUID) -> i32,
        }
        const CLSID: GUID = GUID { data1: 0xaa509086, data2: 0x5ca9, data3: 0x4c25, data4: [0x8f, 0x95, 0x58, 0x9d, 0x3c, 0x07, 0xb4, 0x8a] };
        const IID: GUID = GUID { data1: 0xa5cd92ff, data2: 0x29be, data3: 0x454c, data4: [0x8d, 0x04, 0xd8, 0x28, 0x79, 0xfb, 0x3f, 0x1b] };
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
        if CoCreateInstance(&CLSID, std::ptr::null_mut(), CLSCTX_ALL, &IID, &mut obj) < 0 || obj.is_null() {
            println!("no virtual desktop manager");
            return;
        }
        let v = &**(obj as *mut *const Vtbl);
        let mut g: GUID = std::mem::zeroed();
        let hr = (v.desktop_of)(obj, h as HWND, &mut g);
        let mut cur = 0i32;
        let hr2 = (v.on_current)(obj, h as HWND, &mut cur);
        println!("its desktop {:08x}-{:04x} (result {hr:#x}); on the desktop in view: {} (result {hr2:#x})", g.data1, g.data2, cur != 0);
        (v.release)(obj);
    }
}

#[cfg(not(windows))]
fn host_report() {}

/// Put this program's own window on the virtual desktop window `host` is on
/// (Benjamin, 14 Dec: "over top of the Claude Code window within the desktop
/// that the code window sits": a new window opens on the desktop he is
/// looking at, which may be another). True once it is there (or there is
/// nothing to do); false to try again next frame.
#[cfg(windows)]
#[allow(dead_code)]
fn to_host_desktop(host: isize, say: bool) -> bool {
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect, GetWindowThreadProcessId};
    if host == 0 {
        return true;
    }
    // IVirtualDesktopManager, by hand (windows-sys has no COM wrappers).
    #[repr(C)]
    struct Vtbl {
        query: unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *mut *mut core::ffi::c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        on_current: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut i32) -> i32,
        desktop_of: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut GUID) -> i32,
        move_to: unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *const GUID) -> i32,
    }
    const CLSID: GUID = GUID { data1: 0xaa509086, data2: 0x5ca9, data3: 0x4c25, data4: [0x8f, 0x95, 0x58, 0x9d, 0x3c, 0x07, 0xb4, 0x8a] };
    const IID: GUID = GUID { data1: 0xa5cd92ff, data2: 0x29be, data3: 0x454c, data4: [0x8d, 0x04, 0xd8, 0x28, 0x79, 0xfb, 0x3f, 0x1b] };
    unsafe {
        // This program's own window (the biggest it has).
        struct Mine(u32, i64, isize);
        unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
            unsafe {
                let m = &mut *(l as *mut Mine);
                let mut pid = 0u32;
                GetWindowThreadProcessId(h, &mut pid);
                if pid != m.0 {
                    return 1;
                }
                let mut r = std::mem::zeroed();
                if GetWindowRect(h, &mut r) != 0 {
                    let a = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
                    if a > m.1 {
                        m.1 = a;
                        m.2 = h as isize;
                    }
                }
                1
            }
        }
        let mut mine = Mine(std::process::id(), 0, 0);
        EnumWindows(Some(each), &mut mine as *mut Mine as LPARAM);
        if mine.2 == 0 {
            return false;
        }
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
        if CoCreateInstance(&CLSID, std::ptr::null_mut(), CLSCTX_ALL, &IID, &mut obj) < 0 || obj.is_null() {
            eprintln!("test window: no virtual desktop manager");
            return true;
        }
        let v = &**(obj as *mut *const Vtbl);
        let (mut want, mut have): (GUID, GUID) = (std::mem::zeroed(), std::mem::zeroed());
        let same = |a: &GUID, b: &GUID| a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4;
        let mut ok = true;
        if (v.desktop_of)(obj, host as HWND, &mut want) >= 0 && !same(&want, &std::mem::zeroed()) {
            (v.desktop_of)(obj, mine.2 as HWND, &mut have);
            let mut host_in_view = 1i32;
            (v.on_current)(obj, host as HWND, &mut host_in_view);
            if !same(&want, &have) {
                let hr = (v.move_to)(obj, mine.2 as HWND, &want);
                (v.desktop_of)(obj, mine.2 as HWND, &mut have);
                ok = same(&want, &have);
                eprintln!("test window: sent to the host window's desktop ({}; the host's desktop is {} in view)", if ok { "there".to_string() } else { format!("not there yet, result {hr:#x}") }, if host_in_view != 0 { "the one" } else { "not the one" });
            } else if say {
                eprintln!("test window: on the host window's desktop (which is {} in view)", if host_in_view != 0 { "the one" } else { "not the one" });
            }
        }
        (v.release)(obj);
        ok
    }
}

#[cfg(not(windows))]
fn to_host_desktop(_host: isize, _say: bool) -> bool {
    true
}

/// --shots: a picture at each of those game seconds after the test blast
/// (game second 2 after the start's run), then quit.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn shots(mut commands: Commands, o: Res<Options>, run: Res<Run>, fleet: Res<drones::Fleet>, mut next: Local<usize>, mut done_at: Local<Option<f64>>, mut base: Local<Option<f64>>, time: Res<Time<Real>>, mut exit: MessageWriter<AppExit>, saving: Local<std::sync::Arc<std::sync::atomic::AtomicBool>>, mut held: Local<bool>) {
    if o.shots.is_empty() {
        return;
    }
    // (The game holds still until each picture is saved: with the screen
    // asleep Windows draws a window 4 times a second, a screenshot takes
    // several frames, and the shots after the first were skipped as
    // "duplicate"; 13 Dec, at night.)
    if saving.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    if *held {
        *held = false;
        run.0.control.lock().paused = false;
    }
    // (A test sapper: from when its blast starts.)
    if o.test_sapper.is_some() && base.is_none() && std::env::var_os("DFT_SHOT_SEND").is_some() {
        *base = Some(2.0);
    }
    if o.test_sapper.is_some() && base.is_none() {
        if run.0.out.lock().stats.blasts == 0 {
            return;
        }
        *base = Some(fleet.clock);
        eprintln!("test sapper: blast at game {:.2}", fleet.clock);
    }
    if let Some(t) = *done_at {
        if time.elapsed_secs_f64() > t + 1.5 {
            exit.write(AppExit::Success);
        }
        return;
    }
    // (The moment drawn, which runs smoothly between the simulation's ticks:
    // shots between ticks show what is drawn between them.)
    let now = fleet.clock - base.unwrap_or(o.run_s.unwrap_or(30.0) + 2.0);
    // Between shots far apart the game runs fast (30x, or 5x when the next
    // is near), back to 1x 2.5 game s before each, so a film's long tail of
    // a fading cloud takes seconds, not minutes (8 Dec, Benjamin: iterate
    // faster). DFT_SHOTS_REALTIME=1 keeps 1x throughout.
    // (The lead-in before a test blast's countdown runs fast too.)
    if o.test_sapper.is_none() && o.test_blast.is_some() && now < -7.0 && (std::env::var_os("DFT_SHOTS_REALTIME").is_none() || std::env::var_os("DFT_FAST_LEADIN").is_some()) {
        let mut c = run.0.control.lock();
        if !c.paused {
            c.speed = 4;
        }
    } else if o.test_sapper.is_none() && o.test_blast.is_some() && now < 0.5 && (std::env::var_os("DFT_SHOTS_REALTIME").is_none() || std::env::var_os("DFT_FAST_LEADIN").is_some()) {
        // (Back to 1x for the countdown: with DFT_FAST_LEADIN alone the
        // fast lead-in ran on through the blast and the stress bench timed
        // a game at 4x; 10 Dec.)
        run.0.control.lock().speed = 0;
    } else if now >= 0.5 && std::env::var_os("DFT_SHOTS_REALTIME").is_none() {
        if let Some(t) = o.shots.get(*next) {
            let gap = t - now;
            let want = if gap > 12.0 { 4 } else if gap > 2.5 { 2 } else { 0 };
            let mut c = run.0.control.lock();
            if !c.paused {
                c.speed = want;
            }
        }
    }
    while *next < o.shots.len() && now >= o.shots[*next] {
        let t = o.shots[*next];
        let path = crate::log::log_dir().join(format!("shot-{t:06.2}.png"));
        saving.store(true, std::sync::atomic::Ordering::Relaxed);
        let flag = saving.clone();
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path))
            .observe(move |_: On<bevy::render::view::screenshot::ScreenshotCaptured>| flag.store(false, std::sync::atomic::Ordering::Relaxed));
        run.0.control.lock().paused = true;
        *held = true;
        // (DFT_COLUMN=x,y: the ground straight up from there printed at each
        // shot, for tracking down what the screen shows.)
        if let Some(at) = std::env::var("DFT_COLUMN").ok().and_then(|v| {
            let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            (p.len() == 2).then(|| (p[0], p[1]))
        }) {
            eprintln!("column at {t} s:{}", run.0.world().column_report(at));
        }
        *next += 1;
        break;
    }
    if *next >= o.shots.len() {
        *done_at = Some(time.elapsed_secs_f64());
        // (The film's run, to replay in a test: logs/film.dftrec.)
        save_recording(&run, "film");
    }
}
