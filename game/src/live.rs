//! Live ground (Benjamin, 3 Dec: ground moving underground stepped at 2 to
//! 3 frames a second; "a one size fits all solution that we can apply to
//! terrain deformation in general"). Two things, for every change to the
//! ground, whatever made it:
//!
//! - **Seen at once.** The ground's pictures (tiles.rs) are rebuilt behind
//!   the simulation, a few at a time: where much changes at once (a crater
//!   forming), each was redrawn two or three times a second. Here, each 8 x
//!   8-cell square whose cells the simulation has changed is painted again
//!   straight away from the screen's copy of the ground, with the tiles'
//!   own painter (`tiles::build_area`, so it matches them), on all the
//!   drawing threads, and drawn over its tile until the tile has caught up.
//! - **Moving smoothly.** Every cell the simulation moves from one place to
//!   another is noted (`dft_sim::world::Track::moves`: anything that swaps
//!   or shifts cells, or calls `World::move_cell`); here it is drawn sliding
//!   from where it was to where it went over the tick it moved in, every
//!   frame, its new place left open in its square's picture until it gets
//!   there. Ground moving a cell a tick for many ticks slides continuously.
//!
//! So anything that moves ground (a crater, settling, a slump, a heave)
//! shows moving at the frame rate by moving cells through the world as it
//! does, with nothing of its own for the screen.
use crate::view::View;
use bevy::prelude::*;
use dft_sim::materials::VACUUM;
use rayon::prelude::*;
// (Bevy's maps, with a fast hasher, as fog.rs: the standard one's hashing
// showed in the frame's hot loops; the code review of 14 Dec 2026.)
use bevy::platform::collections::{HashMap, HashSet};
use std::collections::VecDeque;

/// A square's side (cells): the simulation's own grain of change.
const SQ: i64 = 8;
/// Drawn at this depth: over the ground's pictures (0 and below, up to 3
/// zoomed in), under moving ground (rects.rs, 4.5), swaying plants (5), the
/// light and the fog.
const Z: f32 = 4.0;
/// How long a tick is (game s): what a move is drawn over. (The tick after
/// the one it was made in: the clock drawn by runs level with the
/// simulation's latest, so a move is heard of as its tick ends; drawn over
/// the tick it was made in, it would be over before it was seen. A tenth of
/// a second behind, a cell moved tick after tick slides on without a
/// pause.)
const TICK_S: f64 = 0.1;
/// A moved cell is still drawn where it went this long after it got there
/// (game s), until its square's picture shows it.
const ARRIVE_HOLD_S: f64 = 0.15;
/// A square is drawn over its tile at most this long after it last changed
/// (real s), whether or not its tile has caught up.
const HOLD_S: f64 = 4.0;
/// Squares painted a frame, at most this long (real s, on all the drawing
/// threads), nearest the middle of the view first.
const BUILD_S: f64 = 0.006;
/// Squares kept, and moves drawn, at most.
const SQUARES_MAX: usize = 8_000;
/// Squares being painted in the background at once, at most. (256 at
/// once, a 5 Mt blast's first seconds at 2 m a pixel crowded the processor
/// and the frame rate fell to 37 a second. 16 at once, a 10 Mt blast seen
/// close in at 2 m a pixel left pictures on screen 11.7 s out of date
/// behind the ground's change; 64, 4.8 s; 128, 3.4 s, frames the same;
/// performance sub-milestone, 11 Dec.)
const FLYING_MAX: usize = 128;
const MOVERS_MAX: usize = 300_000;
/// Cells drawn moving only zoomed in this far or more (m a pixel): further
/// out a cell is less than a pixel, its moving too small to see (and
/// marking and drawing hundreds of thousands of cells less than a pixel
/// each cost the frame rate dearly).
const MPP_MAX: f64 = 1.0;
/// Changed ground painted again at once out to this far (m a pixel), in
/// squares as many cells across as the zoom's texels (8 texels a side: 8 m
/// at a metre a pixel, 16 at two, and so on), so as many on screen at any
/// zoom. (Only zoomed in, until 4 Dec: further out, ground a big blast
/// moved stood still in pieces until its tile was next drawn, then jumped:
/// "pieces of terrain that don't move in larger explosions", Benjamin.)
const MPP_SQUARES_MAX: f64 = 64.0;
/// The squares' pictures are kept on shared sheets this many texels a side,
/// each picture in a slot with a texel's border round it (its edge texels
/// again, so nothing of the next slot shows at its edge), so the card draws
/// a sheet's squares together. (Until 7 Dec each square was a picture of its
/// own, a draw of its own: a 100 kt blast seen at a metre a pixel changed
/// 3,000 of them and the frame rate fell from 60 to 18.)
const PAGE: u32 = 512;

