//! Flock flow v2: where a cutter (as a slot) is, as one function of time used
//! at every zoom (Benjamin, 14 Dec 2026: "a patchwork model that isn't smooth
//! ... a beautiful and terrifying fluid motion with mathematical elegance but
//! biomechanical flair"; 13 Dec: "treat the cutters much like a fluid
//! system"). Design and reviews: docs/critiques/2026-12-14-flock-flow-v2/.
//!
//! The simulation books a slot's trip as stops with times (src/units/
//! slots.rs). These functions decide only where it is between them:
//!
//! - **Streamlines** (src/eikonal.rs): a leg out or home follows its flock's
//!   streamline between the drop-off point and the cell, the path light would
//!   take through a medium that thickens near rock.
//! - **A swung hose**: each cutter keeps one lane across its stream for the
//!   whole flight, set by when it left: the lanes of cutters leaving one
//!   after another swing from side to side (accuracy critic's challenge, 14
//!   Dec), so the stream snakes like water from a swung hose while every
//!   cutter flies a near-straight line, never faster than it is booked.
//! - **A loop**: cutters flying out keep to one side of the streamline and
//!   those flying home to the other (cinematic critic), so a flock's traffic
//!   circulates as a convection cell does.
//! - **A rope** (Benjamin, 14 Dec: "analyze the motion of the 'squids' from
//!   The Matrix"): a stream is one dense rope whose bends travel down it with
//!   the cutters (each follows the one ahead), and each cutter corkscrews
//!   round the rope's middle as it goes.
//! - **The waiting swarm**: the cutters waiting at a drop-off point mill
//!   round the hauler, each on its own looping path (three turnings of
//!   different size and pace laid on one another, some one way, some the
//!   other), so they cross over and under one another and no shape repeats.
//!   (A serpent coiled on a three-lobed ring was tried first; Benjamin, 14
//!   Dec: "a three lobed shape that appears too programmatic. can the waiting
//!   machines swarm around the hauler's location randomly like the sentinels
//!   do?")
//! - **At the face**: launched from its orbit it gathers speed all the way,
//!   pounces onto its cell over the last quarter second, recoils, and bites
//!   in and out while it cuts; a hop to the next cell is an arc off the face.
//!
//! Everything is a pure function of the trip, the streamline and two clocks:
//! game time (where it is along its trip) and the show clock (the phase of
//! its orbit and its bite: game time, but never running faster than
//! SHOW_RATE_MOST, so the cloud doesn't whirl at 10x; art and cinematic
//! critics, 14 Dec).

use crate::eikonal::Way;

/// The show clock runs at the game's speed up to this many times real time.
pub const SHOW_RATE_MOST: f64 = 2.0;

