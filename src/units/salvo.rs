//! Salvos (Benjamin, 3 Dec: a MIRV, "multiple objects at varying numbers,
//! spread, and heights; we'll need the functionality later for more than
//! just this"): one call that sends many things to many places, at many
//! heights, a little apart in time. `Salvo::drops` works out where each
//! goes (along the ground from the aim, how high, how much later), and is
//! kept apart from what is sent, so anything that comes down in numbers
//! can use it (warheads, kinetic slugs, and later whatever else is
//! dropped or deployed). `Sim::salvo_call` sends charges with it: kinetic
//! projectiles as kinetic strikes, any other charge as a blast going off
//! at its height (on or under the ground for a height of 0 or less), each
//! called in with its lead, seen coming in.
use super::*;
use crate::charge::Charge;

/// How a salvo's drops lie along the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Pattern {
    /// Anywhere across the spread, at random.
    #[default]
    Scatter,
    /// Evenly along it, end to end.
    Line,
    /// Most near the middle, fewer out to the edges.
    Cluster,
}

impl Pattern {
    pub const ALL: [Pattern; 3] = [Pattern::Scatter, Pattern::Line, Pattern::Cluster];

    pub fn name(self) -> &'static str {
        match self {
            Pattern::Scatter => "scatter",
            Pattern::Line => "line",
            Pattern::Cluster => "cluster",
        }
    }

    pub fn parse(s: &str) -> Option<Pattern> {
        let s = s.trim().to_ascii_lowercase();
        Pattern::ALL.into_iter().find(|p| !s.is_empty() && p.name().starts_with(&s))
    }
}

/// A salvo: how many, how far apart, how high, how spread out in time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Salvo {
    pub count: u32,
    /// How far either side of the aim along the ground they may land (m).
    pub spread_m: f64,
    pub pattern: Pattern,
    /// How high over the ground each goes off, from and to (m; picked for
    /// each between the two; 0 on the ground).
    pub height_min_m: f64,
    pub height_max_m: f64,
    /// Over how long they arrive, the first to the last (s).
    pub stagger_s: f64,
    /// Sent in sequence (Benjamin, 3 Dec: "sequential"): `waves`
    /// projectiles fired from orbit one after another, `interval_s` apart,
    /// each carrying a payload of `count` spread `spread_m` either side
    /// (1: all at once).
    pub waves: u32,
    pub interval_s: f64,
}

/// One of a salvo's drops: along the ground from the aim (m, either way),
/// how high (m over the ground), and how long after the first (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SalvoDrop {
    pub along_m: f64,
    pub height_m: f64,
    pub delay_s: f64,
}

/// The most in one payload, and in one salvo all told (each is a blast of
/// its own).
pub const SALVO_MAX: u32 = 64;
pub const SALVO_TOTAL_MAX: u32 = 256;
/// The most projectiles in sequence.
pub const SALVO_WAVES_MAX: u32 = 32;
/// The most of a salvo's blasts worked out ahead during its lead (the
/// rest are worked out as they go off).
const SALVO_PRIME_MAX: usize = 8;

impl Salvo {
    /// Where each of its drops goes, by its roll of the dice `seed` (the
    /// same every time for the same seed).
    pub fn drops(&self, seed: u64) -> Vec<SalvoDrop> {
        // In sequence: each projectile's payload, `interval_s` after the
        // last (at most SALVO_TOTAL_MAX all told).
        let waves = self.waves.clamp(1, SALVO_WAVES_MAX);
        let per = self.count.clamp(1, SALVO_MAX);
        let waves = waves.min((SALVO_TOTAL_MAX / per).max(1));
        (0..waves)
            .flat_map(|w| {
                let later = w as f64 * self.interval_s.max(0.0);
                self.payload(hash(seed, w as i64, 0, 0x5A19)).into_iter().map(move |d| SalvoDrop { delay_s: d.delay_s + later, ..d })
            })
            .collect()
    }

