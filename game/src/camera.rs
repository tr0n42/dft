//! The camera director: an "action cam" that finds where things are
//! happening and moves smoothly from one to the next, until the player takes
//! the camera (right-drag or the wheel). After 20 s without input, or at once
//! on a middle click or Home, the director takes it back.
//!
//! Every second it scores patches of ground (PATCH metres square) by what is
//! going on there: drones cutting, drones hauling, ground changing (digging,
//! cave-ins, flows), and what the swarm reports happening: a hauler lifting
//! off full, a flock set down or merged, an explosion, a breach into a cave,
//! lava or a sea, rich ore, drones lost. Places shown lately count
//! for less, so the camera roams. A shot is held at least MIN_HOLD seconds
//! (drifting with the action), and replaced when somewhere clearly busier
//! turns up, or when it has gone on long enough. Moves ease in and out; a
//! long move pulls out in an arc so the eye can follow where it goes.
//!
//! The zoom limit: at first the player can only zoom out so far; it opens as
//! more of the body is charted, and fully once a third of it is eaten.
use crate::view::View;
use bevy::prelude::*;
use std::collections::{HashMap, VecDeque};

/// The side of a scored patch of ground, metres.
const PATCH: f64 = 256.0;
/// Shots last at least this long, and are cut after this long (seconds).
const MIN_HOLD: f64 = 8.0;
const MAX_HOLD: f64 = 25.0;
/// A new place must score this much better to cut away early.
const CUT_FACTOR: f32 = 1.4;
/// Seconds without input before the director takes the camera back.
const IDLE_S: f64 = 20.0;
/// How long recently shown places count against being shown again.
const NOVELTY_S: f64 = 90.0;
/// The view span the zoom limit allows at first (metres).
const START_SPAN: f64 = 1500.0;
/// How long a happening keeps drawing the director (seconds).
const HAPPENED_S: f64 = 15.0;

/// What each kind of happening is worth to the director, at first.
fn worth(h: dft_sim::swarm::Happening) -> f32 {
    use dft_sim::swarm::Happening::*;
    match h {
        HaulerLift => 80.0,
        NewFlock => 300.0,
        Merge => 150.0,
        Explosion => 300.0,
        Breach => 250.0,
        RichOre => 25.0,
        Losses => 40.0,
    }
}

fn name(h: dft_sim::swarm::Happening) -> &'static str {
    use dft_sim::swarm::Happening::*;
    match h {
        HaulerLift => "hauler lifting off",
        NewFlock => "new flock",
        Merge => "flocks merging",
        Explosion => "explosion",
        Breach => "breach",
        RichOre => "rich ore",
        Losses => "drones lost",
    }
}

/// The closest and furthest the director frames action (metres per pixel).
const ACTION_MPP: (f64, f64) = (0.15, 1.2);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Activity>().add_systems(Startup, setup).add_systems(PreUpdate, (limit, direct, crate::view::keep_in_bounds).chain().after(crate::view::Controls));
    }
}

/// Recent ground changes by patch (decaying), fed by the tiles as the
/// simulation reports them.
#[derive(Resource, Default)]
pub struct Activity {
    changes: HashMap<(i64, i64), f32>,
}

impl Activity {
    /// A 64-cell block changed.
    pub fn block(&mut self, bx: i64, by: i64) {
        let k = (((bx * 64) as f64 / PATCH).floor() as i64, ((by * 64) as f64 / PATCH).floor() as i64);
        *self.changes.entry(k).or_insert(0.0) += 1.0;
    }
}

#[derive(Clone, Copy, Debug)]
struct Shot {
    /// Where it looks (drifts with the action) and how close.
    x: f64,
    y: f64,
    mpp: f64,
    began: f64,
    score: f32,
    /// The patch it was chosen for.
    patch: (i64, i64),
    whole: bool,
}

#[derive(Clone, Copy, Debug)]
struct Move {
    from: (f64, f64, f64),
    began: f64,
    secs: f64,
    /// The furthest out (log mpp) the arc reaches, over the straight path.
    lift: f64,
}

