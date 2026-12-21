//! Tiles: the body cut into squares of 128 x 128 texels, at levels of detail.
//! A tile at level L covers 64·2^L metres a side, one texel per 2^L cells
//! (sampled at the middle of its block). Tiles are built on worker threads,
//! nearest the middle of the view first, and kept in a cache; coarser
//! stand-ins are drawn underneath while finer ones arrive, so the view never
//! shows holes.
//!
//! Where the swarm has changed the ground, a tile reads the running world
//! (briefly holding it; the simulation waits); everywhere else it asks the
//! generator, which needs no lock at all. When the simulation reports that
//! blocks changed, the tiles over them are rebuilt, and the old picture stays
//! up until the new one is ready.
use crate::sim::Shared;
use crate::view::View;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use dft_sim::materials::{MatId, VACUUM};
use dft_sim::planet::Planet;
// (Bevy's maps, with a fast hasher, as fog.rs: the standard one's hashing
// showed in the frame's hot loops; the code review of 14 Dec 2026.)
use bevy::platform::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Tile-building totals for the log (worker threads add to them): builds,
/// nanoseconds building, builds that read the running world, and nanoseconds
/// those spent waiting for it and holding it.
pub static BUILDS: AtomicU64 = AtomicU64::new(0);
pub static BUILD_NS: AtomicU64 = AtomicU64::new(0);
pub static LIVE_READS: AtomicU64 = AtomicU64::new(0);
pub static WAIT_NS: AtomicU64 = AtomicU64::new(0);
pub static HOLD_NS: AtomicU64 = AtomicU64::new(0);

/// Texels across a tile. Bigger tiles mean fewer sprites to draw (each tile
/// is its own draw, and a few hundred of them cost the GPU side more than
/// anything else on screen); smaller ones, less to rebuild per change.
pub const TEX: i64 = 128;
/// How many tiles may be building at once.
const IN_FLIGHT: usize = 48;
/// How many tiles to keep before forgetting the least recently seen.
const KEEP: usize = 2500;
/// The deepest level kept track of.
const LEVELS: usize = 42;
/// How soon a changed tile may be rebuilt again, in seconds (a tile under
/// busy digging would otherwise be rebuilt every frame). Stand-ins are hidden
/// under finer tiles most of the time and wait longer.
const REBUILD_S: f64 = 0.1;
const REBUILD_UNDER_S: f64 = 1.0;
/// Tiles just off screen (built ahead so panning shows no pop) are rebuilt
/// less often while the ground under them keeps changing.
const REBUILD_AHEAD_S: f64 = 0.5;
/// Zoomed out past this many metres a pixel, those waits grow with the zoom
/// (twice as long at twice this, and so on), up to REBUILD_ZOOM_MAX times:
/// a tile's change is a pixel or less there.
const REBUILD_ZOOM_MPP: f64 = 4.0;
const REBUILD_ZOOM_MAX: f64 = 20.0;
/// The atmosphere's floor is a smooth surface over the ground as it stood,
/// sunk by how much matter is missing beneath it: the depth eaten in each
/// direction (from the published heights), averaged over this far either
/// way (m), twice (a soft bell). A shaft or tunnel sinks it a little over a
/// wide stretch rather than pulling a sliver of haze down into it.
const AIR_SMOOTH_M: f64 = 120.0;
/// The haze reaches this far down into eaten ground below its floor (m),
/// thinning out, so a freshly cut cell shows haze rather than a blank hole.
const HAZE_DEEP_M: f64 = 100.0;
/// Whether the tiles paint the atmosphere and its haze (off since 15 Dec,
/// placeholder art to be redesigned).
const AIR_DRAWN: bool = false;
/// The atmosphere thins (its height, depth and strength) as the body is
/// eaten, gone when this share of it is.
const HAZE_GONE_AT: f64 = 0.5;
/// How far past the screen tiles are built ahead: this many screen widths
/// (and heights) of extra ground around the view, half on each side.
const AHEAD_SCREENS: f64 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Key {
    /// Texel size is 2^level cells: negative levels are zoomed in, several
    /// texels to a cell (where blocks show their textures).
    pub level: i8,
    pub ix: i64,
    pub iy: i64,
    /// A stand-in: drawn under finer tiles while they arrive, so it keeps
    /// only ground safely below the surface and never pokes out past it.
    pub under: bool,
}

/// The simulation reports changes in blocks of 2^6 = 64 cells. `touched`
/// and `areas` are kept in those units, by block level (a block level b
/// region is 64 << b cells across); a tile at level l spans TEX << l cells,
/// which is block level l + TILE_TO_BLOCK.
const BLOCK_SHIFT: i64 = 6;
const TILE_TO_BLOCK: i64 = TEX.trailing_zeros() as i64 - BLOCK_SHIFT;

/// Plants are drawn on tiles finer than this level (texels under 16 m).
const FLORA_LEVEL: i8 = 4;

/// Plants sway on tiles this fine or finer (two texels a cell and up): they
/// are left out of the tile's picture and drawn by sway.rs over it.
pub const SWAY_LEVEL: i8 = -1;

/// A plant cell drawn swaying: where it is, its colour, how far it is up
/// its plant (cells), and how it moves.
#[derive(Clone, Copy, Debug)]
pub struct SwayCell {
    pub x: i64,
    pub y: i64,
    pub c: [u8; 3],
    pub h: f32,
    /// 1 sway, 2 ripple, 3 drift (as flora::Motion).
    pub motion: u8,
    pub amp: f32,
    pub leaf: bool,
}

/// Per material: how its cells sway (None: they don't), and whether it is
/// plant tissue at all.
struct SwayTable {
    kind: Vec<Option<(u8, f32, bool, bool)>>,
    tissue: Vec<bool>,
}

fn sway_table(p: &Planet) -> Option<SwayTable> {
    use dft_sim::flora::{Motion, Niche};
    let f = p.flora.as_ref()?;
    let n = p.mats.len();
    let mut t = SwayTable { kind: vec![None; n], tissue: vec![false; n] };
    for sp in &f.species {
        let code = match sp.motion {
            Motion::Rigid => 0,
            Motion::Sway => 1,
            Motion::Ripple => 2,
            Motion::Drift => 3,
        };
        for (k, m) in [sp.stem_m, sp.foliage_m, sp.organ_m, sp.root_m].into_iter().enumerate() {
            if (m as usize) >= n || m == VACUUM {
                continue;
            }
            t.tissue[m as usize] = true;
            // Roots are in the ground: they don't move.
            if code != 0 && k != 3 {
                t.kind[m as usize] = Some((code, sp.sway as f32, sp.niche == Niche::CaveRoof, k == 1));
            }
        }
    }
    Some(t)
}

/// The finest level: 16 texels to a cell.
const FINEST: i8 = -4;

/// Cells a tile at `level` covers across.
fn span_cells(level: i8) -> i64 {
    if level >= 0 { TEX << level } else { TEX >> -level }
}

impl Key {
    pub fn span(&self) -> f64 {
        span_cells(self.level) as f64
    }
    /// The cell rectangle it covers: (x0, x1, y0, y1), ends exclusive.
    fn rect(&self) -> [i64; 4] {
        let s = span_cells(self.level);
        [self.ix * s, self.ix * s + s, self.iy * s, self.iy * s + s]
    }
    /// Whether any direction round the body it covers is marked in `moved`
    /// (one flag per equal slice of the full turn).
    fn faces_moved(&self, moved: &[bool]) -> bool {
        let n = moved.len();
        if n == 0 {
            return false;
        }
        let [x0, x1, y0, y1] = self.rect();
        // Holding the body's centre: every direction.
        if x0 <= 0 && x1 >= 0 && y0 <= 0 && y1 >= 0 {
            return moved.iter().any(|&m| m);
        }
        let tau = std::f64::consts::TAU;
        let mut a: Vec<f64> = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].iter().map(|&(x, y)| (y as f64).atan2(x as f64).rem_euclid(tau)).collect();
        a.sort_by(f64::total_cmp);
        // The smallest arc holding all four corners (it may wrap past 0).
        let mut gap = (a[0] + tau - a[3], 3usize);
        for i in 0..3 {
            if a[i + 1] - a[i] > gap.0 {
                gap = (a[i + 1] - a[i], i);
            }
        }
        let (from, to) = if gap.1 == 3 { (a[0], a[3]) } else { (a[gap.1 + 1], a[gap.1] + tau) };
        let (i0, i1) = ((from / tau * n as f64).floor() as i64 - 1, (to / tau * n as f64).ceil() as i64 + 1);
        (i0..=i1).any(|i| moved[i.rem_euclid(n as i64) as usize])
    }
    /// The 64-cell block it lies in (tiles no bigger than a block).
    fn block(&self) -> (i64, i64) {
        let sh = (BLOCK_SHIFT - span_cells(self.level).trailing_zeros() as i64).max(0);
        (self.ix >> sh, self.iy >> sh)
    }
}

/// What a tile shows now.
enum Shown {
    /// Nothing yet: its first build hasn't finished.
    Pending,
    /// Nothing to draw (all open space).
    Empty,
    Sprite(Entity, Handle<Image>),
}

