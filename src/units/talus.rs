//! Loose ground failing in bulk (Benjamin, 9 Dec: "We only need VISUAL
//! accuracy, not sim accuracy... this is about destruction and mass
//! conservation"). Settling moves a loose cell at a time by its neighbours
//! in the grid: a heap's face standing at 45 degrees and steeper in steps,
//! each cell with ground beside it, never moved, and a kinetic rod's heaps
//! stood in spires 300 m tall for minutes.
//!
//! Here, near a fresh blast, the ground's top is gone along a metre at a
//! time along the ground, each column's height its distance from the body's
//! centre (true down, not the grid's). A column whose top stands steeper
//! than FAIL_DEG over any column up to TALUS_LOOK m either way (a few
//! degrees either way by place) fails: its loose ground over the line of
//! STOP_DEG drawn up from those columns (the wedge) is lifted out as one
//! body of grains in the pour, going down the slope at the speed of its
//! drop, sqrt(2 g h). The pour moves them under its pull and sets them down
//! where they come to rest, so the slide's speed, its run-out past its foot
//! and how it is drawn are the pour's, as any fall's. Two angles, as dry
//! rock has (it holds to about 37 degrees and runs on to about 30), so a
//! slope holds, then lets go as a slab, not sagging all over at once. (The
//! three critics, 9 Dec, docs/critiques/2026-12-09-settling-design: wedges
//! of grains, not cells moved top to top; a baseline of columns, not
//! neighbours only, so the angle can be told on a metre grid; heights
//! against true down.) Only loose ground moves: rock walls, melt, glass
//! and liquids stand. Every cell is moved, none made or lost.
use super::*;
use crate::world::Look;

/// The angle loose rock holds to before it fails, and the angle it runs on
/// to once it does (degrees), and how far both vary by place.
const FAIL_DEG: f64 = 37.0;
const STOP_DEG: f64 = 31.0;
const TALUS_VARY_DEG: f64 = 3.0;
/// How far either way a column's top is held against others (m).
const TALUS_LOOK: usize = 8;
/// The most cells set going a tick in all.
const TALUS_MOVES: usize = 30_000;
/// How long after a blast its ground is gone over (game s).
const TALUS_S: f64 = 180.0;
/// The most columns gone over round a spot.
const TALUS_COLS: usize = 12_000;
/// The least drop (m) over which a face fails in bulk; lower, the pour and
/// settling see to it.
const TALUS_MIN_DROP: f64 = 12.0;
/// How fast a slide sets off along the slope (m/s).
const SLIDE_START_MPS: f64 = 2.0;
/// How far down the slope (m) a face's height is looked for.
const TALUS_FACE_LOOK: usize = 64;

impl Sim {
    /// Over-steep loose ground near fresh blasts fails in bulk (each tick,
    /// before `settle`).
    pub(super) fn talus(&mut self) {
        if self.fresh_spots.is_empty() || std::env::var_os("DFT_NO_TALUS").is_some() {
            return;
        }
        let now = self.time();
        let spots: Vec<((f64, f64), f64)> = self.fresh_spots.iter().filter(|s| now - s.0 < TALUS_S).map(|s| (s.1, s.2)).collect();
        let mut left = TALUS_MOVES;
        for (at, reach) in spots {
            if left == 0 || !self.pour.room(1) {
                break;
            }
            let moved = self.talus_at(at, reach, left);
            left = left.saturating_sub(moved);
        }
        if super::sapper::blast_log() && TALUS_MOVES > left && self.tick % self.ticks(5.0) == 0 {
            eprintln!("blast log: slopes failed: {} cells set sliding this tick", TALUS_MOVES - left);
        }
    }

