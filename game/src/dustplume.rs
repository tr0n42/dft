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
const JOIN: f64 = 0.6;
/// How long a patch's dust stays once nothing more is poured in (s): it
/// rises a little, drifts with the wind and breaks up into the air.
const AFTER_S: f64 = 18.0;

struct Pour {
    at: (f64, f64),
    rise: f64,
    spread: f64,
    size: f32,
    amount: f32,
    heat: f32,
}

struct Patch {
    mouth: (f64, f64),
    last: f64,
    seed: u64,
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
pub fn pour_amount(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32) {
    pour_hot(x, y, rise, spread, size, amount, 0.15);
}

/// As `pour_amount`, as hot as `heat` (a vent's gas, rising on it).
pub fn pour_hot(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32, heat: f32) {
    let mut q = POURS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < 4000 && amount > 0.0 {
        q.push(Pour { at: (x, y), rise, spread, size, amount, heat });
    }
}

/// Steps and paints every patch's plume.
pub fn draw(v: &View, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    let pours = std::mem::take(&mut *POURS.lock().unwrap_or_else(|e| e.into_inner()));
    let mut patches = PATCHES.lock().unwrap_or_else(|e| e.into_inner());
    if pours.is_empty() && patches.is_empty() {
        return;
    }
    patches.retain(|p| now - p.last < AFTER_S + 2.0 && now >= p.last - 1.0);
    // Each pour to the plume it falls in (the nearest within JOIN of its
    // reach), or a new one round it: its sources this frame.
    let mut by: HashMap<usize, Vec<crate::plume::Source>> = HashMap::new();
    for (n, p) in pours.iter().enumerate() {
        let near = patches.iter().enumerate().map(|(i, q)| (i, (q.mouth.0 - p.at.0).hypot(q.mouth.1 - p.at.1))).filter(|x| x.1 < JOIN * REACH_M).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        let key = match near {
            Some(i) => i,
            None => {
                patches.push(Patch { mouth: p.at, last: now, seed: dft_sim::noise::hash((p.at.0 * 4.0) as i64 as u64, (p.at.1 * 4.0) as i64, (now * 10.0) as i64, 0xD057) });
                patches.len() - 1
            }
        };
        let e = &mut patches[key];
        e.last = now;
        let rr = p.at.0.hypot(p.at.1).max(1.0);
        let up = (p.at.0 / rr, p.at.1 / rr);
        let side = (-up.1, up.0);
        let u = |k: u64| crate::rnd::unit(e.seed ^ (now * 60.0) as u64, n as u64 * 4 + k);
        let w = p.rise * (0.6 + 0.8 * u(0));
        let sd = (u(1) - 0.5) * p.spread;
        by.entry(key).or_default().push(crate::plume::Source {
            at: p.at,
            vel: (up.0 * w + side.0 * sd, up.1 * w + side.1 * sd),
            r: (if p.heat > 0.5 { 1.0 } else { 3.0 } * p.size as f64).max(3.0),
            dust: p.amount,
            heat: p.heat,
            knot: false,
            load: 0.0,
            tint: 1.0,
        });
    }
    let ids: Vec<u64> = patches
        .iter()
        .enumerate()
        .map(|(key, p)| {
            let id = p.seed ^ 0xD057_F1D0;
            let st = crate::plume::Style { pal: &crate::look::DUST, knot_own_s: 1.0, drag: 0.9, stretch: 0.25, grow: 0.06, thin_s: 60.0, knot_cool_s: 0.5, tone: 0.5, project: 0, shade_steps: true, tint_fade_s: 6.0, knot_area_m2: 0.0, knot_r: 0.8, veil: 0.03 };
            crate::plume::style(id, st);
            let src = by.remove(&key).unwrap_or_default();
            crate::plume::feed(id, p.mouth, REACH_M, now, &src, &[], 0.0, None, open);
            crate::plume::billow(id, 40.0);
            // Once no longer fed, breaking up into the air over AFTER_S.
            crate::plume::disperse(id, p.last + 1.0, AFTER_S - 1.0, 60.0);
            crate::plume::fade(id, (1.0 - (now - p.last - 0.8 * AFTER_S) / (0.2 * AFTER_S)).clamp(0.0, 1.0) as f32);
            id
        })
        .collect();
    if !ids.is_empty() {
        crate::plume::draw(v, crate::look::grid_m(v), now, under, &[], &[], &ids);
    }
}
