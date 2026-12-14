//! Flock flow: cutters (as slots) moving as a fluid (Benjamin, 13 Dec 2026:
//! "a flock flow system that can bolt onto the statistical model that lets us
//! treat the cutters much like a fluid system, meaning we can establish flows
//! and effects near things like jagged terrain, other machines, and motion
//! driven much like flocks of birds ... applying the beauty of mathematics in
//! their motion"). Design and reviews: docs/critiques/2026-12-13-flock-flow/.
//!
//! The simulation books a slot's trip as stops with fixed times
//! (src/units/slots.rs). This module decides only the path between them and
//! the speed along it, as pure functions of the trip, the flock's flow field
//! (with its clearance: room to the nearest rock), the machines near the way
//! and hashes; the simulation (where a blast finds slots) and the game (where
//! it draws them) call the same functions, so a slot is where it is seen.
//!
//! - **Streamlines.** A leg's way through open space (the flow field's walk)
//!   relaxed into a smooth curve that keeps to the middle of passages, as a
//!   stream keeps off the walls of a channel (`Curve`).
//! - **A tube of lanes.** A wave flies in a tube round the streamline whose
//!   half-width follows the room there: it pinches through gaps and blooms in
//!   the open. The same flux through a narrower tube flows faster; near the
//!   walls of a tight gap the outer lanes lag the middle (Poiseuille's
//!   parabola), so a wave's front bends into an arrowhead. Every slot still
//!   arrives exactly when the simulation says.
//! - **Stirring.** A divergence-free displacement (the curl of a stream
//!   function, Bridson et al. 2007) in the tube's own coordinates, its pattern
//!   carried down the stream: ribbons fold and meander like a murmuration
//!   without bunching into clumps or leaving holes; it dies away near rock
//!   (laminar in tunnels, turbulent in the open sky).
//! - **Machines in the stream.** Each machine near the way bends the stream
//!   round it as a cylinder does in potential flow: a smooth one-to-one map
//!   of the plane onto the plane outside it.
//! - **The cloud.** Idle slots circle their drop-off point as a Lamb-Oseen
//!   vortex: the inside turns as one, the outside lags, so clumps shear into
//!   spiral arms.

use crate::flow::FlowField;

/// The tube's widest half-width (m).
pub const W_MAX: f64 = 6.0;
/// The tube's half-width is this share of the room round the streamline.
const W_OF_CLEAR: f64 = 0.7;
/// Narrowest half-width (m), so a stream in a tight gap is still a stream.
const W_MIN: f64 = 0.4;
/// Half-width at which the stream flows at its cruise (m): wider is slower,
/// narrower faster (the same flux), within SPEED_MIN..SPEED_MAX.
const W_CRUISE: f64 = 4.0;
const SPEED_MIN: f64 = 0.7;
const SPEED_MAX: f64 = 1.8;
/// How much the outer lanes lag in the tightest tube (Poiseuille).
const WALL_LAG: f64 = 0.5;
/// Points of a streamline this far apart (m).
const SPACING: f64 = 2.0;
/// Relaxation passes, and how much room a stream tries to keep from rock (m).
const PASSES: usize = 12;
const CENTRE_M: f64 = 10.0;
/// Never relaxed to a point with less room than this (m), unless it had less.
const KEEP_M: f64 = 1.5;
/// The tube opens over this far from either end of a leg (m), so a slot
/// leaves and reaches its exact point.
const EASE_M: f64 = 15.0;
/// Stirring at its strongest (m), where the room reaches STIR_ROOM_M; the
/// spectacle lever's flow part scales it.
const STIR_M: f64 = 4.0;
const STIR_ROOM_M: f64 = 14.0;
/// A wave's own sideways bulge at its strongest (m).
const BULGE_M: f64 = 9.0;
/// Never drawn closer to rock than this share of the room at the streamline.
const KEEP_SHARE: f64 = 0.85;

/// A leg's streamline: points along it with their arc length, the tube's
/// half-width there, and the time weights (`ta` for the middle lane, `tb` the
/// extra for the outermost lanes, both summed from the start).
#[derive(Debug, Clone)]
pub struct Curve {
    pts: Vec<(f64, f64)>,
    s: Vec<f64>,
    w: Vec<f32>,
    ta: Vec<f64>,
    tb: Vec<f64>,
    /// Room at each point (m).
    room: Vec<f32>,
}

