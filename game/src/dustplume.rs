//! A blast's loose dust as fluid smoke (behind `fluid_smoke`): what a
//! fissure's cracks and pools, or a vent, throw up (fx::blast_dust) poured
//! into one plume (plume.rs) per patch of ground, rather than flung as loose
//! blocks, which read as sprites over the fluid (Benjamin, 10 Dec: "looks
//! like there's sprites drawn over the fluid sim and it's ugly"). Each patch
//! is a plume of its own, kept while it is fed and for a while after,
//! breaking up into the air once it is no longer fed.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::view::View;

/// How far either side of its first dust one plume reaches (m): dust
/// poured within JOIN of it goes into it, so a fissure's dust is one fluid.
/// (A plume to each 500 m square, each round its first dust, overlapped,
/// and where two did the dust was drawn twice: dark boxes.)
const REACH_M: f64 = 700.0;
/// (Within 0.6 of it, dust a little further out started a plume of its own
/// whose grid overlapped the first: art critic, 10 Dec.)
const JOIN: f64 = 0.9;
/// How long a patch's dust stays once nothing more is poured in (s, times
/// the lever's `smoke_life`): its coarse part settling back, its fine part
/// drifting on the wind and breaking up into the air. (18 s and then faded
/// out where it hung, on no lever: accuracy critic, 10 Dec.)
const AFTER_S: f64 = 30.0;
/// How heavy its dust is (plume.rs `settle`): heavier than the air, so it
/// falls back and runs along the ground unless hot gas lifts it (it had no
/// weight and every pour was warm, so cold ground dust climbed for ever:
/// accuracy critic, 10 Dec).
const SETTLE: f32 = 1.0;
/// How fast its own wind dies (1/s): at 0.9 a burst's pour stalled at
/// half the height the painted one reached in its first two seconds
/// (cinematic and art critics, 10 Dec).
const DRAG: f32 = 0.35;

struct Pour {
    at: (f64, f64),
    rise: f64,
    spread: f64,
    out: (f64, f64),
    size: f32,
    amount: f32,
    heat: f32,
    tint: f32,
}

struct Patch {
    mouth: (f64, f64),
    last: f64,
    seed: u64,
    /// The biggest it has been fed at (m): its billows and the air's eddies
    /// sized by it, not fixed (accuracy critic, 10 Dec).
    scale: f64,
}

static POURS: Mutex<Vec<Pour>> = Mutex::new(Vec::new());
static PATCHES: Mutex<Vec<Patch>> = Mutex::new(Vec::new());

/// Dust thrown up from (x, y) at `rise` m/s, `spread` m/s to the sides, in
/// blocks `size` m across (fx::blast_dust's): poured in at the next draw.
pub fn pour(x: f64, y: f64, rise: f64, spread: f64, _life: f32, size: f32) {
    pour_amount(x, y, rise, spread, size, 1.2);
}

/// As `pour`, `amount` of it (a beat pouring every frame gives its rate
/// times the frame's time).
/// Ground dust: cold, rock (DUST's colours).
pub fn pour_amount(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32) {
    pour_full(x, y, rise, spread, (0.0, 0.0), size, amount, 0.0, 1.0);
}

/// As `pour_amount`, as hot as `heat` (a charge's gas, rising on it; 1.2 a
/// nuclear charge's, some 0.25 a chemical one's), its `tint` the share of
/// it that is rock dust (0 the charge's soot).
pub fn pour_hot(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32, heat: f32, tint: f32) {
    pour_full(x, y, rise, spread, (0.0, 0.0), size, amount, heat, tint);
}

/// Every kind of pour: `out` a velocity of its own besides its rise and
/// spread (a base surge's, running out along the ground).
#[allow(clippy::too_many_arguments)]
pub fn pour_full(x: f64, y: f64, rise: f64, spread: f64, out: (f64, f64), size: f32, amount: f32, heat: f32, tint: f32) {
    // (Into the smoke module when it is on: one air for all smoke. Its
    // amount as concentration (`smoke_pour_k` kg/m³ an amount), its heat as
    // kelvin over the air, its tint splitting rock dust from soot.)
    if crate::smoke::on() {
        if amount <= 0.0 {
            return;
        }
        let rr = x.hypot(y).max(1.0);
        let up = (x / rr, y / rr);
        let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * amount;
        crate::smoke::source(crate::smoke::Source {
            at: (x, y),
            r: (2.0 * size as f64).max(4.0),
            dust: k * tint,
            soot: k * (1.0 - tint),
            steam: 0.0,
            heat: heat * 400.0,
            vel: ((up.0 * rise + out.0) as f32, (up.1 * rise + out.1) as f32),
            take: 0.15,
            size: REACH_M,
        });
        let _ = spread;
        return;
    }
    let mut q = POURS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < 6000 && amount > 0.0 {
        q.push(Pour { at: (x, y), rise, spread, out, size, amount, heat, tint });
    }
}