struct Slot {
    shown: Shown,
    /// A hash of the picture it shows (0: none yet), to skip uploading the
    /// same picture again (see `collect`).
    px_hash: u64,
    task: Option<Task<BuildResult>>,
    /// Its plants drawn swaying (left out of its picture).
    plants: Arc<Vec<SwayCell>>,
    /// It shows some of the backdrop behind eaten ground (redrawn as the
    /// backdrop collapses).
    ghost: bool,
    /// The ground under it changed since its last build started.
    stale: bool,
    /// When its last build started (seconds since the game began), when
    /// the build of the picture it shows now started, and when the ground
    /// under it last changed.
    built_at: f64,
    image_from: f64,
    changed_at: f64,
    /// The last frame the view wanted it.
    seen: u64,
    /// The view stopped wanting it for a while and came back: the ground may
    /// have changed under it unseen, so if it did, its old picture isn't
    /// shown (a stand-in is) until the rebuild lands. A tile the view kept
    /// wanting just keeps its picture until then, so it never blinks.
    away: bool,
    /// Its molten rock, if any (see lava.rs).
    lava: Option<Lava>,
}

impl Tiles {
    /// Tile k's picture and its molten rock, if it has any and is drawn.
    pub fn lava(&self, k: &Key) -> Option<(Handle<Image>, Lava)> {
        let s = self.slots.get(k)?;
        match (&s.shown, s.lava) {
            (Shown::Sprite(_, h), Some(l)) => Some((h.clone(), l)),
            _ => None,
        }
    }
}

#[derive(Resource, Default)]
pub struct Tiles {
    slots: HashMap<Key, Slot>,
    frame: u64,
    building: usize,
    /// Tiles the current view still needs.
    missing: usize,
    /// Tiles the view wants this frame (on screen, stand-ins and the ring
    /// built ahead): the budget never drops below a margin over this, so a
    /// big window doesn't forget tiles it is about to draw again.
    wanted_n: usize,
    level: i8,
    /// The backdrop's current collapse radius (see `collapse_radius`).
    collapse: f64,
    /// The ground's height round the body as last published, and its sweep.
    heights: Option<(u64, Arc<Vec<f32>>)>,
    /// The heights the tiles were last brought up to date with.
    heights_seen: Option<Arc<Vec<f32>>>,
    /// How far the atmosphere has thinned (0 whole, 1 gone), in steps.
    thin: f64,
    /// When each 64-cell block last changed (seconds): zoomed-in tiles, many
    /// to a block, check it rather than being marked one by one.
    block_changed: HashMap<(i64, i64), f64>,
    /// The size past which `block_changed` is next pruned.
    block_prune_at: usize,
    /// A game loaded from a save: the ground may have changed anywhere, so
    /// every tile reads the running world.
    pub all_touched: bool,
    /// Every tile (by level) the swarm has ever changed anything under; the
    /// rest are exactly as generated.
    touched: Vec<HashSet<(i64, i64)>>,
    /// Whole areas emptied at once, noted at the first level where a few
    /// tiles cover them: every finer tile inside counts as touched.
    areas: Vec<HashSet<(i64, i64)>>,
    /// Rebuilt pictures held back until the rest of the wave is in (see
    /// `collect`): each tile, what its build gave, and when it started.
    held: Vec<(Key, BuildResult, f64)>,
    /// The tiles on screen still to come in for the wave held, and when
    /// it started.
    wave: HashSet<Key>,
    wave_at: f64,
}

/// What a tile's build gives (see `build`).
type BuildResult = Option<Built>;

/// A tile's picture as its worker made it, with what the main thread needs
/// of it worked out there too: its hash (to skip uploading the same picture)
/// and its lava. (Worked out on the main thread, a wave of tiles after a big
/// blast arriving at once took up to 7 ms of one frame; 15 Dec.)
struct Built {
    px: Vec<u8>,
    ghost: bool,
    plants: Vec<SwayCell>,
    hash: u64,
    lava: Option<Lava>,
}

/// The longest a rebuilt picture is held back for the rest of its wave (s).
const WAVE_MAX_S: f64 = 0.5;

impl Tiles {
    /// Everything the view needs is drawn and up to date.
    pub fn settled(&self) -> bool {
        self.building == 0 && self.missing == 0 && self.held.is_empty()
    }

    /// For the dev panel: tiles kept, tiles building, the level drawn.
    pub fn counts(&self) -> (usize, usize, i8) {
        (self.slots.len(), self.building, self.level)
    }

    /// Whether the tile drawn over cell (x, y) at the level on screen shows a
    /// picture whose build started after `t` (seconds since the game began,
    /// as `Time`), with nothing changed under it since (see live.rs).
    pub fn fresh_since(&self, x: i64, y: i64, t: f64) -> bool {
        let s = span_cells(self.level);
        let k = Key { level: self.level, ix: x.div_euclid(s), iy: y.div_euclid(s), under: false };
        self.slots.get(&k).is_some_and(|sl| matches!(sl.shown, Shown::Sprite(..)) && sl.image_from > t && !sl.stale && sl.task.is_none())
    }

    /// What a picture of the ground is painted with (see `build_area`): the
    /// backdrop's collapse, the ground's heights, how thin the atmosphere.
    pub fn paint_params(&self) -> (f64, Option<Arc<Vec<f32>>>, f64) {
        (self.collapse, self.heights.as_ref().map(|h| h.1.clone()), self.thin)
    }

    /// Forget every tile (a new body).
    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, s) in self.slots.drain() {
            if let Shown::Sprite(e, _) = s.shown {
                commands.entity(e).despawn();
            }
        }
        *self = Tiles::default();
    }

    fn is_touched(&self, k: Key) -> bool {
        if self.all_touched {
            return true;
        }
        if self.touched.is_empty() {
            return false;
        }
        // (In block units: a tile no bigger than a block, by its block.)
        let b = k.level as i64 + TILE_TO_BLOCK;
        let (l, ix, iy) = if b <= 0 { (0usize, k.block().0, k.block().1) } else { (b as usize, k.ix, k.iy) };
        if l >= LEVELS {
            return false;
        }
        self.touched[l].contains(&(ix, iy)) || (l..LEVELS).any(|a| self.areas[a].contains(&(ix >> (a - l), iy >> (a - l))))
    }

    /// Take what the simulation says changed: note it, and mark the tiles over it.
    fn changed(&mut self, blocks: HashSet<(i64, i64)>, rects: Vec<[i64; 4]>, fine: HashSet<(i64, i64)>, now: f64) {
        if self.touched.is_empty() {
            self.touched = vec![HashSet::new(); LEVELS];
            self.areas = vec![HashSet::new(); LEVELS];
        }
        // Zoomed-in tiles: only those over 8 x 8-cell squares whose cells
        // actually changed in the screen's copy are redrawn (marking every
        // tile in a changed 64-cell block redrew dozens for each cell cut).
        for (sx, sy) in fine {
            let (cx, cy) = (sx * 8, sy * 8);
            for l in FINEST..0 {
                let span = span_cells(l);
                let at = (cx.div_euclid(span), cy.div_euclid(span));
                for under in [false, true] {
                    if let Some(s) = self.slots.get_mut(&Key { level: l, ix: at.0, iy: at.1, under }) {
                        s.stale = true;
                        s.changed_at = now;
                    }
                }
            }
        }
        // (Only a zoomed-in tile's picture older than a change matters (see
        // `show`): changes older than every such picture are let go. Kept,
        // it gained a record for every block ever changed: the code review
        // of 14 Dec 2026.)
        if self.block_changed.len() > self.block_prune_at.max(200_000) {
            let oldest = self.slots.iter().filter(|(k, _)| k.level < 0).map(|(_, s)| s.image_from).fold(f64::INFINITY, f64::min);
            self.block_changed.retain(|_, t| *t > oldest);
            self.block_prune_at = 2 * self.block_changed.len();
        }
        for (bx, by) in blocks {
            self.block_changed.insert((bx, by), now);
            for l in 0..LEVELS {
                let at = (bx >> l, by >> l);
                self.touched[l].insert(at);
                // The tile at this block level (zoomed-in ones are marked
                // from the finer squares above).
                let tl = l as i64 - TILE_TO_BLOCK;
                if tl < 0 {
                    continue;
                }
                for under in [false, true] {
                    if let Some(s) = self.slots.get_mut(&Key { level: tl as i8, ix: at.0, iy: at.1, under }) {
                        s.stale = true;
                        s.changed_at = now;
                    }
                }
            }
        }
        for r in rects {
            for (k, s) in self.slots.iter_mut() {
                let [x0, x1, y0, y1] = k.rect();
                if r[0] < x1 && x0 < r[1] && r[2] < y1 && y0 < r[3] {
                    s.stale = true;
                    s.changed_at = now;
                }
            }
            // The first level where at most 2 x 2 tiles cover it.
            let tiles_at = |l: usize| (((r[1] - 1) >> (6 + l)) - (r[0] >> (6 + l)) + 1, ((r[3] - 1) >> (6 + l)) - (r[2] >> (6 + l)) + 1);
            let mut lr = 0;
            while lr + 1 < LEVELS && { let (a, b) = tiles_at(lr); a > 2 || b > 2 } {
                lr += 1;
            }
            for l in lr..LEVELS {
                for iy in (r[2] >> (6 + l))..=((r[3] - 1) >> (6 + l)) {
                    for ix in (r[0] >> (6 + l))..=((r[1] - 1) >> (6 + l)) {
                        if l == lr {
                            self.areas[l].insert((ix, iy));
                        }
                        self.touched[l].insert((ix, iy));
                    }
                }
            }
        }
    }
}

