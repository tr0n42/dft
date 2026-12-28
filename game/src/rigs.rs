//! The rigs on screen (dft-sim units/rigs.rs): the units Benjamin approved on
//! 28 Dec and the lottery's, each drawn by its own file under rigs/, and what
//! every tier shares (docs/art-direction/2026-12-28-unit-set/direction.md):
//!
//! - Elite, "the Forge refit": raised armour with a lit STEEL lip, fresh PRIMER
//!   refit plates among the weathered livery, BRASS collars, a second lamp
//!   group, the fix shown, steadier motion.
//! - Overclocked, "the Accelerator's graft": one off-centre wet organ with a
//!   VAT core that lights what is near it, TEMPER bloom on the hull round it,
//!   filaments to the working part, surges and stalls (the sim's pace), and
//!   the takeover: a rope of couriers bringing the VAT pod down from the
//!   mother swarm the first time.
//!
//! --rig tiller:elite,maw:oc makes them (free, to watch) --rig-at game s in
//! (20 by default) over the busiest flock (or --view's point with
//! --rig-here), and the view follows the first.

use bevy::prelude::*;
use dft_sim::swarm::{RigKind, RigView, Tier};

use crate::units::{lin, lina, shade, Pen};
use crate::view::View;

mod tiller;
mod fracker;
mod express;
mod dowser;
mod tender;
mod siphon;
mod helios;
mod maw;
mod necromancer;
mod phage;
mod shepherd;
mod eater;

pub struct RigsPlugin;

impl Plugin for RigsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (press_rigs, press_tiers, follow_rig, follow_other));
    }
}

/// The Evolutionary Accelerator's vat fluid (homeworld.rs), the Overclocked
/// graft's core: lightest first. [needs Benjamin: a new game-wide palette.]
pub const VAT: [[f32; 3]; 3] = [[220.0 / 255.0, 1.0, 235.0 / 255.0], [150.0 / 255.0, 235.0 / 255.0, 190.0 / 255.0], [110.0 / 255.0, 170.0 / 255.0, 146.0 / 255.0]];

/// The rigs asked for on the command line, made once the game is that far in.
fn press_rigs(o: Res<crate::Options>, run: Option<Res<crate::Run>>, view: Res<View>, mut done: Local<bool>) {
    let Some(run) = run else { return };
    if *done || o.rigs.is_empty() || run.0.out.lock().stats.time < o.rig_at {
        return;
    }
    *done = true;
    let here = o.rig_here.then(|| o.view.map_or((view.x, view.y), |v| (v.0, v.1)));
    let mut c = run.0.control.lock();
    for (i, (k, t)) in o.rigs.iter().enumerate() {
        // (Side by side along the ground when several share one place.)
        let over = here.map(|p| {
            let r = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
            let a = p.1.atan2(p.0) + i as f64 * 90.0 / r;
            (a.cos() * r, a.sin() * r)
        });
        if let Some(slot) = c.rigs.iter_mut().find(|s| s.is_none()) {
            *slot = Some((*k, *t, over));
        }
    }
}

/// With --tier: the built kinds' tiers set once the game runs.
fn press_tiers(o: Res<crate::Options>, run: Option<Res<crate::Run>>, mut done: Local<bool>) {
    let Some(run) = run else { return };
    if *done || o.tiers.is_empty() || run.0.out.lock().stats.time < 0.5 {
        return;
    }
    *done = true;
    let mut c = run.0.control.lock();
    for (i, t) in o.tiers.iter().take(8).enumerate() {
        c.tiers[i] = Some(*t);
    }
}

/// With --rig: the view kept on the first rig made (unless --rig-still).
fn follow_rig(o: Res<crate::Options>, run: Option<Res<crate::Run>>, mut view: ResMut<View>) {
    let Some(run) = run else { return };
    if o.rigs.is_empty() || o.rig_still {
        return;
    }
    let out = run.0.out.lock();
    let Some(r) = out.rigs.first() else { return };
    let t = out.stats.time;
    let (x, y) = r.at(t);
    let rr = (x * x + y * y).sqrt().max(1.0);
    let up = o.rig_up;
    view.x = x + x / rr * up;
    view.y = y + y / rr * up;
}

