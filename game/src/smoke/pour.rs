//! The ways the rest of the game puts smoke and dust into the smoke
//! module's air: a blast's loose dust (fx::blast_dust), the beats' pours
//! (cine.rs), vents and base surges (drones.rs), a fissure's gas, an ion
//! beam's plume, and the small puffs of units at work (fx::dust,
//! fx::smoke). All of it is the one simulated air (Benjamin, 12 Dec:
//! "remove all old smoke and replace it with the new entirely"): the older
//! fluid plumes (plume.rs, dustplume.rs, flow.rs, fluidpic.rs), the painted
//! clouds and the particle puffs are gone.

/// How much room (m) a pour asks for round it: its cloud's grid.
const REACH_M: f64 = 700.0;

/// Dust thrown up from (x, y) at `rise` m/s, `spread` m/s to the sides, in
/// blocks `size` m across (fx::blast_dust's).
pub fn pour(x: f64, y: f64, rise: f64, spread: f64, _life: f32, size: f32) {
    pour_amount(x, y, rise, spread, size, 1.2);
}

/// As `pour`, `amount` of it (a beat pouring every frame gives its rate
/// times the frame's time). Ground dust: cold, rock.
pub fn pour_amount(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32) {
    pour_full(x, y, rise, spread, (0.0, 0.0), size, amount, 0.0, 1.0);
}

/// As `pour_amount`, as hot as `heat` (a charge's gas, rising on it; 1.2 a
/// nuclear charge's, some 0.25 a chemical one's), its `tint` the share of
/// it that is rock dust (0 the charge's soot).
#[allow(clippy::too_many_arguments)]
pub fn pour_hot(x: f64, y: f64, rise: f64, spread: f64, size: f32, amount: f32, heat: f32, tint: f32) {
    pour_full(x, y, rise, spread, (0.0, 0.0), size, amount, heat, tint);
}

/// Every kind of pour: `out` a velocity of its own besides its rise (a base
/// surge's, running out along the ground). Its amount as concentration
/// (`smoke_pour_k` kg/m³ an amount), its heat as kelvin over the air, its
/// tint splitting rock dust from soot.
#[allow(clippy::too_many_arguments)]
pub fn pour_full(x: f64, y: f64, rise: f64, spread: f64, out: (f64, f64), size: f32, amount: f32, heat: f32, tint: f32) {
    if amount <= 0.0 {
        return;
    }
    let rr = x.hypot(y).max(1.0);
    let up = (x / rr, y / rr);
    let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * amount;
    let (vx, vy) = (up.0 * rise + out.0, up.1 * rise + out.1);
    super::source(super::Source {
        fuel: 0.0, burn: 0.0, age0: 0.0, at: (x, y),
        r: (2.0 * size as f64).max(4.0),
        dust: k * tint,
        soot: k * (1.0 - tint),
        steam: 0.0,
        heat: heat * 400.0,
        vel: (vx as f32, vy as f32),
        take: 0.15,
        size: REACH_M,
    });
    let _ = spread;
}

/// Room a cutter's wisp asks for either side (m), and how long it keeps it
/// after the last (s).
const WISP_ROOM_M: f64 = 24.0;
const WISP_KEEP_S: f64 = 20.0;