/// The stream's widest half-width (m) for a lone cutter, and what each
/// cutter of its wave adds (by the square root: a wave's area follows its
/// count).
const TUBE_BASE_M: f64 = 1.6;
const TUBE_PER_SQRT: f64 = 0.8;
/// A stream never takes more than this share of the room to rock, less a
/// cutter's own half size and a margin (m).
const TUBE_OF_ROOM: f64 = 0.6;
const BODY_M: f64 = 1.2;
/// The lanes fade in over this far from the drop-off point and out over this
/// far from the cell (m).
// (Its place in the cloud is up to 30 m from the point: let go over 30 m of
// flight, it came in sideways as fast as it flew, 55 m/s on the screen.)
const EASE_DOCK_M: f64 = 80.0;
const EASE_CELL_M: f64 = 14.0;
/// The hose swings once every this many seconds (at 20 m/s, a snake 70 m long).
const SWING_S: f64 = 3.5;
/// How far each direction keeps to its own side (a share of the tube).
const KEEP_SIDE: f64 = 0.38;
/// The waiting swarm: each cutter's path is three turnings laid on one
/// another. The widest is SWARM_MAIN_M (lowest and highest) across and takes
/// SWARM_MAIN_S to go round, swelling and shrinking by SWARM_BREATH; the
/// second is a share SWARM_SECOND of it, in SWARM_SECOND_S; the third
/// SWARM_THIRD_M, in SWARM_THIRD_S. Flattened along the local up.
const SWARM_MAIN_M: (f64, f64) = (11.0, 19.0);
const SWARM_MAIN_S: (f64, f64) = (14.0, 28.0);
const SWARM_BREATH: f64 = 0.15;
const SWARM_SECOND: (f64, f64) = (0.15, 0.35);
const SWARM_SECOND_S: (f64, f64) = (5.5, 10.0);
const SWARM_THIRD_M: (f64, f64) = (1.0, 2.5);
const SWARM_THIRD_S: (f64, f64) = (2.2, 3.8);
const CLOUD_FLAT: f64 = 0.75;
/// A cutter corkscrews round its rope once in this far along it (m).
const TWIST_M: f64 = 34.0;
/// The furthest a waiting cutter is from its drop-off point (m).
pub const RING_OUT_M: f64 = SWARM_MAIN_M.1 * (1.0 + SWARM_BREATH + SWARM_SECOND.1) + SWARM_THIRD_M.1;
/// A cutter hovers this far out from its cell's middle while it cuts (m),
/// lands this far out at the end of its pounce, and bites this deep.
const HOVER_M: f64 = 0.95;
const LAND_M: f64 = 0.45;
const BITE_M: f64 = 0.3;
const BITE_HZ: f64 = 2.6;
/// The pounce: the last POUNCE_S of a flight out cover its last POUNCE_M.
const POUNCE_S: f64 = 0.25;
const POUNCE_M: f64 = 3.0;
/// The gather before a lift: how long (s) and how far in (a share).
const GATHER_S: f64 = 0.7;
const GATHER_IN: f64 = 0.4;
/// The bites along a face run as a wave this long (m): each cutter bites a
/// moment after its neighbour, as a millipede's legs step (a metachronal
/// rhythm), so the feeding is seen as one ripple along the rock.
const BITE_WAVE_M: f64 = 11.0;

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn unit(h: u64) -> f64 {
    crate::noise::unit(h)
}

fn hash(a: u64, b: i64, c: i64, d: u64) -> u64 {
    crate::noise::hash(a, b, c, d)
}

/// Who a slot is to the flow: its own number (kept for life), its flock, the
/// wave it left in and how many left in it, and when it left (game s).
#[derive(Debug, Clone, Copy)]
pub struct Who {
    pub id: u32,
    pub flock: u32,
    pub wave_n: u16,
    pub lag: f32,
    pub t0: f64,
}

/// A slot's lane across its stream, -1 to 1: mostly the hose's swing at the
/// moment it left (so cutters leaving one after another fan across the
/// stream and the whole stream snakes), a little its own.
pub fn lane(who: &Who) -> f64 {
    let hf = hash(who.flock as u64, 0, 0, 0x5E1);
    let swing = (std::f64::consts::TAU * (who.t0 / SWING_S + unit(hf))).sin();
    let own = unit(hash(who.id as u64, 0, 0, 0x1A7E)) * 2.0 - 1.0;
    (0.7 * swing + 0.3 * own).clamp(-1.0, 1.0)
}

/// The stream's half-width (m) with `room` to rock, for a wave of `n`.
pub fn tube_half(room: f64, n: u16) -> f64 {
    let want = TUBE_BASE_M + TUBE_PER_SQRT * (n.max(1) as f64).sqrt();
    want.min(TUBE_OF_ROOM * (room - BODY_M)).max(0.0)
}