#[derive(Component)]
pub struct Tile(pub Key);

pub struct TilesPlugin;

impl Plugin for TilesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tiles>().init_resource::<crate::sway::Shown>().add_systems(Update, (take_changes, request, collect, place, crate::sway::draw).chain());
    }
}

/// The finest level worth drawing at this zoom: a texel at least 3/4 of a
/// pixel (sharp, so detail doesn't arrive in visible jumps while zooming).
pub fn level_for(mpp: f64) -> i8 {
    let mut l = FINEST;
    while 2f64.powi(l as i32) < mpp * 0.75 && l < 40 {
        l += 1;
    }
    l
}

/// The coarsest level: one tile covers the whole body.
fn top_level(p: &Planet) -> i8 {
    let d = 2.0 * (p.max_radius + p.spec.atmosphere_m);
    let mut l = 0i8;
    while ((TEX << l) as f64) < d && l < 40 {
        l += 1;
    }
    l
}

fn keys_in_view(view: &View, level: i8, margin: i64, under: bool) -> Vec<Key> {
    let s = span_cells(level) as f64;
    let (l, b, r, t) = view.bounds();
    let (x0, x1) = ((l / s).floor() as i64 - margin, (r / s).floor() as i64 + margin);
    let (y0, y1) = ((b / s).floor() as i64 - margin, (t / s).floor() as i64 + margin);
    let mut out = Vec::with_capacity(((x1 - x0 + 1) * (y1 - y0 + 1)) as usize);
    for iy in y0..=y1 {
        for ix in x0..=x1 {
            out.push(Key { level, ix, iy, under });
        }
    }
    // Nearest the middle of the view first.
    let (cx, cy) = (view.x / s - 0.5, view.y / s - 0.5);
    out.sort_by(|a, b| {
        let da = (a.ix as f64 - cx).powi(2) + (a.iy as f64 - cy).powi(2);
        let db = (b.ix as f64 - cx).powi(2) + (b.iy as f64 - cy).powi(2);
        da.total_cmp(&db)
    });
    out
}

/// Build a tile's pixels (RGBA, top row first), or None if it's all empty
/// space. `live`: the running world, read where the swarm has been.
fn build(p: &Planet, k: Key, live: Option<Arc<Shared>>, collapse: f64, heights: Option<Arc<Vec<f32>>>, thin: f64) -> Option<(Vec<u8>, bool, Vec<SwayCell>)> {
    let t0 = std::time::Instant::now();
    let r = build_inner(p, k, live, collapse, heights.as_deref().map(|v| v.as_slice()), thin);
    BUILDS.fetch_add(1, Relaxed);
    BUILD_NS.fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    r
}

/// How a cell with a look is coloured, as the sapper proving ground colours
/// what a blast leaves: cracks dark; pieces held together a little dark;
/// rubble a little darker, block by block; rock baked short of melting
/// changed (limestone burned to quicklime, sandstone glassy green, the rest
/// reddened and darkened); melt glowing; melt cooled to glass, near black
/// (green from sandstone).
fn look_tint(p: &Planet, m: MatId, c: [u8; 3], look: u8, cx: i64, cy: i64) -> [u8; 3] {
    use dft_sim::world::Look;
    let f = |c: [u8; 3], k: f32| [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8];
    let mix = |a: [u8; 3], b: [f32; 3], t: f32| [(a[0] as f32 + (b[0] - a[0] as f32) * t) as u8, (a[1] as f32 + (b[1] - a[1] as f32) * t) as u8, (a[2] as f32 + (b[2] - a[2] as f32) * t) as u8];
    let comp = &p.mats.get(m).composition;
    let share = |e: &str| comp.get(e).copied().unwrap_or(0.0);
    let n = dft_sim::noise::unit(dft_sim::noise::hash(0x10C, cx, cy, 3)) as f32;
    // (DFT_LOOKS=1: each look in a loud colour of its own, to see which
    // marks are where: cracked magenta, held green, rubble blue, baked
    // yellow, molten cyan, glass red.)
    if dft_sim::flag!("DFT_LOOKS") {
        return match look {
            Look::CRACKED => [255, 0, 255],
            Look::HELD => [0, 255, 0],
            Look::RUBBLE => [0, 128, 255],
            Look::BAKED => [255, 255, 0],
            Look::MELT => [0, 255, 255],
            Look::GLASS => [255, 0, 0],
            Look::SCORCHED => [255, 128, 0],
            _ => c,
        };
    }
    match look {
        // (A step darker, not near black: crowded beside a blast's column,
        // near-black crack marks stood as streaks through the rock: 4 Dec.)
        Look::CRACKED => f(c, 0.62),
        Look::HELD => f(c, 0.82),
        Look::RUBBLE => f(c, 0.75 + 0.25 * n),
        // Scorched by a blast's flash: charred toward a warm near-black, in
        // patches.
        Look::SCORCHED => mix(f(c, 0.55 + 0.2 * n), [34.0, 26.0, 22.0], 0.45),
        Look::BAKED => {
            // (Limestone burned toward quicklime: paler and warmer, not
            // near white. Mixed 85% toward quicklime's white, a blast's
            // baked rubble stood as white specks and blocks all through the
            // rock, glaring under its flash: Benjamin, 4 Dec.)
            let b = if share("Ca") > 0.15 {
                mix(c, [196.0, 186.0, 168.0], 0.4)
            } else if share("Si") > 0.38 {
                mix(c, [150.0, 176.0, 150.0], 0.6)
            } else {
                [(c[0] as f32 * 0.85 + 12.0).min(255.0) as u8, (c[1] as f32 * 0.68) as u8, (c[2] as f32 * 0.66) as u8]
            };
            f(b, 0.9 + 0.2 * n)
        }
        Look::MELT => {
            let k = 0.85 + 0.15 * n;
            [(255.0 * k) as u8, (150.0 * k) as u8, (55.0 * k) as u8]
        }
        Look::GLASS => {
            let g = if share("Si") > 0.38 && share("Ca") < 0.1 && share("Fe") < 0.05 { [96.0, 140.0, 116.0] } else { [30.0, 28.0, 36.0] };
            f(mix(c, g, 0.85), 0.85 + 0.3 * n)
        }
        _ => c,
    }
}

/// The backdrop's collapse: as the body is eaten, the ghost of what was
/// there crumbles away from the outside in, in blocky debris, so a body
/// eaten whole leaves only the stars. `collapse` is the radius it has
/// shrunk to (metres); the band it crumbles over is a share of the body.
const CRUMBLE: f64 = 0.12;

/// Draw the ghost backdrop behind eaten ground (off for now: it doesn't
/// match the ground's sharpness; eaten ground shows the starfield). See
/// "Backdrop behind eaten ground" in ROADMAP.md.
const GHOST: bool = false;

/// The ghost's radius when `eaten` (0 to 1) of the body is gone, in steps
/// (tiles are redrawn only when it moves a step).
pub fn collapse_radius(p: &Planet, eaten: f64) -> f64 {
    let full = p.max_radius * (1.0 + CRUMBLE);
    let r = full * (1.0 - eaten.clamp(0.0, 1.0)).sqrt();
    (r / full * 400.0).ceil() / 400.0 * full
}

/// The alpha marking a texel as molten rock (lava.rs draws it alive; at
/// 254 the picture alone looks the same).
pub const LAVA_ALPHA: u8 = 254;

/// A tile's molten rock, where it is: the tile cut into LAVA_MASK x
/// LAVA_MASK squares, bottom row first, each the number of its texels molten
/// (of 64), for the light it gives (lava.rs).
#[derive(Clone, Copy, Debug)]
pub struct Lava {
    pub mask: [u8; LAVA_MASK * LAVA_MASK],
}

/// Squares a side in a tile's lava mask (8 x 8 texels each).
pub const LAVA_MASK: usize = 16;

fn lava_of(px: &[u8]) -> Option<Lava> {
    let mut n = 0usize;
    let mut mask = [0u8; LAVA_MASK * LAVA_MASK];
    let per = TEX as usize / LAVA_MASK;
    for (o, rgba) in px.chunks_exact(4).enumerate() {
        if rgba[3] == LAVA_ALPHA {
            n += 1;
            let (i, j) = (o % TEX as usize, TEX as usize - 1 - o / TEX as usize);
            mask[(j / per) * LAVA_MASK + i / per] += 1;
        }
    }
    if n == 0 {
        return None;
    }
    Some(Lava { mask })
}

/// The air's most see-through strength, at the ground (it was 0.55; Benjamin,
/// 26 Nov: the sky a bit darker and more varied).
const AIR_ALPHA: f64 = 0.42;