/// With --follow flock: the view over the flock with the most cutters (picked
/// once it has some, then kept); --follow acc: on the first Accumulator; --follow cuts: on
/// where the flock with the most trips is cutting (eased there, so the view drifts with the
/// dig face rather than jumping).
fn follow_other(o: Res<crate::Options>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, mut view: ResMut<View>, mut held: Local<Option<(f64, f64)>>, mut eased: Local<Option<(f64, f64)>>) {
    let (Some(what), Some(run)) = (o.follow.as_deref(), run) else { return };
    if what == "cuts" {
        // (Cutters cut cell by cell only near the view, so until some do the view goes over the
        // flock with the most cutters, as --follow flock does.)
        if held.is_none() {
            *held = run.0.out.lock().hubs.iter().filter(|h| h.2 != 3 && h.3 > 20).max_by_key(|h| h.3).map(|h| (h.0, h.1));
        }
        if let (Some(((x, y), n)), Some(h)) = (fleet.flow.busiest_cuts(), held.as_mut()) {
            if n >= 10 {
                h.0 += (x - h.0) * 0.02;
                h.1 += (y - h.1) * 0.02;
            }
        }
        let Some((x, y)) = *held else { return };
        let rr = (x * x + y * y).sqrt().max(1.0);
        view.x = x + x / rr * o.rig_up;
        view.y = y + y / rr * o.rig_up;
        return;
    }
    let out = run.0.out.lock();
    let p = match what {
        // (--follow hauler: over the flock with the most cutters, where its haulers hang
        // filling, until one lifts off full; then up with that one, eased onto it.)
        "hauler" => {
            let t = out.stats.time;
            if held.is_none() {
                if let Some(h) = out.haulers.iter().find(|h| h.state == dft_sim::swarm::HaulerState::Lifting && t - h.t0 < 2.0) {
                    *held = Some((h.id as f64, 0.0));
                    eprintln!("follow hauler {} at game {t:.1}", h.id);
                }
            }
            let to = match *held {
                Some((id, _)) => out.haulers.iter().find(|h| h.id == id as u32).map(|h| h.at(t)),
                None => out.hubs.iter().filter(|h| h.2 != 3 && h.3 > 20).max_by_key(|h| h.3).map(|h| (h.0, h.1)),
            };
            match (to, eased.as_mut()) {
                (Some(p), Some(e)) => {
                    let k = if held.is_some() { 0.08 } else { 1.0 };
                    e.0 += (p.0 - e.0) * k;
                    e.1 += (p.1 - e.1) * k;
                }
                (Some(p), None) => *eased = Some(p),
                _ => {}
            }
            *eased
        }
        "acc" | "accumulator" => out.stats.accs.first().map(|a| {
            let r = a.foot_r.iter().sum::<f64>() / 4.0 + 12.0;
            (a.a.cos() * r, a.a.sin() * r)
        }),
        // (--follow feet: on the first Accumulator's feet, the middle of the four (to film
        // what they do to the ground: the Overclocked GLUTTON's glass).)
        "feet" => out.stats.accs.first().map(|a| {
            let (x, y) = (0..4).fold((0.0, 0.0), |s, j| (s.0 + a.foot_a[j].cos() * a.foot_r[j] / 4.0, s.1 + a.foot_a[j].sin() * a.foot_r[j] / 4.0));
            (x, y)
        }),
        _ => {
            if held.is_none() {
                *held = out.hubs.iter().filter(|h| h.2 != 3 && h.3 > 20).max_by_key(|h| h.3).map(|h| (h.0, h.1));
            }
            *held
        }
    };
    let Some((x, y)) = p else { return };
    let rr = (x * x + y * y).sqrt().max(1.0);
    view.x = x + x / rr * o.rig_up;
    view.y = y + y / rr * o.rig_up;
}

/// Where one rig is drawn this frame, and its light.
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub p: Vec2,
    pub half: f32,
    /// The way along the ground its +u points (radians on screen).
    pub angle: f32,
    /// +1 when its front is at +u, -1 mirrored.
    pub face: f32,
    pub now: f64,
    pub real_t: f64,
    pub lc: [f32; 3],
    pub lamp: f32,
    #[allow(dead_code)]
    pub cell_px: f32,
}

impl Frame {
    /// A point in the world from its own frame (u along its +u, w up; m).
    pub fn world(&self, u: f32, w: f32) -> (f64, f64) {
        let (s, c) = (self.angle as f64).sin_cos();
        (self.x + u as f64 * c - w as f64 * s, self.y + u as f64 * s + w as f64 * c)
    }

    /// The swarm's lamp colour at strength k.
    pub fn light(&self, k: f32) -> [f32; 4] {
        let k = k * self.lamp;
        lin(self.lc[0] * k, self.lc[1] * k, self.lc[2] * k)
    }
}