/// How far through a flight out's way a cutter is (0 at the drop-off point,
/// 1 at its cell), a share `tau` (0 to 1) of the way through the flight's
/// `dur_s` seconds along a way `len_m` long: it gathers speed all the way
/// from its orbit's pace (cinematic critic: no step in speed at the lift),
/// and covers the last POUNCE_M in the last POUNCE_S.
pub fn out_share(tau: f64, dur_s: f64, len_m: f64) -> f64 {
    let tau = tau.clamp(0.0, 1.0);
    if dur_s <= 2.0 * POUNCE_S || len_m <= 2.0 * POUNCE_M {
        return tau.powf(1.15);
    }
    let (tp, kp) = (1.0 - POUNCE_S / dur_s, 1.0 - POUNCE_M / len_m);
    if tau <= tp {
        kp * (tau / tp).powf(1.15)
    } else {
        // (The pounce: quickening to the end.)
        let u = (tau - tp) / (1.0 - tp);
        kp + (1.0 - kp) * u * u
    }
}

/// The same for a flight home (0 at the cell, 1 at the drop-off point):
/// laden, it gets going slowly and eases into the cloud.
pub fn home_share(tau: f64) -> f64 {
    let t = tau.clamp(0.0, 1.0);
    // (Slow off the face, steady, easing in: a smoothstep leaned forward.)
    0.75 * t + 0.25 * smooth(t)
}

/// How much of its orbit a slot keeps `dt` seconds from its lift (before:
/// negative): the cloud's cutters about to go draw in toward the hauler
/// over GATHER_S and swing back out as they leave (cinematic critic, 14
/// Dec: a gather before each lift, so the wave is seen coming).
pub fn gather(dt: f64) -> f64 {
    1.0 - GATHER_IN * smooth(1.0 - (dt / GATHER_S).abs())
}

/// A waiting slot's place in its flock's swarm, as an offset from the
/// drop-off point (m), at show time `show_t`; `up` is the unit vector away
/// from the body's centre there. Its own looping path: three turnings of
/// its own sizes, paces and senses laid on one another (an epicycle on an
/// epicycle), the widest breathing in and out. No two cutters share a path
/// and no path closes on itself. Also its heading (a unit vector).
pub fn orbit(id: u32, flock: u32, show_t: f64, up: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    // (A fresh hash for each number. Read as shifted pieces of one hash
    // they all came out near nothing, `unit` taking a hash's top bits: every
    // cutter had the same pace, sense and angle, and the swarm was a bar
    // turning round the hauler. Benjamin, 14 Dec: "a bar of cutters slowly
    // rotating around a hauler".)
    let u = |k: i64| unit(hash(id as u64, flock as i64, k, 0xC10D));
    let w = |k: i64| unit(hash(id as u64, flock as i64, 16 + k, 0xC10D));
    let tau = std::f64::consts::TAU;
    let pick = |r: (f64, f64), x: f64| r.0 + (r.1 - r.0) * x;
    let sign = |x: f64| if x < 0.5 { 1.0 } else { -1.0 };
    // The three turnings: radius, turns a second (signed), phase.
    let breath_s = 9.0 + 8.0 * w(0);
    let r1 = pick(SWARM_MAIN_M, u(0)) * (1.0 + SWARM_BREATH * (tau * (show_t / breath_s + w(1))).sin());
    let dr1 = pick(SWARM_MAIN_M, u(0)) * SWARM_BREATH * tau / breath_s * (tau * (show_t / breath_s + w(1))).cos();
    let f1 = sign(u(1)) / pick(SWARM_MAIN_S, u(2));
    let r2 = pick(SWARM_MAIN_M, u(0)) * pick(SWARM_SECOND, u(3));
    let f2 = sign(u(4)) / pick(SWARM_SECOND_S, u(5));
    let r3 = pick(SWARM_THIRD_M, w(2));
    let f3 = sign(w(3)) / pick(SWARM_THIRD_S, w(4));
    let (a1, a2, a3) = (tau * (f1 * show_t + u(6)), tau * (f2 * show_t + w(5)), tau * (f3 * show_t + w(6)));
    let x = r1 * a1.cos() + r2 * a2.cos() + r3 * a3.cos();
    let y = r1 * a1.sin() + r2 * a2.sin() + r3 * a3.sin();
    let vx = dr1 * a1.cos() - r1 * tau * f1 * a1.sin() - r2 * tau * f2 * a2.sin() - r3 * tau * f3 * a3.sin();
    let vy = dr1 * a1.sin() + r1 * tau * f1 * a1.cos() + r2 * tau * f2 * a2.cos() + r3 * tau * f3 * a3.cos();
    let ex = (-up.1, up.0);
    let p = (ex.0 * x + up.0 * y * CLOUD_FLAT, ex.1 * x + up.1 * y * CLOUD_FLAT);
    let v = (ex.0 * vx + up.0 * vy * CLOUD_FLAT, ex.1 * vx + up.1 * vy * CLOUD_FLAT);
    let l = v.0.hypot(v.1);
    (p, if l > 1e-6 { (v.0 / l, v.1 / l) } else { ex })
}