/// How strongly the body's air is drawn over the open sky (0 clear, up to about 0.5 for thick air),
/// as the tiles draw it (the body whole): what the smoke's night values follow (smoke/mod.rs).
/// 0 while the air isn't drawn (since 15 Dec).
pub fn air_alpha(p: &dft_sim::planet::Planet) -> f64 {
    if !AIR_DRAWN || p.spec.atmosphere_m <= 0.0 {
        return 0.0;
    }
    let density = (1.0 + 0.25 * (p.spec.atmosphere_m.max(1.0) / 600.0).log10()).clamp(0.75, 1.3);
    AIR_ALPHA * density
}

/// One texel of air at (x, y), `r` from the centre and a share `t` of the
/// way up the atmosphere: denser near the ground and thinning faster with
/// height (the sky above goes toward space), in haze layers lying along the
/// ground (`layers`: how much they vary), lighter low down where it
/// scatters the light, deeper in colour higher up.
fn air(p: &dft_sim::planet::Planet, x: f64, y: f64, r: f64, t: f64, faint: f64, layers: f64) -> [u8; 4] {
    let along = y.atan2(x) * r;
    let fall = (1.0 - t).max(0.0).powf(1.7);
    let n1 = dft_sim::noise::value(0xA17, along / 220.0, r / 45.0);
    let n2 = dft_sim::noise::value(0xA18, along / 70.0, r / 14.0);
    let v = (1.0 + layers * ((n1 - 0.5) * 1.4 + (n2 - 0.5) * 0.5)).max(0.0);
    let a = (faint * fall * v).clamp(0.0, 0.9);
    let c = p.palette.atmosphere;
    let lift = 0.18 * (1.0 - t) - 0.12 * t;
    let ch = |k: u8| {
        let k = k as f64;
        (if lift >= 0.0 { k + (255.0 - k) * lift } else { k * (1.0 + lift) }).clamp(0.0, 255.0) as u8
    };
    [ch(c[0]), ch(c[1]), ch(c[2]), (a * 255.0) as u8]
}

/// The atmosphere's floor in each published direction (see AIR_SMOOTH_M),
/// from the ground's published heights `h`.
fn air_floor(p: &Planet, h: &[f32]) -> Vec<f32> {
    let n = h.len();
    if n == 0 {
        return Vec::new();
    }
    let tau = std::f64::consts::TAU;
    let ground: Vec<f64> = (0..n).map(|i| {
        let a = tau * i as f64 / n as f64;
        p.surface_radius(a.cos(), a.sin())
    }).collect();
    let mut d: Vec<f64> = (0..n).map(|i| (ground[i] - h[i] as f64).max(0.0)).collect();
    let arc = tau * p.max_radius / n as f64;
    let w = ((AIR_SMOOTH_M / arc.max(1e-6)).round() as usize).clamp(0, (n - 1) / 2);
    if w > 0 {
        for _ in 0..2 {
            let mut out = vec![0.0; n];
            let mut sum: f64 = (0..=2 * w).map(|j| d[(j + n - w) % n]).sum();
            for (i, o) in out.iter_mut().enumerate() {
                *o = sum / (2 * w + 1) as f64;
                sum += d[(i + w + 1) % n] - d[(i + n - w) % n];
            }
            d = out;
        }
    }
    // (No higher than the ground there: smoothed over AIR_SMOOTH_M, a blast's
    // crater narrower than that was filled with haze in the shape of the
    // ground it threw out, a pale ghost of the old hill over it for good;
    // Benjamin's review, 7 Dec.)
    (0..n).map(|i| ((ground[i] - d[i]) as f32).min(h[i])).collect()
}

fn build_inner(p: &Planet, k: Key, live: Option<Arc<Shared>>, collapse: f64, heights: Option<&[f32]>, thin: f64) -> Option<(Vec<u8>, bool, Vec<SwayCell>)> {
    let span = span_cells(k.level);
    build_area(p, Area { level: k.level, x0: k.ix * span, y0: k.iy * span, span, tex: TEX, under: k.under, sway: true, hide: None, no_air: false }, live, collapse, heights, thin)
}

/// A square of ground to paint (see `build_area`): its level (texels a
/// texel's side in cells is 2^level), its corner and side (cells), its
/// texels a side, whether it is a stand-in (deep ground only), whether
/// swaying plants are left out (drawn apart by sway.rs), and cells to paint
/// as open space whatever the ground holds (ground on its way somewhere:
/// see live.rs).
pub struct Area<'a> {
    pub level: i8,
    pub x0: i64,
    pub y0: i64,
    pub span: i64,
    pub tex: i64,
    pub under: bool,
    pub sway: bool,
    pub hide: Option<&'a HashMap<(i64, i64), u32>>,
    /// The open air left clear (live.rs: laid over a tile that already has
    /// its haze, it was hazed twice, a pale square in the sky).
    pub no_air: bool,
}

/// Paints a square of ground (a tile, or one of live.rs's squares: the same
/// colouring for both, so they match), RGBA, top row first.
/// Each material's texture kind, and whether it is molten rock (a liquid
/// that freezes well above room heat: marked in the picture, alpha
/// LAVA_ALPHA, for lava.rs to draw alive over it), cached for the planet.
fn mat_kinds(p: &Planet) -> (Arc<Vec<dft_sim::texture::Kind>>, Arc<Vec<bool>>) {
    type Cache = Option<(usize, usize, Arc<Vec<dft_sim::texture::Kind>>, Arc<Vec<bool>>)>;
    static CACHE: std::sync::Mutex<Cache> = std::sync::Mutex::new(None);
    // (By the materials themselves, not the planet's place in memory: a new
    // body made where an old one was freed would have taken its kinds; the
    // art and performance critics, 11 Dec.)
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for m in &p.mats.list {
            m.name.hash(&mut h);
        }
        (h.finish() as usize, p.mats.list.len())
    };
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((a, n, k, h)) = c.as_ref() {
        if (*a, *n) == key {
            return (k.clone(), h.clone());
        }
    }
    let k = Arc::new(dft_sim::texture::kinds(&p.mats));
    let h: Arc<Vec<bool>> = Arc::new(p.mats.list.iter().map(|m| m.state == dft_sim::materials::State::Liquid && m.freezes_at_k.is_some_and(|f| f > 500.0)).collect());
    *c = Some((key.0, key.1, k.clone(), h.clone()));
    (k, h)
}