/// Draw every rig in view into the haulers' mesh (after the specialists).
#[allow(clippy::too_many_arguments)]
pub fn draw(rigs: &[RigView], now: f64, real_t: f64, v: &View, bounds: [f64; 4], cell_px: f32, lc: [f32; 3], pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let [l, b, r, t] = bounds;
    for rg in rigs {
        let (x, y) = rg.at(now);
        // (Its takeover's rope and its thrown spoil reach far from it: the
        // honest box is its whole span, cull.rs.)
        // (Its honest box, cull.rs's rule: everything it draws away from its middle: its points,
        // its mark and goal, a dowser's wave out to its reach, and for the kinds that fly up to the
        // mother swarm or work over it, the way there; the performance critic, 28 Dec.)
        let far = |p: (f64, f64)| if p.0.is_finite() && p.1.is_finite() && (p.0 != 0.0 || p.1 != 0.0) { (p.0 - x).hypot(p.1 - y) } else { 0.0 };
        let mut reach = 80.0f64.max(far(rg.mark)).max(far(rg.goal));
        for &p in &rg.pts {
            let d = far(p);
            if d < 5000.0 {
                reach = reach.max(d);
            }
        }
        if rg.kind == RigKind::Dowser {
            reach = reach.max(rg.a as f64 * 1.3);
        }
        let to_mother = matches!(rg.kind, RigKind::Helios | RigKind::Express | RigKind::Shepherd | RigKind::Siphon | RigKind::Phage | RigKind::Eater);
        if rg.took_at > -1e8 || to_mother {
            reach = reach.max(far(rg.mother) + 120.0);
        }
        let reach = reach + 40.0;
        if x < l - reach || x > r + reach || y < b - reach || y > t + reach {
            continue;
        }
        let a = y.atan2(x);
        let up_angle = (a - std::f64::consts::FRAC_PI_2) as f32;
        let f = Frame {
            x,
            y,
            p: v.to_screen(x, y),
            half: cell_px * 0.5,
            angle: up_angle,
            // (The sim's +dir runs anticlockwise round the body; +u here is clockwise.)
            face: -rg.dir.signum(),
            now,
            real_t,
            lc,
            lamp: crate::lights::Lights::pulse(real_t, a),
            cell_px,
        };
        if rg.took_at > -1e8 {
            takeover_rope(rg, &f, v, pos, col);
        }
        match rg.kind {
            RigKind::Tiller => tiller::draw(rg, &f, v, pos, col),
            RigKind::Fracker => fracker::draw(rg, &f, v, pos, col),
            RigKind::Express => express::draw(rg, &f, v, pos, col),
            RigKind::Dowser => dowser::draw(rg, &f, v, pos, col),
            RigKind::Tender => tender::draw(rg, &f, v, pos, col),
            RigKind::Siphon => siphon::draw(rg, &f, v, pos, col),
            RigKind::Helios => helios::draw(rg, &f, v, pos, col),
            RigKind::Maw => maw::draw(rg, &f, v, pos, col),
            RigKind::Necromancer => necromancer::draw(rg, &f, v, pos, col),
            RigKind::Phage => phage::draw(rg, &f, v, pos, col),
            RigKind::Shepherd => shepherd::draw(rg, &f, v, pos, col),
            RigKind::Eater => eater::draw(rg, &f, v, pos, col),
        }
    }
}

/// The fog's cells (`cell` m a side) the rigs chart this frame (game s
/// `now`): the dowser's wave lifting it over its half-shell (fog.rs marks
/// them).
pub fn charting(rigs: &[RigView], now: f64, cell: f64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for rg in rigs {
        if rg.kind == RigKind::Dowser {
            dowser::charts(rg, now, cell, &mut out);
        }
    }
    out
}

/// A block's own shade in [0, 1) (the same every frame).
pub fn sh(id: u32, u: i32, w: i32) -> f32 {
    shade(id, u, w)
}

/// sRGB 0-1 to the mesh's colour, times k.
pub fn c3(c: [f32; 3], k: f32) -> [f32; 4] {
    lin(c[0] * k, c[1] * k, c[2] * k)
}

/// A palette step with the block's grain (a few percent either way).
pub fn grain(c: [f32; 3], id: u32, u: i32, w: i32) -> [f32; 4] {
    c3(c, 0.93 + 0.14 * sh(id, u, w))
}

/// The Elite's refit: whether block (u, w) is one of the fresh PRIMER plates
/// (30-50% of plates; a plate is 4 x 3 blocks).
pub fn refit_plate(id: u32, u: i32, w: i32) -> bool {
    sh(id ^ 0xE11E, u.div_euclid(4), w.div_euclid(3)) < 0.4
}

/// The Overclocked graft's state this frame: how far its TEMPER bloom has
/// spread (blocks; full after the takeover), how hard it shudders now, its
/// core's light (0-1).
pub struct Graft {
    pub bloom: f32,
    pub shudder: (f32, f32),
    pub light: f32,
    pub surging: bool,
}

