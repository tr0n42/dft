//! The motion audit (DFT_FLOWAUDIT=1): counts what Benjamin called the
//! patchwork (14 Dec 2026: "entire groups of cutters teleporting, swarms
//! moving positions suddenly, and zooming in and out causing the cutters to
//! re-initialize"). Every frame the cutter drawing notes where it drew a
//! sample of the cutters (one in SAMPLE by number, whatever the zoom); at the
//! frame's end each is held against where it was drawn the frame before:
//! - a **jump**: it moved more than JUMP_M at over JUMP_MPS (game time), three
//!   times a cutter's flight speed;
//! - a **pop**: it was drawn well inside the window and is no longer (or the
//!   other way round), away from anything it could have gone into (a hauler,
//!   a drop-off point, the mother swarm's height) and with the window still
//!   over the spot.
//! Each is counted apart for frames where the drawing changed its method
//! (the zoom crossed one of its steps) and frames where it did not, and for
//! the half second after the camera's zoom changed. Printed every 10 s of
//! real time and at the end as "flowaudit ..." lines; a smooth swarm reads
//! zero in every column.

use std::collections::HashMap;
use std::sync::Mutex;

/// One cutter in this many is watched.
const SAMPLE: u32 = 4;
// (A jump was 3 m in a frame, which at 60 frames a second let 180 m/s
// through: accuracy critic, 14 Dec. Now anything over 45 m/s, more than
// twice a cutter's flight, further than 0.9 m in the frame.)
const JUMP_M: f64 = 0.9;
const JUMP_MPS: f64 = 45.0;
/// A cutter this near a hauler or drop-off point (m) may come and go.
const CONTAINER_M: f64 = 14.0;
/// A waiting cloud's reach round one (m): pops there are counted apart
/// (Benjamin, 13 Dec: stand-ins "can appear and disappear from dense parts
/// of their flocks").
const CLOUD_M: f64 = 36.0;

#[derive(Default)]
struct State {
    notes: Vec<(u32, f64, f64)>,
    prev: HashMap<u32, (f64, f64)>,
    prev_t: f64,
    prev_bounds: (f64, f64, f64, f64),
    prev_method: u8,
    prev_mpp: f64,
    zoom_changed_at: f64,
    /// [same method, method changed] x [steady camera, zoom just changed]
    jumps: [[u64; 2]; 2],
    pops: [[u64; 2]; 2],
    /// Pops inside a waiting cloud (within CLOUD_M of a hauler or point).
    cloud_pops: u64,
    /// Slots that came out of a hauler far from where they were (a move
    /// between flocks, by design).
    transits: u64,
    /// Cutter-frames watched, and frames.
    watched: u64,
    frames: u64,
    worst_jump: f64,
    last_print: f64,
    /// Jumps and pops by the zoom at the time (under 0.6, 0.6-2, 2-4, 4-5, over 5 m a pixel).
    by_zoom: [[u64; 3]; 5],
    /// Flock flow's own counts, summed over frames: gaps it took up,
    /// cutter-frames cutting while drawn over 2 m from their place; and the
    /// widest offset it was closing, the most drawn in a frame.
    gaps: u64,
    gaps_by: [u64; 4],
    cutting_off: u64,
    widest: f32,
    most_drawn: u32,
    /// Frames over a tenth of a second of real time (hitches).
    long_frames: u64,
    last_real: f64,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DFT_FLOWAUDIT").is_some())
}

/// Whether cutter `id` is one of the watched.
#[inline]
pub fn watched(id: u32) -> bool {
    dft_sim::noise::hash(id as u64, 0, 0, 0xA0D1) as u32 % SAMPLE == 0
}

/// Cutter `id` was drawn at (x, y) this frame (call only when `on()`).
pub fn note(id: u32, x: f64, y: f64) {
    if !watched(id) {
        return;
    }
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(State::default).notes.push((id, x, y));
}

/// Several at once (from a worker's own list).
pub fn note_all(list: &[(u32, f64, f64)]) {
    if list.is_empty() {
        return;
    }
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(State::default).notes.extend_from_slice(list);
}

/// Flock flow's counts for this frame (see `State::gaps`).
pub fn flow_stats(st: &crate::flockflow::Stats) {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(State::default);
    s.gaps += st.gaps as u64;
    for k in 0..4 {
        s.gaps_by[k] += st.gaps_by[k] as u64;
    }
    s.cutting_off += st.cutting_off as u64;
    s.widest = s.widest.max(st.widest);
    s.most_drawn = s.most_drawn.max(st.drawn);
}

fn zoom_class(mpp: f64) -> usize {
    if mpp <= 0.6 {
        0
    } else if mpp <= 2.0 {
        1
    } else if mpp <= 4.0 {
        2
    } else if mpp < 5.0 {
        3
    } else {
        4
    }
}