pub fn build_area(p: &Planet, area: Area, live: Option<Arc<Shared>>, collapse: f64, heights: Option<&[f32]>, thin: f64) -> Option<(Vec<u8>, bool, Vec<SwayCell>)> {
    use dft_sim::texture::{self as tx, Sides};
    let Area { level, x0, y0, span, tex, under, sway, hide, no_air } = area;
    // Texel size in cells, and texels per cell.
    let s = 2f64.powi(level as i32);
    let ppc = 1.0 / s;
    // Skip tiles wholly beyond the atmosphere.
    let reach = p.max_radius + p.spec.atmosphere_m + 2.0;
    let near_x = 0f64.clamp(x0 as f64, (x0 + span) as f64);
    let near_y = 0f64.clamp(y0 as f64, (y0 + span) as f64);
    if near_x * near_x + near_y * near_y > reach * reach {
        return None;
    }
    // (Each material's texture kind, and whether it is molten rock, worked
    // out once a planet: worked out again for every square built, by the
    // materials' names (dozens of substring searches each), they were a
    // sixth of the drawing threads' time while a fissure's ground moved;
    // performance sub-milestone, 10 Dec.)
    let (kinds, hot) = mat_kinds(p);
    let (kinds, hot) = (&kinds[..], &hot[..]);
    // The cells this tile needs: one per texel when zoomed out (sampled at the
    // middle of its block); when zoomed in, every cell it covers and a ring
    // around (the bevels look at neighbours).
    let fine = level < 0;
    let (gx0, gy0, gn) = if fine { (x0 - 1, y0 - 1, span + 2) } else { (0, 0, tex) };
    let cell_of = |i: i64, j: i64| -> (i64, i64) {
        if fine { (gx0 + i, gy0 + j) } else { (x0 + i * (1i64 << level) + (1i64 << level) / 2, y0 + j * (1i64 << level) + (1i64 << level) / 2) }
    };
    // What the swarm has changed, from the screen's own copy of the dug
    // ground (never the running world: drawing doesn't wait on it).
    let mut looks: Vec<u8> = Vec::new();
    let stored: Option<Vec<Option<MatId>>> = live.map(|live| {
        let tw = std::time::Instant::now();
        let mirror = live.mirror.read();
        let th = std::time::Instant::now();
        let mut v = Vec::with_capacity((gn * gn) as usize);
        for j in 0..gn {
            for i in 0..gn {
                let (x, y) = cell_of(i, j);
                // (Ground on its way somewhere is painted as open space: it
                // is drawn moving, apart.)
                v.push(if hide.is_some_and(|h| h.contains_key(&(x, y))) { Some(VACUUM) } else { mirror.get(x, y) });
            }
        }
        // A blast's marks on the cells (see dft_sim::world::Look).
        let mut any = false;
        let (ax, ay) = cell_of(0, 0);
        let (bx, by) = cell_of(gn - 1, gn - 1);
        mirror.looks_in(ax, bx, ay, by, |_, _| any = true);
        if any {
            looks = vec![0; (gn * gn) as usize];
            for j in 0..gn {
                for i in 0..gn {
                    let (x, y) = cell_of(i, j);
                    looks[(j * gn + i) as usize] = mirror.look(x, y);
                }
            }
        }
        drop(mirror);
        LIVE_READS.fetch_add(1, Relaxed);
        WAIT_NS.fetch_add((th - tw).as_nanos() as u64, Relaxed);
        HOLD_NS.fetch_add(th.elapsed().as_nanos() as u64, Relaxed);
        v
    });
    // Far out (texels of 16 m and more) plants are smaller than a texel:
    // leave them out rather than grow every forest on the body to draw them.
    let coarse = level >= FLORA_LEVEL;
    let mut cells = Vec::with_capacity((gn * gn) as usize);
    for j in 0..gn {
        for i in 0..gn {
            let (x, y) = cell_of(i, j);
            cells.push(stored.as_ref().and_then(|v| v[(j * gn + i) as usize]).unwrap_or_else(|| if coarse { p.base_material(x, y) } else { p.material(x, y) }));
        }
    }
    // A cell by world position (fine tiles only: the grid holds them all).
    let at = |cx: i64, cy: i64| -> MatId { cells[((cy - gy0) * gn + (cx - gx0)) as usize] };
    // Plants that sway are drawn apart, over the tile.
    let swaying = if sway && fine && level <= SWAY_LEVEL && !under { sway_table(p) } else { None };
    let mut plants = Vec::new();
    if let Some(tab) = &swaying {
        let inside = |x: i64, y: i64| x >= gx0 && x < gx0 + gn && y >= gy0 && y < gy0 + gn;
        for cy in y0..y0 + span {
            for cx in x0..x0 + span {
                let m = at(cx, cy);
                let Some((motion, amp, hang, leaf)) = tab.kind[m as usize] else { continue };
                // How far up its plant: plant cells between it and its ground.
                let (fx, fy) = (cx as f64 + 0.5, cy as f64 + 0.5);
                let r = (fx * fx + fy * fy).sqrt().max(1e-9);
                let st = |u: f64| if u > 0.38 { 1 } else if u < -0.38 { -1 } else { 0 };
                let (mut bx, mut by) = (-st(fx / r), -st(fy / r));
                if hang {
                    (bx, by) = (-bx, -by);
                }
                let (mut qx, mut qy, mut h) = (cx, cy, 0);
                while h < 64 {
                    qx += bx;
                    qy += by;
                    let q = if inside(qx, qy) { at(qx, qy) } else { p.material(qx, qy) };
                    if !tab.tissue.get(q as usize).copied().unwrap_or(false) {
                        break;
                    }
                    h += 1;
                }
                let ground = p.surface_radius(fx / r, fy / r);
                let c0 = dft_sim::render::colour_at(p, m, cx, cy, ground);
                let c = tx::texel(kinds.get(m as usize).copied().unwrap_or(tx::Kind::Rock), c0, cx, cy, 0.5, 0.5, ppc, Sides::default());
                plants.push(SwayCell { x: cx, y: cy, c, h: h as f32, motion, amp, leaf });
            }
        }
    }
    let sways = |m: MatId| swaying.as_ref().is_some_and(|t| t.kind[m as usize].is_some());
    let mut ghosts: HashMap<(i64, i64), [u8; 3]> = HashMap::new();
    let mut ghost = |g: (i64, i64)| *ghosts.entry(g).or_insert_with(|| tx::ghost(p, g.0 + 1, g.1 + 1));
    let gm = tx::GHOST_M;
    // The atmosphere as the body is eaten: lower, shallower and fainter.
    let whole = 1.0 - thin;
    // (Not drawn since 15 Dec: Benjamin, "maybe just drop haze and
    // atmosphere entirely and we'll redesign them later. it was all
    // placeholder art in the first place." The open air is left clear;
    // AIR_DRAWN brings the old look back.)
    let atm = if AIR_DRAWN { p.spec.atmosphere_m * whole } else { 0.0 };
    // (`deep` also says how far below the old floor eaten ground still
    // counts as open sky, not a cave: kept with the haze off, or every
    // eaten cell drew as a dark cave, grey blocks where the cutters dug;
    // 15 Dec, filmed.)
    let deep = HAZE_DEEP_M * whole;
    // (Thicker air is denser: the Dev planet's 600 m as it was, a hothouse's
    // 6 km murkier. Its layers stand out more with glamour.)
    let density = (1.0 + 0.25 * (p.spec.atmosphere_m.max(1.0) / 600.0).log10()).clamp(0.75, 1.3);
    let faint = AIR_ALPHA * whole.sqrt() * density;
    let layers = 0.25 + 0.5 * p.spec.glamour.unwrap_or(0.0).clamp(0.0, 1.0);
    let band = CRUMBLE * p.max_radius;
    let debris = (p.max_radius / 300.0).max(2.0);
    let mut has_ghost = false;
    let mut px = vec![0u8; (tex * tex * 4) as usize];
    for row in 0..tex {
        let j = tex - 1 - row;
        for i in 0..tex {
            // The texel's middle, in cells, and the cell it falls in.
            let (x, y) = if fine { (x0 as f64 + (i as f64 + 0.5) * s, y0 as f64 + (j as f64 + 0.5) * s) } else {
                let c = cell_of(i, j);
                (c.0 as f64 + 0.5, c.1 as f64 + 0.5)
            };
            let (cx, cy) = (x.floor() as i64, y.floor() as i64);
            let (u, v) = (x - cx as f64, y - cy as f64);
            let m = if fine { at(cx, cy) } else { cells[(j * tex + i) as usize] };
            // (A swaying plant is drawn over the tile: here, what's behind it.)
            let m = if sways(m) { VACUUM } else { m };
            // A pinhole: an open cell with ground on all four sides (a gap a
            // cell wide in a blast's rubble), drawn as a dark gap in the
            // ground round it, not as the air. (As the air's haze, a blast's
            // rubble was speckled pale all through, glaring white under its
            // flash: "little checkerboards of white blocks underground",
            // Benjamin, 4 Dec. Tunnels and caves, wider, keep their haze.)
            let (m, pin) = if m == VACUUM && !under {
                let n4 = if fine {
                    [at(cx + 1, cy), at(cx - 1, cy), at(cx, cy + 1), at(cx, cy - 1)]
                } else {
                    let g = |ii: i64, jj: i64| if ii >= 0 && jj >= 0 && ii < tex && jj < tex { cells[(jj * tex + ii) as usize] } else { VACUUM };
                    [g(i + 1, j), g(i - 1, j), g(i, j + 1), g(i, j - 1)]
                };
                if n4.iter().all(|&q| q != VACUUM && !sways(q)) { (n4[0], true) } else { (m, false) }
            } else {
                (m, false)
            };
            let o = ((row * tex + i) * 4) as usize;
            let (fx, fy) = (cx as f64 + 0.5, cy as f64 + 0.5);
            let r = (fx * fx + fy * fy).sqrt().max(1e-9);
            let ground = p.surface_radius(fx / r, fy / r);
            // A stand-in leaves the outermost layer clear: only texels wholly
            // below the ground (with a texel's margin for rough relief) and
            // outside craters are drawn, and only solid ground.
            if under && (r + 2.0 * s.max(1.0) > ground || p.in_crater(fx, fy) || m == VACUUM) {
                continue;
            }
            let rgba: [u8; 4] = if m == VACUUM {
                // The ground as it stands now: where the swarm has eaten it
                // well down, the top of what's left (so the atmosphere sinks
                // with it instead of hanging as a halo over nothing).
                let now = match heights {
                    Some(h) if !h.is_empty() => {
                        let nh = h.len();
                        let t = (fy.atan2(fx).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * nh as f64;
                        let i = t.floor() as usize % nh;
                        let f = t - t.floor();
                        let top = h[i] as f64 * (1.0 - f) + h[(i + 1) % nh] as f64 * f;
                        top
                    }
                    _ => ground,
                };
                // (Redrawn when the ground's height is next published.)
                if r < ground + atm {
                    has_ghost = true;
                }
                // (Haze reaches `deep` below the floor: eaten ground there
                // is hazy, not a hole.)
                let below = now - r;
                let underground = below > deep && !p.in_crater(fx, fy);
                if no_air && !underground {
                    continue;
                }
                if !underground && below > 0.0 && !p.in_crater(fx, fy) {
                    if atm <= 0.0 || deep <= 0.0 {
                        continue;
                    }
                    let u = (1.0 - below / deep).clamp(0.0, 1.0);
                    let a = faint * u * u * (3.0 - 2.0 * u);
                    let c = p.palette.atmosphere;
                    px[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], (a * 255.0) as u8]);
                    continue;
                }
                // The ghost crumbles at the collapse's edge: each block of
                // debris holds on until the edge passes its own depth.
                let hold = if underground {
                    let n = dft_sim::noise::unit(dft_sim::noise::hash(0xC011, (x / debris).floor() as i64, (y / debris).floor() as i64, 3));
                    let global = (collapse - r - band * n) / band;
                    // It also crumbles away where the ground above it has
                    // been eaten down: only what still lies under ground
                    // left standing (tunnels, caves) keeps its ghost.
                    let local = match heights {
                        Some(h) if !h.is_empty() => {
                            let nh = h.len();
                            let t = (fy.atan2(fx).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * nh as f64;
                            let i = t.floor() as usize % nh;
                            let f = t - t.floor();
                            let top = h[i] as f64 * (1.0 - f) + h[(i + 1) % nh] as f64 * f;
                            let lb = (4.0 * debris).max(8.0);
                            (top - r - lb * n) / lb
                        }
                        _ => f64::INFINITY,
                    };
                    global.min(local)
                } else {
                    -1.0
                };
                if underground && !GHOST {
                    // Eaten ground shows the stars behind it.
                    continue;
                }
                if underground && hold <= 0.0 {
                    has_ghost = true;
                    continue;
                }
                if underground {
                    has_ghost = true;
                    // Eaten ground (or a buried void): the dim ghost of the
                    // rock that was there, scored with the swarm's drill marks.
                    let c = if ppc < 0.5 {
                        let g = ghost((cx.div_euclid(gm) * gm, cy.div_euclid(gm) * gm));
                        if g == tx::VOID && p.material(cx, cy) != VACUUM { tx::ghost(p, cx, cy) } else { g }
                    } else {
                        let (gi, gj) = ((x / gm as f64 - 0.5).floor() as i64, (y / gm as f64 - 0.5).floor() as i64);
                        let mut four = [[0u8; 3]; 4];
                        for (q, (di, dj)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
                            four[q] = ghost(((gi + di) * gm, (gj + dj) * gm));
                        }
                        // Along the old surface, a ghost block can fall in
                        // open space: use this cell's own ghost there.
                        if four.contains(&tx::VOID) && p.material(cx, cy) != VACUUM {
                            let fill = tx::ghost(p, cx, cy);
                            for q in four.iter_mut().filter(|q| **q == tx::VOID) {
                                *q = fill;
                            }
                        }
                        let mut c = tx::backdrop(four, x, y);
                        // Ground standing over the gap casts a shadow into it.
                        if fine && ppc >= 4.0 {
                            let e = (2.5 / ppc).max(0.15);
                            let mut f = 1.0;
                            if v > 1.0 - e && at(cx, cy + 1) != VACUUM {
                                f *= 0.55;
                            }
                            if u < e && at(cx - 1, cy) != VACUUM {
                                f *= 0.75;
                            }
                            if u > 1.0 - e && at(cx + 1, cy) != VACUUM {
                                f *= 0.75;
                            }
                            c = [(c[0] as f64 * f) as u8, (c[1] as f64 * f) as u8, (c[2] as f64 * f) as u8];
                        }
                        c
                    };
                    // Darker toward the crumbling edge.
                    let f = 0.45 + 0.55 * hold.min(1.0);
                    let c = [(c[0] as f64 * f) as u8, (c[1] as f64 * f) as u8, (c[2] as f64 * f) as u8];
                    [c[0], c[1], c[2], 255]
                } else {
                    // Above the ground: the atmosphere, see-through and fading
                    // with height (the stars show behind); beyond it, nothing.
                    let h = (r - now).max(0.0);
                    if atm <= 0.0 || h >= atm {
                        continue;
                    }
                    air(p, fx, fy, r, h / atm, faint, layers)
                }
            } else {
                let mut c = dft_sim::render::colour_at(p, m, cx, cy, ground);
                if !looks.is_empty() {
                    let li = if fine { ((cy - gy0) * gn + (cx - gx0)) as usize } else { (j * tex + i) as usize };
                    let look = looks.get(li).copied().unwrap_or(0);
                    if look != 0 {
                        c = look_tint(p, m, c, look, cx, cy);
                    }
                }
                if ppc >= 1.0 {
                    let sides = if fine && ppc >= 4.0 {
                        let ns = [at(cx, cy + 1), at(cx, cy - 1), at(cx - 1, cy), at(cx + 1, cy)];
                        Sides { open: ns.map(|q| q == VACUUM), other: ns.map(|q| q != m) }
                    } else {
                        Sides::default()
                    };
                    c = tx::texel(kinds.get(m as usize).copied().unwrap_or(tx::Kind::Rock), c, cx, cy, u, v, ppc, sides);
                }
                let c = if pin { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c };
                [c[0], c[1], c[2], if hot.get(m as usize).copied().unwrap_or(false) { LAVA_ALPHA } else { 255 }]
            };
            px[o..o + 4].copy_from_slice(&rgba);
        }
    }
    Some((px, has_ghost, plants))
}