/// A square's picture on its way to the graphics card: its sheet, its
/// corner there and its side (texels, its border included), its texels.
/// (Until 14 Dec the picture was written into the sheet's copy kept in
/// memory, and Bevy copied that whole sheet, 1 MB, and sent the card all
/// of it, for every sheet a square changed on, every frame; now only the
/// square goes, a few KB, and the sheets are kept on the card alone: the
/// code review of 14 Dec 2026.)
struct Upload {
    image: AssetId<Image>,
    x: u32,
    y: u32,
    side: u32,
    px: Vec<u8>,
}

/// The frame's pictures to send, taken by the drawing side as it takes the
/// frame (`extract_uploads`), so each goes with the frame that shows it.
static UPLOADS: std::sync::Mutex<Vec<Upload>> = std::sync::Mutex::new(Vec::new());

/// The drawing side's pictures to send, and how many frames each has
/// waited for its sheet (one made this frame is ready after the assets are
/// prepared; one let go is never: dropped after a few).
#[derive(Resource, Default)]
struct Pending(Vec<(Upload, u8)>);

fn extract_uploads(mut pending: ResMut<Pending>) {
    let mut u = UPLOADS.lock().unwrap_or_else(|e| e.into_inner());
    pending.0.extend(u.drain(..).map(|u| (u, 0)));
}

fn write_uploads(mut pending: ResMut<Pending>, images: Res<bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>>, queue: Res<bevy::render::renderer::RenderQueue>) {
    use bevy::render::render_resource::{Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect};
    pending.0.retain_mut(|(u, age)| {
        let Some(g) = images.get(u.image) else {
            *age += 1;
            return *age < 8;
        };
        queue.write_texture(
            TexelCopyTextureInfo { texture: &g.texture, mip_level: 0, origin: Origin3d { x: u.x, y: u.y, z: 0 }, aspect: TextureAspect::All },
            &u.px,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(u.side * 4), rows_per_image: None },
            Extent3d { width: u.side, height: u.side, depth_or_array_layers: 1 },
        );
        false
    });
}

/// Frames a sheet stays wholly free before it is let go (about 10 s).
const PAGE_IDLE_FRAMES: u32 = 600;

/// A sheet of squares' pictures, all `tex` texels a side.
struct Page {
    image: Handle<Image>,
    free: Vec<u32>,
    /// Frames it has been wholly free (see the sheets let go in `show`).
    idle: u32,
}

/// Where a square's picture is: its size (texels a side), sheet and slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Slot {
    tex: u32,
    page: u32,
    at: u32,
}

/// Slots a side on a sheet of pictures `tex` texels a side.
fn per_side(tex: u32) -> u32 {
    (PAGE / (tex + 2)).max(1)
}

/// A slot's picture's corner on its sheet (texels, from the top left).
fn slot_corner(s: Slot) -> (u32, u32) {
    let per = per_side(s.tex);
    ((s.at % per) * (s.tex + 2) + 1, (s.at / per) * (s.tex + 2) + 1)
}

/// How many times SQ cells a square's side is at this zoom (a power of 2).
fn q_for(mpp: f64) -> u32 {
    if mpp <= 1.0 {
        0
    } else {
        level_for(mpp).max(0) as u32
    }
}

pub struct LivePlugin;

impl Plugin for LivePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Live>();
        // DFT_NO_LIVE=1: without it, to compare (the films of ground moving).
        if std::env::var_os("DFT_NO_LIVE").is_none() {
            app.add_systems(Update, (clock_in, take, paint, show, clock_out).chain().after(crate::tiles::place));
            if let Some(ra) = app.get_sub_app_mut(bevy::render::RenderApp) {
                ra.init_resource::<Pending>()
                    .add_systems(bevy::render::ExtractSchedule, extract_uploads)
                    .add_systems(bevy::render::Render, write_uploads.in_set(bevy::render::RenderSystems::PrepareResources));
            }
        }
    }
}

/// The time the moving ground takes a frame, for the log (its part
/// "live ground"; performance critic, 11 Dec), and how many squares in view
/// it left waiting.
fn clock_in(mut live: ResMut<Live>) {
    live.clock = Some(std::time::Instant::now());
}