/// The frame is drawn: game time `now`, real time `real_t`, the zoom, the
/// window's bounds in the world (l, b, r, t), which method drew the cutters
/// (any number that changes when the method does), where cutters may come
/// and go (haulers, drop-off points), and the mother swarm's inner radius.
pub fn frame(now: f64, real_t: f64, mpp: f64, bounds: (f64, f64, f64, f64), method: u8, containers: &[(f64, f64)], sky_r: f64) {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(State::default);
    let cur: HashMap<u32, (f64, f64)> = s.notes.drain(..).map(|(i, x, y)| (i, (x, y))).collect();
    let dt = now - s.prev_t;
    if s.last_real > 0.0 && real_t - s.last_real > 0.1 {
        s.long_frames += 1;
    }
    s.last_real = real_t;
    if (mpp / s.prev_mpp.max(1e-9)).ln().abs() > 0.002 {
        s.zoom_changed_at = real_t;
    }
    let zooming = (real_t - s.zoom_changed_at < 0.5) as usize;
    let changed = (method != s.prev_method) as usize;
    // Well inside both this frame's window and the last's.
    let shrink = |b: (f64, f64, f64, f64)| {
        let (mx, my) = (0.12 * (b.2 - b.0), 0.12 * (b.3 - b.1));
        (b.0 + mx, b.1 + my, b.2 - mx, b.3 - my)
    };
    let (a, c) = (shrink(bounds), shrink(s.prev_bounds));
    let inside = |p: (f64, f64)| p.0 > a.0.max(c.0) && p.0 < a.2.min(c.2) && p.1 > a.1.max(c.1) && p.1 < a.3.min(c.3);
    // 0 in the open, 1 in a waiting cloud, 2 at something it can go into.
    let place = |p: (f64, f64)| -> u8 {
        if p.0.hypot(p.1) > sky_r - 40.0 {
            return 2;
        }
        let d = containers.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f64::INFINITY, f64::min);
        if d < CONTAINER_M {
            2
        } else if d < CLOUD_M {
            1
        } else {
            0
        }
    };
    let zc = zoom_class(mpp);
    if dt > 0.0 && dt < 5.0 && s.frames > 0 {
        s.frames += 1;
        s.watched += cur.len() as u64;
        for (id, &p) in &cur {
            match s.prev.get(id) {
                Some(&q) => {
                    let d = (p.0 - q.0).hypot(p.1 - q.1);
                    if d > JUMP_M && d / dt > JUMP_MPS && (inside(p) || inside(q)) {
                        // (Out of a hauler: a slot the simulation gave
                        // another flock, shown going into one hauler and
                        // coming out of another; counted apart.)
                        if d > 40.0 && place(p) == 2 {
                            s.transits += 1;
                            continue;
                        }
                        if std::env::var_os("DFT_FLOWDBG").is_some() && dt < 0.05 && s.jumps[0][0] % 20 == 0 {
                            eprintln!("auditjump id {} {:.0} m/s: ({:.1},{:.1}) -> ({:.1},{:.1}) dt {:.3} mpp {:.2}", id & 0x7FFF_FFFF, d / dt, q.0, q.1, p.0, p.1, dt, mpp);
                        }
                        s.jumps[changed][zooming] += 1;
                        s.by_zoom[zc][0] += 1;
                        s.worst_jump = s.worst_jump.max(d);
                    }
                }
                None => {
                    match (inside(p), place(p)) {
                        (true, 0) => {
                            s.pops[changed][zooming] += 1;
                            s.by_zoom[zc][1] += 1;
                        }
                        (true, 1) => s.cloud_pops += 1,
                        _ => {}
                    }
                }
            }
        }
        for (id, &q) in &s.prev {
            if !cur.contains_key(id) && inside(q) {
                match place(q) {
                    0 => {
                        s.pops[changed][zooming] += 1;
                        s.by_zoom[zc][2] += 1;
                    }
                    1 => s.cloud_pops += 1,
                    _ => {}
                }
            }
        }
    } else {
        s.frames += 1;
    }
    s.prev = cur;
    s.prev_t = now;
    s.prev_bounds = bounds;
    s.prev_method = method;
    s.prev_mpp = mpp;
    if real_t - s.last_print > 10.0 {
        s.last_print = real_t;
        print(s);
    }
}

fn print(s: &State) {
    eprintln!(
        "flowaudit frames {} watched {} | jumps: steady {} zooming {} at a method change {} | pops: steady {} zooming {} at a method change {} in clouds {} through haulers {} | worst jump {:.0} m | by zoom [jumps, in, out] <0.6 {:?} 0.6-2 {:?} 2-4 {:?} 4-5 {:?} >5 {:?} | flow: gaps {} {:?} cutting-off {} widest {:.0} m most drawn {} | long frames {}",
        s.frames,
        s.watched,
        s.jumps[0][0],
        s.jumps[0][1],
        s.jumps[1][0] + s.jumps[1][1],
        s.pops[0][0],
        s.pops[0][1],
        s.pops[1][0] + s.pops[1][1],
        s.cloud_pops,
        s.transits,
        s.worst_jump,
        s.by_zoom[0],
        s.by_zoom[1],
        s.by_zoom[2],
        s.by_zoom[3],
        s.by_zoom[4],
        s.gaps,
        s.gaps_by,
        s.cutting_off,
        s.widest,
        s.most_drawn,
        s.long_frames,
    );
}

/// The totals so far, printed (at the end of a scripted run).
pub fn report() {
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = g.as_ref() {
        print(s);
    }
}