/// A slot in flight along `way` (which runs from the drop-off point to the
/// cell), a share `k` of the way through the way's flying time measured from
/// the drop-off point (see `out_share`, `home_share`: flying home it is
/// 1 - home_share), `out` flying out. `dock` is the point it leaves from or
/// makes for (the way's own start, or another of the flock's points: the
/// way is leaned over to it), `up` the unit vector away from the body's
/// centre there. Returns where it is and its heading.
pub fn in_flight(way: &Way, who: &Who, k: f64, out: bool, dock: (f64, f64), up: (f64, f64), show_t: f64, tuck: f64) -> ((f64, f64), (f64, f64)) {
    let (p, dir, s, room) = way.at(k);
    let len = way.len_m();
    let Some(&start) = way.pts.first() else { return (dock, (1.0, 0.0)) };
    let near_dock = 1.0 - smooth(s / EASE_DOCK_M.min(0.8 * len).max(1e-6));
    // (The lean over to another of the flock's points: let go over the
    // whole flight, as a straight course from there would be.)
    let lean_k = 1.0 - s / len.max(1e-6);
    let near_cell = 1.0 - smooth((len - s) / EASE_CELL_M.min(0.4 * len).max(1e-6));
    let open = (1.0 - near_dock) * (1.0 - near_cell);
    // Its lane, and its direction's side of the stream.
    let tube = tube_half(room, who.wave_n);
    let side = if out { KEEP_SIDE } else { -KEEP_SIDE };
    let spread = 0.45 + 0.55 * who.lag as f64;
    // (Corkscrewing round the rope's middle as it goes.)
    let twist = (std::f64::consts::TAU * (s / TWIST_M + unit(hash(who.id as u64, 0, 3, 0x7157)))).sin();
    let across = (side + (1.0 - KEEP_SIDE) * (0.62 * lane(who) + 0.38 * twist) * spread) * tube * open;
    let normal = (-dir.1, dir.0);
    // Its place in the cloud, fading as it leaves the point (and back in as
    // it comes home), and the lean over to the point it uses.
    let (orb, orb_dir) = orbit(who.id, who.flock, show_t, up);
    let orb = (orb.0 * tuck, orb.1 * tuck);
    let lean = (dock.0 - start.0, dock.1 - start.1);
    let at = (p.0 + normal.0 * across + orb.0 * near_dock + lean.0 * lean_k, p.1 + normal.1 * across + orb.1 * near_dock + lean.1 * lean_k);
    let fly = if out { dir } else { (-dir.0, -dir.1) };
    let h = (fly.0 * (1.0 - near_dock) + orb_dir.0 * near_dock, fly.1 * (1.0 - near_dock) + orb_dir.1 * near_dock);
    let l = h.0.hypot(h.1);
    (at, if l > 1e-6 { (h.0 / l, h.1 / l) } else { fly })
}

/// Which way is open at a cell at the far end of `way` (a unit vector from
/// the cell's middle toward where the way comes in).
pub fn open_side(way: &Way) -> (f64, f64) {
    let n = way.pts.len();
    if n < 2 {
        return (0.0, 1.0);
    }
    let cell = way.pts[n - 1];
    // (From a few points back, so the march's last wiggle doesn't steer it.)
    let from = way.pts[n.saturating_sub(4)];
    let d = (from.0 - cell.0, from.1 - cell.1);
    let l = d.0.hypot(d.1);
    if l > 1e-6 { (d.0 / l, d.1 / l) } else { (0.0, 1.0) }
}

