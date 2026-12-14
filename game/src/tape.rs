//! The tape: the game filmed frame by frame on its own clock.
//!
//! Benjamin, 14 Dec 2026: "tie your screen recording to the frame timings
//! so you can slow-mo, pause, and fast forward in any increment you want".
//! A film of shots every few seconds (`--shots`) misses what happens
//! between them, and runs on the wall clock, so what a frame shows depends
//! on how busy the machine was.
//!
//! With `DFT_TAPE` set the game is frame-locked: every frame drawn moves
//! game time on by an exact step, the simulation runs to that time and the
//! screen waits for it (sim.rs `LOCK_TO`), and the screen's own clock
//! (`Time<Real>`, pace.rs) moves by the same frame. Nothing the game shows
//! depends on the wall clock, so a take can be slowed, sped up or filmed
//! again from the same start and shows the same thing.
//!
//! `DFT_TAPE` is a plan of stretches, in game seconds from time zero:
//!   `<until>@<speed>x[/<every>]`, comma-separated, e.g.
//!   `5@0.25x/1,60@1x/6,300@1x/60`
//! To 5 s at a quarter speed (each frame 1/240 game s), every frame kept;
//! to 60 s at 1x (1/60 s a frame), every sixth kept; to 300 s, one a
//! second. Speeds over 1 are the game's own fast speeds (each frame that
//! many sixtieths, as playing at that speed does). `/0` keeps none (to
//! pass over a stretch). With no `/every`, about ten a game second.
//!
//! Time zero: a test sapper's blast; a test blast's moment (`--run-s` + 2);
//! else `DFT_TAPE_ZERO` game seconds (default 0). Before it the game runs
//! at the speed set (30x at most), unfilmed.
//!
//! Frames go to `DFT_TAPE_DIR` (default logs/tape) as `t+000012.250.png`
//! (seconds from zero), with `index.csv`: file, seconds from zero, game
//! time, frame number, the frame's real time on this machine (ms), and how
//! long the screen waited for the simulation (ms). tools/film/tape.py
//! reads them (sheets, GIFs at any speed, an activity trace).

use bevy::prelude::*;
use std::io::Write;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The screen clock's step this frame, seconds (bits of an f64; 0: no
/// tape). pace.rs takes it in place of the wall clock's.
static REAL_STEP: AtomicU64 = AtomicU64::new(0);

/// The step the screen's clock takes this frame, with a tape running.
pub fn real_step() -> Option<f64> {
    let b = REAL_STEP.load(Ordering::Relaxed);
    (b != 0).then(|| f64::from_bits(b))
}

/// Whether a tape is asked for (the window then takes frames as fast as
/// they come).
pub fn asked() -> bool {
    std::env::var_os("DFT_TAPE").is_some()
}

#[derive(Clone, Copy, Debug)]
struct Stretch {
    until: f64,
    speed: f64,
    every: u32,
}

#[derive(Resource)]
struct Tape {
    plan: Vec<Stretch>,
    dir: std::path::PathBuf,
    index: Option<std::fs::File>,
    zero: Option<f64>,
    zero_asked: f64,
    /// The game time drawn.
    t: Option<f64>,
    frame: u64,
    /// Frames since the stretch began, and which stretch.
    in_stretch: u64,
    stretch: usize,
    pending: Arc<AtomicUsize>,
    kept: u64,
    done: Option<Instant>,
    held: u64,
    told: bool,
}

pub struct TapePlugin;

/// A clip: the screen recorded while the player has Record on (the button
/// by the clock, bottom left, or F7), as it plays, on the wall clock
/// (Benjamin, 14 Dec 2026: "put a timer up in the bottom left of the
/// screen along with a record button so if something breaks, I can record
/// it happening without you needing to second guess"). Ten frames a second
/// into logs/clips/clip-<time>/ with an index.csv tape.py reads (seconds
/// since Record was pressed, game time, the view, the speed), and, when
/// it is stopped, the game's own recording (clip.dftrec: the simulation
/// replayed from it in a test).
#[derive(Resource, Default)]
pub struct Clip {
    pub on: bool,
    dir: std::path::PathBuf,
    index: Option<std::fs::File>,
    began: Option<Instant>,
    last: Option<Instant>,
    frames: u64,
    pending: Arc<AtomicUsize>,
    /// What to say by the button (where the last clip went), and since when.
    pub note: Option<(String, Instant)>,
    ask: bool,
}

impl Clip {
    /// Record on or off, at the next frame.
    pub fn press(&mut self) {
        self.ask = true;
    }

    /// Seconds recorded so far.
    pub fn seconds(&self) -> f64 {
        self.began.map_or(0.0, |b| b.elapsed().as_secs_f64())
    }
}

const CLIP_EVERY_S: f64 = 0.1;