fn clock_out(mut live: ResMut<Live>, mut perf: ResMut<crate::log::Perf>) {
    if let Some(t) = live.clock.take() {
        perf.frame[crate::log::P_LIVE] += t.elapsed().as_secs_f64();
    }
    perf.live_backlog = perf.live_backlog.max(live.backlog);
    perf.live_backlog_age = perf.live_backlog_age.max(live.backlog_age);
}

/// A square drawn over its tile.
struct Square {
    entity: Option<Entity>,
    /// Where its picture is (see `Page`).
    slot: Option<Slot>,
    /// The slot its sprite (and its lava, `LiveLava`) were last set to.
    shown: Option<Slot>,
    /// The level its picture is painted at (tiles.rs's: 2^level cells a
    /// texel), and whether it needs painting again.
    level: i8,
    dirty: bool,
    /// When its cells last changed (real s, as `Time`).
    changed: f64,
    /// Since when it has waited to be painted (real s, as `Time`): when it
    /// was last painted or, if clean then, changed.
    dirty_since: f64,
    /// Whether it is beyond the air (nothing to draw).
    empty: bool,
    /// Whether its picture has molten rock in it (lava.rs draws it alive
    /// over it, as over the tiles), and whether its sprite says so.
    lava: bool,
    lava_tagged: bool,
    /// Frames since it was marked as having molten rock: shown only once
    /// lava.rs has had time to lay its lava over it (shown at once, it was
    /// flat orange for a frame or two).
    lava_wait: u8,
    /// How many times its cells have changed (a picture painted since the
    /// last is still behind).
    edits: u64,
}

/// A square's sprite with molten rock in it: its corner and side (m), for
/// lava.rs to lay the living lava over it, and where its picture is on its
/// sheet (the corner and side as shares of the sheet's).
/// (Over its square's own picture until 7 Dec: see `PAGE`.) (Without, the lava under a
/// square flickered between alive and flat as squares came and went: 4
/// Dec, Benjamin.)
#[derive(Component)]
pub struct LiveLava(pub f64, pub f64, pub f64, pub [f32; 3]);

/// A cell on its way: from, to, and the game times it leaves and gets
/// there.
/// Its colour (of what got there, from the screen's copy when it moved).
#[derive(Clone, Copy)]
struct Mover {
    from: (i64, i64),
    to: (i64, i64),
    t0: f64,
    t1: f64,
    colour: [f32; 4],
}

/// The movers in the order they move (so in order of arriving); the first
/// `arrived` of them there already. Kept with them: how many on their way
/// into each cell (left open in the pictures till they get there) and into
/// or out of each square (kept on screen till they are done).
#[derive(Resource, Default)]
pub struct Live {
    /// When this frame's moving ground began (clock_in), and the squares in
    /// view it left waiting to be repainted.
    clock: Option<std::time::Instant>,
    backlog: usize,
    /// How long the longest-waiting of those on screen (an old picture of
    /// it shown, at this zoom) has waited (s).
    backlog_age: f64,
    squares: HashMap<(i64, i64), Square>,
    movers: VecDeque<Mover>,
    arrived: usize,
    hide: HashMap<(i64, i64), u32>,
    busy: HashMap<(i64, i64), u32>,
    /// The squares' size now (see `q_for`).
    q: u32,
    /// Zoomed out, squares are painted in the background (see `paint`):
    /// those on their way, and those done (size, square, level, its
    /// changes' count when sent, texels a side, picture).
    flying: HashSet<(i64, i64)>,
    done: std::sync::Arc<std::sync::Mutex<Vec<Painted>>>,
    /// The sheets of pictures, by their pictures' size (see `PAGE`).
    pages: HashMap<u32, Vec<Page>>,
}

impl Live {
    /// Everything of the world before let go (a save loaded, a new body):
    /// its squares' sprites, the cells on their way, the cells kept hidden
    /// for them, its sheets. (Kept, a load to an earlier time in a close-up
    /// blast left its blocks and holes on screen until the clock caught up:
    /// the code review of 14 Dec 2026.) Pictures still being painted for it
    /// go into the old list, and are dropped with it.
    pub fn reset(&mut self, commands: &mut Commands) {
        for s in self.squares.values() {
            if let Some(e) = s.entity {
                commands.entity(e).despawn();
            }
        }
        *self = Live::default();
    }
}