/// Where a flight out ends: just outside the cell's middle on its open side
/// (the end of the pounce).
pub fn landing(cell: (f64, f64), open: (f64, f64)) -> (f64, f64) {
    (cell.0 + open.0 * LAND_M, cell.1 + open.1 * LAND_M)
}

/// A slot cutting at `cell` (its middle), `since` seconds after it landed,
/// at show time `show_t`: it recoils from its pounce out to its hover, then
/// bites in and out, shifting a little along the face. Its heading is into
/// the rock.
pub fn at_cell(cell: (f64, f64), open: (f64, f64), id: u32, since: f64, show_t: f64) -> ((f64, f64), (f64, f64)) {
    let h = hash(id as u64, 0, 2, 0xB17E);
    // (Its place along the face sets its beat, a little its own.)
    let along_face = cell.0 * open.1 - cell.1 * open.0;
    let ph = std::f64::consts::TAU * (along_face / BITE_WAVE_M + 0.12 * unit(h));
    let recoil = (HOVER_M - LAND_M) * (1.0 - (-since.max(0.0) / 0.08).exp());
    // (A gnawing rhythm: two beats and a longer pull.)
    let beat = std::f64::consts::TAU * BITE_HZ * show_t - ph;
    let bite = BITE_M * (0.5 - 0.5 * (beat.sin() * 0.7 + (beat * 0.5 + 1.0).sin() * 0.3)) * smooth(since / 0.3);
    let out = LAND_M + recoil - bite;
    let along = 0.18 * (show_t * (0.9 + 0.6 * unit(hash(id as u64, 0, 3, 0xB17E))) + ph).sin();
    let t = (-open.1, open.0);
    ((cell.0 + open.0 * out + t.0 * along, cell.1 + open.1 * out + t.1 * along), (-open.0, -open.1))
}

