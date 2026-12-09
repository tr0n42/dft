//! The kinds of blast (Benjamin, 27 Nov: "visually appealing and
//! spectacular"). Nuclear and conventional are built; the rest are coming,
//! one at a time, each with its own sequence of events (see
//! docs/explosion-sequence.md). Until a kind is built it goes off as a
//! nuclear one, and the test-blast panel shows it greyed out.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Charge {
    /// Fission: a fireball and flash in the open, glowing gas, baked rock.
    #[default]
    Nuclear,
    /// Chemical: vents sooner, brown fumes, no glow.
    Conventional,
    /// A blinding white-violet gamma flash reaching far, a tight hot
    /// fireball, a smaller blast for its size.
    Antimatter,
    /// A dart driven into the ground cracks it in a fan of fissures below,
    /// fills them with a flowing explosive (no air needed) and sets them
    /// off from the dart outward: the ground heaves, is loosened, and
    /// slumps into the fissures; no crater. (It replaced a fuel-air
    /// charge, 28 Nov.)
    Fissure,
    /// Something dropped from orbit: a streak down at an angle, a lopsided
    /// crater, rock thrown downrange.
    Kinetic,
    /// A jet punched straight down: a narrow glowing shaft, a plume shot
    /// back up.
    Shaped,
    /// Everything dragged inward and crushed into a glowing ball, then a
    /// flash and a rebound.
    Gravity,
    /// Superheated acid that digests whatever it touches into a hot slurry
    /// that runs and eats its way down.
    Acid,
    /// From orbit: a charged-particle beam boring a glass-lined shaft, or
    /// cutting a trench as it sweeps (docs/destructive-toybox.md).
    Ion,
    /// From orbit: a mirror array's focused sunlight, slowly melting a
    /// spreading pool of lava.
    Lance,
    /// From orbit: a magnetised plasma toroid hitting as a ball of fire, a
    /// dazzling flash, a broad shallow melt and a strong air blast.
    Plasma,
    /// From orbit: a stream of antimatter pellets, a row of annihilation
    /// blasts walking along the ground.
    Annihilation,
    /// Buried: shakes the ground until it slides, sinks and caves in.
    Seismic,
}

impl Charge {
    /// Every kind, in the order they are built.
    pub const ALL: [Charge; 13] = [Charge::Nuclear, Charge::Conventional, Charge::Antimatter, Charge::Fissure, Charge::Kinetic, Charge::Shaped, Charge::Gravity, Charge::Acid, Charge::Ion, Charge::Lance, Charge::Plasma, Charge::Annihilation, Charge::Seismic];