pub fn graft_state(rg: &RigView, now: f64) -> Graft {
    if rg.tier != Tier::Overclocked {
        return Graft { bloom: 0.0, shudder: (0.0, 0.0), light: 0.0, surging: false };
    }
    let since_take = now - rg.took_at;
    // The takeover: the pod comes down (0-2 s), clamps on and sinks in
    // (2-2.5), the TEMPER spreads (2.5-4.5), the unit convulses (3.5-4.5).
    let taking = rg.state == dft_sim::swarm::RIG_TAKEOVER;
    let bloom = if taking { (((since_take - 2.5) / 2.0).clamp(0.0, 1.0) * 12.0) as f32 } else { 12.0 };
    let attached = !taking || since_take > 2.0;
    let convulse = taking && since_take > 3.5;
    // Stalled: a 1-block shudder at about 3 Hz (motion, never a shimmer).
    let stalled = rg.mood == 2;
    let shudder = if stalled || convulse {
        let k = (now * 3.1 * std::f64::consts::TAU).sin();
        let j = (now * 2.3 * std::f64::consts::TAU + 1.0).sin();
        ((k.signum() * if k.abs() > 0.3 { 1.0 } else { 0.0 }) as f32, (j.signum() * if j.abs() > 0.6 { 1.0 } else { 0.0 }) as f32)
    } else {
        (0.0, 0.0)
    };
    // Its light flickers irregularly (never periodic: two unrelated rates).
    let fl = 0.75 + 0.25 * (((now * 1.7).sin() * (now * 4.3 + 2.0).sin()) as f32).abs();
    // (Never past VAT's own lightest step: pure white is for the hottest instant only; the art
    // critic, 28 Dec. A surge shows as the flicker steadying at full.)
    Graft { bloom, shudder, light: if attached { if rg.mood == 1 { 1.0 } else { fl * 0.9 } } else { 0.0 }, surging: rg.mood == 1 }
}

/// TEMPER's step for a hull block `d` blocks from the graft (None outside the
/// bloom), with a ragged stepped edge. Scale `bloom` to the hull: about half its
/// length (Overclocked 3: 4-12 blocks), so the livery still shows.
pub fn temper_at(d: f32, bloom: f32, id: u32, u: i32, w: i32) -> Option<[f32; 3]> {
    let edge = bloom * (0.8 + 0.4 * sh(id ^ 0x7E3, u / 2, w / 2));
    if d > edge || bloom <= 0.0 {
        return None;
    }
    // (Banded by area, not by equal steps of the radius: straw out to half, bronze to 0.7, purple
    // to 0.85, blue only a ragged rim, each 2x2 patch nudged so the steps dither; the art critic,
    // 28 Dec: equal bands put the most saturated two over three quarters of it.)
    let t = d / edge.max(1.0) + 0.06 * (sh(id ^ 0x7E4, u.div_euclid(2), w.div_euclid(2)) - 0.5);
    let k = if t < 0.5 { 0 } else if t < 0.7 { 1 } else if t < 0.85 { 2 } else { 3 };
    Some(crate::parts::TEMPER[k])
}

/// The graft itself: a wet organ of plates and sacs, its core VAT, `n` blocks
/// square (at least 4) with its lower-left at (u0, w0) in body coords (front at
/// +u), and its light into the light pass (6-10 m).
pub fn draw_graft(pen: &mut Pen, f: &Frame, g: &Graft, id: u32, u0: i32, w0: i32, n: i32) {
    if g.light <= 0.0 {
        return;
    }
    let c = (n as f32 - 1.0) * 0.5;
    for du in 0..n {
        for dw in 0..n + 1 {
            let (x, y) = (du as f32 - c, dw as f32 - c);
            let d = (x * x + y * y * 1.2).sqrt();
            // A lumpy outline (sacs), never a circle.
            let edge = c + 0.6 + 0.8 * sh(id ^ 0x6AF7, du, dw);
            if d > edge {
                continue;
            }
            let colour = if d < c * 0.45 {
                c3(VAT[0], g.light)
            } else if d < c * 0.8 {
                c3(VAT[1], 0.85 + 0.15 * g.light)
            } else if sh(id ^ 0x5AC, du, dw) < 0.5 {
                // Plates over the sacs, wet: OIL with VERDI.
                c3(crate::parts::VERDI[2], 0.8)
            } else {
                c3(crate::parts::OIL[0], 1.4)
            };
            pen.block((u0 + du) as f32 * f.face, (w0 + dw) as f32, colour);
        }
    }
    let (wx, wy) = f.world((u0 as f32 + c) * f.face, w0 as f32 + c);
    crate::fx::emit(wx, wy, 8.0, [220.0, 255.0, 235.0], 0.55 * g.light);
}

/// A sagging filament from the graft to the working part (body coords, front
/// at +u): a chain of blocks, beads of VAT moving along it.
pub fn draw_filament(pen: &mut Pen, f: &Frame, g: &Graft, from: (i32, i32), to: (i32, i32)) {
    if g.light <= 0.0 {
        return;
    }
    let n = ((to.0 - from.0).abs().max((to.1 - from.1).abs()) as usize).max(2);
    let sag = 2.0 + n as f32 * 0.12;
    let mut last = ((from.0 as f32 * f.face) as i32, from.1);
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let u = from.0 as f32 + (to.0 - from.0) as f32 * k;
        let w = from.1 as f32 + (to.1 - from.1) as f32 * k - sag * 4.0 * k * (1.0 - k);
        let q = ((u * f.face).round() as i32, w.round() as i32);
        let bead = ((k * 6.0 - (f.real_t as f32) * 1.5).rem_euclid(1.0)) < 0.18;
        let colour = if bead { c3(VAT[1], g.light) } else { lin(0.12, 0.13, 0.15) };
        pen.line(last, q, |_, _, _| colour);
        last = q;
    }
}

