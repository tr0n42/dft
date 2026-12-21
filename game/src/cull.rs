//! What is drawn: one rule for every craft (Benjamin, 21 Dec: "Adjust your culling code to more
//! of a regional and zoom architecture ... right now it's just poorly constrained"; "it's the
//! cutters and fuel couriers I noticed the most. adjust this feature for ALL craft").
//!
//! The fault it replaces: each craft was culled by its middle and a reach guessed for it, and
//! what it draws away from its middle went with it. The Accumulator's fuel couriers fly hundreds
//! of metres up to the storage ships, but the whole machine, couriers and all, was dropped once a
//! point over its body was 220 m off the screen, so a stream of couriers in the middle of the
//! screen vanished at once as the view passed one place (filmed frame by frame, 21 Dec). A flock's
//! cutters out on trips went the same way once its cloud was 260 m off, and a hauler's refit
//! couriers, coming down from the mother swarm, went with their hauler.
//!
//! How engines do it, and so how it is done here:
//! - **Honest boxes.** A group (a flock, an Accumulator, a hauler) is culled by a box holding
//!   everything it draws (its trips, its couriers' lanes, its legs) plus padding for what moves
//!   inside a frame, never by its middle and a guess. (Unity's visual effect bounds: "if the
//!   bounds are too small, Unity may cull the visual effect even if some of the effect's
//!   particles are still on screen"; Cesium's hierarchical culling: a parent's volume holds its
//!   children's.)
//! - **A margin in pixels, so it holds at every zoom.** The view's box is grown by EDGE_PX screen
//!   pixels turned into metres at this zoom: a craft straddling the edge is drawn whether a pixel
//!   is a quarter metre or eight.
//! - **Regions.** Groups are filed by the cells of a grid their boxes cover (`Regions`), so a
//!   frame looks only at the cells round the view, however big the world gets (spatial hashing:
//!   the whole-planet coverage goal is many thousands of flocks).
//! - **Zoom bands with a buffer.** A detail switch tied to the zoom (`Band`) changes only once
//!   the zoom is a little past its threshold, so hovering on it doesn't flicker (Godot's
//!   visibility ranges' hysteresis).
//!
//! Positions and culls use the same frame's view (the view moves in PreUpdate, everything draws
//! in Update, in screen space with the camera still), so no look-ahead for the pan is needed:
//! what is culled is what that frame's picture would not show.

use crate::view::View;
use bevy::platform::collections::HashMap;

/// The view's box is grown by this many screen pixels each side (in metres at the zoom).
pub use crate::machines::EDGE_PX;

/// A box in the world (metres from the body's middle, +y up). Empty until a point is added.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Default for Aabb {
    fn default() -> Self {
        Aabb::EMPTY
    }
}

impl Aabb {
    pub const EMPTY: Aabb = Aabb { x0: f64::INFINITY, y0: f64::INFINITY, x1: f64::NEG_INFINITY, y1: f64::NEG_INFINITY };

    /// The box round `p`, `r` metres each way.
    pub fn around(p: (f64, f64), r: f64) -> Aabb {
        Aabb { x0: p.0 - r, y0: p.1 - r, x1: p.0 + r, y1: p.1 + r }
    }

    pub fn is_empty(&self) -> bool {
        self.x0 > self.x1 || self.y0 > self.y1
    }

    /// Grown to hold `p`.
    pub fn add(&mut self, p: (f64, f64)) {
        self.x0 = self.x0.min(p.0);
        self.y0 = self.y0.min(p.1);
        self.x1 = self.x1.max(p.0);
        self.y1 = self.y1.max(p.1);
    }

    /// Grown to hold `p` with `r` metres round it.
    pub fn add_r(&mut self, p: (f64, f64), r: f64) {
        self.x0 = self.x0.min(p.0 - r);
        self.y0 = self.y0.min(p.1 - r);
        self.x1 = self.x1.max(p.0 + r);
        self.y1 = self.y1.max(p.1 + r);
    }

    /// Grown to hold `o`.
    pub fn union(&mut self, o: &Aabb) {
        if o.is_empty() {
            return;
        }
        self.x0 = self.x0.min(o.x0);
        self.y0 = self.y0.min(o.y0);
        self.x1 = self.x1.max(o.x1);
        self.y1 = self.y1.max(o.y1);
    }