fn clip(mut commands: Commands, mut clip: ResMut<Clip>, keys: Res<ButtonInput<KeyCode>>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, view: Res<crate::view::View>, pace: Res<crate::pace::Pace>) {
    let Some(run) = run else { return };
    let clip = &mut *clip;
    if keys.just_pressed(KeyCode::F7) {
        clip.ask = true;
    }
    if std::mem::take(&mut clip.ask) {
        if clip.on {
            clip.on = false;
            let path = clip.dir.join("clip.dftrec");
            let saved = run.0.world().save_recording(&path).is_ok();
            let said = format!("{} frames in {}{}", clip.frames, clip.dir.display(), if saved { "" } else { " (the game's recording was not saved)" });
            println!("clip saved: {said}");
            clip.note = Some((said, Instant::now()));
            clip.index = None;
            clip.began = None;
        } else {
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            clip.dir = crate::log::log_dir().join("clips").join(format!("clip-{stamp}"));
            if std::fs::create_dir_all(&clip.dir).is_err() {
                clip.note = Some(("could not make the clip's folder".into(), Instant::now()));
                return;
            }
            clip.index = std::fs::File::create(clip.dir.join("index.csv")).ok().map(|mut f| {
                let _ = writeln!(f, "file,rel_s,game_s,frame,frame_ms,wait_ms,speed,view_x,view_y,mpp");
                f
            });
            clip.on = true;
            clip.began = Some(Instant::now());
            clip.last = None;
            clip.frames = 0;
            clip.note = None;
        }
    }
    if !clip.on || clip.last.is_some_and(|l| l.elapsed().as_secs_f64() < CLIP_EVERY_S) || clip.pending.load(Ordering::Relaxed) > 8 {
        return;
    }
    clip.last = Some(Instant::now());
    let rel = clip.seconds();
    let name = format!("t{rel:+011.3}.png");
    let speed = crate::sim::SPEEDS[run.0.control.lock().speed.min(crate::sim::SPEEDS.len() - 1)];
    if let Some(f) = clip.index.as_mut() {
        let _ = writeln!(f, "{name},{rel:.4},{:.4},{},{:.2},0,{speed},{:.2},{:.2},{:.4}", fleet.clock, clip.frames, pace.raw * 1000.0, view.x, view.y, view.mpp);
    }
    clip.frames += 1;
    clip.pending.fetch_add(1, Ordering::Relaxed);
    let flag = clip.pending.clone();
    commands
        .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
        .observe(bevy::render::view::screenshot::save_to_disk(clip.dir.join(name)))
        .observe(move |_: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
            flag.fetch_sub(1, Ordering::Relaxed);
        });
}

impl Plugin for TapePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Clip>().add_systems(Update, clip);
        let Ok(plan) = std::env::var("DFT_TAPE") else { return };
        let plan = match parse(&plan) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("tape: {e}");
                return;
            }
        };
        let dir = std::env::var_os("DFT_TAPE_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| crate::log::log_dir().join("tape"));
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name();
                let n = n.to_string_lossy();
                if n.starts_with('t') && n.ends_with(".png") || n == "index.csv" {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        let index = std::fs::File::create(dir.join("index.csv")).ok().map(|mut f| {
            let _ = writeln!(f, "file,rel_s,game_s,frame,frame_ms,wait_ms,speed");
            f
        });
        REAL_STEP.store((1.0f64 / 60.0).to_bits(), Ordering::Relaxed);
        app.insert_resource(Tape {
            plan,
            dir,
            index,
            zero: None,
            zero_asked: std::env::var("DFT_TAPE_ZERO").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0),
            t: None,
            frame: 0,
            in_stretch: 0,
            stretch: 0,
            pending: Arc::new(AtomicUsize::new(0)),
            kept: 0,
            done: None,
            held: 0,
            told: false,
        })
        .add_systems(PreUpdate, roll.before(crate::drones::advance_clock));
    }
}

fn parse(s: &str) -> Result<Vec<Stretch>, String> {
    let mut out = Vec::new();
    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (until, rest) = part.split_once('@').ok_or_else(|| format!("'{part}': want <until>@<speed>x[/<every>]"))?;
        let (speed, every) = match rest.split_once('/') {
            Some((a, b)) => (a, Some(b)),
            None => (rest, None),
        };
        let until: f64 = until.parse().map_err(|_| format!("'{part}': the time"))?;
        let speed: f64 = speed.trim_end_matches('x').parse().map_err(|_| format!("'{part}': the speed"))?;
        if !(speed > 0.0) || speed > 300.0 {
            return Err(format!("'{part}': a speed over 0, to 300"));
        }
        let every = match every {
            Some(e) => e.parse().map_err(|_| format!("'{part}': every"))?,
            None => (6.0 / speed).round().max(1.0) as u32,
        };
        out.push(Stretch { until, speed, every });
    }
    if out.is_empty() {
        return Err("an empty plan".into());
    }
    Ok(out)
}