/// A slot freed.
fn free_slot(pages: &mut HashMap<u32, Vec<Page>>, s: Slot) {
    if let Some(p) = pages.get_mut(&s.tex).and_then(|v| v.get_mut(s.page as usize)) {
        p.free.push(s.at);
    }
}

/// Square `k`'s new picture (`tex` texels a side, `px` its texels, top row
/// first), written onto its sheet, in its slot (a new one if it had none of
/// this size); or, with none, its slot given back.
fn put_picture(squares: &mut HashMap<(i64, i64), Square>, pages: &mut HashMap<u32, Vec<Page>>, images: &mut Assets<Image>, k: (i64, i64), tex: u32, px: Option<Vec<u8>>) {
    let Some(s) = squares.get_mut(&k) else { return };
    let Some(px) = px else {
        s.empty = true;
        if let Some(old) = s.slot.take() {
            free_slot(pages, old);
        }
        return;
    };
    s.empty = false;
    s.lava = px.chunks_exact(4).any(|c| c[3] == crate::tiles::LAVA_ALPHA);
    if s.slot.is_some_and(|o| o.tex != tex) {
        free_slot(pages, s.slot.take().unwrap());
    }
    let slot = match s.slot {
        Some(o) => o,
        None => {
            let list = pages.entry(tex).or_default();
            let at = list.iter().position(|p| !p.free.is_empty());
            let page = match at {
                Some(i) => i,
                None => {
                    let mut img = Image::new_fill(
                        bevy::render::render_resource::Extent3d { width: PAGE, height: PAGE, depth_or_array_layers: 1 },
                        bevy::render::render_resource::TextureDimension::D2,
                        &[0, 0, 0, 0],
                        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                        // (On the card alone: see `Upload`.)
                        bevy::asset::RenderAssetUsages::RENDER_WORLD,
                    );
                    img.sampler = bevy::image::ImageSampler::nearest();
                    let n = per_side(tex) * per_side(tex);
                    list.push(Page { image: images.add(img), free: (0..n).rev().collect(), idle: 0 });
                    list.len() - 1
                }
            };
            let at = list[page].free.pop().unwrap_or(0);
            let o = Slot { tex, page: page as u32, at };
            s.slot = Some(o);
            o
        }
    };
    let Some(image) = pages.get(&tex).and_then(|v| v.get(slot.page as usize)).map(|p| p.image.id()) else { return };
    let (cx, cy) = slot_corner(slot);
    let t = tex as usize;
    if px.len() < t * t * 4 {
        return;
    }
    // Its rows, and a border round them of its edge texels again.
    let w = t + 2;
    let mut out = vec![0u8; w * w * 4];
    for r in 0..w {
        let sr = r.saturating_sub(1).min(t - 1);
        let src = &px[sr * t * 4..(sr + 1) * t * 4];
        let row = &mut out[r * w * 4..(r + 1) * w * 4];
        row[4..(t + 1) * 4].copy_from_slice(src);
        row[0..4].copy_from_slice(&src[0..4]);
        row[(t + 1) * 4..].copy_from_slice(&src[(t - 1) * 4..t * 4]);
    }
    UPLOADS.lock().unwrap_or_else(|e| e.into_inner()).push(Upload { image, x: cx - 1, y: cy - 1, side: w as u32, px: out });
}

/// A square painted in the background.
type Painted = (u32, (i64, i64), i8, u64, i64, Option<Vec<u8>>);

fn sq(c: (i64, i64)) -> (i64, i64) {
    (c.0.div_euclid(SQ), c.1.div_euclid(SQ))
}

fn down(m: &mut HashMap<(i64, i64), u32>, k: (i64, i64)) {
    if let Some(n) = m.get_mut(&k) {
        *n -= 1;
        if *n == 0 {
            m.remove(&k);
        }
    }
}

impl Live {
    fn mark(&mut self, c: (i64, i64), real: f64) {
        let span = SQ << self.q;
        let k = (c.0.div_euclid(span), c.1.div_euclid(span));
        if self.squares.len() >= SQUARES_MAX && !self.squares.contains_key(&k) {
            return;
        }
        let s = self.squares.entry(k).or_insert(Square { entity: None, slot: None, shown: None, level: i8::MIN, dirty: true, changed: real, dirty_since: real, empty: false, lava: false, lava_tagged: false, lava_wait: 0, edits: 0 });
        if !s.dirty {
            s.dirty_since = real;
        }
        s.dirty = true;
        s.changed = real;
        s.edits += 1;
    }
}