/// The Overclocked mark, "the infection" (docs/art-direction/2026-12-28-unit-set/answers.md,
/// OC-B to OC-G; the art and cinematic critics' challenges merged, 28 Dec): VAT veins 1 block wide
/// along seams the hull already has (the unit gives them as a path from its knot to its working
/// part; keep them to 6-12% of its blocks), mostly VAT[2], VAT[1] where they meet, VAT[0] on at most
/// two knot pixels; a knot of 3x3 (2x2 when `small`) where they meet, its rim VERDI and OIL plates,
/// irregular; heat streaks of TEMPER beside the veins (straw and bronze, a purple or blue tip now and
/// then, never a disc); its light at most 0.6; on a surge a light runs from the knot down the veins
/// to the tool, whose edge then takes VAT[0]. During the takeover (`g.bloom` growing 0 to 12) the
/// veins creep out from the knot block by block. All in body coords (front at +u).
pub fn draw_infection(pen: &mut Pen, f: &Frame, g: &Graft, id: u32, knot: (i32, i32), veins: &[&[(i32, i32)]], small: bool) {
    if g.light <= 0.0 {
        return;
    }
    let grow = (g.bloom / 12.0).clamp(0.0, 1.0);
    let put = |pen: &mut Pen, u: i32, w: i32, c: [f32; 4]| pen.block(u as f32 * f.face, w as f32, c);
    let mut tool_ends = Vec::new();
    for (vi, path) in veins.iter().enumerate() {
        // The vein's blocks, edge to edge along its path.
        let mut cells: Vec<(i32, i32)> = Vec::new();
        let mut last = knot;
        for &p in path.iter() {
            let (mut x, mut y) = last;
            for _ in 0..400 {
                if (x, y) == p {
                    break;
                }
                if (p.0 - x).abs() >= (p.1 - y).abs() {
                    x += (p.0 - x).signum();
                } else {
                    y += (p.1 - y).signum();
                }
                cells.push((x, y));
            }
            last = p;
        }
        let shown = ((cells.len() as f32) * grow).ceil() as usize;
        for (k, &(u, w)) in cells.iter().take(shown).enumerate() {
            let meet = k == 0 || k + 1 == cells.len();
            put(pen, u, w, if meet { c3(VAT[1], g.light) } else { c3(VAT[2], 0.85 + 0.15 * g.light) });
            // Heat streaks: every few blocks one runs off beside the vein, 2-6 long, straw then
            // bronze, a purple tip one in three, a blue one in six.
            let h = sh(id ^ 0x57E4, u * 7 + vi as i32, w);
            if k % 4 == 2 && h < 0.6 {
                let n = 2 + (h * 7.0) as i32 % 5;
                let side = if sh(id, u, w ^ 0x51) < 0.5 { 1 } else { -1 };
                let along = if (cells.get(k + 1).map_or(0, |c| c.0) - u).abs() > 0 { (1, 0) } else { (0, 1) };
                for j in 0..n {
                    let (su, sw) = (u + along.0 * j + along.1 * side, w + along.1 * j + along.0 * side);
                    let tip = j == n - 1;
                    let t = if tip && h < 0.1 { 3 } else if tip && h < 0.2 { 2 } else if j < n / 2 { 0 } else { 1 };
                    put(pen, su, sw, grain(crate::parts::TEMPER[t], id, su, sw));
                }
            }
        }
        if shown >= cells.len() {
            if let Some(&end) = cells.last() {
                tool_ends.push((end, cells.clone()));
            }
        }
    }
    // The knot: 3x3 (2x2), corners dropped by the seed, an irregular rim of plates.
    let n = if small { 2 } else { 3 };
    for du in -1..=n {
        for dw in -1..=n {
            let (u, w) = (knot.0 + du, knot.1 + dw);
            let rim = du < 0 || dw < 0 || du >= n || dw >= n;
            if rim {
                if sh(id ^ 0x6A1, du, dw) < 0.55 {
                    put(pen, u, w, if sh(id ^ 0x6A2, du, dw) < 0.5 { c3(crate::parts::VERDI[2], 0.9) } else { c3(crate::parts::OIL[0], 1.5) });
                }
                continue;
            }
            let core = (du, dw) == (n / 2, n / 2) || (n == 3 && (du, dw) == (1, 2));
            put(pen, u, w, if core { c3(VAT[0], g.light.min(1.0)) } else { c3(VAT[1], 0.8 + 0.2 * g.light) });
        }
    }
    let (kx, ky) = f.world(knot.0 as f32 * f.face, knot.1 as f32);
    crate::fx::emit(kx, ky, 7.0, [220.0, 255.0, 235.0], 0.6 * g.light.min(1.0));
    // On a surge: a light down the veins to the tool, and the tool's edge lit.
    if g.surging {
        for (end, cells) in &tool_ends {
            let k = ((f.real_t * 3.3).fract() * cells.len() as f64) as usize;
            if let Some(&(u, w)) = cells.get(k) {
                let (x, y) = f.world(u as f32 * f.face, w as f32);
                crate::fx::emit(x, y, 3.5, [150.0, 235.0, 190.0], 0.4);
            }
            put(pen, end.0, end.1, c3(VAT[0], 1.0));
        }
    }
}