/// A thin wisp of a cutter's cutting at (x, y), game time `t` (Benjamin, 15
/// Dec: "make the puffs of smoke from cutter digging a smaller, closer to
/// the size of the cutter itself. I'm imaginin thin little wisps"): about a
/// cutter across (`wisp_r` m), a little rock dust and soot, barely warm,
/// rising slowly with a drift to one side (`side`, -1 to 1). `age` s: one
/// put in as if made that long ago (see drones.rs, the wisps resumed), risen
/// and drifted that far, wider and thinner. Its room is fine and brief
/// (`claim_wisps`): a grid of only wisps may be half a metre a cell.
pub fn wisp(x: f64, y: f64, t: f64, amount: f32, side: f64, age: f64) {
    let rr = x.hypot(y).max(1.0);
    let up = (x / rr, y / rr);
    let along = (-up.1, up.0);
    let rise = crate::tune::screen("wisp_rise", 1.2);
    let drift = 0.6 * side;
    let r0 = crate::tune::screen("wisp_r", 0.6);
    let a = age.max(0.0);
    // (Risen and drifted for `age`, spread as a puff does, thinning as it
    // spreads: the same smoke over a wider patch.)
    let (px, py) = (x + up.0 * rise * a + along.0 * drift * a, y + up.1 * rise * a + along.1 * drift * a);
    let r = r0 + 0.25 * a;
    let thin = (r0 / r).powi(2) as f32;
    let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * crate::tune::screen("wisp_amount", 4.0) as f32 * amount * thin;
    super::claim_wisps(px, py, WISP_ROOM_M, t, WISP_KEEP_S);
    // (Born near the end of smoke's life: it lives `wisp_life_s`, fading.)
    let life = (super::life_s() - crate::tune::screen("wisp_life_s", 5.0).max(0.5) + a).max(0.0) as f32;
    super::source(super::Source {
        fuel: 0.0, burn: 0.0, age0: life, at: (px, py),
        r,
        dust: k * 0.6,
        soot: k * 0.4,
        steam: 0.0,
        heat: if a > 0.0 { 0.0 } else { 20.0 },
        vel: ((up.0 * rise + along.0 * drift) as f32, (up.1 * rise + along.1 * drift) as f32),
        take: 0.3,
        size: 0.0,
    });
}

/// What an ion beam's plume pours each frame: where (m), its velocity
/// (m/s), radius (m), how much dust (1 a thick puff), how hot (0..2), and
/// the share of it that is rock dust (`tint`; else the beam's soot).
#[derive(Clone, Copy)]
pub struct PlumeSource {
    pub at: (f64, f64),
    pub vel: (f64, f64),
    pub r: f64,
    pub dust: f32,
    pub heat: f32,
    pub tint: f32,
}

/// An ion beam's plume into the air: its sources as sources (`smoke_plume_k`:
/// the concentration, kg/m³, a source's dust stands for; its heat as
/// kelvin), the chunks stirring it (where, their speed, their radius) as
/// bodies through the air; `reach` the room it asks for (m).
pub fn feed_plume(reach: f64, sources: &[PlumeSource], stirs: &[((f64, f64), (f64, f64), f64)]) {
    let k = crate::tune::screen("smoke_plume_k", 0.001) as f32;
    for s in sources {
        super::source(super::Source {
            fuel: 0.0, burn: 0.0, age0: 0.0, at: s.at,
            r: s.r.max(3.0),
            dust: k * s.dust * s.tint,
            soot: k * s.dust * (1.0 - s.tint),
            steam: 0.0,
            heat: s.heat * 1500.0,
            vel: (s.vel.0 as f32, s.vel.1 as f32),
            take: 0.5,
            size: reach,
        });
    }
    for &(at, vel, r) in stirs {
        super::mover(super::Mover { at, r: r.max(2.0), vel: (vel.0 as f32, vel.1 as f32), rate: 4.0 });
    }
}

/// How thick the smoke is at `p` (0 none; about 0.15 a cloud's edge, 0.35
/// well inside), for the ion beam's lightning and a laser's line of sight:
/// from each grid's coarse copy read back from the card every few frames
/// (8 cells a side each), its mean extinction (each kind's own, as drawn)
/// as opacity through `smoke_thick_m` (200 m).
pub fn thick_at(p: (f64, f64)) -> f32 {
    let maps = super::MAPS.lock().unwrap_or_else(|e| e.into_inner());
    let n = super::MAP_N as usize;
    let mut best = 0.0f32;
    let depth = crate::tune::screen("smoke_thick_m", 200.0) as f32;
    for (_, corner, h, when, m) in maps.iter() {
        if when.elapsed().as_secs_f64() > 2.0 || m.len() < n * n {
            continue;
        }
        let cell = h * (super::N as f64 / n as f64);
        let (gx, gy) = ((p.0 - corner.0) / cell - 0.5, (p.1 - corner.1) / cell - 0.5);
        if gx < -0.5 || gy < -0.5 || gx > n as f64 - 0.5 || gy > n as f64 - 0.5 {
            continue;
        }
        let (x0, y0) = (gx.floor().clamp(0.0, n as f64 - 1.0) as usize, gy.floor().clamp(0.0, n as f64 - 1.0) as usize);
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = ((gx - x0 as f64).clamp(0.0, 1.0) as f32, (gy - y0 as f64).clamp(0.0, 1.0) as f32);
        let at = |x: usize, y: usize| m[y * n + x].max(0.0);
        let c = (at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx) * (1.0 - ty) + (at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx) * ty;
        // (The map holds the drawing's extinction a metre, each kind's own.)
        best = best.max(1.0 - (-depth * c).exp());
    }
    best
}