/// The simulation's news: squares changed, cells moved.
fn take(mut commands: Commands, mut live: ResMut<Live>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, view: Res<View>, time: Res<Time>, fleet: Res<crate::drones::Fleet>) {
    let Some(run) = run else { return };
    let news = std::mem::take(&mut run.0.out.lock().live);
    let real = time.elapsed_secs_f64();
    let live = &mut *live;
    // A new size of square for a new zoom: the old ones dropped (their
    // tiles show).
    let q = q_for(view.mpp);
    if q != live.q {
        for (_, s) in live.squares.drain() {
            if let Some(e) = s.entity {
                commands.entity(e).despawn();
            }
            if let Some(o) = s.slot {
                free_slot(&mut live.pages, o);
            }
        }
        live.q = q;
    }
    if view.mpp > MPP_SQUARES_MAX {
        live.movers.clear();
        live.arrived = 0;
        live.hide.clear();
        live.busy.clear();
        return;
    }
    let moving = view.mpp <= MPP_MAX;
    if !moving {
        // Zoomed out: no cells drawn moving (see MPP_MAX); what was on its
        // way forgotten; changed ground still painted again at once.
        live.movers.clear();
        live.arrived = 0;
        live.hide.clear();
        live.busy.clear();
    }
    let p = &body.0;
    let (l, b, r, t) = view.bounds();
    let (l, b, r, t) = (l - 64.0, b - 64.0, r + 64.0, t + 64.0);
    let near = |c: (i64, i64)| (c.0 as f64) > l && (c.0 as f64) < r && (c.1 as f64) > b && (c.1 as f64) < t;
    {
        let mirror = run.0.mirror.read_recursive();
        // Where the cells moved this tick are (the mover each is), to join
        // a cell's moves within a tick into one: a column moved down a cell
        // a time several times over in a tick (an impact crater's gaps
        // closed) slides the whole way as one, rather than as a cell's
        // worth of slides each, with the cells between left open.
        let mut at: HashMap<(i64, i64), usize> = HashMap::new();
        let first = live.movers.len();
        for n in &news {
            at.clear();
            for &(sx, sy) in &n.fine {
                live.mark((sx * SQ, sy * SQ), real);
            }
            for &(a, z) in n.moves.iter().filter(|_| moving) {
                // (Only what is near the view.)
                if !near(a) && !near(z) {
                    continue;
                }
                live.mark(a, real);
                live.mark(z, real);
                if let Some(i) = at.remove(&a) {
                    let old = live.movers[i].to;
                    down(&mut live.hide, old);
                    down(&mut live.busy, sq(old));
                    live.movers[i].to = z;
                    *live.hide.entry(z).or_insert(0) += 1;
                    *live.busy.entry(sq(z)).or_insert(0) += 1;
                    at.insert(z, i);
                    continue;
                }
                if live.movers.len() >= MOVERS_MAX {
                    continue;
                }
                at.insert(z, live.movers.len());
                live.movers.push_back(Mover { from: a, to: z, t0: n.t, t1: n.t + TICK_S, colour: [0.0; 4] });
                *live.hide.entry(z).or_insert(0) += 1;
                *live.busy.entry(sq(a)).or_insert(0) += 1;
                *live.busy.entry(sq(z)).or_insert(0) += 1;
            }
        }
        // Each the colour of what is where it went now (it got there; none,
        // not drawn, if that is open: lifted out since).
        for i in first..live.movers.len() {
            let z = live.movers[i].to;
            let mat = mirror.get(z.0, z.1).unwrap_or_else(|| p.material(z.0, z.1));
            if mat == VACUUM {
                continue;
            }
            let (fx, fy) = (z.0 as f64 + 0.5, z.1 as f64 + 0.5);
            let rr = fx.hypot(fy).max(1e-9);
            let c = dft_sim::render::colour_at(p, mat, z.0, z.1, p.surface_radius(fx / rr, fy / rr));
            live.movers[i].colour = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0];
        }
    }
    // Got there: no longer left open.
    let now = fleet.clock;
    while live.arrived < live.movers.len() && live.movers[live.arrived].t1 <= now {
        let z = live.movers[live.arrived].to;
        down(&mut live.hide, z);
        live.arrived += 1;
    }
    // Done (and shown arrived a moment): their squares painted again, with
    // them where they went.
    while let Some(m) = live.movers.front().copied() {
        if now < m.t1 + ARRIVE_HOLD_S {
            break;
        }
        live.movers.pop_front();
        if live.arrived > 0 {
            live.arrived -= 1;
        } else {
            down(&mut live.hide, m.to);
        }
        down(&mut live.busy, sq(m.from));
        down(&mut live.busy, sq(m.to));
        live.mark(m.to, real);
    }
}

