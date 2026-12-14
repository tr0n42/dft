//! Streamlines by Fermat's principle (flock flow v2, docs/critiques/
//! 2026-12-14-flock-flow-v2; Benjamin, 14 Dec 2026: "a beautiful and
//! terrifying fluid motion with mathematical elegance").
//!
//! A flock's flow field (src/flow.rs) knows which 2 m squares round it are
//! open. Over those, this solves the eikonal equation |grad T| = 1 / F by
//! fast marching: T is the flying time (in metres at cruise) from the flock's
//! drop-off points, F the local speed as a share of cruise: 1 in the open,
//! falling to F_WALL at rock (by the clearance: the distance to the nearest
//! square holding any rock). A cutter's way to a cell is the path of steepest
//! descent of T: the path light takes through a medium that thickens near
//! rock ("fast marching square", Garrido, Moreno et al. 2006). It is straight
//! at any angle in the open, bends smoothly round spurs, keeps to the middle
//! of gaps and never touches rock; one field serves every leg out and home.
//!
//! The sky above the field's lid is open air: the squares under the lid are
//! seeded with their straight distance to the nearest drop-off point
//! (Huygens' principle), so T under the lid is the time from the point
//! itself, which hangs in the sky above.
//!
//! Everything here is a pure function of the squares' kinds and the points:
//! the same on any machine and any number of threads.

/// A square's kind, as the field's sweep found it.
pub const UNSEEN: u8 = 0;
/// Open, no rock in it.
pub const OPEN: u8 = 1;
/// Not open: rock.
pub const ROCK: u8 = 2;
/// Not open: sky above the field's lid (open air the sweep doesn't cover).
pub const SKY: u8 = 3;
/// Open, with some rock in it (a jagged face).
pub const OPEN_ROCKY: u8 = 5;

/// Side of a square (m), as the flow field's.
const H: f64 = crate::flow::CELL as f64;
/// The slowest a stream flows, hard against rock (a share of cruise), and
/// how far from rock it is back at cruise (m). (At 0.5 a way round a spur
/// still hugged its corner, 0.12 m off; at 0.25 or less it stands 4 to 6 m
/// off: accuracy critic, 14 Dec.)
pub const F_WALL: f64 = 0.2;
pub const F_ROOM_M: f64 = 6.0;
/// How fast a cutter is drawn along a way with that much room (a share of
/// its flight's own pace): it brakes as rock nears, far less than the
/// streamlines' own slowing (which shapes the way, not the flight).
const PACE_WALL: f64 = 0.6;
const PACE_ROOM_M: f64 = 5.0;
/// Clearance is kept up to this (m).
pub const CLEAR_CAP_M: f64 = 40.0;
/// T is kept in units of this (m), in a u16.
const UNIT: f64 = 1.0 / 64.0;
const FAR: u16 = u16::MAX;
/// Steps of a traced path (m).
const STEP_M: f64 = 1.0;

/// The solved field: for each square, T and the room to rock.
#[derive(Debug, Clone)]
pub struct Eikonal {
    pub ox: i64,
    pub oy: i64,
    pub n: i64,
    t: Vec<u16>,
    /// Clearance in quarter metres (capped).
    clear: Vec<u8>,
    /// Which drop-off point each square's way leads to, and whether it is a
    /// seed (under the lid: from it the way is straight up to the point).
    label: Vec<u8>,
    seed: Vec<bool>,
    pub docks: Vec<(f64, f64)>,
}