/// Smoke from one of the Accumulator's stacks at (x, y), game time `t`
/// (accumulator.rs): a plume sized to what makes it (the art critic, 15 Dec),
/// its room claimed only while in view (the performance critic). With its
/// soot share (the rest rock dust) and, for the heart's
/// fission vent, steam instead.
pub fn stack_full(x: f64, y: f64, t: f64, amount: f32, side: f64, soot_share: f32, steam: bool) {
    let rr = x.hypot(y).max(1.0);
    let up = (x / rr, y / rr);
    let along = (-up.1, up.0);
    let rise = crate::tune::screen("stack_rise", 7.0);
    let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * crate::tune::screen("stack_amount", 0.6) as f32 * amount;
    super::claim_wisps(x, y, 60.0, t, WISP_KEEP_S);
    super::source(super::Source {
        fuel: 0.0, burn: 0.0, age0: 0.0, at: (x, y),
        r: crate::tune::screen("stack_r", 1.5),
        dust: if steam { 0.0 } else { k * (1.0 - soot_share) },
        soot: if steam { 0.0 } else { k * soot_share },
        steam: if steam { k } else { 0.0 },
        heat: 60.0,
        vel: ((up.0 * rise + along.0 * side) as f32, (up.1 * rise + along.1 * side) as f32),
        take: 0.3,
        size: 0.0,
    });
}

/// Dust kicked up where one of the Accumulator's feet lands: a low ring of
/// rock dust `size` m across, spreading along the ground.
pub fn foot_dust(x: f64, y: f64, t: f64, size: f32) {
    let rr = x.hypot(y).max(1.0);
    let up = (x / rr, y / rr);
    let along = (-up.1, up.0);
    let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * crate::tune::screen("foot_dust", 2.0) as f32;
    super::claim_wisps(x, y, 40.0, t, WISP_KEEP_S);
    for side in [-1.0f64, 1.0] {
        super::source(super::Source {
            fuel: 0.0, burn: 0.0, age0: 0.0, at: (x + along.0 * side * size as f64 * 0.3, y + along.1 * side * size as f64 * 0.3),
            r: size as f64 * 0.3,
            dust: k,
            soot: 0.0,
            steam: 0.0,
            heat: 5.0,
            vel: ((up.0 * 0.8 + along.0 * side * 3.0) as f32, (up.1 * 0.8 + along.1 * side * 3.0) as f32),
            take: 0.3,
            size: 0.0,
        });
    }
}

/// Fire put into the fluid (docs/design/fluid-fire.md): fuel that burns
/// where it is hot and has air, heat, and what glows (dust, soot), at game
/// time `t`, its room claimed round it. Nothing on a body with no air
/// (nothing burns, and there is no gas to hold the heat).
pub fn fire(p: &crate::energy_art::FirePuff, t: f64) {
    if super::vacuum() {
        return;
    }
    let k = crate::tune::screen("fire_pour_k", 1.0) as f32;
    if k <= 0.0 {
        return;
    }
    if p.room > 0.0 {
        let mut q = super::CLAIMS_IN.lock().unwrap_or_else(|e| e.into_inner());
        q.push(super::Claim { lo: (p.at.0 - p.room, p.at.1 - p.room), hi: (p.at.0 + p.room, p.at.1 + p.room), t, born: None, feed_s: 0.0, keep: Some(p.keep), fine: p.room < 200.0 });
    }
    super::source(super::Source {
        fuel: p.fuel * k,
        burn: p.burn,
        age0: 0.0,
        at: p.at,
        r: p.r,
        dust: p.dust * k,
        soot: p.soot * k,
        steam: 0.0,
        heat: p.heat,
        vel: p.vel,
        take: 0.6,
        size: p.room,
    });
}