/// The level to paint at for the view (as the tiles are: 2^level cells a
/// texel; zoomed in, several texels a cell, at most 8).
fn level_for(mpp: f64) -> i8 {
    if mpp > 1.0 {
        crate::tiles::level_for(mpp)
    } else if mpp >= 1.0 {
        0
    } else {
        (mpp.log2().floor() as i8).max(-3)
    }
}

/// Paint the changed squares in view, nearest first, while the frame's time
/// for it lasts.
#[allow(clippy::too_many_arguments)]
fn paint(mut live: ResMut<Live>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, tiles: Res<crate::tiles::Tiles>, view: Res<View>, fleet: Res<crate::drones::Fleet>, mut images: ResMut<Assets<Image>>, time: Res<Time>) {
    let Some(run) = run else { return };
    // What was painted in the background, taken in (for squares of this
    // size still there; behind if they changed since it was sent).
    {
        let done = std::mem::take(&mut *live.done.lock().unwrap_or_else(|e| e.into_inner()));
        let q = live.q;
        for (dq, k, lv, edits, tex, px) in done {
            live.flying.remove(&k);
            if dq != q {
                continue;
            }
            let Some(s) = live.squares.get_mut(&k) else { continue };
            if s.edits == edits {
                s.dirty = false;
            }
            // (Repainted, if changed again meanwhile: waiting from now.)
            s.dirty_since = time.elapsed_secs_f64();
            s.level = lv;
            let Live { squares, pages, .. } = &mut *live;
            put_picture(squares, pages, &mut images, k, tex as u32, px);
        }
    }
    live.backlog = 0;
    live.backlog_age = 0.0;
    if view.mpp > MPP_SQUARES_MAX {
        return;
    }
    let t0 = std::time::Instant::now();
    let lv = level_for(view.mpp);
    let (l, b, r, t) = view.bounds();
    let span = SQ << live.q;
    let m = span as f64;
    let in_view = |k: &(i64, i64)| {
        let (x0, y0) = (k.0 as f64 * m, k.1 as f64 * m);
        x0 < r + m && x0 + m > l - m && y0 < t + m && y0 + m > b - m
    };
    // Repainted for a new zoom too.
    let mut todo: Vec<(i64, i64)> = live.squares.iter().filter(|(k, s)| (s.dirty || s.level != lv) && in_view(k)).map(|(k, _)| *k).collect();
    if todo.is_empty() {
        return;
    }
    let (cx, cy) = (view.x / m, view.y / m);
    todo.sort_by(|a, b| ((a.0 as f64 - cx).powi(2) + (a.1 as f64 - cy).powi(2)).total_cmp(&((b.0 as f64 - cx).powi(2) + (b.1 as f64 - cy).powi(2))));
    // The cells on their way now: left open in the pictures.
    let _ = &fleet;
    let (collapse, heights, thin) = tiles.paint_params();
    let p = body.0.clone();
    // (8 texels a side zoomed out, a texel 2^lv cells; zoomed in, several
    // texels a cell.)
    let tex = if lv >= 0 { span >> lv } else { span << (-lv) };
    let pool = crate::sim::draw_pool();
    if view.mpp > MPP_MAX {
        // Zoomed out (no cells drawn moving, nothing left open): painted in
        // the background, the main thread only sending them off and taking
        // what is done the next frame. (Painted while it waited, as zoomed
        // in, a 10 Mt blast seen at 2 m a pixel lost 6 ms a frame to it.)
        let q = live.q;
        let want: Vec<(i64, i64)> = todo.iter().copied().filter(|k| !live.flying.contains(k)).take(FLYING_MAX.saturating_sub(live.flying.len())).collect();
        for k in want {
            let edits = live.squares.get(&k).map_or(0, |s| s.edits);
            live.flying.insert(k);
            let (p, run, heights, done) = (p.clone(), run.0.clone(), heights.clone(), live.done.clone());
            // (On the background threads the tiles are built on, not the
            // drawing helpers: there it held up the frame's effects.)
            bevy::tasks::AsyncComputeTaskPool::get()
                .spawn(async move {
                    let area = crate::tiles::Area { level: lv, x0: k.0 * span, y0: k.1 * span, span, tex, under: false, sway: false, hide: None, no_air: true };
                    let px = crate::tiles::build_area(&p, area, Some(run), collapse, heights.as_deref().map(|h| h.as_slice()), thin).map(|x| x.0);
                    done.lock().unwrap_or_else(|e| e.into_inner()).push((q, k, lv, edits, tex, px));
                })
                .detach();
        }
        live.backlog = todo.iter().filter(|k| !live.flying.contains(*k)).count();
        let now = time.elapsed_secs_f64();
        live.backlog_age = todo.iter().filter_map(|k| live.squares.get(k)).filter(|s| s.slot.is_some() && s.level == lv).map(|s| now - s.dirty_since).fold(0.0, f64::max);
        let _ = (t0, time);
        return;
    }
    let hide = std::mem::take(&mut live.hide);
    // (Two squares a helper a batch, and a batch begun only if one as long
    // as the last still fits in the frame's time for it: four a helper,
    // looked at only between batches, the last batch ran a fissure's frames
    // to 10 ms; performance sub-milestone, 10 Dec. The first batch always.)
    let batch = pool.current_num_threads().max(1) * 2;
    let mut i = 0;
    let mut last = 0.0f64;
    while i < todo.len() && (i == 0 || t0.elapsed().as_secs_f64() + last < BUILD_S) {
        let tb = std::time::Instant::now();
        let some = &todo[i..(i + batch).min(todo.len())];
        i += some.len();
        let built: Vec<((i64, i64), Option<Vec<u8>>)> = pool.install(|| {
            some.par_iter()
                .map(|&k| {
                    let area = crate::tiles::Area { level: lv, x0: k.0 * span, y0: k.1 * span, span, tex, under: false, sway: false, hide: Some(&hide), no_air: true };
                    (k, crate::tiles::build_area(&p, area, Some(run.0.clone()), collapse, heights.as_deref().map(|h| h.as_slice()), thin).map(|x| x.0))
                })
                .collect()
        });
        for (k, px) in built {
            let Some(s) = live.squares.get_mut(&k) else { continue };
            s.dirty = false;
            s.dirty_since = time.elapsed_secs_f64();
            s.level = lv;
            let Live { squares, pages, .. } = &mut *live;
            put_picture(squares, pages, &mut images, k, tex as u32, px);
        }
        last = tb.elapsed().as_secs_f64();
    }
    live.hide = hide;
    live.backlog = todo.len() - i;
    let now = time.elapsed_secs_f64();
    live.backlog_age = todo[i..].iter().filter_map(|k| live.squares.get(k)).filter(|s| s.slot.is_some() && s.level == lv).map(|s| now - s.dirty_since).fold(0.0, f64::max);
    let _ = time;
}