/// A traced way: points from a drop-off point to a place, with the flying
/// time (in metres at the flight's pace: see `pace_at`) and the arc length
/// from the point at each, and the room to rock there.
#[derive(Debug, Clone, Default)]
pub struct Way {
    pub pts: Vec<(f64, f64)>,
    pub time: Vec<f32>,
    pub arc: Vec<f32>,
    pub room: Vec<f32>,
    /// Which drop-off point it starts from.
    pub dock: usize,
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The share of cruise a stream flows at with `clear_m` of room.
pub fn speed_at(clear_m: f64) -> f64 {
    F_WALL + (1.0 - F_WALL) * smooth(clear_m / F_ROOM_M)
}

/// The pace a cutter is drawn at with `clear_m` of room (see PACE_WALL).
pub fn pace_at(clear_m: f64) -> f64 {
    PACE_WALL + (1.0 - PACE_WALL) * smooth(clear_m / PACE_ROOM_M)
}

impl Eikonal {
    /// Solve over an `n` x `n` grid of squares whose lower-left corner is at
    /// (ox, oy) m, of the given kinds, from the drop-off points `docks`
    /// (none: nothing is reached).
    pub fn build(ox: i64, oy: i64, n: i64, kind: &[u8], docks: &[(f64, f64)]) -> Eikonal {
        let size = (n * n) as usize;
        let nu = n as usize;
        debug_assert_eq!(kind.len(), size);
        let open = |i: usize| kind[i] == OPEN || kind[i] == OPEN_ROCKY;
        // Room to rock: a two-pass chamfer from every square holding rock
        // (in quarter metres; a step to a side neighbour is 8, to a corner 11).
        let cap = (CLEAR_CAP_M * 4.0) as u32;
        let (st, dg) = ((H * 4.0) as u32, (H * 4.0 * std::f64::consts::SQRT_2) as u32);
        let mut c = vec![cap; size];
        for i in 0..size {
            if kind[i] == ROCK || kind[i] == OPEN_ROCKY {
                c[i] = 0;
            }
        }
        for y in 0..nu {
            for x in 0..nu {
                let i = y * nu + x;
                let mut v = c[i];
                if x > 0 {
                    v = v.min(c[i - 1] + st);
                }
                if y > 0 {
                    v = v.min(c[i - nu] + st);
                    if x > 0 {
                        v = v.min(c[i - nu - 1] + dg);
                    }
                    if x + 1 < nu {
                        v = v.min(c[i - nu + 1] + dg);
                    }
                }
                c[i] = v.min(cap);
            }
        }
        for y in (0..nu).rev() {
            for x in (0..nu).rev() {
                let i = y * nu + x;
                let mut v = c[i];
                if x + 1 < nu {
                    v = v.min(c[i + 1] + st);
                }
                if y + 1 < nu {
                    v = v.min(c[i + nu] + st);
                    if x + 1 < nu {
                        v = v.min(c[i + nu + 1] + dg);
                    }
                    if x > 0 {
                        v = v.min(c[i + nu - 1] + dg);
                    }
                }
                c[i] = v.min(cap);
            }
        }
        let clear: Vec<u8> = c.iter().map(|&v| v.min(255) as u8).collect();
        let mut e = Eikonal { ox, oy, n, t: vec![FAR; size], clear, label: vec![0; size], seed: vec![false; size], docks: docks.to_vec() };
        if docks.is_empty() || size == 0 {
            return e;
        }
        // Seeds: open squares touching the sky (from there the way is
        // straight to the nearest point), and a point's own square if it
        // hangs under the lid.
        let mut t = vec![f32::INFINITY; size];
        let middle = |i: usize| ((ox + (i % nu) as i64 * crate::flow::CELL) as f64 + H / 2.0, (oy + (i / nu) as i64 * crate::flow::CELL) as f64 + H / 2.0);
        let nearest = |p: (f64, f64)| -> (usize, f64) {
            let mut best = (0, f64::INFINITY);
            for (k, d) in docks.iter().enumerate() {
                let dd = (d.0 - p.0).hypot(d.1 - p.1);
                if dd < best.1 {
                    best = (k, dd);
                }
            }
            best
        };
        // Buckets a quarter metre wide (a label-correcting sweep in order of
        // T: a square whose T falls is put back).
        const BUCKET_M: f32 = 0.25;
        let mut buckets: Vec<Vec<u32>> = Vec::new();
        let push = |buckets: &mut Vec<Vec<u32>>, i: usize, v: f32| {
            let b = (v / BUCKET_M) as usize;
            if b >= buckets.len() {
                buckets.resize(b + 1, Vec::new());
            }
            buckets[b].push(i as u32);
        };
        for i in 0..size {
            if !open(i) {
                continue;
            }
            let (x, y) = (i % nu, i / nu);
            let sky_beside = (x > 0 && kind[i - 1] == SKY) || (x + 1 < nu && kind[i + 1] == SKY) || (y > 0 && kind[i - nu] == SKY) || (y + 1 < nu && kind[i + nu] == SKY);
            if sky_beside {
                let (k, d) = nearest(middle(i));
                t[i] = d as f32;
                e.label[i] = k as u8;
                e.seed[i] = true;
                push(&mut buckets, i, t[i]);
            }
        }
        for (k, d) in docks.iter().enumerate() {
            let (sx, sy) = ((d.0.floor() as i64 - ox).div_euclid(crate::flow::CELL), (d.1.floor() as i64 - oy).div_euclid(crate::flow::CELL));
            if sx >= 0 && sy >= 0 && sx < n && sy < n {
                let i = (sy * n + sx) as usize;
                if open(i) && t[i] > 0.0 {
                    t[i] = 0.0;
                    e.label[i] = k as u8;
                    e.seed[i] = true;
                    push(&mut buckets, i, 0.0);
                }
            }
        }
        // March.
        let slow: Vec<f32> = (0..size).map(|i| (H / speed_at(e.clear[i] as f64 / 4.0)) as f32).collect();
        let mut b = 0;
        while b < buckets.len() {
            let Some(i) = buckets[b].pop() else {
                b += 1;
                continue;
            };
            let i = i as usize;
            // (Out of date: it has since fallen into an earlier bucket.)
            if (t[i] / BUCKET_M) as usize != b {
                continue;
            }
            let (x, y) = (i % nu, i / nu);
            for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let (jx, jy) = (x as i64 + dx, y as i64 + dy);
                if jx < 0 || jy < 0 || jx >= n || jy >= n {
                    continue;
                }
                let j = (jy * n + jx) as usize;
                if !open(j) || e.seed[j] && t[j] <= t[i] {
                    continue;
                }
                // The upwind update at j from its lowest neighbour each way.
                let (jxu, jyu) = (jx as usize, jy as usize);
                let side = |k: usize| if open(k) { t[k] } else { f32::INFINITY };
                let a = f32::min(if jxu > 0 { side(j - 1) } else { f32::INFINITY }, if jxu + 1 < nu { side(j + 1) } else { f32::INFINITY });
                let bb = f32::min(if jyu > 0 { side(j - nu) } else { f32::INFINITY }, if jyu + 1 < nu { side(j + nu) } else { f32::INFINITY });
                let s = slow[j];
                let (lo, hi) = (a.min(bb), a.max(bb));
                let v = if hi - lo >= s { lo + s } else { 0.5 * (lo + hi + (2.0 * s * s - (hi - lo) * (hi - lo)).sqrt()) };
                if v < t[j] - 1e-4 {
                    t[j] = v;
                    e.label[j] = e.label[i];
                    e.seed[j] = false;
                    let nb = (v / BUCKET_M) as usize;
                    push(&mut buckets, j, v);
                    if nb < b {
                        b = nb;
                    }
                }
            }
        }
        for i in 0..size {
            if t[i].is_finite() {
                e.t[i] = ((t[i] as f64 / UNIT).round() as u32).min(FAR as u32 - 1) as u16;
            }
        }
        e
    }

