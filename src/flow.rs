//! Flow fields: how far it is to fly from a flock's hauler to anywhere near
//! it through open space (D6).
//!
//! Drones don't each search for a path: that would be far too much with
//! hundreds of thousands of them. Each flock has one field instead, a
//! sweep outward from its hauler over open ground in 2 m squares, rebuilt
//! every few seconds (all flocks due side by side on the simulation's
//! threads). From it a drone's flight to any cell is known at once: its
//! length (for choosing work and timing the flight), whether the cell can be
//! reached at all, and the way (downhill toward the hauler), which the game
//! draws drones following on screen.

/// Side of the field's squares (m).
pub const CELL: i64 = 2;
/// Cost of a step to a side neighbour and to a corner neighbour; 10 is one
/// square (2 m), so a unit is 0.2 m.
const STRAIGHT: u32 = 10;
const DIAG: u32 = 14;
const M_PER_UNIT: f64 = CELL as f64 / STRAIGHT as f64;
/// Unreached.
const FAR: u16 = u16::MAX;

/// One flock's field.
#[derive(Debug, Clone)]
pub struct FlowField {
    /// Where it was swept from (the hauler's spot then).
    pub hub: (f64, f64),
    /// The world position (m) of the lower-left corner of square (0, 0),
    /// and squares across (it is square).
    pub ox: i64,
    pub oy: i64,
    pub n: i64,
    /// Distance from the hub to each square's middle, in units (FAR: unreached).
    dist: Vec<u16>,
    /// Each reached square's way down toward the hub: which of `STEPS` its
    /// next square is (NO_STEP at the hub), worked out once so a drone's
    /// way is walked a lookup a square.
    down: Vec<u8>,
    /// A number no other field built in this run has (drawing caches key on it).
    pub id: u64,
    /// Each square's distance from its middle to the nearest square of rock
    /// (in units, capped at CLEAR_CAP): how much room a stream has there
    /// (flock flow, src/flock_flow.rs). Squares never looked at (beyond the
    /// reached ones) count as open.
    clear: Vec<u8>,
}

/// Clearance kept up to this many units (40 m).
const CLEAR_CAP: u32 = 200;

static NEXT_FIELD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// The eight neighbours, in the order `down` names them.
const STEPS: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
const NO_STEP: u8 = u8::MAX;