/// Each square over its tile while its tile is behind; the cells on their
/// way drawn going there.
#[allow(clippy::too_many_arguments)]
pub fn show(mut commands: Commands, mut live: ResMut<Live>, tiles: Res<crate::tiles::Tiles>, view: Res<View>, body: Res<crate::Body>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, time: Res<Time>, mut ground: ResMut<crate::rects::Ground>, mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility)>) {
    let real = time.elapsed_secs_f64();
    let lv = level_for(view.mpp);
    let (l, b, r, t) = view.bounds();
    let span = SQ << live.q;
    let m = span as f64;
    // Done with: its tile caught up (or long enough).
    let mut gone = Vec::new();
    for (k, s) in live.squares.iter() {
        let caught_up = !s.dirty && tiles.fresh_since(k.0 * span, k.1 * span, s.changed);
        if caught_up || real - s.changed > HOLD_S {
            gone.push(*k);
        }
    }
    // (Not while a cell is on its way into or out of it.)
    for k in gone {
        if live.busy.contains_key(&k) {
            continue;
        }
        if let Some(s) = live.squares.remove(&k) {
            if let Some(e) = s.entity {
                commands.entity(e).despawn();
            }
            if let Some(o) = s.slot {
                free_slot(&mut live.pages, o);
            }
        }
    }
    // Sheets at the end of their lists with nothing left on them let go
    // (new squares go on the first sheet with room, so the last ones empty
    // first). (Kept, one big blast seen close in left about 200 sheets, a
    // megabyte each on the card, for the rest of the game: the code review
    // of 14 Dec 2026.)
    // (Only after a while wholly free, and never the first: let go the
    // moment it emptied, a sheet was often wanted again the next frame, and
    // a new sheet isn't on the card for a frame or two, so the squares put
    // on it showed nothing over their hidden tiles: blocks blinking where
    // cutters dug, 203 in 3 s; Benjamin, 15 Dec: "I'm still seeing blinking
    // blocks when zoomed in".)
    for (tex, list) in live.pages.iter_mut() {
        let n = (per_side(*tex) * per_side(*tex)) as usize;
        for p in list.iter_mut() {
            p.idle = if p.free.len() >= n { p.idle.saturating_add(1) } else { 0 };
        }
        while list.len() > 1 && list.last().is_some_and(|p| p.free.len() >= n && p.idle > PAGE_IDLE_FRAMES) {
            list.pop();
        }
    }
    let Live { squares, pages, .. } = &mut *live;
    for (k, s) in squares.iter_mut() {
        let (x0, y0) = (k.0 as f64 * m, k.1 as f64 * m);
        let on = !s.empty && s.level == lv && s.slot.is_some() && x0 < r && x0 + m > l && y0 < t && y0 + m > b;
        let Some(slot) = s.slot else { continue };
        let Some(h) = pages.get(&slot.tex).and_then(|v| v.get(slot.page as usize)).map(|p| p.image.clone()) else { continue };
        let (cx, cy) = slot_corner(slot);
        let rect = Rect::new(cx as f32, cy as f32, (cx + slot.tex) as f32, (cy + slot.tex) as f32);
        let e = *s.entity.get_or_insert_with(|| commands.spawn((Sprite { image: h.clone(), rect: Some(rect), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, Z), Visibility::Hidden)).id());
        if s.lava != s.lava_tagged || (s.lava && s.shown != Some(slot)) {
            if s.lava {
                let k = PAGE as f32;
                commands.entity(e).insert(LiveLava(x0, y0, m, [cx as f32 / k, cy as f32 / k, slot.tex as f32 / k]));
            } else {
                commands.entity(e).remove::<LiveLava>();
            }
            if s.lava != s.lava_tagged {
                s.lava_wait = 0;
            }
            s.lava_tagged = s.lava;
        }
        s.shown = Some(slot);
        s.lava_wait = s.lava_wait.saturating_add(1);
        let Ok((mut tf, mut sprite, mut vis)) = q.get_mut(e) else { continue };
        let on = on && (!s.lava || s.lava_wait > 3);
        let v = if on { Visibility::Visible } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
        if !on {
            continue;
        }
        // Edges snapped to whole pixels, as the tiles' are.
        let a = view.to_screen(x0, y0);
        let z = view.to_screen(x0 + m, y0 + m);
        let (ax, ay, zx, zy) = (a.x.round(), a.y.round(), z.x.round(), z.y.round());
        tf.translation = Vec3::new((ax + zx) / 2.0, (ay + zy) / 2.0, Z);
        sprite.custom_size = Some(Vec2::new((zx - ax).max(1.0), (zy - ay).max(1.0)));
        if sprite.image != h {
            sprite.image = h;
        }
        if sprite.rect != Some(rect) {
            sprite.rect = Some(rect);
        }
    }
    // The cells on their way, each a block of its own colour sliding from
    // where it was to where it went over its tick.
    let _ = (&run, &body);
    let now = fleet.clock;
    let mut out = Vec::with_capacity(live.movers.len().min(100_000));
    for mv in &live.movers {
        let k = ((now - mv.t0) / (mv.t1 - mv.t0).max(1e-6)).clamp(0.0, 1.0);
        let x = mv.from.0 as f64 + (mv.to.0 - mv.from.0) as f64 * k;
        let y = mv.from.1 as f64 + (mv.to.1 - mv.from.1) as f64 * k;
        if mv.colour[3] == 0.0 || x + 1.0 < l || x > r || y + 1.0 < b || y > t {
            continue;
        }
        let a0 = view.to_screen(x, y);
        let a1 = view.to_screen(x + 1.0, y + 1.0);
        let (x0, y0) = (a0.x.round(), a0.y.round());
        let (x1, y1) = (a1.x.round().max(x0 + 1.0), a1.y.round().max(y0 + 1.0));
        out.push(crate::rects::record(x0, y0, x1, y1, mv.colour));
    }
    ground.0 = out;
}