    pub fn name(self) -> &'static str {
        match self {
            Charge::Nuclear => "nuclear",
            Charge::Conventional => "conventional",
            Charge::Antimatter => "antimatter",
            Charge::Fissure => "fissure",
            Charge::Kinetic => "kinetic",
            Charge::Shaped => "shaped",
            Charge::Gravity => "gravity",
            Charge::Acid => "acid",
            Charge::Ion => "ion cannon",
            Charge::Lance => "solar lance",
            Charge::Plasma => "plasma bolt",
            Charge::Annihilation => "annihilation beam",
            Charge::Seismic => "seismic resonator",
        }
    }

    /// From its name, or the first letters of it ("conv", "anti").
    pub fn parse(s: &str) -> Option<Charge> {
        let s = s.trim().to_ascii_lowercase();
        if s.is_empty() {
            return None;
        }
        if s == "nuke" {
            return Some(Charge::Nuclear);
        }
        Charge::ALL.into_iter().find(|c| c.name().starts_with(&s))
    }

    /// Whether its own sequence of events is built yet.
    pub fn built(self) -> bool {
        matches!(self, Charge::Nuclear | Charge::Conventional | Charge::Antimatter | Charge::Fissure | Charge::Kinetic | Charge::Ion)
    }

    /// Whether it goes off as a nuclear blast does (glowing gas, a fireball
    /// and heat flash in the open, baked rock): nuclear, antimatter (with its
    /// own fireball, flash and radiation), and for now every kind not built
    /// yet. Not conventional or fissure (chemical: fumes, no glow).
    pub fn nuclear(self) -> bool {
        !matches!(self, Charge::Conventional | Charge::Fissure | Charge::Kinetic)
    }

    /// Whether it holds uranium (some of it left in the rubble): nuclear,
    /// and for now every kind not built yet. Not antimatter.
    pub fn fissile(self) -> bool {
        self.nuclear() && self != Charge::Antimatter
    }

    /// A sapper's charge, from the uranium in it.
    pub fn of_fissile(fissile_kg: f64) -> Charge {
        if fissile_kg > 0.0 { Charge::Nuclear } else { Charge::Conventional }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for c in Charge::ALL {
            assert_eq!(Charge::parse(c.name()), Some(c));
        }
        assert_eq!(Charge::parse("conv"), Some(Charge::Conventional));
        assert_eq!(Charge::parse("nuke"), Some(Charge::Nuclear));
        assert_eq!(Charge::parse("x"), None);
    }

    /// An antimatter charge on the ground: the air glowing 900 m round, a
    /// fireball of 41 m (a nuclear one's is 221), a weaker heat flash, a
    /// bowl twice as big; buried, no glow; no uranium in it.
    #[test]
    fn antimatter_in_the_open() {
        use crate::swarm::BlastTimeline;
        let a = BlastTimeline::of(Charge::Antimatter, 10.0, 0.0, 3_000.0, true);
        let n = BlastTimeline::of(Charge::Nuclear, 10.0, 0.0, 3_000.0, true);
        assert!((a.glow_m - 900.0).abs() < 1e-6 && n.glow_m == 0.0, "{a:?}");
        assert!((a.fireball_m - 41.0).abs() < 1e-6 && n.fireball_m > 200.0, "{a:?} {n:?}");
        assert!(a.thermal_q > 0.0 && a.thermal_q < n.thermal_q && a.bowl_m > 1.9 * n.bowl_m, "{a:?} {n:?}");
        assert_eq!(BlastTimeline::of(Charge::Antimatter, 10.0, 79.0, 3_000.0, true).glow_m, 0.0);
        assert_eq!(BlastTimeline::of(Charge::Antimatter, 10.0, 0.0, 3_000.0, false).glow_m, 0.0);
        assert!(!Charge::Antimatter.fissile() && Charge::Nuclear.fissile() && !Charge::Conventional.fissile());
    }

    /// A fissure charge: its dart 9 m down at 10 kt (whatever depth was
    /// asked), its detonation running a reach (90 m) in 0.8 s, the ground
    /// heaving at 10 m/s over 90 m either side; no crater, fireball, flash
    /// or uranium.
    #[test]
    fn fissure_timeline() {
        use crate::swarm::{BlastTimeline, CraterKind};
        let t = BlastTimeline::of(Charge::Fissure, 10.0, 79.0, 3_000.0, true);
        assert!((t.depth_m - 9.05).abs() < 0.01 && (t.shock_mps - 113.1).abs() < 0.1, "{t:?}");
        assert!((t.spall_v0 - 9.95).abs() < 0.01 && (t.spall_m - 90.5).abs() < 0.1, "{t:?}");
        assert!(t.kind == CraterKind::Subsidence && t.bowl_m == 0.0 && t.fireball_m == 0.0 && t.thermal_q == 0.0, "{t:?}");
        assert!(!Charge::Fissure.nuclear() && !Charge::Fissure.fissile() && Charge::Fissure.built());
    }

    /// A kinetic strike: built, no radiation, no uranium.
    #[test]
    fn kinetic_is_built_and_clean() {
        assert!(Charge::Kinetic.built() && !Charge::Kinetic.nuclear() && !Charge::Kinetic.fissile());
    }
}
