//! Caving: rock over a void falling into it (docs/explosion-sequence.md,
//! "Caving"). Shared by any charge that leaves open space underground (a
//! fissure charge's blown-open cracks; later, a cavity).
//!
//! What really happens over a void underground (mine and tunnel collapse,
//! the chimneys over underground nuclear tests): the roof breaks and falls
//! in, and the rock that falls swells as it breaks (bulking, by a factor of
//! about 1.2 to 1.5), so the broken rock fills more room than it did whole.
//! The collapse climbs until the swollen rubble has filled the void: about
//! two to five times the void's height. Only a void near enough the surface
//! lets the ground over it sink (Rainier, 1.7 kt: a cavity 19 m round, a
//! chimney 122 m tall that stopped underground).
//!
//! Here each column over a void (along the way down) falls as a column:
//! the cells over the open run, up to CAVE_BULK times its height, drop in
//! (their beds in order), and the room is left in them as pores, the
//! swollen rubble's. Columns side by side over the same stretch of a void
//! (CAVE_BLOCK m) fall the same distance, the stretch's middling void
//! height, as rock breaks in blocks wedged between their neighbours: where
//! a column's void is taller, the rest stays open under the jammed rock.
//! (Each one-metre column falling by its own void, the beds over a ragged
//! crack sheared into vertical streaks: 30 Nov.) what a short column (the surface near) has
//! no room for is left at its top, so the ground there sinks. Matter only
//! moves. The cells that fell are cracked rubble to look at (not loose:
//! their pores would only fill again, a cell a tick, as loose rubble
//! settles), and are shown falling (see `Pour::show_fall`).
use super::*;
use crate::world::Look;

/// How many times a void's height the rock over it falls in (the swollen
/// rubble filling it): 1 / (bulking - 1), for bulking about 1.35.
pub(super) const CAVE_BULK: f64 = 2.9;
/// The longest open run in a column taken at once (cells), and the most
/// cells over it that fall.
const CAVE_RUN_MAX: usize = 256;
const CAVE_OVER_MAX: usize = 1024;
/// How wide the blocks are that fall together (m), and how far apart up
/// voids may lie and still count as the same stretch.
const CAVE_BLOCK: i64 = 4;
const CAVE_BLOCK_UP: i64 = 6;