/// Take the simulation's news of changed ground.
fn take_changes(mut tiles: ResMut<Tiles>, run: Option<Res<crate::Run>>, time: Res<Time>, mut activity: ResMut<crate::camera::Activity>, mut perf: ResMut<crate::log::Perf>) {
    let t0 = std::time::Instant::now();
    let _timer = Timer(&mut perf, crate::log::P_CHANGES, t0);
    let Some(run) = run else { return };
    let (blocks, rects, fine) = {
        let mut out = run.0.out.lock();
        (std::mem::take(&mut out.blocks), std::mem::take(&mut out.rects), std::mem::take(&mut out.fine))
    };
    for &(bx, by) in &blocks {
        activity.block(bx, by);
    }
    if !blocks.is_empty() || !rects.is_empty() || !fine.is_empty() {
        tiles.changed(blocks, rects, fine, time.elapsed_secs_f64());
    }
}

/// Ask for the tiles the view needs: the level the zoom wants, plus coarser
/// stand-ins underneath while they arrive. Changed tiles are rebuilt.
/// Adds the time from its start to a part of the frame when it goes out of scope.
struct Timer<'a, 'w>(&'a mut ResMut<'w, crate::log::Perf>, usize, std::time::Instant);

impl Drop for Timer<'_, '_> {
    fn drop(&mut self) {
        let (part, t0) = (self.1, self.2);
        self.0.add(part, t0);
    }
}