    /// Grown by `m` metres each side.
    pub fn pad(mut self, m: f64) -> Aabb {
        if !self.is_empty() {
            self.x0 -= m;
            self.y0 -= m;
            self.x1 += m;
            self.y1 += m;
        }
        self
    }

    /// As (left, bottom, right, top), for the loops written on `View::bounds`.
    pub fn ltrb_tuple(&self) -> (f64, f64, f64, f64) {
        (self.x0, self.y0, self.x1, self.y1)
    }

    pub fn overlaps(&self, o: &Aabb) -> bool {
        !self.is_empty() && !o.is_empty() && self.x0 <= o.x1 && self.x1 >= o.x0 && self.y0 <= o.y1 && self.y1 >= o.y0
    }
}

/// This frame's view, grown by the margin: what may show.
#[derive(Clone, Copy, Debug)]
pub struct Cull {
    /// The window's box grown by EDGE_PX at this zoom.
    pub seen: Aabb,
}

impl Cull {
    pub fn new(v: &View) -> Cull {
        let (l, b, r, t) = v.bounds();
        Cull { seen: Aabb { x0: l, y0: b, x1: r, y1: t }.pad(EDGE_PX * v.mpp) }
    }

    /// Whether anything in `bb` may show.
    pub fn sees(&self, bb: &Aabb) -> bool {
        self.seen.overlaps(bb)
    }

    /// Whether a thing drawn at `p`, reaching `r` metres from it, may show.
    pub fn sees_point(&self, p: (f64, f64), r: f64) -> bool {
        p.0 + r >= self.seen.x0 && p.0 - r <= self.seen.x1 && p.1 + r >= self.seen.y0 && p.1 - r <= self.seen.y1
    }

}

/// Groups filed by the grid cells their boxes cover (a spatial hash), so the groups that may show
/// are found from the cells round the view, not by going through every group in the world.
/// A group is filed again only when the cells its box covers change.
pub struct Regions {
    cell: f64,
    cells: HashMap<(i32, i32), Vec<u32>>,
    filed: HashMap<u32, (i32, i32, i32, i32, Aabb)>,
}

impl Default for Regions {
    /// Cells 512 m square.
    fn default() -> Self {
        Regions::new(512.0)
    }
}

impl Regions {
    /// Cells `cell` metres square.
    pub fn new(cell: f64) -> Regions {
        Regions { cell, cells: HashMap::default(), filed: HashMap::default() }
    }

    fn span(&self, bb: &Aabb) -> (i32, i32, i32, i32) {
        let c = |v: f64| (v / self.cell).floor().clamp(-1.0e9, 1.0e9) as i32;
        (c(bb.x0), c(bb.y0), c(bb.x1), c(bb.y1))
    }

    /// File (or refile) group `id` with box `bb` (an empty box takes it out).
    pub fn set(&mut self, id: u32, bb: Aabb) {
        if bb.is_empty() {
            self.remove(id);
            return;
        }
        let s = self.span(&bb);
        if let Some(f) = self.filed.get_mut(&id) {
            if (f.0, f.1, f.2, f.3) == s {
                f.4 = bb;
                return;
            }
        }
        self.remove(id);
        // (A box over a great many cells is a group spread over the world: filed in the cells at
        // its corners' span only up to 64 x 64, else it would cost more than it saves; such a
        // group is kept in a list of its own and always looked at.)
        if (s.2 - s.0) as i64 * (s.3 - s.1) as i64 > 4096 {
            self.cells.entry((i32::MIN, i32::MIN)).or_default().push(id);
        } else {
            for cy in s.1..=s.3 {
                for cx in s.0..=s.2 {
                    self.cells.entry((cx, cy)).or_default().push(id);
                }
            }
        }
        self.filed.insert(id, (s.0, s.1, s.2, s.3, bb));
    }