#[derive(Resource)]
pub struct Camera {
    /// The director drives (C toggles it; off by default, and never with a
    /// fixed --view or a benchmark script).
    pub director: bool,
    /// Whether C may turn the director on (not in benchmarks or screenshots).
    pub can_direct: bool,
    /// The player's last input (real seconds); None: the director drives.
    pub manual_at: Option<f64>,
    /// The zoom limit on, and the furthest out it allows now (m per pixel).
    pub limit_on: bool,
    pub max_mpp: f64,
    shot: Option<Shot>,
    moving: Option<Move>,
    shown: VecDeque<(f64, f64, f64)>,
    last_eval: f64,
    hubs_seen: usize,
    /// Happenings lately: what, where, when.
    happened: Vec<(dft_sim::swarm::Happening, f64, f64, f64)>,
    pub status: String,
    /// What drew the director to the current shot.
    why: &'static str,
    /// A unit the camera is following (the Watch panel), over the director
    /// and the player alike until the player drags or pans.
    pub follow: Option<Follow>,
    /// On the Accumulator (DFT_LOOK_ACC=1, once the run-game-accumulator-*.bat
    /// launchers) until the player pans or drags: zoom stays free. Whether it
    /// has been framed yet.
    pub on_acc: bool,
    acc_framed: bool,
    /// Which Accumulator (its id; none: the first).
    acc_id: Option<u32>,
}

/// The camera on one unit: it glides there and zooms in, then stays on it.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    pub id: u32,
    pub kind: dft_sim::production::Unit,
    /// When it began (real seconds), and the view then.
    pub began: f64,
    pub from: (f64, f64, f64),
    /// Where the unit was last seen, and since when it hasn't been.
    pub last: (f64, f64),
    pub lost_at: Option<f64>,
}

impl Follow {
    pub fn new(id: u32, kind: dft_sim::production::Unit, now: f64, view: &View) -> Follow {
        Follow { id, kind, began: now, from: (view.x, view.y, view.mpp), last: (view.x, view.y), lost_at: None }
    }
}

/// Following a unit: the glide there (s), how close it ends (m per pixel),
/// and how long the view waits where a unit vanished (blew up, retired)
/// before letting go (s).
const FOLLOW_GLIDE_S: f64 = 1.5;
const FOLLOW_MPP: f64 = 0.25;
const FOLLOW_LOST_S: f64 = 3.0;

impl Camera {
    /// The player moved the camera.
    pub fn manual(&mut self, now: f64) {
        self.manual_at = Some(now);
        self.moving = None;
    }

    /// On Accumulator id (the Watch panel), framed afresh.
    pub fn look_at_acc(&mut self, id: u32) {
        self.follow = None;
        self.on_acc = true;
        self.acc_framed = false;
        self.acc_id = Some(id);
    }

    /// Hand the camera back to the director now.
    pub fn resume(&mut self) {
        self.manual_at = None;
        self.shot = None;
    }
}

fn setup(mut commands: Commands, o: Res<crate::Options>) {
    commands.insert_resource(Camera {
        director: o.view.is_none() && o.camera.is_none() && o.screenshot.is_none() && !o.no_director,
        can_direct: o.camera.is_none() && o.screenshot.is_none(),
        manual_at: None,
        limit_on: !o.free_zoom && o.camera.is_none(),
        max_mpp: f64::INFINITY,
        shot: None,
        moving: None,
        shown: VecDeque::new(),
        last_eval: -10.0,
        hubs_seen: 0,
        happened: Vec::new(),
        status: String::new(),
        why: "",
        follow: None,
        on_acc: std::env::var_os("DFT_LOOK_ACC").is_some(),
        acc_framed: false,
        acc_id: None,
    });
}