fn request(mut tiles: ResMut<Tiles>, view: Res<View>, body: Res<crate::Body>, run: Option<Res<crate::Run>>, time: Res<Time>, mut perf: ResMut<crate::log::Perf>) {
    let _timer = Timer(&mut perf, crate::log::P_REQUEST, std::time::Instant::now());
    tiles.frame += 1;
    // The backdrop collapses as the body is eaten: when it moves a step,
    // every tile showing some of it is redrawn.
    if let Some(run) = &run {
        let (eaten, heights) = {
            let out = run.0.out.lock();
            (out.stats.consumed, out.heights.clone())
        };
        let c = collapse_radius(&body.0, eaten);
        let new_heights = heights.as_ref().map(|h| h.0) != tiles.heights.as_ref().map(|h| h.0);
        if new_heights {
            // (Kept as the atmosphere's floor, which is all the tiles use.)
            tiles.heights = heights.map(|(v, h)| (v, Arc::new(air_floor(&body.0, &h))));
        }
        let thin = ((eaten / HAZE_GONE_AT).clamp(0.0, 1.0) * 50.0).round() / 50.0;
        let thinned = thin != tiles.thin;
        tiles.thin = thin;
        // Which directions round the body the ground's height changed in.
        let mut moved: Option<Vec<bool>> = None;
        if new_heights {
            let old = tiles.heights_seen.take();
            if let Some((_, h)) = &tiles.heights {
                moved = Some(match old {
                    Some(o) if o.len() == h.len() => o.iter().zip(h.iter()).map(|(a, b)| (a - b).abs() > 4.0).collect(),
                    _ => vec![true; h.len()],
                });
                tiles.heights_seen = Some(h.clone());
            }
        }
        if (GHOST && c != tiles.collapse) || thinned || moved.as_ref().is_some_and(|m| m.iter().any(|&x| x)) {
            let all = (GHOST && c != tiles.collapse) || thinned;
            tiles.collapse = c;
            for (k, s) in tiles.slots.iter_mut() {
                if s.ghost && (all || moved.as_ref().is_some_and(|m| k.faces_moved(m))) {
                    s.stale = true;
                }
            }
        }
        tiles.collapse = c;
    }
    let level = level_for(view.mpp);
    let top = top_level(&body.0).max(level);
    tiles.level = level;
    // In order: the tiles on screen, then the coarse stand-ins, then the
    // ring of tiles built ahead around the view (only with building room to
    // spare, so they never hold up what's on screen).
    // First, a coarse picture of the whole view two levels up (a sixteenth
    // as many tiles): whatever finer tiles are still on their way while
    // zooming and panning, a piece of one of these covers the gap, so
    // nothing is ever left blank.
    let mut wanted: Vec<(Key, bool)> = Vec::new();
    let stand = (level + 2).min(top);
    if stand > level {
        wanted.extend(keys_in_view(&view, stand, 1, false).into_iter().map(|k| (k, false)));
    }
    wanted.extend(keys_in_view(&view, level, 1, false).into_iter().map(|k| (k, false)));
    for l in [top, (level + 3).min(top)] {
        if l > level {
            wanted.extend(keys_in_view(&view, l, 0, true).into_iter().map(|k| (k, false)));
        }
    }
    {
        let (l, b, r, t) = view.bounds();
        let s = span_cells(level) as f64;
        let ahead = ((r - l).max(t - b) / s * AHEAD_SCREENS * 0.5).ceil() as i64;
        if ahead > 1 {
            let near: HashSet<Key> = wanted.iter().map(|w| w.0).collect();
            wanted.extend(keys_in_view(&view, level, ahead, false).into_iter().filter(|k| !near.contains(k)).map(|k| (k, true)));
        }
    }
    let frame = tiles.frame;
    let now = time.elapsed_secs_f64();
    // Zoomed out, a changed tile waits longer for its rebuild (see
    // REBUILD_ZOOM_MPP): with cutters busy all over, every tile in view was
    // rebuilt ten times a second, each one reading the world under its lock,
    // which slowed the simulation by a third.
    let zoomed_out = (view.mpp / REBUILD_ZOOM_MPP).clamp(1.0, REBUILD_ZOOM_MAX);
    let mut missing = 0;
    // What to build: tiles never built come first (a gap on screen), then
    // rebuilds of tiles already showing a picture (the ground changed).
    let mut fresh_builds: Vec<(Key, bool)> = Vec::new();
    let mut rebuilds: Vec<(Key, bool)> = Vec::new();
    let mut listed: HashSet<Key> = HashSet::new();
    tiles.wanted_n = wanted.len();
    for (k, ahead) in wanted {
        if !listed.insert(k) {
            continue;
        }
        let (fresh, due) = match tiles.slots.get_mut(&k) {
            Some(s) => {
                if s.seen + 1 < frame {
                    s.away = true;
                }
                s.seen = frame;
                let wait = (if k.under { REBUILD_UNDER_S } else if ahead { REBUILD_AHEAD_S } else { REBUILD_S }) * zoomed_out;
                let due = s.task.is_none() && s.stale && now - s.built_at >= wait;
                if !k.under && !ahead && (matches!(s.shown, Shown::Pending) || s.task.is_some() || s.stale) {
                    missing += 1;
                }
                (false, due)
            }
            None => {
                if !k.under && !ahead {
                    missing += 1;
                }
                (true, true)
            }
        };
        if due {
            let first = fresh || tiles.slots.get(&k).is_some_and(|s| matches!(s.shown, Shown::Pending));
            if first {
                fresh_builds.push((k, ahead));
            } else {
                rebuilds.push((k, ahead));
            }
        }
    }
    // On screen first (new, then rebuilds), then the ring ahead.
    let (fa, fs): (Vec<_>, Vec<_>) = fresh_builds.into_iter().partition(|x| x.1);
    let (ra, rs): (Vec<_>, Vec<_>) = rebuilds.into_iter().partition(|x| x.1);
    for (k, ahead) in fs.into_iter().chain(rs).chain(fa).chain(ra) {
        if tiles.building >= if ahead { IN_FLIGHT / 2 } else { IN_FLIGHT } {
            if ahead {
                continue;
            }
            break;
        }
        let touched = tiles.is_touched(k);
        let fresh = !tiles.slots.contains_key(&k);
        let p = body.0.clone();
        let live = if touched { run.as_ref().map(|r| r.0.clone()) } else { None };
        let collapse = tiles.collapse;
        let heights = tiles.heights.as_ref().map(|h| h.1.clone());
        let thin = tiles.thin;
        let task = AsyncComputeTaskPool::get().spawn(async move { build(&p, k, live, collapse, heights, thin).map(|(px, ghost, plants)| Built { hash: px_hash(&px), lava: lava_of(&px), px, ghost, plants }) });
        tiles.building += 1;
        if fresh {
            tiles.slots.insert(k, Slot { shown: Shown::Pending, px_hash: 0, task: Some(task), plants: Arc::new(Vec::new()), stale: false, built_at: now, image_from: now, changed_at: 0.0, seen: frame, ghost: false, away: false, lava: None });
        } else {
            let s = tiles.slots.get_mut(&k).unwrap();
            s.task = Some(task);
            s.stale = false;
            s.built_at = now;
        }
    }
    tiles.missing = missing;
}

/// A hash of a picture's bytes, eight at a time.
fn px_hash(px: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ px.len() as u64;
    for ch in px.chunks(8) {
        let mut w = [0u8; 8];
        w[..ch.len()].copy_from_slice(ch);
        h = (h ^ u64::from_le_bytes(w)).wrapping_mul(0x0100_0000_01b3).rotate_left(23);
    }
    h.max(1)
}

fn image(px: Vec<u8>) -> Image {
    image_of(px, TEX as u32)
}