    /// One spot's ground, `reach` m either side of over `at`. Returns how
    /// many cells were set going.
    fn talus_at(&mut self, at: (f64, f64), reach: f64, most: usize) -> usize {
        let a0 = at.1.atan2(at.0);
        let g0 = self.ground_at(a0, true);
        let n = ((2.0 * reach) as usize).clamp(16, TALUS_COLS);
        let step = 1.0 / g0.max(1.0);
        let first = a0 - 0.5 * n as f64 * step;
        // Each column's top (m from the centre; NaN where not in sight: out
        // of it, settling waits too).
        // (Where the pour moves grains: out of its attention they are set
        // down at once where they were lifted, and a slope there was lifted
        // and set back again every tick.)
        let att = self.sandbox.attention_now();
        let mut tops = Vec::with_capacity(n);
        let mut near = g0;
        for i in 0..n {
            let a = first + i as f64 * step;
            let top = self.ground_from(a, true, near);
            near = top;
            let (ux, uy) = (a.cos(), a.sin());
            let cell = ((ux * (top - 0.5)).floor() as i64, (uy * (top - 0.5)).floor() as i64);
            tops.push(if self.sandbox.shows(cell) && crate::sandbox::in_attention(att, cell) { top } else { f64::NAN });
        }
        let mut moved = 0usize;
        // (The highest first: a slope fails from its top.)
        let mut order: Vec<usize> = (0..n).filter(|&i| !tops[i].is_nan()).collect();
        order.sort_by(|&a, &b| tops[b].partial_cmp(&tops[a]).unwrap_or(std::cmp::Ordering::Equal));
        for i in order {
            if moved >= most || !self.pour.room(1) {
                break;
            }
            moved += self.talus_column(&mut tops, i, first, step);
        }
        moved
    }

    /// Column `i`: if it stands steeper than its fail angle over a column
    /// within TALUS_LOOK, its loose ground over its stop line goes as grains
    /// down the slope. Returns how many cells were set going.
    fn talus_column(&mut self, tops: &mut [f64], i: usize, first: f64, step: f64) -> usize {
        let h = tops[i];
        let a = first + i as f64 * step;
        let (ux, uy) = (a.cos(), a.sin());
        let top_cell = ((ux * (h - 0.5)).floor() as i64, (uy * (h - 0.5)).floor() as i64);
        if !self.talus_movable(top_cell) {
            return 0;
        }
        let vary = TALUS_VARY_DEG * (2.0 * crate::noise::unit(hash(0x7A1, top_cell.0 >> 3, top_cell.1 >> 3, 0)) - 1.0);
        let (tf, ts) = ((FAIL_DEG + vary).to_radians().tan(), (STOP_DEG + vary).to_radians().tan());
        // Whether it fails, which way, and how high its stop line is (the
        // lowest of the lines drawn up from the columns lower than it).
        let (mut fails, mut stop, mut way, mut foot) = (false, f64::INFINITY, 0i64, h);
        for dir in [-1i64, 1] {
            for k in 1..=TALUS_LOOK as i64 {
                let o = i as i64 + dir * k;
                if o < 0 || o as usize >= tops.len() {
                    break;
                }
                let t = tops[o as usize];
                if t.is_nan() {
                    break;
                }
                if h - t > tf * k as f64 {
                    fails = true;
                }
                let line = t + ts * k as f64;
                if line < stop {
                    stop = line;
                    way = dir;
                }
                foot = foot.min(t);
            }
        }
        if !fails || h - stop < 1.0 {
            return 0;
        }
        // How tall the face is: walked down the way it fails while it goes
        // on dropping (up to TALUS_FACE_LOOK m along), not only within the
        // columns it is held against. (Within those 8 m alone, a 12 m drop
        // asked for a slope of 56 degrees, and faces of 37 to 56 stood; the
        // accuracy critic, 9 Dec.) Only faces this tall fail in bulk: a small
        // heap the pour spreads well on its own (lifted again and again as
        // it came down, it stood in lumps).
        let mut face_foot = h;
        {
            let mut o = i as i64;
            for _ in 0..TALUS_FACE_LOOK {
                let n = o + way;
                if n < 0 || n as usize >= tops.len() || tops[n as usize].is_nan() || tops[n as usize] > tops[o as usize] + 0.5 {
                    break;
                }
                o = n;
                face_foot = face_foot.min(tops[o as usize]);
            }
        }
        foot = foot.min(face_foot);
        if h - face_foot < TALUS_MIN_DROP {
            return 0;
        }
        // The wedge: its loose ground from the top down to the stop line,
        // through the gaps in it (open, or kept open as broken rock's pores:
        // stopped at the first, a heap standing as a lattice over its pores
        // had only its top cells skimmed off, tick after tick, and stood).
        // Its pores go with it: the broken rock that held them open has gone.
        let mut cells = Vec::new();
        let mut r = h - 0.5;
        let mut last = None;
        while r > stop {
            let c = ((ux * r).floor() as i64, (uy * r).floor() as i64);
            r -= 1.0;
            if last == Some(c) {
                continue;
            }
            last = Some(c);
            if self.world.material(c.0, c.1) == VACUUM {
                if self.pour.holds(c) {
                    break;
                }
                self.pour.pores.remove(&c);
                continue;
            }
            if !self.talus_movable(c) {
                break;
            }
            cells.push(c);
        }
        if cells.is_empty() {
            return 0;
        }
        // Let go nearly at rest, moving off down the slope: its speed comes
        // from its fall under the pour's pull. (Set off at the speed of its
        // drop, sqrt(2 g h), and then falling it too, it had its drop's
        // energy twice over; the accuracy critic, 9 Dec.)
        let drop = (h - foot).max(1.0);
        let along = (-uy * way as f64, ux * way as f64);
        let v = (along.0 * SLIDE_START_MPS, along.1 * SLIDE_START_MPS);
        let n = self.pour_lift(&cells, v);
        tops[i] = h - n as f64;
        if n > 0 && self.slides.len() < 256 {
            // (For the screen: dust where it comes down.)
            let toe = h - drop;
            let toe_a = a + way as f64 * (drop / ts.max(0.1)).min(TALUS_LOOK as f64 * 4.0) * step;
            self.slides.push((toe_a.cos() * toe, toe_a.sin() * toe, n as f32, drop as f32));
        }
        n
    }