/// How far out the player may zoom: a span that grows with what has been
/// charted, up to the whole body.
fn limit(mut cam: ResMut<Camera>, view: Res<View>, body: Res<crate::Body>, fog: Res<crate::fog::Fog>, run: Res<crate::Run>) {
    let whole = {
        let mut v = *view;
        v.fit(&body.0);
        v.mpp * 2.0
    };
    if !cam.limit_on {
        cam.max_mpp = whole;
        return;
    }
    let (eaten, launched) = {
        let out = run.0.out.lock();
        (out.stats.consumed, out.stats.launched_at.is_some())
    };
    let charted_m2 = fog.charted() as f64 * crate::fog::CELL * crate::fog::CELL;
    let span = START_SPAN.max(4.0 * charted_m2.sqrt());
    cam.max_mpp = if launched || eaten > 0.33 { whole } else { (span / view.w.min(view.h).max(1.0)).min(whole) };
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[allow(clippy::too_many_arguments)]
fn direct(
    mut cam: ResMut<Camera>,
    mut view: ResMut<View>,
    mut activity: ResMut<Activity>,
    fleet: Res<crate::drones::Fleet>,
    run: Res<crate::Run>,
    body: Res<crate::Body>,
    time: Res<Time<Real>>,
    mut perf: ResMut<crate::log::Perf>,
) {
    let now = time.elapsed_secs_f64();
    let dt = time.delta_secs_f64();
    // Recent changes fade (half-life about 5 s).
    let fade = 0.5f32.powf(dt as f32 / 5.0);
    activity.changes.retain(|_, v| {
        *v *= fade;
        *v > 0.05
    });
    let (t_game, new, launched) = {
        let mut out = run.0.out.lock();
        (out.stats.time, std::mem::take(&mut out.happenings), out.stats.launched_at.is_some())
    };
    // What the swarm reports happening is worth a look for a while.
    for (what, x, y) in new {
        if cam.happened.len() < 3000 {
            cam.happened.push((what, x, y, now));
        }
    }
    cam.happened.retain(|h| now - h.3 < HAPPENED_S);
    let _ = cam.hubs_seen;
    // (DFT_LOOK_SHIPS=<m a pixel>: held on an energy storage ship (eships.rs; the DFT_LOOK_SHIP_N'th,
    // 0 the first), DFT_LOOK_SHIPS_UP m over its middle; for filming them. Until one is drawn,
    // over the mother swarm's middle, above it.)
    if let Some(m) = std::env::var("DFT_LOOK_SHIPS").ok().and_then(|v| v.parse::<f64>().ok()) {
        let n = std::env::var("DFT_LOOK_SHIP_N").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        let up = std::env::var("DFT_LOOK_SHIPS_UP").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
        let ships = crate::eships::ships_now();
        view.mpp = m;
        if let Some(sh) = ships.get(n.min(ships.len().saturating_sub(1))) {
            view.x = sh.mid.0 + sh.up.0 * up;
            view.y = sh.mid.1 + sh.up.1 * up;
            cam.status = "on an energy storage ship".into();
            return;
        }
        let (c, _, alt) = run.0.out.lock().mother;
        if alt > 0.0 {
            view.x = c.cos() * (alt + 250.0);
            view.y = c.sin() * (alt + 250.0);
            return;
        }
    }
    if cam.on_acc {
        let first = { let out = run.0.out.lock(); cam.acc_id.and_then(|id| out.stats.accs.iter().find(|a| a.id == id)).or(out.stats.accs.first()).cloned() };
        if let Some(a) = first {
            // (Its collar's middle, a little above, so it stands whole in
            // view with its heart and its feet.)
            let p = crate::accumulator::pose(&a, fleet.clock);
            let r = p.mid.0.hypot(p.mid.1).max(1.0);
            let up = (p.mid.0 / r, p.mid.1 / r);
            // (DFT_LOOK_ACC a number over 0.05: that zoom, m a pixel.)
            let want = std::env::var("DFT_LOOK_ACC").ok().and_then(|v| v.parse::<f64>().ok()).filter(|&m| m > 0.05).unwrap_or(0.45);
            if !cam.acc_framed {
                cam.acc_framed = true;
                view.mpp = want;
            }
            // Shot from the ground (the cinematic critic, 17 Dec: locked on
            // the package, its fall was a still picture): the landing site
            // low in the frame, the view pulling in from wide as the package
            // comes down, so it is seen coming and the ground rushes up.
            let ground = a.foot_r.iter().sum::<f64>() / 4.0;
            let gp = (up.0 * ground, up.1 * ground);
            if fleet.clock < a.landed {
                let h = (r - ground).max(0.0) + 80.0;
                let span = (h / 0.7).max(view.h * want);
                view.mpp = span / view.h.max(1.0);
                let c = span * 0.35;
                view.x = gp.0 + up.0 * c;
                view.y = gp.1 + up.1 * c;
            } else if fleet.clock < a.landed + a.wake_s {
                // (Waking: the same framing, at the zoom it ended at.)
                let c = view.h * view.mpp * 0.35;
                view.x = gp.0 + up.0 * c;
                view.y = gp.1 + up.1 * c;
            } else {
                // (Walking: easing from that framing onto its body over 3 s.)
                let k = ((fleet.clock - a.landed - a.wake_s) / 3.0).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                let c0 = view.h * view.mpp * 0.35;
                let (gx, gy) = (gp.0 + up.0 * c0, gp.1 + up.1 * c0);
                let (bx, by) = (p.mid.0 + up.0 * 10.0, p.mid.1 + up.1 * 10.0);
                view.x = gx + (bx - gx) * k;
                view.y = gy + (by - gy) * k;
            }
            cam.status = "on the Accumulator (pan or drag to let go)".into();
            return;
        }
    }
    if cam.follow.is_some() {
        follow(&mut cam, &mut view, &fleet, &run, now);
        return;
    }
    if !cam.director {
        cam.status = "fixed".into();
        return;
    }
    if let Some(t) = cam.manual_at {
        if now - t < IDLE_S {
            cam.status = format!("manual (director back in {:.0} s, or middle click)", IDLE_S - (now - t));
            return;
        }
        cam.resume();
    }
    // Choose shots once a second.
    if now - cam.last_eval >= 1.0 {
        cam.last_eval = now;
        // What's going on where: drones (a sample, if the swarm is huge) by
        // patch, cutting worth more than hauling.
        let mut score: HashMap<(i64, i64), (f32, f64, f64, f32)> = HashMap::new();
        let legs = &fleet.legs;
        let stride = (legs.len() / 40_000).max(1);
        let w = stride as f32;
        for leg in legs.iter().step_by(stride) {
            if leg.state > 2 || leg.state == 0 {
                continue;
            }
            let (x, y) = leg.at(t_game);
            let k = ((x / PATCH).floor() as i64, (y / PATCH).floor() as i64);
            let e = score.entry(k).or_insert((0.0, 0.0, 0.0, 0.0));
            let v = if leg.state == 1 { 1.0 } else { 0.5 } * w;
            e.0 += v;
            e.1 += x * v as f64;
            e.2 += y * v as f64;
            e.3 += v;
        }
        for (&k, &c) in &activity.changes {
            let e = score.entry(k).or_insert((0.0, 0.0, 0.0, 0.0));
            e.0 += 3.0 * c;
        }
        // Happenings count fully only where drones are at work now (what
        // happened in an empty patch has nothing left to see).
        let busy: HashMap<(i64, i64), f32> = score.iter().map(|(k, e)| (*k, e.3)).collect();
        // Per patch, the happening that counts most there (for the status line).
        let mut why: HashMap<(i64, i64), (f32, dft_sim::swarm::Happening)> = HashMap::new();
        for &(what, x, y, t) in &cam.happened {
            let k = ((x / PATCH).floor() as i64, (y / PATCH).floor() as i64);
            let e = score.entry(k).or_insert((0.0, 0.0, 0.0, 0.0));
            let here = busy.get(&k).copied().unwrap_or(0.0);
            let v = worth(what) * (1.0 - ((now - t) / HAPPENED_S) as f32) * if here >= 3.0 { 1.0 } else { 0.15 };
            e.0 += v;
            if e.3 == 0.0 {
                e.1 = x;
                e.2 = y;
                e.3 = 1.0;
            }
            let w = why.entry(k).or_insert((0.0, what));
            if v > w.0 {
                *w = (v, what);
            }
        }
        // Places shown lately count for less.
        let novelty = |x: f64, y: f64, shown: &VecDeque<(f64, f64, f64)>| -> f32 {
            let mut keep = 1.0f32;
            for &(sx, sy, t) in shown {
                let d2 = (x - sx).powi(2) + (y - sy).powi(2);
                let near = (-d2 / (2.0 * (2.0 * PATCH).powi(2))).exp() as f32;
                let recent = (1.0 - (now - t) / NOVELTY_S).max(0.0) as f32;
                keep = keep.min(1.0 - 0.75 * near * recent);
            }
            keep
        };
        let centre = |k: (i64, i64), e: &(f32, f64, f64, f32)| if e.3 > 0.0 { (e.1 / e.3 as f64, e.2 / e.3 as f64) } else { ((k.0 as f64 + 0.5) * PATCH, (k.1 as f64 + 0.5) * PATCH) };
        let best = score
            .iter()
            .map(|(k, e)| {
                let (x, y) = centre(*k, e);
                (*k, e.0 * novelty(x, y, &cam.shown), x, y)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        // How the current shot is doing (its own patch, without the novelty
        // penalty it gave itself).
        if let Some(s) = cam.shot {
            if !s.whole {
                let cur = score.get(&s.patch).map_or(0.0, |e| e.0);
                cam.shot.as_mut().unwrap().score = cur;
                // Drift with the action.
                if let Some(e) = score.get(&s.patch) {
                    let (x, y) = centre(s.patch, e);
                    let sh = cam.shot.as_mut().unwrap();
                    sh.x += (x - sh.x) * 0.25;
                    sh.y += (y - sh.y) * 0.25;
                }
            }
        }
        let held = cam.shot.map_or(f64::INFINITY, |s| now - s.began);
        let want_whole = launched;
        let next = if want_whole {
            if cam.shot.is_some_and(|s| s.whole) { None } else { Some(((i64::MIN, 0), 1.0f32, 0.0, 0.0, true)) }
        } else if let Some((k, sc, x, y)) = best {
            let cur = cam.shot.map_or(0.0, |s| s.score);
            let cut = cam.shot.is_none() || (held >= MIN_HOLD && (sc > cur * CUT_FACTOR || held >= MAX_HOLD || cur <= 0.0));
            (cut && sc > 0.0 && cam.shot.is_none_or(|s| s.patch != k || held >= MAX_HOLD)).then_some((k, sc, x, y, false))
        } else {
            None
        };
        if let Some((k, sc, x, y, whole)) = next {
            let (x, y, mpp) = if whole {
                let mut v = *view;
                v.fit(&body.0);
                (v.x, v.y, v.mpp)
            } else {
                // Frame the patch's action: its spread of drones, roughly.
                let spread = PATCH * 0.9;
                let m = (spread / view.w.min(view.h).max(1.0)).clamp(ACTION_MPP.0, ACTION_MPP.1);
                // (A body smaller than that, a pebble: the body and its mother swarm whole, the
                // body's middle in the middle; the small start, 29 Dec.)
                let over = run.0.out.lock().mother.2;
                let small = 2.2 * body.0.max_radius.max(over) / view.w.min(view.h).max(1.0);
                if small < m { (0.0, 0.0, small) } else { (x, y, m) }
            };
            let mpp = mpp.min(cam.max_mpp);
            // The move: longer for longer distances, with an arc out.
            let dist = ((x - view.x).powi(2) + (y - view.y).powi(2)).sqrt();
            let span_px = view.w.min(view.h).max(1.0);
            let secs = (1.6 + 0.6 * (1.0 + dist / (span_px * view.mpp.max(mpp))).log2()).clamp(1.6, 5.0);
            let peak = (dist / (0.7 * span_px)).max(view.mpp).max(mpp).min(cam.max_mpp.max(view.mpp));
            // A long way off: cut straight there rather than sweep across
            // empty ground and sky to get there.
            let far = dist > 4.0 * span_px * view.mpp.max(mpp);
            if far {
                view.x = x;
                view.y = y;
                view.mpp = mpp;
                cam.moving = None;
            } else {
                cam.moving = Some(Move { from: (view.x, view.y, view.mpp), began: now, secs, lift: peak.ln() });
            }
            cam.shot = Some(Shot { x, y, mpp, began: now, score: sc, patch: k, whole });
            cam.why = why.get(&k).map(|w| name(w.1)).unwrap_or("activity");
            if !whole {
                cam.shown.push_back((x, y, now));
                while cam.shown.len() > 12 {
                    cam.shown.pop_front();
                }
            }
            perf.events.push(("shot".into(), format!(",\"x\":{:.0},\"y\":{:.0},\"mpp\":{:.2},\"score\":{:.0},\"whole\":{whole},\"why\":\"{}\"", x, y, mpp, sc, cam.why)));
        }
    }
    // Fly the camera.
    let Some(s) = cam.shot else {
        cam.status = "director: looking".into();
        return;
    };
    if let Some(m) = cam.moving {
        let t = ((now - m.began) / m.secs).clamp(0.0, 1.0);
        let e = smooth(t);
        let (fx, fy, fm) = m.from;
        view.x = fx + (s.x - fx) * e;
        view.y = fy + (s.y - fy) * e;
        // Zoom in log space, lifted toward the arc's top midway.
        let straight = fm.ln() + (s.mpp.ln() - fm.ln()) * e;
        let lift = (m.lift - straight).max(0.0) * (std::f64::consts::PI * e).sin();
        view.mpp = (straight + lift).exp();
        if t >= 1.0 {
            cam.moving = None;
        }
    } else {
        // Hold, easing toward the drifting target.
        let k = 1.0 - (-dt / 1.5).exp();
        view.x += (s.x - view.x) * k;
        view.y += (s.y - view.y) * k;
        view.mpp = (view.mpp.ln() + (s.mpp.ln() - view.mpp.ln()) * k).exp();
    }
    cam.status = if s.whole { "director: the whole body".into() } else { format!("director: {} · shot {:.0} s, score {:.0}", cam.why, now - s.began, s.score) };
}

/// Keep the view on the unit being followed: a glide there (zooming in,
/// in log space), then locked on it, drawn where the screen draws it (at
/// the drones' clock). A walker's body rides high on its legs: the view
/// centres between body and feet. The wheel still zooms (about the unit).
fn follow(cam: &mut Camera, view: &mut View, fleet: &crate::drones::Fleet, run: &crate::Run, now: f64) {
    let Some(mut f) = cam.follow else { return };
    let seen = {
        let out = run.0.out.lock();
        out.units.iter().find(|u| u.id == f.id && u.kind == f.kind).map(|u| {
            let (x, y) = u.at(fleet.clock);
            let r = (x * x + y * y).sqrt().max(1.0);
            // (`lift` is a walker's height; a tunneler's or heat sink's crew.)
            let walker = matches!(u.kind, dft_sim::production::Unit::Forester | dft_sim::production::Unit::Abductor);
            let up = if walker { u.lift as f64 * 0.5 } else { 0.0 };
            (x + x / r * up, y + y / r * up)
        })
    };
    match seen {
        Some(p) => {
            f.last = p;
            f.lost_at = None;
        }
        None => {
            let t = *f.lost_at.get_or_insert(now);
            if now - t > FOLLOW_LOST_S {
                cam.follow = None;
                cam.manual(now);
                cam.status = format!("the {} is gone", f.kind.name());
                return;
            }
        }
    }
    let e = smooth((now - f.began) / FOLLOW_GLIDE_S);
    let (x, y) = f.last;
    view.x = f.from.0 + (x - f.from.0) * e;
    view.y = f.from.1 + (y - f.from.1) * e;
    if e < 1.0 {
        let to = f.from.2.min(FOLLOW_MPP);
        view.mpp = (f.from.2.ln() + (to.ln() - f.from.2.ln()) * e).exp();
    }
    cam.follow = Some(f);
    cam.moving = None;
    cam.status = if f.lost_at.is_some() { format!("the {} is gone", f.kind.name()) } else { format!("following the {} (drag or pan to let go)", f.kind.name()) };
}
