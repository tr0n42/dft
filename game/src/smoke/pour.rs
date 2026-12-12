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
        at: (x, y),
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
            at: s.at,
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

/// How thick the smoke is at `p` (0 none; about 0.15 a cloud's edge), for
/// the ion beam's lightning and a laser's line of sight. The module keeps
/// its air on the graphics card with no copy read back yet, so this is 0
/// for now: those effects act as if the air were clear (as they have since
/// the module took over the beam's plume, 11 Dec).
pub fn thick_at(_p: (f64, f64)) -> f32 {
    0.0
}