fn lerp(a: (f64, f64), b: (f64, f64), k: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The raw way from `a` to `b` through field `f` (as the flow field walks
/// it: into the field, down toward the hub to where the two ways meet, and
/// up to the other end), or straight when the field can't take it. `docks`:
/// which ends are drop-off points hanging in the air over the field (only
/// those may come down into it from above, `drop_m` at most).
pub fn route(f: Option<&FlowField>, a: (f64, f64), b: (f64, f64), docks: (bool, bool), drop_m: f64) -> Vec<(f64, f64)> {
    let Some(f) = f else { return vec![a, b] };
    let d = |dock: bool| if dock { drop_m } else { 0.0 };
    let (Some(ea), Some(eb)) = (f.way_in(a, d(docks.0)), f.way_in(b, d(docks.1))) else { return vec![a, b] };
    let (Some(wa), Some(wb)) = (f.way_points(ea), f.way_points(eb)) else { return vec![a, b] };
    // (Both run from the hub: the shared start is where they meet.)
    let mut k = 0;
    while k + 1 < wa.len() && k + 1 < wb.len() && dist(wa[k + 1], wb[k + 1]) < 1e-6 {
        k += 1;
    }
    let mut pts = vec![a];
    pts.extend(wa[k..].iter().rev().copied());
    pts.extend(wb[k + 1..].iter().copied());
    pts.push(b);
    pts.dedup_by(|p, q| dist(*p, *q) < 1e-6);
    pts
}

/// `pts` resampled every SPACING metres (both ends kept).
fn resample(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if pts.len() < 2 || total < 1e-6 {
        return pts.to_vec();
    }
    let n = ((total / SPACING).round() as usize).max(1);
    let step = total / n as f64;
    let mut out = Vec::with_capacity(n + 1);
    out.push(pts[0]);
    let (mut seg, mut into) = (0usize, 0.0f64);
    for k in 1..n {
        let mut want = step;
        loop {
            let l = dist(pts[seg], pts[seg + 1]);
            if into + want <= l || seg + 2 >= pts.len() {
                into = (into + want).min(l);
                out.push(lerp(pts[seg], pts[seg + 1], if l > 0.0 { into / l } else { 0.0 }));
                break;
            }
            want -= l - into;
            into = 0.0;
            seg += 1;
        }
        let _ = k;
    }
    out.push(*pts.last().unwrap());
    out
}

impl Curve {
    /// The streamline from `a` to `b` (see `route`), relaxed: smoothed, and
    /// each point pushed toward the middle of the passage up to CENTRE_M from
    /// rock; never to a point with less room than KEEP_M (or than it had).
    pub fn build(f: Option<&FlowField>, a: (f64, f64), b: (f64, f64), docks: (bool, bool), drop_m: f64) -> Curve {
        let mut p = resample(&route(f, a, b, docks, drop_m));
        let room = |q: (f64, f64)| f.map_or(CENTRE_M * 4.0, |f| f.clear_m(q.0, q.1));
        if let Some(f) = f {
            let n = p.len();
            for _ in 0..PASSES {
                for i in 1..n.saturating_sub(1) {
                    let (prev, here, next) = (p[i - 1], p[i], p[i + 1]);
                    // Smoothing: halfway to the middle of its neighbours.
                    let mid = ((prev.0 + next.0) * 0.5, (prev.1 + next.1) * 0.5);
                    let mut q = lerp(here, mid, 0.5);
                    // Centring: up the room's slope, the less room the harder.
                    let c = f.clear_m(q.0, q.1);
                    if c < CENTRE_M {
                        let g = f.clear_grad(q.0, q.1);
                        let gl = g.0.hypot(g.1);
                        if gl > 1e-6 {
                            let push = 0.6 * (1.0 - c / CENTRE_M);
                            q = (q.0 + g.0 / gl * push, q.1 + g.1 / gl * push);
                        }
                    }
                    let before = f.clear_m(here.0, here.1);
                    if f.clear_m(q.0, q.1) >= before.min(KEEP_M) {
                        p[i] = q;
                    }
                }
            }
        }
        let n = p.len();
        let mut s = Vec::with_capacity(n);
        let mut w = Vec::with_capacity(n);
        let mut rm = Vec::with_capacity(n);
        let (mut ta, mut tb) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let (mut acc, mut aa, mut ab) = (0.0, 0.0, 0.0);
        for i in 0..n {
            if i > 0 {
                acc += dist(p[i - 1], p[i]);
            }
            let r = room(p[i]);
            let wi = (W_OF_CLEAR * r).clamp(W_MIN, W_MAX);
            if i > 0 {
                let ds = s.last().map_or(0.0, |&l: &f64| acc - l);
                // (The segment's speed from its two ends' widths.)
                let wm = 0.5 * (wi + w[i - 1] as f64);
                let v = (W_CRUISE / wm).clamp(SPEED_MIN, SPEED_MAX);
                let tight = 1.0 - wm / W_MAX;
                aa += ds / v;
                ab += ds / v * WALL_LAG * tight;
            }
            s.push(acc);
            w.push(wi as f32);
            rm.push(r as f32);
            ta.push(aa);
            tb.push(ab);
        }
        Curve { pts: p, s, w, ta, tb, room: rm }
    }

    /// Its length (m).
    pub fn len(&self) -> f64 {
        *self.s.last().unwrap_or(&0.0)
    }

    /// Whether it has no length.
    pub fn is_empty(&self) -> bool {
        self.len() < 1e-9
    }

    /// Where lane `u` (-1 to 1, 0 the middle) is a share `k` (0 to 1) of the
    /// way through the leg's time: (index of the segment, share along it).
    fn seek(&self, k: f64, u: f64) -> (usize, f64) {
        let n = self.pts.len();
        if n < 2 {
            return (0, 0.0);
        }
        let u2 = u * u;
        let tau = |i: usize| self.ta[i] + u2 * self.tb[i];
        let total = tau(n - 1);
        if total <= 0.0 {
            return (0, k.clamp(0.0, 1.0));
        }
        let want = k.clamp(0.0, 1.0) * total;
        // (Both weights only grow along the curve: a binary search.)
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            if tau(m) <= want {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (t0, t1) = (tau(lo), tau(hi));
        (lo, if t1 > t0 { ((want - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 0.0 })
    }

    /// The streamline's point, direction (unit), arc length, tube half-width
    /// and room there, for lane `u` a share `k` of the way through the leg's
    /// time.
    pub fn sample(&self, k: f64, u: f64) -> Sample {
        let n = self.pts.len();
        if n == 0 {
            return Sample { at: (0.0, 0.0), dir: (1.0, 0.0), s: 0.0, w: 0.0, room: 0.0 };
        }
        if n == 1 {
            return Sample { at: self.pts[0], dir: (1.0, 0.0), s: 0.0, w: 0.0, room: self.room[0] as f64 };
        }
        let (i, a) = self.seek(k, u);
        let j = (i + 1).min(n - 1);
        let at = lerp(self.pts[i], self.pts[j], a);
        let (dx, dy) = (self.pts[j].0 - self.pts[i].0, self.pts[j].1 - self.pts[i].1);
        let l = dx.hypot(dy).max(1e-9);
        let s = self.s[i] + (self.s[j] - self.s[i]) * a;
        let w = self.w[i] as f64 + (self.w[j] as f64 - self.w[i] as f64) * a;
        let room = self.room[i] as f64 + (self.room[j] as f64 - self.room[i] as f64) * a;
        Sample { at, dir: (dx / l, dy / l), s, w, room }
    }
}

/// A point on a streamline (see `Curve::sample`).
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub at: (f64, f64),
    pub dir: (f64, f64),
    pub s: f64,
    pub w: f64,
    pub room: f64,
}

fn unit(h: u64) -> f64 {
    crate::noise::unit(h)
}

fn hash(a: u64, b: i64, c: i64, d: u64) -> u64 {
    crate::noise::hash(a, b, c, d)
}

/// Who a slot is to the flow: its flock and number, and the wave it flew
/// out in (its key, and how late in the wave it left: 0 first to 1 last).
#[derive(Debug, Clone, Copy)]
pub struct Who {
    pub flock: u32,
    pub slot: u32,
    pub wave: u64,
    pub lag: f64,
}

/// A slot's lane in its wave's tube (-1 to 1): a chevron (the later it left,
/// the further out, on a side by hash) loosened by a little of its own.
pub fn lane(who: &Who) -> f64 {
    let h = hash(who.slot as u64, who.flock as i64, 0, 0x1A7E);
    let side = if h & 1 == 0 { 1.0 } else { -1.0 };
    let own = unit(h >> 1) - 0.5;
    (side * (0.15 + 0.7 * who.lag.clamp(0.0, 1.0)) + 0.3 * own).clamp(-1.0, 1.0)
}

/// The stirring in the tube at arc length `s`, lane offset `n` (m), game time
/// `t`: (along, across) in metres, the curl of a stream function in the
/// tube's coordinates whose pattern runs down the stream (so slots weave
/// through meanders that drift with them, and neighbours fold together).
/// `amp` scales it (0 for none).
fn stir(key: u64, s: f64, n: f64, t: f64, amp: f64) -> (f64, f64) {
    if amp <= 0.0 {
        return (0.0, 0.0);
    }
    // Three scales of waves; each runs down the stream at its own pace, a
    // little slower than the slots (so they flow through it).
    const WAVES: [(f64, f64, f64, f64); 3] = [
        // (wavelength along m, across m, pace m/s, share)
        (55.0, 40.0, 3.0, 0.6),
        (24.0, 18.0, 5.0, 0.3),
        (11.0, 9.0, 7.0, 0.1),
    ];
    let (mut ds, mut dn) = (0.0, 0.0);
    for (k, &(la, lc, pace, share)) in WAVES.iter().enumerate() {
        let h = hash(key, k as i64, 0, 0x5717);
        let ph = unit(h) * std::f64::consts::TAU;
        let (ks, kn) = (std::f64::consts::TAU / la, std::f64::consts::TAU / lc);
        let arg = ks * (s - pace * t) + kn * n + ph;
        // psi = A sin(arg) / |k|: displacement (d psi/dn, -d psi/ds), so each
        // scale moves by about its share of `amp`.
        let kk = ks.hypot(kn);
        let c = arg.cos() * share * amp / kk;
        ds += c * kn;
        dn -= c * ks;
    }
    (ds, dn)
}

/// A slot's place in flight on a leg through `curve`, a share `k` of the
/// way through the leg's time, at game time `t`; `stir_amp` (m) is the
/// stirring at its strongest (STIR_M times the lever's factor; 0 for none).
/// Returns where it is drawn and found.
pub fn in_flight(curve: &Curve, who: &Who, k: f64, t: f64, stir_amp: f64) -> (f64, f64) {
    let u = lane(who);
    let sm = curve.sample(k, u);
    let len = curve.len();
    if len < 1e-6 {
        return sm.at;
    }
    // The tube opens after the start and closes before the end.
    let ease = EASE_M.min(0.5 * len);
    let env = smooth(sm.s.min(len - sm.s) / ease.max(1e-6));
    let normal = (-sm.dir.1, sm.dir.0);
    // Its lane, and the wave's own bulge (one for the whole wave, by room).
    let hw = hash(who.wave, who.flock as i64, 0, 0xB016);
    let bulge = (unit(hw) * 2.0 - 1.0) * BULGE_M.min(0.5 * sm.room) * (std::f64::consts::PI * sm.s / len).sin() * (stir_amp / STIR_M).min(1.5);
    let mut across = (u * sm.w + bulge) * env;
    // Stirring, faded near rock (Bridson's ramp) and at the ends.
    let ramp = smooth(sm.room / STIR_ROOM_M);
    let (ds, dn) = stir(who.flock as u64 ^ (who.wave << 20), sm.s, across, t, stir_amp * ramp * env);
    across += dn;
    // Never closer to rock than the room allows.
    let most = KEEP_SHARE * sm.room;
    across = across.clamp(-most, most);
    let along = ds.clamp(-0.5 * most.max(1.0), 0.5 * most.max(1.0));
    (sm.at.0 + normal.0 * across + sm.dir.0 * along, sm.at.1 + normal.1 * across + sm.dir.1 * along)
}

/// A machine in a stream: where it is and how big (m).
#[derive(Debug, Clone, Copy)]
pub struct Machine {
    pub at: (f64, f64),
    pub r: f64,
}

/// Point `p` bent round the machines (potential flow round a cylinder: a
/// point at distance d < 3R from a machine moves out along the radius to
/// about sqrt(d^2 + R^2), easing back to where it was at 3R; nothing passes
/// through a machine and the stream crowds at its flanks).
pub fn round_machines(p: (f64, f64), machines: &[Machine]) -> (f64, f64) {
    let mut q = p;
    for m in machines {
        let (dx, dy) = (q.0 - m.at.0, q.1 - m.at.1);
        let d = dx.hypot(dy);
        let reach = 3.0 * m.r;
        if d >= reach || m.r <= 0.0 {
            continue;
        }
        let out = ((d * d + m.r * m.r).sqrt() - d) * (1.0 - smooth(d / reach));
        let (ux, uy) = if d > 1e-6 { (dx / d, dy / d) } else { (1.0, 0.0) };
        q = (q.0 + ux * out, q.1 + uy * out);
    }
    q
}

/// An idle slot's place in its flock's cloud round drop-off point `at`, at
/// game time `t`: a Lamb-Oseen vortex (the core turns as one, the outside
/// lags), so the clumps slots come home in shear into spiral arms. `up` is
/// the local up (unit), `room_below` the room under the point (m): the cloud
/// is squashed against the ground. `spin` is +1 or -1 (the flock's way).
pub fn in_cloud(at: (f64, f64), flock: u32, slot: u32, t: f64, cloud_m: f64, up: (f64, f64), room_below: f64) -> (f64, f64) {
    let h = hash(slot as u64, flock as i64, 1, 0xC10D);
    let rc = (0.3 * cloud_m).max(2.0);
    // Radii spread over the disc (more out where there is more room).
    let r = (0.12 + 0.88 * unit(h).sqrt()) * cloud_m;
    // omega(r) = G / (2 pi r^2) (1 - exp(-r^2 / rc^2)), G set so the core
    // turns at CORE_W rad/s.
    const CORE_W: f64 = 0.55;
    let g = CORE_W * std::f64::consts::TAU * rc * rc / (1.0 - (-1.0f64).exp());
    let omega = g / (std::f64::consts::TAU * r * r) * (1.0 - (-(r * r) / (rc * rc)).exp());
    let spin = if hash(flock as u64, 0, 0, 0x5B1) & 1 == 0 { 1.0 } else { -1.0 };
    // Clumps of about two dozen (slots come home in waves of neighbours).
    let clump = hash((slot / 24) as u64, flock as i64, 2, 0xC1A3);
    let a0 = unit(clump) * std::f64::consts::TAU + 0.35 * (unit(h >> 7) - 0.5);
    let a = a0 + spin * omega * t;
    // The flattened disc: wider across the local up than along it.
    let ex = (-up.1, up.0);
    let (ca, sa) = (a.cos() * r, a.sin() * r * 0.75);
    // Squashed against the ground below.
    let down = -sa;
    let sa = if down > 0.0 && room_below > 0.0 { -(down.min(0.8 * room_below)) } else { sa };
    let wob = 1.0 + 0.08 * (t * (0.6 + unit(h >> 13)) + a0).sin();
    (at.0 + (ex.0 * ca + up.0 * sa) * wob, at.1 + (ex.1 * ca + up.1 * sa) * wob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_straight_curve_reaches_both_ends_on_time() {
        let c = Curve::build(None, (0.0, 0.0), (100.0, 0.0), (false, false), 0.0);
        let who = Who { flock: 1, slot: 7, wave: 3, lag: 0.5 };
        let a = in_flight(&c, &who, 0.0, 10.0, STIR_M);
        let b = in_flight(&c, &who, 1.0, 10.0, STIR_M);
        assert!(dist(a, (0.0, 0.0)) < 1e-6 && dist(b, (100.0, 0.0)) < 1e-6, "{a:?} {b:?}");
        // In the middle it is off the line (its lane), but within the tube.
        let m = in_flight(&c, &who, 0.5, 10.0, STIR_M);
        assert!(m.1.abs() > 0.1 && m.1.abs() < W_MAX + BULGE_M + STIR_M, "{m:?}");
    }

    #[test]
    fn nothing_passes_through_a_machine() {
        let m = [Machine { at: (0.0, 0.0), r: 5.0 }];
        for k in 0..100 {
            let p = (-20.0 + k as f64 * 0.4, 0.3);
            let q = round_machines(p, &m);
            assert!(q.0.hypot(q.1) >= 5.0 - 1e-9, "{p:?} -> {q:?}");
        }
        // Far off, nothing moves.
        assert_eq!(round_machines((50.0, 0.0), &m), (50.0, 0.0));
    }
}
