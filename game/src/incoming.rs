//! Edge-of-screen markers for what is coming in from orbit (Benjamin, 21 Dec: "make edge-of-screen
//! indicators showing where orbital things will enter"): the Accumulator's pod falling, the
//! swarm's streams coming in (the arrival), kinetic strikes on their way. Each thing's way ahead is
//! followed to where it first comes into the window; while it is still outside, a chevron at that
//! place on the window's edge points the way it will come, with what it is and the seconds till it
//! is in. Hard-edged blocks, as everything is drawn (the chunky art rule), not a smooth arrow.

use crate::view::View;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

pub struct IncomingPlugin;

impl Plugin for IncomingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, markers);
    }
}

/// A thing's way ahead: what it is, its colour, and where it will be when (game s, world m).
struct Way {
    what: &'static str,
    colour: [u8; 3],
    pts: Vec<(f64, (f64, f64))>,
}

/// A marker: what is coming, its colour, where on the window's edge (egui's points), the way it
/// comes (screen, y down), and the seconds till it is in.
struct Mark {
    what: &'static str,
    colour: [u8; 3],
    pos: egui::Pos2,
    dir: (f32, f32),
    eta: f64,
}

/// Markers of one kind nearer than this (px) are shown as one.
const MERGE_PX: f32 = 140.0;

/// How many places along a way are looked at.
const STEPS: usize = 64;
/// A marker's block (px), and how far in from the window's edge it sits.
const BLOCK: f32 = 4.0;
const INSET: f32 = 34.0;