impl FlowField {
    /// Sweep outward from `hub` over squares `open(sx, sy)` says can be flown
    /// through (square (sx, sy) covers world cells sx*CELL .. sx*CELL+CELL),
    /// up to `radius` metres. Corners are only cut where both sides are open.
    pub fn build(hub: (f64, f64), radius: f64, mut open: impl FnMut(i64, i64) -> bool) -> FlowField {
        let r = (radius / CELL as f64).ceil() as i64;
        let n = 2 * r + 1;
        let (hx, hy) = ((hub.0.floor() as i64).div_euclid(CELL), (hub.1.floor() as i64).div_euclid(CELL));
        let (ox, oy) = ((hx - r) * CELL, (hy - r) * CELL);
        let size = (n * n) as usize;
        // Whether each square is open: 0 not looked at yet, 1 open, 2 not.
        let mut seen = vec![0u8; size];
        let mut dist = vec![FAR; size];
        let mut is_open = |i: usize, seen: &mut Vec<u8>| -> bool {
            if seen[i] == 0 {
                let (sx, sy) = ((i as i64) % n, (i as i64) / n);
                seen[i] = if open(ox / CELL + sx, oy / CELL + sy) { 1 } else { 2 };
            }
            seen[i] == 1
        };
        // A bucket queue (costs are small whole numbers): bucket d % 16 holds
        // squares at distance d.
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); 16];
        let start = (r * n + r) as usize;
        dist[start] = 0;
        buckets[0].push(start as u32);
        let mut pending = 1usize;
        let mut d: u32 = 0;
        while pending > 0 {
            let b = (d % 16) as usize;
            let list = std::mem::take(&mut buckets[b]);
            for &i in &list {
                pending -= 1;
                let i = i as usize;
                if dist[i] as u32 != d {
                    continue;
                }
                let (x, y) = ((i as i64) % n, (i as i64) / n);
                let mut side_open = [false; 4];
                for (k, (dx, dy)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= n || ny >= n {
                        continue;
                    }
                    let j = (ny * n + nx) as usize;
                    if !is_open(j, &mut seen) {
                        continue;
                    }
                    side_open[k] = true;
                    let nd = d + STRAIGHT;
                    if nd < dist[j] as u32 && nd < FAR as u32 {
                        dist[j] = nd as u16;
                        buckets[(nd % 16) as usize].push(j as u32);
                        pending += 1;
                    }
                }
                for (dx, dy, a, c) in [(1, 1, 0, 2), (1, -1, 0, 3), (-1, 1, 1, 2), (-1, -1, 1, 3)] {
                    if !(side_open[a] && side_open[c]) {
                        continue;
                    }
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= n || ny >= n {
                        continue;
                    }
                    let j = (ny * n + nx) as usize;
                    if !is_open(j, &mut seen) {
                        continue;
                    }
                    let nd = d + DIAG;
                    if nd < dist[j] as u32 && nd < FAR as u32 {
                        dist[j] = nd as u16;
                        buckets[(nd % 16) as usize].push(j as u32);
                        pending += 1;
                    }
                }
            }
            d += 1;
        }
        let clear = clearance(&seen, n);
        let mut f = FlowField { hub, ox, oy, n, dist, down: Vec::new(), id: NEXT_FIELD.fetch_add(1, std::sync::atomic::Ordering::Relaxed), clear };
        f.down = (0..size).map(|i| if f.dist[i] == FAR { NO_STEP } else { f.find_downhill(i) }).collect();
        f
    }

    fn square(&self, x: f64, y: f64) -> Option<usize> {
        let sx = (x.floor() as i64 - self.ox).div_euclid(CELL);
        let sy = (y.floor() as i64 - self.oy).div_euclid(CELL);
        (sx >= 0 && sy >= 0 && sx < self.n && sy < self.n).then_some((sy * self.n + sx) as usize)
    }

    fn middle(&self, i: usize) -> (f64, f64) {
        let (sx, sy) = ((i as i64) % self.n, (i as i64) / self.n);
        ((self.ox + sx * CELL) as f64 + CELL as f64 / 2.0, (self.oy + sy * CELL) as f64 + CELL as f64 / 2.0)
    }

    /// Flying distance (m) from the hub to point (x, y), if it was reached.
    pub fn dist_m(&self, x: f64, y: f64) -> Option<f64> {
        let i = self.square(x, y)?;
        (self.dist[i] != FAR).then(|| self.dist[i] as f64 * M_PER_UNIT)
    }

    /// Flying distance (m) from the hub to beside cell c (a drone cuts from
    /// the open side): the nearest reached square touching it. None: it
    /// can't be reached from here.
    pub fn reach_m(&self, c: (i64, i64)) -> Option<f64> {
        // Its square and the eight round it (a cell on a jagged face may sit
        // in a square that is mostly rock, beside open ones), each a
        // square's width further (diagonals 1.4).
        let sx = (c.0 - self.ox).div_euclid(CELL);
        let sy = (c.1 - self.oy).div_euclid(CELL);
        let mut best = u32::MAX;
        for dy in -1i64..=1 {
            let y = sy + dy;
            if y < 0 || y >= self.n {
                continue;
            }
            for dx in -1i64..=1 {
                let x = sx + dx;
                if x < 0 || x >= self.n {
                    continue;
                }
                let d = self.dist[(y * self.n + x) as usize];
                if d == FAR {
                    continue;
                }
                let extra = if dx != 0 && dy != 0 { DIAG } else if dx != 0 || dy != 0 { STRAIGHT } else { 0 };
                best = best.min(d as u32 + extra);
            }
        }
        (best != u32::MAX).then(|| (best as f64 * M_PER_UNIT - CELL as f64).max(0.0))
    }

    /// The way from the hub to `to`, `s` metres along it (the way is found
    /// backwards, downhill from `to`'s square toward the hub). None if `to`
    /// wasn't reached.
    pub fn along(&self, to: (f64, f64), s: f64) -> Option<(f64, f64)> {
        let mut i = self.entry_square(to)?;
        let total = self.dist[i] as f64 * M_PER_UNIT;
        if s >= total {
            return Some(to);
        }
        // Walk down from the far end until within `s` of the hub.
        let mut prev = to;
        let mut at_d = total;
        let mut guard = 0;
        while guard < 4096 {
            guard += 1;
            let next = self.downhill(i)?;
            let nd = self.dist[next] as f64 * M_PER_UNIT;
            let p = self.middle(next);
            if nd <= s {
                // Between prev (at at_d) and p (at nd).
                let k = if at_d > nd { (at_d - s) / (at_d - nd) } else { 1.0 };
                return Some((prev.0 + (p.0 - prev.0) * k, prev.1 + (p.1 - prev.1) * k));
            }
            prev = p;
            at_d = nd;
            i = next;
        }
        Some(self.hub)
    }

    /// The reached square for `p`: its own or one touching it, else the
    /// nearest to the hub of the eight round its own (a cell cut from a
    /// jagged face, see `reach_m`).
    fn entry_square(&self, p: (f64, f64)) -> Option<usize> {
        if let Some(i) = self.near_square(p) {
            return Some(i);
        }
        let sx = (p.0.floor() as i64 - self.ox).div_euclid(CELL);
        let sy = (p.1.floor() as i64 - self.oy).div_euclid(CELL);
        let mut best: Option<usize> = None;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (x, y) = (sx + dx, sy + dy);
                if x < 0 || y < 0 || x >= self.n || y >= self.n {
                    continue;
                }
                let i = (y * self.n + x) as usize;
                if self.dist[i] != FAR && best.is_none_or(|b| self.dist[i] < self.dist[b]) {
                    best = Some(i);
                }
            }
        }
        best
    }

    /// Flying distance (m) from the hub to `p` the way `along` goes (its
    /// square, or the best one touching it).
    pub fn way_m(&self, p: (f64, f64)) -> Option<f64> {
        self.entry_square(p).map(|i| self.dist[i] as f64 * M_PER_UNIT)
    }

    /// Distance from the hub (m) to where the ways down from `a` and `b`
    /// meet: the way between them through open space runs down from one
    /// to there and back up to the other. None if either wasn't reached.
    pub fn meet_m(&self, a: (f64, f64), b: (f64, f64)) -> Option<f64> {
        let (mut i, mut j) = (self.entry_square(a)?, self.entry_square(b)?);
        let mut guard = 0;
        // (Each square's way down is one way, so once the two meet they
        // run together: step the one further from the hub until they do.)
        while i != j {
            guard += 1;
            if guard > 100_000 {
                return None;
            }
            let (di, dj) = (self.dist[i], self.dist[j]);
            if di >= dj {
                i = self.downhill(i)?;
            }
            if dj >= di {
                j = self.downhill(j)?;
            }
        }
        Some(self.dist[i] as f64 * M_PER_UNIT)
    }

    /// Where a drone at `p` comes into the field: `p` itself if it was
    /// reached, else the first reached square straight below it (toward
    /// the body's centre) within `max_m` (a drop-off point hangs in the
    /// clear air over the field's top).
    pub fn way_in(&self, p: (f64, f64), max_m: f64) -> Option<(f64, f64)> {
        if self.entry_square(p).is_some() {
            return Some(p);
        }
        let r = (p.0 * p.0 + p.1 * p.1).sqrt().max(1e-9);
        let (ux, uy) = (p.0 / r, p.1 / r);
        let step = CELL as f64;
        let mut d = step;
        while d <= max_m {
            let q = (p.0 - ux * d, p.1 - uy * d);
            if self.square(q.0, q.1).is_some_and(|i| self.dist[i] != FAR) {
                return Some(q);
            }
            d += step;
        }
        None
    }

    /// The reached square for `p`: its own, or one touching it.
    fn near_square(&self, p: (f64, f64)) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            if let Some(i) = self.square(p.0 + dx, p.1 + dy).filter(|&i| self.dist[i] != FAR) {
                if best.is_none_or(|b| self.dist[i] < self.dist[b]) {
                    best = Some(i);
                }
            }
        }
        best
    }

    /// The neighbouring square nearest the hub.
    fn downhill(&self, i: usize) -> Option<usize> {
        let k = *self.down.get(i)?;
        if k == NO_STEP {
            return None;
        }
        let (dx, dy) = STEPS[k as usize];
        Some((i as i64 + dy * self.n + dx) as usize)
    }

    /// The neighbour nearest the hub, nearer than square i (which of STEPS).
    fn find_downhill(&self, i: usize) -> u8 {
        let (x, y) = ((i as i64) % self.n, (i as i64) / self.n);
        let mut best: Option<(usize, u8)> = None;
        for (k, (dx, dy)) in STEPS.into_iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= self.n || ny >= self.n {
                continue;
            }
            let j = (ny * self.n + nx) as usize;
            if self.dist[j] < self.dist[i] && best.is_none_or(|(b, _)| self.dist[j] < self.dist[b]) {
                best = Some((j, k as u8));
            }
        }
        best.map_or(NO_STEP, |b| b.1)
    }

    /// Whether `p` is inside the field's square of ground.
    pub fn covers(&self, p: (f64, f64)) -> bool {
        self.square(p.0, p.1).is_some()
    }

    /// Room round point p (m): how far it is to the nearest rock the field
    /// saw, between the squares' middles (bilinear); 40 m at most, and 40
    /// off the field.
    pub fn clear_m(&self, x: f64, y: f64) -> f64 {
        let (fx, fy) = ((x - self.ox as f64) / CELL as f64 - 0.5, (y - self.oy as f64) / CELL as f64 - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (ax, ay) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let at = |sx: i64, sy: i64| -> f64 {
            if sx < 0 || sy < 0 || sx >= self.n || sy >= self.n {
                return CLEAR_CAP as f64;
            }
            self.clear[(sy * self.n + sx) as usize] as f64
        };
        let u = at(x0, y0) * (1.0 - ax) * (1.0 - ay) + at(x0 + 1, y0) * ax * (1.0 - ay) + at(x0, y0 + 1) * (1.0 - ax) * ay + at(x0 + 1, y0 + 1) * ax * ay;
        // (From a square's middle to the rock square's edge: a square less.)
        (u * M_PER_UNIT - CELL as f64 * 0.5).max(0.0)
    }

    /// Which way the room round p grows fastest (not normalised; m per m).
    pub fn clear_grad(&self, x: f64, y: f64) -> (f64, f64) {
        let e = CELL as f64 * 0.5;
        ((self.clear_m(x + e, y) - self.clear_m(x - e, y)) / (2.0 * e), (self.clear_m(x, y + e) - self.clear_m(x, y - e)) / (2.0 * e))
    }

    /// The field's way from the hub to `to` as points: the hub, the middles of
    /// the squares walked down from `to` (in order from the hub), and `to`.
    /// None if `to` wasn't reached.
    pub fn way_points(&self, to: (f64, f64)) -> Option<Vec<(f64, f64)>> {
        let mut i = self.entry_square(to)?;
        let mut pts = vec![to];
        let mut guard = 0;
        while let Some(next) = self.downhill(i) {
            guard += 1;
            if guard > 4096 {
                break;
            }
            pts.push(self.middle(next));
            i = next;
        }
        pts.push(self.hub);
        pts.reverse();
        Some(pts)
    }
}