/// One weld for every rig that welds (the tender's mites, the necromancer's clamps; the art
/// critic, 28 Dec: one weld in two looks): an arc `len` blocks long from (u, w) in the pen's frame
/// one block at a time along `step`, FIRE[1] with FIRE[0] at its tip (the hottest instant), the
/// tip's light (world point `tip`, its reach growing with the arc) and now and then a few FIRE
/// sparks falling from it (`flick` 0-1, the caller's flicker).
pub fn draw_weld(pen: &mut Pen, at: (f32, f32), step: (f32, f32), len: i32, tip: (f64, f64), flick: f32) {
    use crate::eships::FIRE;
    for j in 1..=len.max(1) {
        let c = if j == len.max(1) { c3(FIRE[0], 1.0) } else { c3(FIRE[1], 1.0) };
        pen.block(at.0 + step.0 * j as f32, at.1 + step.1 * j as f32, c);
    }
    crate::fx::emit(tip.0, tip.1, 3.0 + 1.5 * len as f64, [255.0, 240.0, 190.0], 0.7);
    if flick < 0.12 + 0.04 * len as f32 {
        crate::fx::spark(tip.0, tip.1, 1 + len as usize / 2, [255.0, 200.0, 90.0], 4.0 + 2.0 * len as f64);
    }
}

/// The takeover's rope: couriers bringing the VAT pod down from the mother
/// swarm (0-2 s after it began), then going back up (2-4 s).
fn takeover_rope(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let s = f.now - rg.took_at;
    if !(0.0..4.5).contains(&s) {
        return;
    }
    let top = rg.mother;
    let bottom = f.world(0.0, 14.0);
    // The pod: down the rope 0-2 s.
    let k = (s / 2.0).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let pod = (top.0 + (bottom.0 - top.0) * k, top.1 + (bottom.1 - top.1) * k);
    let len = (top.0 - bottom.0).hypot(top.1 - bottom.1);
    // Couriers along the rope: going down with it, then back up.
    let n = ((len / 9.0) as usize).clamp(4, 60);
    for i in 0..n {
        let j = i as f64 / n as f64;
        let ph = if s < 2.0 { (j + s * 0.12).fract() } else { (j - (s - 2.0) * 0.5).max(0.0) };
        if s >= 2.0 && ph <= 0.0 {
            continue;
        }
        // (Along a slight curve, each a little off it: a loose rope, not a line.)
        let off = (sh(rg.id, i as i32, 7) as f64 - 0.5) * 6.0;
        let p = (top.0 + (bottom.0 - top.0) * ph, top.1 + (bottom.1 - top.1) * ph);
        let rr = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
        let side = (-p.1 / rr, p.0 / rr);
        let q = (p.0 + side.0 * (off + 8.0 * (ph * std::f64::consts::PI).sin()), p.1 + side.1 * (off + 8.0 * (ph * std::f64::consts::PI).sin()));
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
        pen.block(0.0, 0.0, lin(0.3, 0.31, 0.33));
        pen.block(1.0, 0.0, f.light(0.9));
    }
    if s < 2.0 {
        // The pod itself, 4x4, VAT through its plates.
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(pod.0, pod.1), f.half, f.angle);
        for du in -2..2 {
            for dw in -2..2 {
                let edge = du == -2 || du == 1 || dw == -2 || dw == 1;
                let colour = if edge { c3(crate::parts::OIL[0], 1.5) } else { c3(VAT[0], 1.0) };
                pen.block(du as f32, dw as f32, colour);
            }
        }
        crate::fx::emit(pod.0, pod.1, 7.0, [220.0, 255.0, 235.0], 0.8);
    }
    let _ = lina;
}

