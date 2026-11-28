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
    /// A cloud sprayed low over the ground, then lit: a wall of flame and a
    /// long heavy push of air; needs air.
    Thermobaric,
    /// Something dropped from orbit: a streak down at an angle, a lopsided
    /// crater, rock thrown downrange.
    Kinetic,
    /// A jet punched straight down: a narrow glowing shaft, a plume shot
    /// back up.
    Shaped,
    /// Cracks racing out along the rock's layers; the ground slumps into
    /// rubble, little thrown.
    Fracture,
    /// Everything dragged inward and crushed into a glowing ball, then a
    /// flash and a rebound.
    Gravity,
    /// Superheated acid that digests whatever it touches into a hot slurry
    /// that runs and eats its way down.
    Acid,
}

impl Charge {
    /// Every kind, in the order they are built.
    pub const ALL: [Charge; 9] = [Charge::Nuclear, Charge::Conventional, Charge::Antimatter, Charge::Thermobaric, Charge::Kinetic, Charge::Shaped, Charge::Fracture, Charge::Gravity, Charge::Acid];

    pub fn name(self) -> &'static str {
        match self {
            Charge::Nuclear => "nuclear",
            Charge::Conventional => "conventional",
            Charge::Antimatter => "antimatter",
            Charge::Thermobaric => "thermobaric",
            Charge::Kinetic => "kinetic",
            Charge::Shaped => "shaped",
            Charge::Fracture => "fracture",
            Charge::Gravity => "gravity",
            Charge::Acid => "acid",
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
        matches!(self, Charge::Nuclear | Charge::Conventional | Charge::Antimatter | Charge::Thermobaric)
    }

    /// Whether it goes off as a nuclear blast does (glowing gas, a fireball
    /// and heat flash in the open, baked rock): nuclear, antimatter (with its
    /// own fireball, flash and radiation), and for now every kind not built
    /// yet. Not conventional or thermobaric (chemical: fumes, no glow).
    pub fn nuclear(self) -> bool {
        !matches!(self, Charge::Conventional | Charge::Thermobaric)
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

    /// A thermobaric charge on the ground, with Earth's oxygen: a cloud 235 m
    /// round and 71 m tall at 10 kt, lit after 1.6 s, all of it burning,
    /// no crater, a weaker heat flash than a nuclear one's. With too little
    /// oxygen it is never lit; with none at all, no air, no cloud.
    #[test]
    fn thermobaric_cloud() {
        use crate::swarm::{BlastTimeline, CraterKind};
        let t = BlastTimeline::of_o2(Charge::Thermobaric, 10.0, 0.0, 3_000.0, true, 0.21);
        assert!((t.cloud_m - 235.5).abs() < 0.5 && (t.cloud_h - 70.6).abs() < 0.2, "{t:?}");
        assert!((t.ignite_s - 1.57).abs() < 0.01 && t.burns == 1.0 && t.front_mps == 1_800.0, "{t:?}");
        assert!((t.fireball_m - 1.15 * t.cloud_m).abs() < 1e-6 && t.fireball_s > t.ignite_s, "{t:?}");
        assert!(t.kind == CraterKind::Air && t.bowl_m == 0.0 && !t.nuclear && t.glow_m == 0.0, "{t:?}");
        let n = BlastTimeline::of(Charge::Nuclear, 10.0, 0.0, 3_000.0, true);
        assert!(t.thermal_q > 0.0 && t.thermal_q < n.thermal_q);
        let thin = BlastTimeline::of_o2(Charge::Thermobaric, 10.0, 0.0, 3_000.0, true, 0.05);
        assert!(thin.cloud_m > 0.0 && thin.ignite_s == 0.0 && thin.fireball_m == 0.0 && thin.thermal_q == 0.0, "{thin:?}");
        let half = BlastTimeline::of_o2(Charge::Thermobaric, 10.0, 0.0, 3_000.0, true, 0.09);
        assert!((half.burns - 0.5).abs() < 1e-9 && half.ignite_s > 0.0);
        assert_eq!(BlastTimeline::of_o2(Charge::Thermobaric, 10.0, 0.0, 3_000.0, false, 0.0).cloud_m, 0.0);
        assert!(!Charge::Thermobaric.fissile() && !Charge::Thermobaric.nuclear());
    }
}