/// Each square's distance (in units) to the nearest square known to be rock
/// (`seen` 2), by a two-pass chamfer transform with the sweep's own costs
/// (side 10, corner 14), capped at CLEAR_CAP.
fn clearance(seen: &[u8], n: i64) -> Vec<u8> {
    let size = (n * n) as usize;
    let mut d = vec![CLEAR_CAP; size];
    for (i, &s) in seen.iter().enumerate() {
        if s == 2 {
            d[i] = 0;
        }
    }
    let n_ = n as usize;
    // Forward: from the left, below, and the corners below.
    for y in 0..n_ {
        for x in 0..n_ {
            let i = y * n_ + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + STRAIGHT);
            }
            if y > 0 {
                v = v.min(d[i - n_] + STRAIGHT);
                if x > 0 {
                    v = v.min(d[i - n_ - 1] + DIAG);
                }
                if x + 1 < n_ {
                    v = v.min(d[i - n_ + 1] + DIAG);
                }
            }
            d[i] = v.min(CLEAR_CAP);
        }
    }
    // Backward: from the right, above, and the corners above.
    for y in (0..n_).rev() {
        for x in (0..n_).rev() {
            let i = y * n_ + x;
            let mut v = d[i];
            if x + 1 < n_ {
                v = v.min(d[i + 1] + STRAIGHT);
            }
            if y + 1 < n_ {
                v = v.min(d[i + n_] + STRAIGHT);
                if x + 1 < n_ {
                    v = v.min(d[i + n_ + 1] + DIAG);
                }
                if x > 0 {
                    v = v.min(d[i + n_ - 1] + DIAG);
                }
            }
            d[i] = v.min(CLEAR_CAP);
        }
    }
    d.into_iter().map(|v| v as u8).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_round_a_wall() {
        // A wall from y = -10 to 10 at x = 10 (2 m thick), open elsewhere.
        let wall = |sx: i64, sy: i64| !(sx == 5 && (-5..=5).contains(&sy));
        let f = FlowField::build((0.5, 0.5), 60.0, wall);
        let straight = 20.0;
        let d = f.dist_m(20.5, 0.5).unwrap();
        assert!(d > straight + 8.0, "should go round the wall: {d}");
        // Halfway along, the way is off to one side of the wall's ends.
        let p = f.along((20.5, 0.5), d / 2.0).unwrap();
        assert!(p.1.abs() >= 9.0, "the way should pass the end of the wall: {p:?}");
        // Sealed in: not reachable.
        let boxed = |sx: i64, sy: i64| !(sx.abs() == 10 && sy.abs() <= 10 || sy.abs() == 10 && sx.abs() <= 10) || (sx.abs() < 10 && sy.abs() < 10);
        let g = FlowField::build((0.5, 0.5), 60.0, boxed);
        assert!(g.dist_m(40.5, 0.5).is_none());
    }
}
