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
        matches!(self, Charge::Nuclear | Charge::Conventional)
    }

    /// Whether it goes off as a nuclear blast does (glowing gas, a fireball
    /// and heat flash in the open, baked rock): nuclear, and for now every
    /// kind not built yet.
    pub fn nuclear(self) -> bool {
        self != Charge::Conventional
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
}
