//! Kinetic strikes (Benjamin, 3 Dec): a projectile dropped from orbit, its
//! mass, shape and speed set by whoever calls it in (spotter drones, to
//! come; the test-blast panel now). It hits at an angle, going one way
//! along the ground; all it does it does with its speed:
//!
//! - Its energy is its motion's, half its mass times its speed squared
//!   (4.184e12 J a kiloton).
//! - It gets into the ground before that energy is let go, as deep as its
//!   length times the square root of how much denser it is than the ground
//!   (hydrodynamic penetration, Alekseevskii-Tate: a long rod goes deep, a
//!   ball stays near the top), less below HYDRO_MPS (it stays whole and
//!   slows). Its energy goes off half way along that path: a rod's as a
//!   buried charge (a dome, a vent), a ball's near the surface (a crater).
//! - What it throws goes mostly downrange, faster and flatter that way;
//!   little uprange from a shallow strike (the "forbidden zone"), and its
//!   crater reaches further downrange than up (`Impactor::lean`, carried on
//!   its blast's `BlastTimeline::lean` to its crater's throw).
//! - No radiation and no uranium. Fast enough (VAPOUR_MPS), it vaporises
//!   itself and some of the rock: a fireball of glowing vapour, as a
//!   conventional charge's hot gas is sized.
//!
//! Called in with a lead (`kinetic_incoming`), the screen is told where it
//! comes from and when it hits, to draw it coming in; its crater is worked
//! out meanwhile (`prime_kinetic`), as a test charge's is.
use super::*;
use crate::charge::Charge;

/// Energy of a kiloton of TNT (J).
pub const KT_J: f64 = 4.184e12;
/// Below this speed (m/s) a projectile stays whole as it goes in and gets
/// less far than the hydrodynamic depth (by the share of this its speed
/// is, to the KINETIC_SLOW_POW).
pub const HYDRO_MPS: f64 = 3_000.0;
const KINETIC_SLOW_POW: f64 = 0.7;
/// From this speed (m/s) it vaporises itself and the rock it hits, and its
/// blast glows (a fireball of rock vapour).
pub const VAPOUR_MPS: f64 = 12_000.0;
/// The ground's density if none is found where it hits (kg/m3).
const GROUND_KG_M3: f64 = 2_700.0;
/// Its energy goes off this share of the way along its path into the
/// ground.
const KINETIC_CENTRE: f64 = 0.5;

/// A projectile called in from orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impactor {
    /// Its mass (kg) and speed as it hits (m/s).
    pub mass_kg: f64,
    pub speed_mps: f64,
    /// Its shape: length over width (1 a stubby slug, about a ball; 20 a
    /// long rod), and what it is made of (kg/m3: tungsten 19,300, iron
    /// 7,800, rock 3,000, ice 900).
    pub aspect: f64,
    pub density: f64,
    /// How steeply it comes down (degrees over the level: 90 straight
    /// down), and which way it goes along the ground (+1 the way the angle
    /// round the body grows, -1 the other).
    pub angle_deg: f64,
    pub heading: f64,
}

impl Impactor {
    /// Its energy (kt of TNT).
    pub fn kt(&self) -> f64 {
        0.5 * self.mass_kg.max(0.0) * self.speed_mps * self.speed_mps / KT_J
    }

    /// Its width and length (m): a cylinder `aspect` times as long as wide.
    pub fn size_m(&self) -> (f64, f64) {
        let vol = self.mass_kg.max(1e-6) / self.density.max(1.0);
        let a = self.aspect.max(0.2);
        let d = (4.0 * vol / (std::f64::consts::PI * a)).cbrt();
        (d, a * d)
    }

    /// How far along its path it gets into ground `ground_kg_m3` dense (m).
    pub fn penetration_m(&self, ground_kg_m3: f64) -> f64 {
        let (_, l) = self.size_m();
        let hydro = l * (self.density / ground_kg_m3.max(100.0)).sqrt();
        hydro * (self.speed_mps / HYDRO_MPS).clamp(0.0, 1.0).powf(KINETIC_SLOW_POW)
    }

    /// Its way down (a unit vector) at `ground`, a point on the ground: down
    /// at its angle, along the ground its heading's way.
    pub fn way(&self, ground: (f64, f64)) -> (f64, f64) {
        let u = unit_of(ground);
        let t = (-u.1 * self.heading.signum(), u.0 * self.heading.signum());
        let a = self.angle_deg.clamp(5.0, 90.0).to_radians();
        (-u.0 * a.sin() + t.0 * a.cos(), -u.1 * a.sin() + t.1 * a.cos())
    }

    /// How much it throws downrange: signed the way of its heading, 0
    /// straight down, up to 1 grazing (the cosine of its angle).
    pub fn lean(&self) -> f64 {
        self.angle_deg.clamp(5.0, 90.0).to_radians().cos() * self.heading.signum()
    }