    /// Whether the cell at `c` is loose ground free to slide: loose broken
    /// rock (or scorched); not melt or glass, not held for a fissure's
    /// slump.
    fn talus_movable(&self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM || self.fissure_holds(c) {
            return false;
        }
        let look = self.world.look(c.0, c.1);
        if look == Look::MELT || look == Look::GLASS {
            return false;
        }
        // (Only ground a blast loosened: taken whatever its state, the
        // hillside's own soil slid away round a heap, 50 m deep.)
        // (Nor loose sand, soil or clay: poured, a column of it took the
        // hillside's own clay along under it, and slopes 30 m deep slid
        // away round a heap; 9 Dec.)
        self.loose.contains(&c) && super::sapper::rubbly(look) && self.world.planet.mats.get(m).state == State::Solid
    }
}

impl Sim {
    /// For tests: a pillar of loose broken rock `w` m wide and `h` m tall
    /// stood on the ground at angle `a`, of the rock under it (matter added
    /// from outside, as a wreck's is), its spot marked fresh. Returns how
    /// many cells it holds.
    pub fn test_heap(&mut self, a: f64, w: f64, h: f64) -> usize {
        let g = self.ground_at(a, true);
        let (ux, uy) = (a.cos(), a.sin());
        // (Of the first solid rock under the ground: soil would settle as sand.)
        let m = (1..400)
            .map(|d| {
                let c = ((ux * (g - 0.5 - d as f64)).floor() as i64, (uy * (g - 0.5 - d as f64)).floor() as i64);
                self.world.material(c.0, c.1)
            })
            .find(|&m| m != VACUUM && self.world.planet.mats.get(m).state == State::Solid)
            .unwrap_or_else(|| self.world.material((ux * (g - 1.5)).floor() as i64, (uy * (g - 1.5)).floor() as i64));
        let mut n = 0;
        let cols = w.max(1.0) as i64;
        for i in -cols / 2..=cols / 2 {
            let ai = a + i as f64 / g;
            let gi = self.ground_at(ai, true);
            let (vx, vy) = (ai.cos(), ai.sin());
            for k in 0..h as i64 {
                let r = gi + 0.5 + k as f64;
                let c = ((vx * r).floor() as i64, (vy * r).floor() as i64);
                if self.world.deposit_cell(c.0, c.1, m) {
                    self.loose.insert(c);
                    self.world.set_look(c.0, c.1, Look::RUBBLE);
                    n += 1;
                }
            }
        }
        self.fresh_spots.push((self.time(), (ux * g, uy * g), w + 4.0 * h));
        n
    }
}