/// A picture `side` texels a side from RGBA, top row first.
pub fn image_of(px: Vec<u8>, side: u32) -> Image {
    let mut img = Image::new(
        Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}

/// Turn finished tiles into sprites (or update the picture in place);
/// forget old ones beyond the budget.
/// Finished builds put up. A rebuild of a picture already showing (the
/// ground changed under it) is held back until every tile on screen whose
/// ground had changed when it came in has its rebuild in too, and then
/// they all go up the same frame (at most WAVE_MAX_S late): put up as each
/// came in, tiles side by side showed the ground a step apart, a seam
/// across the screen while a blast's ground sank (Benjamin, 29 Nov).
fn collect(mut commands: Commands, mut tiles: ResMut<Tiles>, mut images: ResMut<Assets<Image>>, mut perf: ResMut<crate::log::Perf>, time: Res<Time>) {
    let t0 = std::time::Instant::now();
    let now = time.elapsed_secs_f64();
    let mut done = Vec::new();
    for (k, s) in tiles.slots.iter_mut() {
        if let Some(task) = &mut s.task {
            if let Some(result) = block_on(poll_once(task)) {
                s.task = None;
                done.push((*k, result));
            }
        }
    }
    let frame = tiles.frame;
    let mut up = Vec::new();
    for (k, result) in done {
        tiles.building -= 1;
        let Some(s) = tiles.slots.get(&k) else { continue };
        let built_at = s.built_at;
        if k.under || !matches!(s.shown, Shown::Sprite(..)) {
            up.push((k, result, built_at));
            continue;
        }
        if tiles.held.is_empty() {
            // A new wave: the tiles on screen changed under, building or
            // waiting to.
            let wave: HashSet<Key> = tiles.slots.iter().filter(|(kk, ss)| !kk.under && ss.seen + 1 >= frame && matches!(ss.shown, Shown::Sprite(..)) && (ss.task.is_some() || ss.stale)).map(|(kk, _)| *kk).collect();
            tiles.wave = wave;
            tiles.wave_at = now;
        }
        tiles.wave.remove(&k);
        tiles.held.push((k, result, built_at));
    }
    if !tiles.held.is_empty() {
        // (Tiles gone from view don't hold the rest up.)
        let slots = std::mem::take(&mut tiles.slots);
        tiles.wave.retain(|k| slots.get(k).is_some_and(|s| s.seen + 1 >= frame));
        tiles.slots = slots;
        if tiles.wave.is_empty() || now - tiles.wave_at > WAVE_MAX_S {
            up.append(&mut tiles.held);
            tiles.wave.clear();
        }
    }
    for (k, result, built_at) in up {
        let Some(s) = tiles.slots.get_mut(&k) else { continue };
        let result = result.map(|b| {
            s.ghost = b.ghost;
            s.plants = Arc::new(b.plants);
            s.lava = b.lava;
            (b.px, b.hash)
        });
        if result.is_none() {
            s.plants = Arc::new(Vec::new());
            s.lava = None;
        }
        s.image_from = built_at;
        s.away = false;
        let old = std::mem::replace(&mut s.shown, Shown::Pending);
        if matches!(old, Shown::Pending) {
            perf.built += 1;
        } else {
            perf.rebuilt += 1;
        }
        s.shown = match (result, old) {
            (None, Shown::Sprite(e, _)) => {
                commands.entity(e).despawn();
                Shown::Empty
            }
            (None, _) => Shown::Empty,
            (Some((px, ph)), Shown::Sprite(e, h)) => {
                // (The same picture again: no upload to the GPU. Judged by a
                // hash of the last picture: the image's own copy is gone
                // once it is on the card, so comparing with it never found
                // a match and every rebuild was uploaded; code review, 14 Dec.)
                if ph != s.px_hash {
                    s.px_hash = ph;
                    if let Some(mut img) = images.get_mut(&h) {
                        img.data = Some(px);
                    }
                }
                Shown::Sprite(e, h)
            }
            (Some((px, ph)), _) => {
                s.px_hash = ph;
                let h = images.add(image(px));
                let e = commands.spawn((Sprite { image: h.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::default(), Visibility::Hidden, Tile(k))).id();
                Shown::Sprite(e, h)
            }
        };
    }
    // Forget the least recently wanted tiles once over budget (never one
    // the view wanted this frame or the last).
    let keep = KEEP.max(tiles.wanted_n * 3 / 2);
    if tiles.slots.len() > keep {
        let recent = tiles.frame.saturating_sub(1);
        let held: HashSet<Key> = tiles.held.iter().map(|h| h.0).collect();
        let mut ages: Vec<(u64, Key)> = tiles.slots.iter().filter(|(k, s)| s.task.is_none() && s.seen < recent && !held.contains(*k)).map(|(k, s)| (s.seen, *k)).collect();
        ages.sort();
        let drop = (tiles.slots.len() - keep * 9 / 10).min(ages.len());
        for (_, k) in ages.into_iter().take(drop) {
            if let Some(Slot { shown: Shown::Sprite(e, _), .. }) = tiles.slots.remove(&k) {
                commands.entity(e).despawn();
            }
        }
    }
    perf.add(crate::log::P_COLLECT, t0);
}

/// A piece of a coarser tile standing in for a finer one still on its way.
#[derive(Component)]
pub(crate) struct Patch;

/// Put every tile where the view says, in screen pixels; finer tiles on top.
/// Tiles finer than the zoom needs are hidden (kept for zooming back in).
/// Where a tile at the zoom's level hasn't arrived yet, the view shows,
/// in order of preference: its four finer tiles (zooming out), the matching
/// piece of a coarser tile (zooming in), or a coarse stand-in of the deep
/// ground. Each place is covered once, so nothing see-through (atmosphere,
/// backdrop) is drawn twice, and nothing blinks while tiles arrive.
#[allow(clippy::type_complexity)]
pub(crate) fn place(
    mut commands: Commands,
    tiles: Res<Tiles>,
    view: Res<View>,
    mut q: Query<(&Tile, &mut Transform, &mut Sprite, &mut Visibility), Without<Patch>>,
    mut patches: Query<(&mut Transform, &mut Sprite, &mut Visibility), (With<Patch>, Without<Tile>)>,
    mut pool: Local<Vec<Entity>>,
    mut perf: ResMut<crate::log::Perf>,
    time: Res<Time>,
    mut swaying: ResMut<crate::sway::Shown>,
) {
    swaying.0.clear();
    let now = time.elapsed_secs_f64();
    let t0 = std::time::Instant::now();
    let mut shown = 0;
    let (l, b, r, t) = view.bounds();
    let level = tiles.level;
    // Arrived, and not long out of date (a tile not looked at for a while
    // may show ground eaten since: better to wait for its rebuild).
    let ready = |k: &Key| tiles.slots.get(k).is_some_and(|s| !matches!(s.shown, Shown::Pending) && !(s.changed_at > s.image_from && now - s.image_from > 3.0));
    // A tile at the zoom's level the view has kept wanting keeps showing its
    // picture until its rebuild lands, however busy the ground under it
    // (swapping it for a stand-in meanwhile is what made tiles blink).
    let ready_here = |k: &Key| tiles.slots.get(k).is_some_and(|s| !matches!(s.shown, Shown::Pending) && !(s.away && s.changed_at > s.image_from));
    let waiting: Vec<Key> = keys_in_view(&view, level, 0, false).into_iter().filter(|k| !ready_here(k)).collect();
    let waiting_set: HashSet<Key> = waiting.iter().copied().collect();
    // Waiting tiles covered by their four finer tiles (all arrived).
    let mut by_children: HashSet<(i64, i64)> = HashSet::new();
    // Waiting tiles covered by a piece of a coarser one: (key, ancestor, image).
    let mut by_piece: Vec<(Key, Key, Handle<Image>)> = Vec::new();
    // Waiting tiles shown with their own out-of-date picture (nothing better).
    let mut old_own: HashSet<Key> = HashSet::new();
    let mut holes = 0usize;
    for w in &waiting {
        if level > FINEST {
            let kids: Vec<Key> = (0..4).map(|i| Key { level: level - 1, ix: w.ix * 2 + (i & 1), iy: w.iy * 2 + (i >> 1), under: false }).collect();
            if kids.iter().all(&ready) {
                by_children.insert((w.ix, w.iy));
                continue;
            }
        }
        let mut found = false;
        for d in 1..=5i8 {
            let a = Key { level: level + d, ix: w.ix >> d, iy: w.iy >> d, under: false };
            // Only an ancestor that is up to date (an old one may show ground
            // since eaten, or the backdrop before it crumbled).
            if !ready(&a) || (a.level < 0 && tiles.block_changed.get(&a.block()).is_some_and(|&t| t > tiles.slots[&a].image_from && now - tiles.slots[&a].image_from > 3.0)) {
                continue;
            }
            match tiles.slots.get(&a).map(|s| &s.shown) {
                Some(Shown::Sprite(_, h)) => {
                    by_piece.push((*w, a, h.clone()));
                    found = true;
                    break;
                }
                // All open space there: nothing to draw.
                Some(Shown::Empty) => {
                    found = true;
                    break;
                }
                _ => {}
            }
        }
        if !found {
            // Better an old picture than a hole: its own (it was away and the
            // ground changed), else any coarser one that has arrived.
            if tiles.slots.get(w).is_some_and(|s| matches!(s.shown, Shown::Sprite(..))) {
                old_own.insert(*w);
                continue;
            }
            for d in 1..=6i8 {
                let a = Key { level: level + d, ix: w.ix >> d, iy: w.iy >> d, under: false };
                match tiles.slots.get(&a).map(|s| &s.shown) {
                    Some(Shown::Sprite(_, h)) => {
                        by_piece.push((*w, a, h.clone()));
                        found = true;
                        break;
                    }
                    Some(Shown::Empty) => {
                        found = true;
                        break;
                    }
                    _ => {}
                }
            }
        }
        if !found {
            // Last, a piece of a coarse stand-in (deep ground only). Only the
            // piece over this tile: a whole stand-in would show through the
            // open ground of tiles already drawn around it.
            for d in 1..=(LEVELS as i8 - 1 - level.max(0)).min(40) {
                let a = Key { level: level + d, ix: w.ix >> d, iy: w.iy >> d, under: true };
                // Up to date only: an old one shows ground since eaten.
                if !ready(&a) {
                    continue;
                }
                if let Some(Shown::Sprite(_, h)) = tiles.slots.get(&a).map(|s| &s.shown) {
                    by_piece.push((*w, a, h.clone()));
                    found = true;
                    break;
                }
            }
            if !found {
                holes += 1;
            }
        }
    }
    let snap = |x0: f64, y0: f64, s: f64| {
        // Edges snapped to whole pixels: neighbours meet exactly, with no
        // gap and no overlap (an overlap shows in the see-through atmosphere).
        let a = view.to_screen(x0, y0);
        let z = view.to_screen(x0 + s, y0 + s);
        let (ax, ay, zx, zy) = (a.x.round(), a.y.round(), z.x.round(), z.y.round());
        (Vec2::new((ax + zx) / 2.0, (ay + zy) / 2.0), Vec2::new((zx - ax).max(1.0), (zy - ay).max(1.0)))
    };
    for (tile, mut tf, mut sprite, mut vis) in q.iter_mut() {
        let k = tile.0;
        let s = k.span();
        let (x0, y0) = (k.ix as f64 * s, k.iy as f64 * s);
        let in_view = x0 < r && x0 + s > l && y0 < t && y0 + s > b;
        // (A tile waiting for its rebuild is hidden: its stand-in covers it.)
        let on = in_view
            && ((k.level == level && !k.under && (!waiting_set.contains(&k) || old_own.contains(&k)))
                || (!k.under && k.level == level - 1 && by_children.contains(&(k.ix >> 1, k.iy >> 1))));
        let v = if on { Visibility::Visible } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        if !on {
            continue;
        }
        shown += 1;
        if let Some(sl) = tiles.slots.get(&k) {
            if !sl.plants.is_empty() {
                swaying.0.push(sl.plants.clone());
            }
        }
        let (c, size) = snap(x0, y0, s);
        tf.translation = Vec3::new(c.x, c.y, -(k.level as f32));
        sprite.custom_size = Some(size);
    }
    // The pieces of coarser tiles, each covering one waiting tile.
    while pool.len() < by_piece.len() {
        let e = commands.spawn((Sprite { custom_size: Some(Vec2::ONE), ..default() }, Transform::default(), Visibility::Hidden, Patch)).id();
        pool.push(e);
    }
    for (i, e) in pool.iter().enumerate() {
        let Ok((mut tf, mut sprite, mut vis)) = patches.get_mut(*e) else { continue };
        let Some((w, a, h)) = by_piece.get(i) else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        let s = w.span();
        let (x0, y0) = (w.ix as f64 * s, w.iy as f64 * s);
        let (c, size) = snap(x0, y0, s);
        // The piece of the ancestor's picture over this tile (its rows run
        // top down).
        let d = a.level - w.level;
        let n = TEX as f32 / (1u64 << d.min(60)) as f32;
        let (ox, oy) = ((w.ix - (a.ix << d)) as f32 * n, (w.iy - (a.iy << d)) as f32 * n);
        sprite.image = h.clone();
        sprite.rect = Some(Rect::new(ox, TEX as f32 - oy - n, ox + n, TEX as f32 - oy));
        sprite.custom_size = Some(size);
        tf.translation = Vec3::new(c.x, c.y, -(w.level as f32));
        if *vis != Visibility::Visible {
            *vis = Visibility::Visible;
        }
        shown += 1;
    }
    perf.tiles_shown = shown;
    perf.tile_holes = holes;
    perf.add(crate::log::P_PLACE, t0);
}