    /// Whether its blast glows (see VAPOUR_MPS).
    pub fn vapour(&self) -> bool {
        self.speed_mps >= VAPOUR_MPS
    }
}

/// A kinetic strike on its way (for the screen): where it hits, its way
/// down, and when it hits (game s).
#[derive(Clone, Copy, Debug)]
pub struct Incoming {
    pub ground: (f64, f64),
    pub way: (f64, f64),
    pub t_hit: f64,
    pub imp: Impactor,
    /// Whether the body has air (a glowing trail through it).
    pub air: bool,
}

impl Sim {
    /// Where a projectile hitting the ground under `over` lets its energy
    /// go, how deep that is under the ground (m), and where it hits.
    pub fn kinetic_point(&self, over: (f64, f64), imp: &Impactor) -> ((f64, f64), f64, (f64, f64)) {
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        let ground = (a.cos() * g, a.sin() * g);
        // The ground's own density just under where it hits.
        let c = cell_of((a.cos() * (g - 1.5), a.sin() * (g - 1.5)));
        let m = self.world.material(c.0, c.1);
        let rho = if m == VACUUM { GROUND_KG_M3 } else { self.world.planet.mats.get(m).density.max(100.0) };
        let p = KINETIC_CENTRE * imp.penetration_m(rho);
        let w = imp.way(ground);
        let at = (ground.0 + w.0 * p, ground.1 + w.1 * p);
        let depth = p * imp.angle_deg.clamp(5.0, 90.0).to_radians().sin();
        (at, depth, ground)
    }

    /// A projectile called in to hit the ground under `over` at game time
    /// `t_hit`: the screen is told, to draw it coming in.
    pub fn kinetic_incoming(&mut self, over: (f64, f64), imp: Impactor, t_hit: f64) {
        let (_, _, ground) = self.kinetic_point(over, &imp);
        let way = imp.way(ground);
        if self.strikes.len() < 64 {
            let air = self.has_air();
            self.strikes.push(Incoming { ground, way, t_hit, imp, air });
        }
    }

    /// Its crater worked out ahead, as a test charge's is (see
    /// `prime_test_blast`), with the view on its way to `mpp` m a pixel.
    pub fn prime_kinetic(&mut self, over: (f64, f64), imp: Impactor, mpp: f64) {
        let (at, depth, _) = self.kinetic_point(over, &imp);
        self.impact_note(at, imp);
        let block = if mpp <= 2.0 { 1 } else { crate::sandbox::block_for_mpp(mpp) };
        self.prime_blast(at, imp.kt(), Charge::Kinetic, depth, block);
    }

    /// A projectile called in on the ground under `over`, to hit `lead_s`
    /// game seconds from now (a spotter's call; the test panel's
    /// countdown): the screen is told, its crater is worked out meanwhile
    /// for a view at `mpp` m a pixel (`prime`), and it goes off on time
    /// (`kinetic_due`).
    pub fn kinetic_call(&mut self, over: (f64, f64), imp: Impactor, lead_s: f64, mpp: f64, prime: bool) {
        let t_hit = self.time() + lead_s.max(0.0);
        self.kinetic_incoming(over, imp, t_hit);
        if prime {
            self.prime_kinetic(over, imp, mpp);
        }
        self.kinetic_calls.push((t_hit, over, imp));
    }

    /// The strikes called in that are due, set off (each tick).
    pub(super) fn kinetic_due(&mut self) {
        if self.kinetic_calls.is_empty() {
            return;
        }
        let now = self.time() + 0.5 * self.eco.tick_s;
        let mut k = 0;
        while k < self.kinetic_calls.len() {
            if self.kinetic_calls[k].0 <= now {
                let (_, over, imp) = self.kinetic_calls.remove(k);
                self.kinetic_strike(over, imp);
            } else {
                k += 1;
            }
        }
    }

    /// A projectile hits the ground under `over` now.
    pub fn kinetic_strike(&mut self, over: (f64, f64), imp: Impactor) {
        let (at, depth, _) = self.kinetic_point(over, &imp);
        self.impact_note(at, imp);
        self.blast_start(at, imp.kt(), 0.0, Charge::Kinetic, &[], 0.0, Some(depth));
        let c0 = cell_of(at);
        self.impacts.retain(|e| e.0 != c0);
    }

    /// The projectile whose blast goes off at `at` (see `blast_setup`).
    fn impact_note(&mut self, at: (f64, f64), imp: Impactor) {
        let c0 = cell_of(at);
        self.impacts.retain(|e| e.0 != c0);
        if self.impacts.len() >= 64 {
            self.impacts.remove(0);
        }
        self.impacts.push((c0, imp));
    }

    /// The projectile, if any, whose blast goes off at `at`.
    pub(super) fn impact_at(&self, at: (f64, f64)) -> Option<Impactor> {
        let c0 = cell_of(at);
        self.impacts.iter().find(|e| e.0 == c0).map(|e| e.1)
    }
}