    fn square(&self, x: f64, y: f64) -> Option<usize> {
        let sx = (x.floor() as i64 - self.ox).div_euclid(crate::flow::CELL);
        let sy = (y.floor() as i64 - self.oy).div_euclid(crate::flow::CELL);
        (sx >= 0 && sy >= 0 && sx < self.n && sy < self.n).then_some((sy * self.n + sx) as usize)
    }

    fn middle(&self, i: usize) -> (f64, f64) {
        let (sx, sy) = ((i as i64) % self.n, (i as i64) / self.n);
        ((self.ox + sx * crate::flow::CELL) as f64 + H / 2.0, (self.oy + sy * crate::flow::CELL) as f64 + H / 2.0)
    }

    fn reached(&self, i: usize) -> bool {
        self.t[i] != FAR
    }

    /// T at a square (m at cruise).
    fn t_m(&self, i: usize) -> f64 {
        self.t[i] as f64 * UNIT
    }

    /// The reached square for `p`: its own, or the lowest of the eight
    /// round it (a cell on a jagged face sits in a square that may be rock).
    fn entry(&self, p: (f64, f64)) -> Option<usize> {
        let i = self.square(p.0, p.1)?;
        if self.reached(i) {
            return Some(i);
        }
        let (sx, sy) = ((i as i64) % self.n, (i as i64) / self.n);
        let mut best: Option<usize> = None;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (x, y) = (sx + dx, sy + dy);
                if x < 0 || y < 0 || x >= self.n || y >= self.n {
                    continue;
                }
                let j = (y * self.n + x) as usize;
                if self.reached(j) && best.is_none_or(|b| self.t[j] < self.t[b]) {
                    best = Some(j);
                }
            }
        }
        best
    }

    /// Flying time (m at cruise) from the nearest drop-off point to beside
    /// cell `c` (cut from its open side). None: it can't be reached.
    pub fn time_to_cell(&self, c: (i64, i64)) -> Option<f64> {
        let p = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
        let i = self.entry(p)?;
        let m = self.middle(i);
        // (From the square's middle to the cell's open side.)
        Some(self.t_m(i) + ((m.0 - p.0).hypot(m.1 - p.1) - 1.0).max(0.0))
    }

    /// Room to the nearest rock at (x, y) (m), between squares; a place the
    /// sweep never looked at (the sky, far off) has all the room there is.
    pub fn clear_m(&self, x: f64, y: f64) -> f64 {
        let fx = (x - self.ox as f64) / H - 0.5;
        let fy = (y - self.oy as f64) / H - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let at = |ix: f64, iy: f64| -> f64 {
            if ix < 0.0 || iy < 0.0 || ix >= self.n as f64 || iy >= self.n as f64 {
                return CLEAR_CAP_M;
            }
            self.clear[(iy as i64 * self.n + ix as i64) as usize] as f64 / 4.0
        };
        let a = at(x0, y0) * (1.0 - tx) + at(x0 + 1.0, y0) * tx;
        let b = at(x0, y0 + 1.0) * (1.0 - tx) + at(x0 + 1.0, y0 + 1.0) * tx;
        a * (1.0 - ty) + b * ty
    }

    /// Which way the room grows fastest at (x, y) (not a unit vector).
    pub fn clear_grad(&self, x: f64, y: f64) -> (f64, f64) {
        let d = H * 0.5;
        ((self.clear_m(x + d, y) - self.clear_m(x - d, y)) / (2.0 * d), (self.clear_m(x, y + d) - self.clear_m(x, y - d)) / (2.0 * d))
    }

    /// T between squares at (x, y), and its slope: unreached squares count
    /// as a little later than the latest reached one round the place, so the
    /// slope leans away from rock. None with no reached square round it.
    fn t_at(&self, x: f64, y: f64) -> Option<(f64, (f64, f64))> {
        let fx = (x - self.ox as f64) / H - 0.5;
        let fy = (y - self.oy as f64) / H - 0.5;
        let (x0, y0) = (fx.floor() as i64, fy.floor() as i64);
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let mut v = [f64::NAN; 4];
        let mut most = f64::NEG_INFINITY;
        for (k, (dx, dy)) in [(0i64, 0i64), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            let (ix, iy) = (x0 + dx, y0 + dy);
            if ix < 0 || iy < 0 || ix >= self.n || iy >= self.n {
                continue;
            }
            let i = (iy * self.n + ix) as usize;
            if self.reached(i) {
                v[k] = self.t_m(i);
                most = most.max(v[k]);
            }
        }
        if !most.is_finite() {
            return None;
        }
        for q in &mut v {
            if q.is_nan() {
                *q = most + H;
            }
        }
        let a = v[0] * (1.0 - tx) + v[1] * tx;
        let b = v[2] * (1.0 - tx) + v[3] * tx;
        let gx = ((v[1] - v[0]) * (1.0 - ty) + (v[3] - v[2]) * ty) / H;
        let gy = (b - a) / H;
        Some((a * (1.0 - ty) + b * ty, (gx, gy)))
    }

    /// The way from its drop-off point to `to` (a cell's middle or any
    /// place): steepest descent of T from `to` up to the lid, then straight
    /// to the point; smoothed, with times and room. None: not reached.
    pub fn trace(&self, to: (f64, f64)) -> Option<Way> {
        let mut i = self.entry(to)?;
        let dock = self.label[i] as usize;
        let goal = *self.docks.get(dock)?;
        // Backwards: from the place toward the point.
        let mut back: Vec<(f64, f64)> = vec![to];
        let mut p = self.middle(i);
        if (p.0 - to.0).hypot(p.1 - to.1) > 0.3 {
            back.push(p);
        }
        let mut guard = 0;
        while guard < 2000 {
            guard += 1;
            if self.seed[i] || (p.0 - goal.0).hypot(p.1 - goal.1) < H {
                break;
            }
            // Steepest descent, a step at a time (the midpoint rule).
            let step = |q: (f64, f64)| -> Option<(f64, f64)> {
                let (_, g) = self.t_at(q.0, q.1)?;
                let l = g.0.hypot(g.1);
                (l > 1e-6).then(|| (-g.0 / l, -g.1 / l))
            };
            let moved = step(p).and_then(|d| {
                let mid = (p.0 + d.0 * STEP_M * 0.5, p.1 + d.1 * STEP_M * 0.5);
                let d2 = step(mid).unwrap_or(d);
                let q = (p.0 + d2.0 * STEP_M, p.1 + d2.1 * STEP_M);
                let j = self.square(q.0, q.1)?;
                (self.reached(j) && self.t[j] <= self.t[i]).then_some((q, j))
            });
            match moved {
                Some((q, j)) => {
                    p = q;
                    i = j;
                }
                None => {
                    // The slope gave nothing usable (a saddle, a corner of
                    // rock): to the lowest reached neighbour's middle.
                    let (sx, sy) = ((i as i64) % self.n, (i as i64) / self.n);
                    let mut best: Option<usize> = None;
                    for dy in -1i64..=1 {
                        for dx in -1i64..=1 {
                            let (x, y) = (sx + dx, sy + dy);
                            if (dx == 0 && dy == 0) || x < 0 || y < 0 || x >= self.n || y >= self.n {
                                continue;
                            }
                            let j = (y * self.n + x) as usize;
                            if self.reached(j) && self.t[j] < self.t[i] && best.is_none_or(|b| self.t[j] < self.t[b]) {
                                // (No cutting a corner of rock.)
                                if dx != 0 && dy != 0 {
                                    let (a, b) = ((sy * self.n + x) as usize, (y * self.n + sx) as usize);
                                    if !self.reached(a) || !self.reached(b) {
                                        continue;
                                    }
                                }
                                best = Some(j);
                            }
                        }
                    }
                    let Some(j) = best else { break };
                    i = j;
                    p = self.middle(j);
                }
            }
            back.push(p);
        }
        if (p.0 - goal.0).hypot(p.1 - goal.1) > 1e-6 {
            // Straight up through the open sky to the point, in steps.
            let d = (goal.0 - p.0).hypot(goal.1 - p.1);
            let k = (d / (4.0 * STEP_M)).ceil().max(1.0) as usize;
            for s in 1..=k {
                let u = s as f64 / k as f64;
                back.push((p.0 + (goal.0 - p.0) * u, p.1 + (goal.1 - p.1) * u));
            }
        }
        back.reverse();
        let mut pts = back;
        // Smoothed (the march's grain taken out), never into less room than
        // a cutter needs or than the point had.
        let n = pts.len();
        for _ in 0..3 {
            for k in 1..n.saturating_sub(1) {
                let q = (0.25 * pts[k - 1].0 + 0.5 * pts[k].0 + 0.25 * pts[k + 1].0, 0.25 * pts[k - 1].1 + 0.5 * pts[k].1 + 0.25 * pts[k + 1].1);
                if self.clear_m(q.0, q.1) >= self.clear_m(pts[k].0, pts[k].1).min(2.0) {
                    pts[k] = q;
                }
            }
        }
        let mut way = Way { pts: Vec::with_capacity(n), time: Vec::with_capacity(n), arc: Vec::with_capacity(n), room: Vec::with_capacity(n), dock };
        let (mut time, mut arc) = (0.0f64, 0.0f64);
        for k in 0..n {
            let room = self.clear_m(pts[k].0, pts[k].1);
            if k > 0 {
                let ds = (pts[k].0 - pts[k - 1].0).hypot(pts[k].1 - pts[k - 1].1);
                let f = 0.5 * (pace_at(room) + pace_at(way.room[k - 1] as f64));
                arc += ds;
                time += ds / f;
            }
            way.pts.push(pts[k]);
            way.time.push(time as f32);
            way.arc.push(arc as f32);
            way.room.push(room as f32);
        }
        Some(way)
    }
}