#[allow(clippy::too_many_arguments)]
fn markers(mut contexts: EguiContexts, view: Res<View>, run: Option<Res<crate::Run>>, swarm: Res<crate::swarmview::SwarmNow>, fleet: Res<crate::drones::Fleet>, body: Res<crate::Body>, lights: Res<crate::lights::Lights>, time: Res<Time<Real>>) -> Result {
    let Some(run) = run else { return Ok(()) };
    // (Not over the campaign's screens.)
    if crate::campaign::COVER.load(std::sync::atomic::Ordering::Relaxed) {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let v = *view;
    let now = fleet.clock;
    let (sh, arr) = (swarm.0, swarm.1);
    let accs = run.0.out.lock().stats.accs.clone();
    let mut ways: Vec<Way> = Vec::new();
    // The Accumulators' pods falling.
    for a in accs.iter().filter(|a| now < a.landed) {
        let pts = (0..=STEPS).map(|k| {
            let t = now + (a.landed - now) * k as f64 / STEPS as f64;
            (t, crate::accumulator::pose(a, t).mid)
        }).collect();
        ways.push(Way { what: "Accumulator", colour: [255, 176, 64], pts });
    }
    // The swarm streaming in (the arrival): each stream's way, by one of its drones near its middle.
    if arr.active && arr.phase <= 1 && sh.exists() {
        // (It sets off as the Accumulator hits the ground.)
        let begin = if arr.phase == 1 { Some(arr.since) } else { accs.first().map(|a| a.landed) };
        if let Some(begin) = begin {
            let spawn = crate::view::spawn_r(body.0.max_radius, body.0.spec.atmosphere_m, &sh, v.w, v.h);
            let far = (spawn - sh.alt).max(1000.0);
            let dur = arr.stream_s.max(1.0);
            let lc = lights.rgb();
            let colour = [(lc[0] * 255.0) as u8, (lc[1] * 255.0) as u8, (lc[2] * 255.0) as u8];
            for st in 0..crate::swarmview::STREAMS {
                let a = sh.thick_a(sh.centre + ((st as f64 + 0.5) / crate::swarmview::STREAMS as f64 - 0.5) * 1.6 * sh.half);
                let (mid, _) = sh.at(a);
                let q = (a.cos() * mid, a.sin() * mid);
                let start = crate::swarmview::stream_start(st, 0.5);
                let pts = (0..=STEPS).map(|k| {
                    let g = k as f64 / STEPS as f64;
                    let e = g * g * (3.0 - 2.0 * g);
                    (begin + dur * (start + crate::swarmview::STREAM_SPAN * g), crate::swarmview::stream_point(st, q, sh.h, far, e))
                }).collect();
                ways.push(Way { what: "Swarm", colour, pts });
            }
        }
    }
    // Kinetic strikes on their way.
    for s in crate::kinetic::SHOWN.lock().unwrap().iter().filter(|s| s.t_hit > now) {
        let speed = s.imp.speed_mps.max(1.0);
        let pts = (0..=STEPS).map(|k| {
            let t = now + (s.t_hit - now) * k as f64 / STEPS as f64;
            let d = (s.t_hit - t) * speed;
            (t, (s.ground.0 - s.way.0 * d, s.ground.1 - s.way.1 * d))
        }).collect();
        ways.push(Way { what: "Strike", colour: [255, 72, 56], pts });
    }
    if ways.is_empty() {
        return Ok(());
    }
    let (l, b, r, t) = v.bounds();
    let inside = |p: (f64, f64)| p.0 > l && p.0 < r && p.1 > b && p.1 < t;
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("incoming")));
    let (w, h) = (v.w as f32, v.h as f32);
    let blink = (time.elapsed_secs() * 2.0).fract() < 0.75;
    let mut marks: Vec<Mark> = Vec::new();
    for way in &ways {
        // (Its way from now on; already in the window, or never coming in: none.)
        let pts: Vec<(f64, (f64, f64))> = way.pts.iter().copied().filter(|&(tt, _)| tt >= now).collect();
        let Some(first) = pts.first() else { continue };
        if inside(first.1) {
            continue;
        }
        let Some(k) = pts.iter().position(|&(_, p)| inside(p)) else { continue };
        let (t0, p0) = pts[k - 1];
        let (t1, p1) = pts[k];
        // Where it comes in, between the last place outside and the first inside (halved down).
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for _ in 0..20 {
            let m = 0.5 * (lo + hi);
            if inside((p0.0 + (p1.0 - p0.0) * m, p0.1 + (p1.1 - p0.1) * m)) {
                hi = m;
            } else {
                lo = m;
            }
        }
        let at = (p0.0 + (p1.0 - p0.0) * hi, p0.1 + (p1.1 - p0.1) * hi);
        let eta = t0 + (t1 - t0) * hi - now;
        // On the screen (egui's: from the top left, y down), kept a little in from the edge.
        let s = v.to_screen(at.0, at.1);
        let pos = egui::pos2((w * 0.5 + s.x).clamp(INSET, w - INSET), (h * 0.5 - s.y).clamp(INSET, h - INSET));
        let (dx, dy) = ((p1.0 - p0.0) as f32, -(p1.1 - p0.1) as f32);
        marks.push(Mark { what: way.what, colour: way.colour, pos, dir: (dx, dy), eta });
    }
    // (Those of one kind close together, one marker: the swarm's streams coming in side by side.)
    let mut shown: Vec<Mark> = Vec::new();
    for m in marks {
        match shown.iter_mut().find(|o| o.what == m.what && (o.pos - m.pos).length() < MERGE_PX) {
            Some(o) => {
                if m.eta < o.eta {
                    o.eta = m.eta;
                }
            }
            None => shown.push(m),
        }
    }
    for m in &shown {
        let (pos, eta) = (m.pos, m.eta);
        let (dx, dy) = m.dir;
        // (In one of eight ways, so its blocks sit square.)
        let ang = (dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
        let (ux, uy) = (ang.cos(), ang.sin());
        let (nx, ny) = (-uy, ux);
        let c = egui::Color32::from_rgb(m.colour[0], m.colour[1], m.colour[2]);
        let dark = egui::Color32::from_rgb(m.colour[0] / 4, m.colour[1] / 4, m.colour[2] / 4);
        // A chevron of blocks pointing the way it will come, a dark one under it to read on
        // anything; blinking as it nears.
        let show = eta > 3.0 || blink;
        if show {
            for (off, col) in [(1.0f32, dark), (0.0, c)] {
                for row in 0..2 {
                    for k in -3i32..=3 {
                        let back = k.unsigned_abs() as f32 + row as f32;
                        let bx = pos.x + off + (-ux * back + nx * k as f32) * BLOCK;
                        let by = pos.y + off + (-uy * back + ny * k as f32) * BLOCK;
                        let (bx, by) = ((bx / BLOCK).round() * BLOCK, (by / BLOCK).round() * BLOCK);
                        painter.rect_filled(egui::Rect::from_min_size(egui::pos2(bx - BLOCK * 0.5, by - BLOCK * 0.5), egui::vec2(BLOCK, BLOCK)), 0.0, col);
                    }
                }
            }
        }
        // What it is and when, just inside the chevron's point (further from the edge).
        let label = if eta >= 1.0 { format!("{} {:.0} s", m.what, eta) } else { m.what.to_string() };
        let lp = egui::pos2(pos.x + ux * 22.0, pos.y + uy * 18.0);
        let lp = egui::pos2(lp.x.clamp(48.0, w - 48.0), lp.y.clamp(14.0, h - 14.0));
        painter.text(lp + egui::vec2(1.0, 1.0), egui::Align2::CENTER_CENTER, &label, egui::FontId::monospace(12.0), egui::Color32::BLACK);
        painter.text(lp, egui::Align2::CENTER_CENTER, &label, egui::FontId::monospace(12.0), c);
    }
    Ok(())
}