/// The tier marks on the built specialists (the tier language on units drawn
/// in units.rs): Elite's lit STEEL lip and second lamp, and its fix shown
/// (the tunneler's second drill ring, the heat sink's doubled fins, the
/// abductor's carapace); Overclocked's graft with its VAT light, and the
/// filament to its working part.
#[allow(clippy::too_many_arguments)]
pub fn unit_marks(units: &[dft_sim::swarm::UnitView], tiers: &[Tier; 8], now: f64, real_t: f64, v: &View, bounds: [f64; 4], cell_px: f32, lc: [f32; 3], pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    use dft_sim::production::Unit;
    use dft_sim::swarm::Hull;
    if tiers.iter().all(|t| *t == Tier::Normal) {
        return;
    }
    let [l, b, r, t] = bounds;
    for un in units {
        if un.state == 9 {
            continue;
        }
        let hull = match un.kind {
            Unit::Sapper => Hull::Sapper,
            Unit::Tunneler => Hull::Tunneler,
            Unit::HeatSink => Hull::HeatSink,
            Unit::Forester => Hull::Forester,
            Unit::Abductor => Hull::Abductor,
            _ => continue,
        };
        let tier = tiers[hull.index()];
        if tier == Tier::Normal {
            continue;
        }
        let (x, y) = un.at(now);
        if x < l - 80.0 || x > r + 80.0 || y < b - 80.0 || y > t + 80.0 {
            continue;
        }
        let a = y.atan2(x);
        let up_angle = (a - std::f64::consts::FRAC_PI_2) as f32;
        let angle = if hull == Hull::Tunneler { (un.b as f32).atan2(un.a as f32) } else { up_angle };
        let f = Frame { x, y, p: v.to_screen(x, y), half: cell_px * 0.5, angle, face: 1.0, now, real_t, lc, lamp: crate::lights::Lights::pulse(real_t, a), cell_px };
        let id = un.id;
        // (Where each kind's marks sit, in its own frame: the top it raises,
        // its second lamp, its graft and the working part the filament goes to.)
        let lift = if matches!(hull, Hull::Forester | Hull::Abductor) { un.lift.round() as i32 } else { 0 };
        let (lip, lamp2, graft, work) = match hull {
            Hull::Sapper => ((-2, 2, 3), (-3, 2), (2, 1, 3), (0, -2)),
            Hull::Tunneler => ((-30, -12, 7), (-20, 5), (-17, 7, 4), (-2, 0)),
            Hull::HeatSink => ((-6, 6, 4), (-5, 2), (2, 6, 4), (0, -6)),
            _ => ((-5, 5, lift + 4), (-4, lift + 2), (-7, lift - 4, 4), (6, lift)),
        };
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        // Elite (and the Overclocked, grown from it): the raised lit lip, the second lamp.
        for u in lip.0..=lip.1 {
            pen.block(u as f32, lip.2 as f32, grain(crate::parts::STEEL[0], id, u, lip.2));
            if u % 4 == 0 {
                pen.block(u as f32, (lip.2 - 1) as f32, grain(crate::parts::BRASS[1], id, u, lip.2 - 1));
            } else {
                pen.block(u as f32, (lip.2 - 1) as f32, grain(crate::parts::PRIMER[1], id, u, lip.2 - 1));
            }
        }
        pen.block(lamp2.0 as f32, lamp2.1 as f32, f.light(1.0));
        pen.block((lamp2.0 + 1) as f32, lamp2.1 as f32, f.light(0.9));
        match hull {
            // The fix shown: a second drill ring behind the cone.
            Hull::Tunneler => {
                for w in -6..=6 {
                    pen.block(-9.0, w as f32, grain(crate::parts::STEEL[if w % 2 == 0 { 0 } else { 1 }], id, -9, w));
                }
            }
            // Twice the fins: a second row of frost-white fins over the radiator.
            Hull::HeatSink => {
                for u in (-6..=6).step_by(2) {
                    for w in 6..8 {
                        pen.block(u as f32, w as f32, lin(0.82, 0.88, 0.92));
                    }
                }
            }
            // The abductor's carapace over its leg tops.
            Hull::Abductor => {
                for u in -7i32..=7 {
                    if u.abs() > 3 {
                        pen.block(u as f32, (lift - 1) as f32, grain(crate::parts::OIL[0], id, u, lift));
                        pen.block(u as f32, (lift - 2) as f32, lin(0.62, 0.6, 0.55));
                    }
                }
            }
            _ => {}
        }
        if tier == Tier::Overclocked {
            let g = Graft { bloom: 0.0, shudder: (0.0, 0.0), light: 0.8 + 0.2 * (((now * 1.7).sin() * (now * 4.3 + 2.0).sin()) as f32).abs(), surging: false };
            // The infection (answers.md OC-B/C): a knot where its graft sat, a vein from it to the
            // working part along the hull.
            let vein: &[(i32, i32)] = &[(work.0, graft.1), work];
            draw_infection(&mut pen, &f, &g, id, (graft.0, graft.1 - 1), &[vein], graft.2 < 4);
        }
    }
}

/// The LEECH's steam bursts: white vapour rolling off round the heat sink.
pub fn steam(bursts: &[(f64, (f64, f64))], now: f64) {
    for &(at, p) in bursts {
        let age = now - at;
        if !(0.0..3.0).contains(&age) {
            continue;
        }
        let k = (1.0 - age / 3.0) as f32;
        // (Real smoke, hot and pale, poured for its first second and a half: the wisps it had
        // were 0.6 m puffs that never showed in a take; the film agent, 28 Dec.)
        if age < 1.5 {
            let rr = p.0.hypot(p.1).max(1.0);
            let along = (-p.1 / rr, p.0 / rr);
            for j in 0..3 {
                let side = j as f64 - 1.0;
                let at = (p.0 + along.0 * side * 5.0, p.1 + along.1 * side * 5.0);
                crate::smoke::pour_full(at.0, at.1, 9.0, 5.0, (along.0 * side * 4.0, along.1 * side * 4.0), 2.0, 0.15 * k, 0.35, 1.0);
            }
        }
        crate::fx::emit(p.0, p.1, 10.0, [235.0, 240.0, 245.0], 0.4 * k);
    }
}