impl Way {
    /// Its flying time (m at cruise) and its length (m).
    pub fn total_time(&self) -> f64 {
        self.time.last().copied().unwrap_or(0.0) as f64
    }
    pub fn len_m(&self) -> f64 {
        self.arc.last().copied().unwrap_or(0.0) as f64
    }

    /// The point a share `k` (0 at the drop-off point, 1 at the far end) of
    /// the way through its flying time: where, which way it runs there (a
    /// unit vector, toward the far end), the arc length and the room.
    pub fn at(&self, k: f64) -> ((f64, f64), (f64, f64), f64, f64) {
        let n = self.pts.len();
        if n == 0 {
            return ((0.0, 0.0), (1.0, 0.0), 0.0, 0.0);
        }
        if n == 1 {
            return (self.pts[0], (1.0, 0.0), 0.0, self.room[0] as f64);
        }
        let want = (k.clamp(0.0, 1.0) * self.total_time()) as f32;
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            if self.time[m] <= want {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (t0, t1) = (self.time[lo], self.time[hi]);
        let a = if t1 > t0 { ((want - t0) / (t1 - t0)) as f64 } else { 0.0 };
        let (p, q) = (self.pts[lo], self.pts[hi]);
        // (The direction from the points either side, so it turns smoothly.)
        let (b0, b1) = (self.pts[lo.saturating_sub(1)], self.pts[(hi + 1).min(n - 1)]);
        let d0 = (q.0 - b0.0, q.1 - b0.1);
        let d1 = (b1.0 - p.0, b1.1 - p.1);
        let d = (d0.0 * (1.0 - a) + d1.0 * a, d0.1 * (1.0 - a) + d1.1 * a);
        let l = d.0.hypot(d.1).max(1e-9);
        ((p.0 + (q.0 - p.0) * a, p.1 + (q.1 - p.1) * a), (d.0 / l, d.1 / l), self.arc[lo] as f64 + (self.arc[hi] - self.arc[lo]) as f64 * a, self.room[lo] as f64 + (self.room[hi] - self.room[lo]) as f64 * a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field 200 m across: sky above y = 60, open below it, rock where
    /// `rock` says.
    fn field(rock: impl Fn(i64, i64) -> bool) -> (i64, Vec<u8>) {
        let n = 100;
        let mut kind = vec![OPEN; (n * n) as usize];
        for y in 0..n {
            for x in 0..n {
                let i = (y * n + x) as usize;
                if y >= 30 {
                    kind[i] = SKY;
                } else if rock(x, y) {
                    kind[i] = ROCK;
                }
            }
        }
        (n, kind)
    }

    #[test]
    fn in_the_open_the_way_is_straight_and_takes_its_length() {
        let (n, kind) = field(|_, y| y < 2);
        let dock = (100.0, 80.0);
        let e = Eikonal::build(0, 0, n, &kind, &[dock]);
        for to in [(41.0, 31.0), (161.0, 21.0), (100.0, 41.0), (21.0, 51.0)] {
            let w = e.trace(to).expect("reached");
            let straight = (dock.0 - to.0).hypot(dock.1 - to.1);
            assert!((w.len_m() - straight).abs() < 0.04 * straight + 1.5, "to {to:?}: {} against {straight}", w.len_m());
            // Never further than 3 m from the straight line.
            for p in &w.pts {
                let off = ((to.0 - dock.0) * (dock.1 - p.1) - (dock.0 - p.0) * (to.1 - dock.1)).abs() / straight;
                assert!(off < 3.0, "to {to:?}: {p:?} is {off} m off the line");
            }
            assert!((w.pts[0].0 - dock.0).hypot(w.pts[0].1 - dock.1) < 1e-6);
            let last = *w.pts.last().unwrap();
            assert!((last.0 - to.0).hypot(last.1 - to.1) < 1e-6);
        }
    }

    #[test]
    fn it_goes_round_a_wall_through_the_gap_and_never_into_rock() {
        // A wall from the floor up to y = 40 at x = 100, 6 m thick, with a
        // gap 8 m high at y = 16..24; the far side is reached over the top
        // or through the gap.
        let rock = |x: i64, y: i64| y < 2 || ((49..52).contains(&x) && y < 20 && !(8..12).contains(&y));
        let (n, kind) = field(rock);
        let e = Eikonal::build(0, 0, n, &kind, &[(60.0, 80.0)]);
        let to = (131.0, 19.0);
        let w = e.trace(to).expect("reached");
        for p in &w.pts {
            let (sx, sy) = ((p.0 / 2.0).floor() as i64, (p.1 / 2.0).floor() as i64);
            assert!(sy >= 30 || !rock(sx, sy), "{p:?} is in rock");
        }
        // Longer than the straight line through the wall would be.
        assert!(w.len_m() > (60.0f64 - 131.0).hypot(80.0 - 19.0));
        // Time runs on along it.
        assert!(w.time.windows(2).all(|t| t[1] >= t[0]));
        assert!(e.time_to_cell((130, 18)).is_some());
    }

    #[test]
    fn a_stream_keeps_off_the_walls_of_a_passage() {
        // A passage 12 m wide between two slabs, running up to the sky.
        let rock = |x: i64, y: i64| y < 2 || (y < 28 && (x < 47 || x >= 53));
        let (n, kind) = field(rock);
        let e = Eikonal::build(0, 0, n, &kind, &[(100.0, 90.0)]);
        let w = e.trace((97.0, 7.0)).expect("reached");
        // Half way up the passage it is near the middle (x = 100).
        let mid = w.pts.iter().filter(|p| p.1 > 20.0 && p.1 < 44.0);
        for p in mid {
            assert!((p.0 - 100.0).abs() < 3.0, "{p:?} hugs a wall");
        }
    }

    /// How long a solve and a trace take on a field of the game's size
    /// (`cargo test --release --lib eikonal -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn timing() {
        let n = 177i64;
        let mut kind = vec![OPEN; (n * n) as usize];
        for y in 0..n {
            for x in 0..n {
                let i = (y * n + x) as usize;
                // Ground with hills and a few caves below row 70, a lid 20 squares over it.
                let g = 70.0 + 8.0 * (x as f64 * 0.11).sin() + 3.0 * (x as f64 * 0.37).cos();
                let cave = ((x as f64 * 0.21).sin() * (y as f64 * 0.19).cos()) > 0.72;
                kind[i] = if (y as f64) < g {
                    if cave { OPEN } else { ROCK }
                } else if (y as f64) < g + 20.0 {
                    OPEN
                } else {
                    SKY
                };
            }
        }
        let dock = (177.0, 2.0 * 70.0 + 60.0);
        let t0 = std::time::Instant::now();
        let mut reached = 0;
        for _ in 0..200 {
            let e = Eikonal::build(0, 0, n, &kind, &[dock]);
            reached = e.t.iter().filter(|&&t| t != FAR).count();
        }
        let per = t0.elapsed().as_secs_f64() / 200.0;
        let e = Eikonal::build(0, 0, n, &kind, &[dock]);
        let t1 = std::time::Instant::now();
        let mut pts = 0;
        for k in 0..2000 {
            let x = 20.0 + (k % 150) as f64 * 2.0;
            if let Some(w) = e.trace((x, 2.0 * (70.0 + 8.0 * (x * 0.5 * 0.11).sin() + 3.0 * (x * 0.5 * 0.37).cos()) + 3.0)) {
                pts += w.pts.len();
            }
        }
        println!("eikonal: {:.2} ms a solve ({} squares reached); a trace {:.1} us ({} points on average)", per * 1000.0, reached, t1.elapsed().as_secs_f64() / 2000.0 * 1e6, pts / 2000);
    }
}