    /// One payload's drops (see `drops`).
    fn payload(&self, seed: u64) -> Vec<SalvoDrop> {
        let n = self.count.clamp(1, SALVO_MAX) as usize;
        let u = |i: usize, k: i64| crate::noise::unit(hash(seed, i as i64, k, 0x5A17));
        let (h0, h1) = (self.height_min_m.min(self.height_max_m), self.height_min_m.max(self.height_max_m));
        (0..n)
            .map(|i| {
                let s = self.spread_m.max(0.0);
                let along = match self.pattern {
                    Pattern::Scatter => (2.0 * u(i, 0) - 1.0) * s,
                    Pattern::Line => {
                        if n == 1 {
                            0.0
                        } else {
                            -s + 2.0 * s * i as f64 / (n - 1) as f64
                        }
                    }
                    // (The mean of three: bunched to the middle.)
                    Pattern::Cluster => ((u(i, 0) + u(i, 1) + u(i, 2)) / 1.5 - 1.0) * s,
                };
                let height = h0 + (h1 - h0) * u(i, 3);
                // (The first at once, the rest spread over the stagger.)
                let delay = if n == 1 { 0.0 } else { self.stagger_s.max(0.0) * if i == 0 { 0.0 } else { u(i, 4) } };
                SalvoDrop { along_m: along, height_m: height, delay_s: delay }
            })
            .collect()
    }
}

/// What a re-entry vehicle carrying a warhead looks like coming in (for
/// the screen only: a small, fast, steep streak).
fn warhead_look() -> Impactor {
    Impactor { mass_kg: 400.0, speed_mps: 7_000.0, aspect: 3.0, density: 2_000.0, angle_deg: 75.0, heading: 1.0 }
}

impl Sim {
    /// A salvo of `charge`s called in round the ground under `over`, the
    /// first to arrive `lead_s` game seconds from now: kinetic projectiles
    /// (`imp`) as kinetic strikes; any other charge of `kt` going off at
    /// each drop's height (or, for a height of 0 or less, at `depth_m` under
    /// the ground: None, as deep as a sapper buries it). Each is seen coming
    /// in; the first few are worked out ahead (`prime`) for a view at `mpp`.
    #[allow(clippy::too_many_arguments)]
    pub fn salvo_call(&mut self, over: (f64, f64), charge: Charge, kt: f64, depth_m: Option<f64>, imp: Option<Impactor>, salvo: &Salvo, lead_s: f64, mpp: f64, prime: bool) {
        let a0 = over.1.atan2(over.0);
        let r = self.world.planet.radius.max(1.0);
        let seed = hash(self.tick, (over.0 * 4.0) as i64, (over.1 * 4.0) as i64, 0x5A1F);
        for (i, d) in salvo.drops(seed).into_iter().enumerate() {
            let a = a0 + d.along_m / r;
            let p = (a.cos() * r, a.sin() * r);
            let lead = lead_s + d.delay_s;
            let prime_it = prime && i < SALVO_PRIME_MAX;
            if charge == Charge::Kinetic {
                let imp = imp.unwrap_or_else(warhead_look);
                self.kinetic_call(p, imp, lead, mpp, prime_it);
                continue;
            }
            let depth = if d.height_m > 0.0 { -d.height_m } else { depth_m.unwrap_or_else(|| self.test_blast_depth(kt)) };
            if prime_it && charge != Charge::Fissure {
                self.prime_test_blast(p, kt, depth, charge, mpp);
            }
            // Seen coming in, to where it goes off (not a buried one or a
            // fissure charge's dart, which are in the ground already).
            if depth <= 0.0 && charge != Charge::Fissure && self.strikes.len() < 64 {
                let g = self.ground_at(a, true);
                let at = (a.cos() * (g - depth), a.sin() * (g - depth));
                let look = Impactor { heading: if crate::noise::unit(hash(seed, i as i64, 9, 0x5A18)) < 0.5 { -1.0 } else { 1.0 }, ..warhead_look() };
                let air = self.has_air();
                self.strikes.push(Incoming { ground: at, way: look.way(at), t_hit: self.time() + lead, imp: look, air, rim_m: 0.0 });
            }
            self.charge_calls.push((self.time() + lead, p, kt, charge, depth));
        }
    }

    /// The charges called in that are due, set off (each tick).
    pub(super) fn charges_due(&mut self) {
        if self.charge_calls.is_empty() {
            return;
        }
        let now = self.time() + 0.5 * self.eco.tick_s;
        let mut k = 0;
        while k < self.charge_calls.len() {
            if self.charge_calls[k].0 <= now {
                let (_, over, kt, charge, depth) = self.charge_calls.remove(k);
                self.test_blast_of(over, kt, depth, charge);
            } else {
                k += 1;
            }
        }
    }
}