/// Steps and paints every patch's plume.
pub fn draw(v: &View, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    // (DFT_HIDE=d: left out.)
    if crate::fx::hidden('d') {
        return;
    }
    let pours = std::mem::take(&mut *POURS.lock().unwrap_or_else(|e| e.into_inner()));
    let mut patches = PATCHES.lock().unwrap_or_else(|e| e.into_inner());
    if pours.is_empty() && patches.is_empty() {
        return;
    }
    let after = AFTER_S * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeLife);
    patches.retain(|p| now - p.last < after + 2.0 && now >= p.last - 1.0);
    // Each pour to the plume it falls in (the nearest within JOIN of its
    // reach), or a new one round it: its sources this frame.
    let mut by: HashMap<usize, Vec<crate::plume::Source>> = HashMap::new();
    for (n, p) in pours.iter().enumerate() {
        let near = patches.iter().enumerate().map(|(i, q)| (i, (q.mouth.0 - p.at.0).hypot(q.mouth.1 - p.at.1))).filter(|x| x.1 < JOIN * REACH_M).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        let key = match near {
            Some(i) => i,
            None => {
                patches.push(Patch { mouth: p.at, last: now, seed: dft_sim::noise::hash((p.at.0 * 4.0) as i64 as u64, (p.at.1 * 4.0) as i64, (now * 10.0) as i64, 0xD057), scale: 0.0 });
                patches.len() - 1
            }
        };
        let e = &mut patches[key];
        e.last = now;
        e.scale = e.scale.max(4.0 * p.size as f64);
        let rr = p.at.0.hypot(p.at.1).max(1.0);
        let up = (p.at.0 / rr, p.at.1 / rr);
        let side = (-up.1, up.0);
        let u = |k: u64| crate::rnd::unit(e.seed ^ (now * 60.0) as u64, n as u64 * 4 + k);
        let w = p.rise * (0.6 + 0.8 * u(0));
        let sd = (u(1) - 0.5) * p.spread;
        by.entry(key).or_default().push(crate::plume::Source {
            at: p.at,
            vel: (up.0 * w + side.0 * sd + p.out.0, up.1 * w + side.1 * sd + p.out.1),
            r: (if p.heat > 0.5 { 1.0 } else { 3.0 } * p.size as f64).max(3.0),
            dust: p.amount,
            heat: p.heat,
            knot: false,
            load: 0.0,
            tint: p.tint,
        });
    }
    let ids: Vec<u64> = patches
        .iter()
        .enumerate()
        .map(|(key, p)| {
            let id = p.seed ^ 0xD057_F1D0;
            // (SOOT for a charge's own gas, DUST for the ground's, as the
            // surface blast's cloud: one painter, one palette for all of a
            // blast's smoke and dust (art critic, 10 Dec). Its rock dust
            // stays rock dust.)
            let st = crate::plume::Style { pal: &crate::look::SOOT, knot_own_s: 1.0, drag: DRAG, stretch: 0.25, grow: 0.06, thin_s: 150.0, knot_cool_s: 0.5, tone: 0.45, project: 0, shade_steps: true, tint_fade_s: 0.0, knot_area_m2: 0.0, knot_r: 0.8, veil: 0.03 };
            crate::plume::style(id, st);
            let src = by.remove(&key).unwrap_or_default();
            crate::plume::feed(id, p.mouth, REACH_M, now, &src, &[], SETTLE, None, open);
            let sc = p.scale.clamp(20.0, 400.0);
            crate::plume::billow(id, sc);
            // Once no longer fed, breaking up into the air over its time
            // (nothing faded out where it hangs: the tears take the last).
            crate::plume::disperse(id, p.last + 1.0, after - 1.0, 1.5 * sc);
            id
        })
        .collect();
    if !ids.is_empty() {
        crate::plume::draw(v, crate::look::grid_m(v), now, under, &[], &[], &ids);
    }
}