impl Sim {
    /// The rock over each of `voids` (open cells; `up` a cell up, one of the
    /// eight steps) caves in, bottom first. Returns how many cells moved.
    pub(super) fn cave_in(&mut self, voids: &mut Vec<(i64, i64)>, up: (i64, i64)) -> usize {
        if voids.is_empty() {
            return 0;
        }
        let dn = (-up.0, -up.1);
        // Bottom first: by how far up (along `up`).
        voids.sort_unstable_by_key(|c| (c.0 * up.0 + c.1 * up.1, c.0 * -up.1 + c.1 * up.0));
        let mut done = crate::swarm::CellBits::default();
        let mut changes = Vec::new();
        let mut falls: HashMap<i64, Vec<((i64, i64), MatId)>> = HashMap::new();
        let mut moved = 0usize;
        let add = |c: (i64, i64), k: i64| (c.0 + up.0 * k, c.1 + up.1 * k);
        // First each open run's height, by the block it is in (across, and
        // how far up), for each block's middling height.
        let key = |c: (i64, i64)| ((c.0 * -up.1 + c.1 * up.0).div_euclid(CAVE_BLOCK), (c.0 * up.0 + c.1 * up.1).div_euclid(CAVE_BLOCK_UP));
        let mut heights: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        {
            let mut seen = crate::swarm::CellBits::default();
            for &v in voids.iter() {
                if seen.contains(&v) || self.world.material(v.0, v.1) != VACUUM {
                    continue;
                }
                let mut n = 0usize;
                while n < CAVE_RUN_MAX && self.world.in_bounds(add(v, n as i64).0, add(v, n as i64).1) && self.world.material(add(v, n as i64).0, add(v, n as i64).1) == VACUUM {
                    seen.insert(add(v, n as i64));
                    n += 1;
                }
                heights.entry(key(v)).or_default().push(n);
            }
        }
        let fall_of = |v: (i64, i64)| -> i64 {
            heights.get(&key(v)).map_or(i64::MAX, |h| {
                let mut h = h.clone();
                h.sort_unstable();
                h[h.len() / 2].max(1) as i64
            })
        };
        for &v in voids.iter() {
            if done.contains(&v) || self.world.material(v.0, v.1) != VACUUM {
                continue;
            }
            // The open run from here up, then the rock over it that falls.
            let mut n = 0usize;
            while n < CAVE_RUN_MAX && self.world.material(add(v, n as i64).0, add(v, n as i64).1) == VACUUM && self.world.in_bounds(add(v, n as i64).0, add(v, n as i64).1) {
                done.insert(add(v, n as i64));
                n += 1;
            }
            // (How far its block falls: see CAVE_BLOCK.)
            let stop = fall_of(v).min(n as i64);
            let want = ((stop as f64 * CAVE_BULK).ceil() as usize).min(CAVE_OVER_MAX);
            let mut h = 0usize;
            let mut open_top = false;
            while h < want {
                let q = add(v, (n + h) as i64);
                if !self.world.in_bounds(q.0, q.1) {
                    break;
                }
                let m = self.world.material(q.0, q.1);
                if m == VACUUM {
                    open_top = true;
                    break;
                }
                // (Rock, soil and sand fall in, and plants in them; not
                // water or melt, which run in on their own.)
                let flora = self.units.is_flora.get(m as usize).copied().unwrap_or(false);
                if !flora && !matches!(self.world.planet.mats.get(m).state, State::Solid | State::Powder) {
                    break;
                }
                h += 1;
            }
            if h == 0 {
                continue;
            }
            // The room the fallen rock's swelling takes as pores; the rest
            // (the surface near) left at its top.
            let span = n + h;
            let pores = if open_top { ((h as f64 / CAVE_BULK).round() as usize).min(n) } else { n };
            // It falls: the rock over the void lifted out as one column,
            // falling the void's height under the pour's pull and landing
            // swollen (see `Pour::add_run_with`), so its fall takes the time
            // a fall takes and is drawn moving at the frame rate. (Moved at
            // once and only shown falling, it went in steps: Benjamin, 30
            // Nov.)
            if self.pour.room(h) {
                let cells: Vec<(i64, i64)> = (n..span).map(|i| add(v, i as i64)).collect();
                // (Falling the block's middling height at most; its pores
                // as many as it falls.)
                let pores = pores.min(stop as usize);
                moved += self.pour_cave_run(&cells, dn, pores as u32, stop);
                for i in 0..span {
                    done.insert(add(v, i as i64));
                }
                continue;
            }
            let top_open = n - pores;
            // Which places in the span end up open: the pores spread evenly
            // (jittered) through the bottom part, the rest at the top.
            let body = span - top_open;
            let mut open_at = vec![false; span];
            for i in 0..pores {
                let jit = crate::noise::unit(crate::noise::hash(v.0 as u64, v.1, i as i64, 0xCA7E)) - 0.5;
                let p = (((i as f64 + 0.5 + 0.8 * jit) * body as f64 / pores as f64) as usize).min(body - 1);
                // (Next free place up if taken.)
                let mut p = p;
                while p < body && open_at[p] {
                    p += 1;
                }
                if p < body {
                    open_at[p] = true;
                }
            }
            for o in open_at.iter_mut().skip(body) {
                *o = true;
            }
            // Fill bottom first: the k-th place to be filled takes the k-th
            // cell of rock over the run (always one at or above it, and the
            // place always open by then: below the rock, or left by a cell
            // already moved down).
            let mut k = 0usize;
            for (i, &open) in open_at.iter().enumerate() {
                if open {
                    continue;
                }
                let src = n + k;
                k += 1;
                if src == i {
                    continue;
                }
                let (sc, tc) = (add(v, src as i64), add(v, i as i64));
                let m = self.world.material(sc.0, sc.1);
                if m == VACUUM || self.world.material(tc.0, tc.1) != VACUUM || !self.world.swap_cells(sc, tc) {
                    continue;
                }
                moved += 1;
                self.cave_moved(sc, tc, m, &mut changes);
                falls.entry((src - i) as i64).or_default().push((tc, m));
            }
            for i in 0..span {
                let c = add(v, i as i64);
                done.insert(c);
            }
        }
        if !changes.is_empty() {
            self.apply_sandbox(changes);
        }
        // Shown falling into place (each group by how far it fell).
        for (d, cells) in falls {
            self.pour.show_fall(cells, dn, d as f64);
        }
        moved
    }

    /// Cell `s` (holding `m`) moved down to `t` as rock caves in: its marks
    /// go with it, and it is cracked rubble there.
    fn cave_moved(&mut self, s: (i64, i64), t: (i64, i64), m: MatId, changes: &mut Vec<crate::sandbox::Change>) {
        self.loose.remove(&s);
        self.fractured.remove(&s);
        self.fissure_held.remove(&s);
        self.fractured.insert(t);
        self.world.set_look(t.0, t.1, Look::RUBBLE);
        if let Some(u) = self.units.dope.remove(&s) {
            self.units.dope.insert(t, u);
        }
        self.progress.remove(&s);
        self.reserved.remove(&s);
        self.sandbox.wake_poured(&self.world, s);
        self.sandbox.wake_poured(&self.world, t);
        changes.push(crate::sandbox::Change { cell: s, from: m, to: VACUUM });
        changes.push(crate::sandbox::Change { cell: t, from: VACUUM, to: m });
    }
}