/// A hauler's tier marks: Elite's lit lip and second lamp; Overclocked
/// (BLOAT) its graft and its hold's drip of rubble.
#[allow(clippy::too_many_arguments)]
pub fn hauler_marks(tier: Tier, id: u32, x: f64, y: f64, p: Vec2, half: f32, angle: f32, right: bool, now: f64, real_t: f64, lc: [f32; 3], pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    if tier == Tier::Normal {
        return;
    }
    let a = y.atan2(x);
    let f = Frame { x, y, p, half, angle, face: if right { 1.0 } else { -1.0 }, now, real_t, lc, lamp: crate::lights::Lights::pulse(real_t, a), cell_px: half * 2.0 };
    let mut pen = Pen::new(&mut *pos, &mut *col, p, half, angle);
    for u in -4..=4 {
        pen.block(u as f32 * f.face, 5.0, grain(crate::parts::STEEL[0], id, u, 5));
    }
    pen.block(-5.0 * f.face, 3.0, f.light(1.0));
    if tier == Tier::Overclocked {
        // (The infection, as on every other unit: a small knot, a vein along the hull to its hold.)
        let g = Graft { bloom: 0.0, shudder: (0.0, 0.0), light: 0.85, surging: false };
        let vein: &[(i32, i32)] = &[(-6, 2), (-2, 3), (3, 2)];
        draw_infection(&mut pen, &f, &g, id, (-7, 1), &[vein], true);
    }
}

/// The Accumulator's tier marks (it had none: the film agent, 28 Dec). Elite (and the Overclocked,
/// grown from it): a lit STEEL lip along the top of its collar with brass studs, and a second lamp.
/// Overclocked (GLUTTON, feeding from the ground under its feet): the infection's knot on the
/// collar, its veins along the collar's seam to both hips. The collar is 64 m wide and 12 high
/// over the anchor (data/machines.toml); 1 block a metre.
#[allow(clippy::too_many_arguments)]
pub fn acc_marks(tier: Tier, id: u32, mid: (f64, f64), angle: f64, facing: f32, now: f64, real_t: f64, v: &View, cell_px: f32, lc: [f32; 3], pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    if tier == Tier::Normal {
        return;
    }
    let (x, y) = mid;
    let a = y.atan2(x);
    let f = Frame { x, y, p: v.to_screen(x, y), half: cell_px * 0.5, angle: angle as f32, face: facing.signum(), now, real_t, lc, lamp: crate::lights::Lights::pulse(real_t, a), cell_px };
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    for u in -30..=30 {
        pen.block(u as f32, 12.0, grain(crate::parts::STEEL[0], id, u, 12));
        let under = if u % 6 == 0 { crate::parts::BRASS[1] } else { crate::parts::PRIMER[1] };
        pen.block(u as f32, 11.0, grain(under, id, u, 11));
    }
    for d in 0..2 {
        pen.block((-24 + d) as f32 * f.face, 9.0, f.light(1.0 - 0.1 * d as f32));
    }
    if tier == Tier::Overclocked {
        let g = Graft { bloom: 0.0, shudder: (0.0, 0.0), light: 0.8 + 0.2 * (((now * 1.3).sin() * (now * 3.1 + 1.0).sin()) as f32).abs(), surging: false };
        let k = (-12 * f.face as i32, 6);
        let left: &[(i32, i32)] = &[k, (-20 * f.face as i32, 4), (-29 * f.face as i32, 2)];
        let right: &[(i32, i32)] = &[k, (2 * f.face as i32, 7), (16 * f.face as i32, 4), (29 * f.face as i32, 2)];
        draw_infection(&mut pen, &f, &g, id, k, &[left, right], false);
    }
}

/// The cutters' tier: Overclocked (GORGER) gorged cutters glow VAT through
/// their bellies, a share of those flying home loaded; Elite a steel glint.
pub fn cutter_marks(tier: Tier, drawn: &[crate::flockflow::Drawn], bounds: [f64; 4]) {
    if tier == Tier::Normal {
        return;
    }
    let [l, b, r, t] = bounds;
    let mut n = 0;
    for d in drawn {
        if d.x < l || d.x > r || d.y < b || d.y > t {
            continue;
        }
        let pick = sh(d.id, 3, 7);
        if tier == Tier::Overclocked && d.state == 2 && pick < 0.5 {
            crate::fx::emit(d.x, d.y, 2.5, [150.0, 235.0, 190.0], 0.7);
            n += 1;
        } else if tier == Tier::Elite && pick < 0.25 {
            crate::fx::emit(d.x, d.y, 1.5, [210.0, 210.0, 200.0], 0.35);
            n += 1;
        }
        if n > 800 {
            break;
        }
    }
}