    pub fn remove(&mut self, id: u32) {
        let Some((x0, y0, x1, y1, _)) = self.filed.remove(&id) else { return };
        let mut drop = |k: (i32, i32)| {
            if let Some(v) = self.cells.get_mut(&k) {
                v.retain(|&g| g != id);
                if v.is_empty() {
                    self.cells.remove(&k);
                }
            }
        };
        if (x1 - x0) as i64 * (y1 - y0) as i64 > 4096 {
            drop((i32::MIN, i32::MIN));
        } else {
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    drop((cx, cy));
                }
            }
        }
    }

    /// Every group whose box may show, each once, in order (callers search it).
    pub fn visible(&self, cull: &Cull) -> Vec<u32> {
        let s = self.span(&cull.seen);
        let n_cells = (s.2 - s.0 + 1) as i64 * (s.3 - s.1 + 1) as i64;
        let mut out: Vec<u32> = Vec::new();
        // (Zoomed far out the view covers more cells than there are groups: then the groups
        // are gone through instead.)
        if n_cells > self.filed.len() as i64 {
            out.extend(self.filed.iter().filter(|(_, f)| cull.sees(&f.4)).map(|(&id, _)| id));
            out.sort_unstable();
            return out;
        }
        let mut push = |ids: &Vec<u32>| {
            for &id in ids {
                if let Some(f) = self.filed.get(&id) {
                    if cull.sees(&f.4) {
                        out.push(id);
                    }
                }
            }
        };
        for cy in s.1..=s.3 {
            for cx in s.0..=s.2 {
                if let Some(ids) = self.cells.get(&(cx, cy)) {
                    push(ids);
                }
            }
        }
        if let Some(ids) = self.cells.get(&(i32::MIN, i32::MIN)) {
            push(ids);
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// A detail switch on the zoom, with a buffer: `fine` while metres a pixel are at most `at`, and
/// it changes over only once the zoom is `buffer` (a share, 0.06 = 6%) past `at`, so a zoom
/// hovering on the threshold doesn't flicker between the two.
pub struct Band {
    pub at: f64,
    pub buffer: f64,
    fine: Option<bool>,
}

impl Band {
    pub const fn new(at: f64, buffer: f64) -> Band {
        Band { at, buffer, fine: None }
    }

    /// Whether the finer detail shows at `mpp` (the band's memory kept).
    pub fn fine(&mut self, mpp: f64) -> bool {
        let f = match self.fine {
            None => mpp <= self.at,
            Some(true) => mpp <= self.at * (1.0 + self.buffer),
            Some(false) => mpp <= self.at * (1.0 - self.buffer),
        };
        self.fine = Some(f);
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(x: f64, y: f64, mpp: f64) -> View {
        View { x, y, mpp, w: 1280.0, h: 720.0 }
    }

    #[test]
    fn margin_scales_with_zoom() {
        let near = Cull::new(&view(0.0, 0.0, 0.25));
        let far = Cull::new(&view(0.0, 0.0, 8.0));
        assert!((near.seen.x1 - (640.0 * 0.25 + EDGE_PX * 0.25)).abs() < 1e-9);
        assert!((far.seen.x1 - (640.0 * 8.0 + EDGE_PX * 8.0)).abs() < 1e-9);
        // A cutter's picture just past the window's edge, still drawn.
        assert!(near.sees_point((640.0 * 0.25 + 1.0, 0.0), 0.0));
    }

    #[test]
    fn a_group_reaching_into_view_is_seen() {
        let c = Cull::new(&view(0.0, 0.0, 1.0));
        // Its middle 900 m off to the right; its couriers' lane reaches back to the middle.
        let mut bb = Aabb::around((900.0, 0.0), 30.0);
        assert!(!c.sees(&bb));
        bb.add_r((100.0, 20.0), 10.0);
        assert!(c.sees(&bb));
    }

    #[test]
    fn regions_find_what_the_view_holds() {
        let mut r = Regions::new(256.0);
        r.set(1, Aabb::around((0.0, 0.0), 10.0));
        r.set(2, Aabb::around((5000.0, 0.0), 10.0));
        let mut long = Aabb::around((5000.0, 5000.0), 10.0);
        long.add((50.0, 50.0));
        r.set(3, long);
        let c = Cull::new(&view(0.0, 0.0, 0.5));
        assert_eq!(r.visible(&c), vec![1, 3]);
        r.set(1, Aabb::around((9000.0, 0.0), 10.0));
        assert_eq!(r.visible(&c), vec![3]);
        r.remove(3);
        assert!(r.visible(&c).is_empty());
        // Zoomed far out: every group in view, by going through them.
        let all = Cull::new(&view(0.0, 0.0, 20.0));
        assert_eq!(r.visible(&all), vec![1, 2]);
    }

    #[test]
    fn band_has_a_buffer() {
        let mut b = Band::new(0.6, 0.06);
        assert!(b.fine(0.6));
        assert!(b.fine(0.62));
        assert!(!b.fine(0.64));
        assert!(!b.fine(0.58));
        assert!(b.fine(0.56));
    }
}