/// One frame: where the plan is, the simulation run to this frame's game
/// time and waited for, the clock set, the picture taken if it is kept.
#[allow(clippy::too_many_arguments)]
fn roll(mut commands: Commands, mut tape: ResMut<Tape>, mut fleet: ResMut<crate::drones::Fleet>, run: Option<Res<crate::Run>>, o: Res<crate::Options>, pace: Res<crate::pace::Pace>, mut exit: MessageWriter<AppExit>) {
    let Some(run) = run else { return };
    let tape = &mut *tape;
    if let Some(at) = tape.done {
        fleet.set_clock(tape.t.unwrap_or(0.0));
        if tape.pending.load(Ordering::Relaxed) == 0 && at.elapsed() > Duration::from_millis(400) || at.elapsed() > Duration::from_secs(30) {
            if !tape.told {
                tape.told = true;
                eprintln!("tape: {} frames kept of {} in {}", tape.kept, tape.frame, tape.dir.display());
                exit.write(AppExit::Success);
            }
        }
        return;
    }
    let (sim_t, blasts, launching) = {
        let out = run.0.out.lock();
        (out.stats.time, out.stats.blasts, out.stats.launched_at.is_some())
    };
    let control = *run.0.control.lock();
    let t = *tape.t.get_or_insert(sim_t);
    // Time zero.
    if tape.zero.is_none() {
        if o.test_sapper.is_some() {
            if blasts > 0 {
                tape.zero = Some(t);
            }
        } else if o.test_blast.is_some() {
            tape.zero = Some(o.run_s.unwrap_or(30.0) + 2.0);
        } else {
            tape.zero = Some(tape.zero_asked);
        }
        if let Some(z) = tape.zero {
            eprintln!("tape: time zero at game {z:.3}");
        }
    }
    let rel = tape.zero.map(|z| t - z);
    // This frame's speed, and whether it is kept.
    let lead = || {
        let s = crate::sim::SPEEDS[control.speed.min(crate::sim::SPEEDS.len() - 1)];
        if s.is_finite() { s.min(30.0) } else { 30.0 }
    };
    let (speed, keep) = match rel {
        // (A test blast's moment is known: at 1x for its last 8 s.)
        Some(r) if r < -1e-9 => (if o.test_blast.is_some() && r > -8.0 { 1.0 } else { lead().min((-r * 60.0).max(1.0)) }, false),
        Some(r) => {
            while tape.stretch < tape.plan.len() && r >= tape.plan[tape.stretch].until - 1e-9 {
                tape.stretch += 1;
                tape.in_stretch = 0;
            }
            match tape.plan.get(tape.stretch) {
                Some(st) => (st.speed, st.every > 0 && tape.in_stretch % st.every as u64 == 0),
                None => {
                    tape.done = Some(Instant::now());
                    crate::sim::LOCK_TO.store(crate::sim::LOCK_OFF, Ordering::Relaxed);
                    run.0.control.lock().paused = true;
                    return;
                }
            }
        }
        None => (lead(), false),
    };
    // (Pictures still being written: wait for them, the game held, so a
    // slow disk never drops a frame nor piles them up in memory.)
    if tape.pending.load(Ordering::Relaxed) > 6 {
        fleet.set_clock(t);
        tape.held += 1;
        return;
    }
    let dt = speed / 60.0;
    let next = t + dt;
    crate::sim::LOCK_TO.store(next.to_bits(), Ordering::SeqCst);
    let w0 = Instant::now();
    let there = loop {
        if f64::from_bits(crate::sim::LOCK_DONE.load(Ordering::SeqCst)) >= next - 1e-9 {
            break true;
        }
        if w0.elapsed() > Duration::from_secs(20) {
            break false;
        }
        std::thread::sleep(Duration::from_micros(150));
    };
    let wait_ms = w0.elapsed().as_secs_f64() * 1000.0;
    if !there || launching {
        // (The simulation can't go on, launching or loading: the frame is
        // drawn where it stands and not counted.)
        fleet.set_clock(t);
        tape.t = Some(run.0.out.lock().stats.time.max(t));
        tape.held += 1;
        return;
    }
    fleet.set_clock(next);
    tape.t = Some(next);
    tape.frame += 1;
    // (The screen's clock: this frame's game time at speeds to 1x, a
    // sixtieth at the fast speeds, as on a screen that kept up.)
    REAL_STEP.store((dt / speed.max(1.0)).to_bits(), Ordering::Relaxed);
    if rel.is_some_and(|r| r >= -1e-9) {
        tape.in_stretch += 1;
    }
    if keep {
        let r = next - tape.zero.unwrap_or(0.0);
        let name = format!("t{r:+011.3}.png");
        if let Some(f) = tape.index.as_mut() {
            let _ = writeln!(f, "{name},{r:.4},{next:.4},{},{:.2},{wait_ms:.2},{speed}", tape.frame, pace.raw * 1000.0);
        }
        tape.pending.fetch_add(1, Ordering::Relaxed);
        let flag = tape.pending.clone();
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(tape.dir.join(name)))
            .observe(move |_: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
                flag.fetch_sub(1, Ordering::Relaxed);
            });
        tape.kept += 1;
    }
}