/// A hop from the hover at cell `a` to the landing at cell `b` (their
/// middles and open sides), a share `k` of the way through its time: an arc
/// lifted off the face, quickening onto the new cell.
pub fn hop(a: (f64, f64), open_a: (f64, f64), b: (f64, f64), open_b: (f64, f64), k: f64) -> ((f64, f64), (f64, f64)) {
    let from = (a.0 + open_a.0 * HOVER_M, a.1 + open_a.1 * HOVER_M);
    let to = landing(b, open_b);
    let d = (to.0 - from.0, to.1 - from.1);
    let dist = d.0.hypot(d.1);
    // (Slow off the cell, quicker onto the next.)
    let u = k.clamp(0.0, 1.0).powf(1.3);
    let lift = (0.3 * dist).min(2.0) * 4.0 * u * (1.0 - u);
    let o = (open_a.0 + open_b.0, open_a.1 + open_b.1);
    let ol = o.0.hypot(o.1);
    let o = if ol > 1e-6 { (o.0 / ol, o.1 / ol) } else { open_a };
    let p = (from.0 + d.0 * u + o.0 * lift, from.1 + d.1 * u + o.1 * lift);
    let dir = if dist > 1e-6 { (d.0 / dist, d.1 / dist) } else { (-open_b.0, -open_b.1) };
    (p, dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight(len: f64) -> Way {
        let n = len as usize + 1;
        let mut w = Way::default();
        for i in 0..n {
            w.pts.push((0.0, 200.0 - i as f64));
            w.time.push(i as f32);
            w.arc.push(i as f32);
            w.room.push(40.0);
        }
        w
    }

    #[test]
    fn a_flight_starts_in_its_orbit_and_ends_at_its_cell() {
        let w = straight(120.0);
        let who = Who { id: 7, flock: 3, wave_n: 30, lag: 0.5, t0: 12.0 };
        let (dock, up) = ((0.0, 200.0), (0.0, 1.0));
        let (o, _) = orbit(who.id, who.flock, 40.0, up);
        let (a, _) = in_flight(&w, &who, 0.0, true, dock, up, 40.0, 1.0);
        assert!((a.0 - (dock.0 + o.0)).abs() < 1e-9 && (a.1 - (dock.1 + o.1)).abs() < 1e-9);
        let (b, _) = in_flight(&w, &who, 1.0, true, dock, up, 40.0, 1.0);
        assert!(b.0.abs() < 1e-9 && (b.1 - 80.0).abs() < 1e-9, "{b:?}");
        // Well on its way it is in its lane, inside the tube (and what is
        // left of its place in the cloud).
        let (m, _) = in_flight(&w, &who, 0.85, true, dock, up, 40.0, 1.0);
        assert!(m.0.abs() <= tube_half(40.0, 30) + 2.0 && m.0.abs() > 0.05, "{m:?}");
        // Out and home keep to opposite sides.
        let mut sides = (0.0, 0.0);
        for id in 0..200 {
            let who = Who { id, flock: 3, wave_n: 30, lag: 0.5, t0: id as f64 * 0.37 };
            sides.0 += in_flight(&w, &who, 0.8, true, dock, up, 0.0, 1.0).0.0;
            sides.1 += in_flight(&w, &who, 0.8, false, dock, up, 0.0, 1.0).0.0;
        }
        assert!(sides.0 * sides.1 < 0.0, "{sides:?}");
    }

    #[test]
    fn the_waiting_swarm_keeps_near_its_point_and_never_races() {
        for id in 0..500u32 {
            let mut last: Option<(f64, f64)> = None;
            for step in 0..200 {
                let t = step as f64 * 0.25;
                let (p, d) = orbit(id, 9, t, (0.0, 1.0));
                // (Flattened along up: inside the ring's ellipse.)
                let r = (p.0 * p.0 + (p.1 / CLOUD_FLAT).powi(2)).sqrt();
                assert!(r < RING_OUT_M + 1e-6 && RING_OUT_M < 32.0, "id {id} t {t}: r {r}");
                assert!((d.0.hypot(d.1) - 1.0).abs() < 1e-6);
                if let Some(q) = last {
                    let v: f64 = (p.0 - q.0).hypot(p.1 - q.1) / 0.25;
                    assert!(v < 24.0, "id {id}: {v} m/s in the swarm");
                }
                last = Some(p);
            }
        }
    }

    #[test]
    fn the_waiting_swarm_is_spread_all_round_and_turns_both_ways() {
        // At any one moment: cutters in every eighth of the circle, moving
        // both ways round, and no line through the point holds them.
        for t in [0.0, 13.0, 57.0] {
            let mut eighths = [0u32; 8];
            let (mut cw, mut ccw) = (0, 0);
            for id in 0..400u32 {
                let (p, d) = orbit(id, 5, t, (0.0, 1.0));
                let a = p.1.atan2(p.0).rem_euclid(std::f64::consts::TAU);
                eighths[((a / std::f64::consts::TAU * 8.0) as usize).min(7)] += 1;
                if p.0 * d.1 - p.1 * d.0 > 0.0 { ccw += 1 } else { cw += 1 }
            }
            assert!(eighths.iter().all(|&n| n > 20), "t {t}: {eighths:?}");
            assert!(cw > 120 && ccw > 120, "t {t}: {cw} one way, {ccw} the other");
        }
    }

    #[test]
    fn a_flight_out_only_ever_goes_forward_and_ends_on_time() {
        let mut last = 0.0;
        for i in 0..=1000 {
            let k = out_share(i as f64 / 1000.0, 6.0, 120.0);
            assert!(k >= last - 1e-12);
            last = k;
        }
        assert!((last - 1.0).abs() < 1e-12);
        assert!(out_share(0.0, 6.0, 120.0).abs() < 1e-12);
        let mut last = 0.0;
        for i in 0..=1000 {
            let k = home_share(i as f64 / 1000.0);
            assert!(k >= last - 1e-12);
            last = k;
        }
        assert!((last - 1.0).abs() < 1e-12);
    }
}
