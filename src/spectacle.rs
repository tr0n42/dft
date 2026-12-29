//! The spectacle lever (Benjamin, 8 Dec): one number, `spectacle`, from 0
//! (what a real blast would show) to 1 (a movie's: huge rolling fireballs,
//! showers of sparks and burning debris, a hard camera shake), so "make it
//! more spectacular" is a number to turn, not a guess.
//!
//! Every part of a blast that it moves has two anchors, written as times
//! today's value: how it would really be (`real`) and how a movie would
//! show it (`movie`). Today's look sits at `TODAY` on the lever, so nothing
//! changes until it moves; below it a part slides towards `real`, above it
//! towards `movie`, evenly on a log scale (each step multiplies it by the
//! same amount). Each part can be set on its own too:
//! `spectacle_<part>` (also 0 to 1) in data/tune.toml overrides the master
//! for that part alone ("bigger fireball, same debris").
//!
//! Parts marked `sim` change the world (how far rock is thrown, how many
//! big pieces): they go through the simulation's tuning, so recordings keep
//! them. The rest only change what is drawn. See docs/spectacle-lever.md
//! for what each anchor rests on and the parts still to wire.

/// Where today's look sits on the lever.
pub const TODAY: f64 = 0.35;

/// A part of a blast the lever moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    FireballSize,
    FireballLife,
    Flash,
    Shake,
    FlungFire,
    Embers,
    Sparks,
    Light,
    SmokeLife,
    Condensation,
    EjectaSpeed,
    BigPieces,
    ShockRing,
    Scour,
    SlowMotion,
    Crater,
    Bursts,
    SlideDust,
    IonBeam,
    IonContact,
    IonLining,
    IonSpray,
    IonPlume,
    IonMouth,
    IonArcs,
    SmokeLean,
    SmokeWake,
    SmokeStir,
    SmokeWind,
    SmokeChurn,
    SurgeSize,
    DebrisTrails,
    SmokeShove,
    MoverWake,
    Fallout,
    ShockCurl,
    SwarmFlinch,
    SwarmBoil,
    AccDrips,
    AccArches,
    AccAnnihilation,
    AccSwallow,
    AccStamp,
    AccEntry,
    AccWake,
    AccFlow,
    AccCascade,
    AccToken,
    AccWave,
    AccLash,
    AccBirth,
    AccStrain,
    StoreJet,
    StoreSlosh,
    StoreContainment,
    StoreBloom,
    RigFall,
    TillerThrow,
    EaterPour,
    MawSpew,
    SiphonDraw,
    HeliosGlint,
    MawBow,
    ShepherdBreak,
    FrackerHeave,
    FrackerCurtain,
    FrackerHold,
    DowserJolt,
}

/// A part's anchors.
pub struct Anchor {
    pub part: Part,
    /// Its name in data/tune.toml (`spectacle_<key>`).
    pub key: &'static str,
    /// Times today's value at the lever's 0 (real) and 1 (movie).
    pub real: f64,
    pub movie: f64,
    /// Whether it changes the world (else only what is drawn).
    pub sim: bool,
}

pub const PARTS: &[Anchor] = &[
    Anchor { part: Part::FireballSize, key: "fireball_size", real: 0.8, movie: 2.2, sim: false },
    Anchor { part: Part::FireballLife, key: "fireball_life", real: 0.4, movie: 3.0, sim: false },
    Anchor { part: Part::Flash, key: "flash", real: 1.0, movie: 1.6, sim: false },
    Anchor { part: Part::Shake, key: "shake", real: 0.3, movie: 2.5, sim: false },
    Anchor { part: Part::FlungFire, key: "flung_fire", real: 0.3, movie: 3.0, sim: false },
    Anchor { part: Part::Embers, key: "embers", real: 0.5, movie: 4.0, sim: false },
    Anchor { part: Part::Sparks, key: "sparks", real: 0.5, movie: 4.0, sim: false },
    Anchor { part: Part::Light, key: "light", real: 1.0, movie: 2.0, sim: false },
    Anchor { part: Part::SmokeLife, key: "smoke_life", real: 1.0, movie: 1.8, sim: false },
    Anchor { part: Part::Condensation, key: "condensation", real: 1.0, movie: 1.6, sim: false },
    Anchor { part: Part::EjectaSpeed, key: "ejecta_speed", real: 0.75, movie: 1.8, sim: true },
    Anchor { part: Part::BigPieces, key: "big_pieces", real: 1.0, movie: 3.0, sim: true },
    // (A shock in rock is not seen: drawn only to show where it is.)
    // (Today's is faint, 8 Dec: as strong as it was, it read as a ring
    // drawn round a buried charge.)
    // (The air blast tearing up the ground's top metres: a game rule;
    // real winds strip centimetres.)
    Anchor { part: Part::Scour, key: "scour", real: 0.05, movie: 1.5, sim: true },
    Anchor { part: Part::ShockRing, key: "shock_ring", real: 0.1, movie: 3.5, sim: false },
    // (The game's speed in a big blast's first seconds, as a share of the
    // speed picked: none today or really, a movie's 0.35x at its end. Only
    // how fast the world's fixed steps come, so recordings are untouched.)
    // (A buried charge's crater: not a multiplier, see `blend`. At 0 the
    // cratering shots' size, today's as it was, at 1 this times the bigger.)
    Anchor { part: Part::Crater, key: "crater", real: 1.0, movie: 1.3, sim: true },
    // (Secondary bursts after a conventional charge's fireball: not a
    // multiplier, a count by the lever's position past today's, none
    // before; see game/src/cine.rs.)
    Anchor { part: Part::Bursts, key: "bursts", real: 1.0, movie: 1.0, sim: false },
    Anchor { part: Part::SlowMotion, key: "slow_motion", real: 1.0, movie: 0.35, sim: false },
    // (The dust a slope's slide raises where it comes down: as much as its
    // mass and drop give at the real end, three times it and a rolling
    // cloud at the movie end; the cinematic critic, 9 Dec.)
    Anchor { part: Part::SlideDust, key: "slide_dust", real: 1.0, movie: 3.0, sim: false },
    // (The ion cannon, docs/critiques/2026-12-09-ion-design: the beam and its
    // sheath's width and brightness; its first contact's dust ring; its
    // shaft's glass lining, in cells (one at the real end: a real glazed
    // skin is millimetres); the droplets' speed out of the mouth; the vapour
    // column over it.)
    Anchor { part: Part::IonBeam, key: "ion_beam", real: 1.0, movie: 2.5, sim: false },
    Anchor { part: Part::IonContact, key: "ion_contact", real: 0.2, movie: 3.0, sim: true },
    Anchor { part: Part::IonLining, key: "ion_lining", real: 1.0, movie: 4.0, sim: true },
    Anchor { part: Part::IonSpray, key: "ion_spray", real: 1.0, movie: 1.5, sim: true },
    Anchor { part: Part::IonPlume, key: "ion_plume", real: 1.0, movie: 1.8, sim: false },
    // (Its mouth blown out into a funnel by the vapour's pressure, how wide
    // over the beam's own radius at the ground: a jet at some 1e8 Pa against
    // no confinement flares the mouth by tens of metres, the build accuracy
    // critic; Benjamin, 9 Dec, "lots of material blasting out from the area
    // itself".)
    Anchor { part: Part::IonMouth, key: "ion_mouth", real: 2.0, movie: 4.0, sim: true },
    // (Lightning in its plume, how many bolts a pulse: volcanic ash plumes
    // make their own as grains collide and charge (Eyjafjallajokull 2010,
    // Sakurajima); a charged-particle beam through rock dust more so. The
    // cinematic critic's challenge, 9 Dec.)
    Anchor { part: Part::IonArcs, key: "ion_arcs", real: 0.5, movie: 3.0, sim: false },
    Anchor { part: Part::SmokeLean, key: "smoke_lean", real: 0.1, movie: 2.0, sim: false },
    // (A blast's fluid cloud: the wake that keeps drawing its stem up into
    // its cap, and a second thermal up the stem. Momentum with no heat
    // behind it, so none at the real end (the accuracy critic, round five):
    // read through `unreal`, 0 real, 1 today, 2 at the movie end.)
    Anchor { part: Part::SmokeWake, key: "smoke_wake", real: 1.0, movie: 1.0, sim: false },
    // (A fluid cloud breaking up into the air (game/src/plume.rs
    // `air_wind`): how hard the air's eddies churn it, as times today's
    // (today's four times a real day's air (eps 0.0043 m^2/s^3), standing
    // in for its break-up taking a minute, where a real one's dust stays
    // for many); and the body's wind on it (today's 10 m/s at 1 km, 7 at
    // the real end, a typical day's). The cinematic and accuracy critics,
    // break-up round, 10 Dec.)
    Anchor { part: Part::SmokeStir, key: "smoke_stir", real: 0.25, movie: 2.5, sim: false },
    Anchor { part: Part::SmokeWind, key: "smoke_wind", real: 0.7, movie: 3.0, sim: false },
    // (A rising thermal's own churn, as a share of its rise speed: about
    // its rise speed really; films boil their clouds harder.)
    Anchor { part: Part::SmokeChurn, key: "smoke_churn", real: 1.0, movie: 2.0, sim: false },
    // (A crater's base surge as drawn: its reach, how long it takes to slow
    // and how long it is seen. Today's is the real one's, as the shots'
    // surges scale (docs/explosion-sequence.md); a movie's rolls out half
    // as far again. The cinematic critic, 11 Dec.)
    Anchor { part: Part::SurgeSize, key: "surge_size", real: 1.0, movie: 1.5, sim: false },
    // (Dust streaming off big thrown pieces into the dust fluid along their
    // way: read through `unreal`, none at or below today's, at the movie end
    // as much as `game/src/air.rs` gives. Nothing real streams a visible
    // trail off a falling block; films do. The cinematic critic, 11 Dec.)
    Anchor { part: Part::DebrisTrails, key: "debris_trails", real: 1.0, movie: 1.0, sim: false },
    // (The smoke module, game/src/smoke/: how hard a blast's air front and
    // its suck-back move smoke (real: Kinney-Graham and Rankine-Hugoniot,
    // a 10 kt front moving smoke 1 km off some 20 m); how hard a body flying
    // through drags the air (real: its drag ½ρC_dAv²); how strongly dust
    // falls out of a cloud's underside. The design-stage critics, 11 Dec.)
    Anchor { part: Part::SmokeShove, key: "smoke_shove", real: 1.0, movie: 10.0, sim: false },
    Anchor { part: Part::MoverWake, key: "mover_wake", real: 1.0, movie: 4.0, sim: false },
    Anchor { part: Part::Fallout, key: "fallout", real: 1.0, movie: 3.0, sim: false },
    // (The spin a blast front leaves at a cloud's edges as it pushes light
    // hot gas harder than the air round it: the physical amount at the real
    // end, five times it at the movie end; the build critics, 11 Dec.)
    Anchor { part: Part::ShockCurl, key: "shock_curl", real: 1.0, movie: 5.0, sim: false },
    // (The mother swarm, an invented thing, so no real value as such: how
    // far a blast front scatters its cells, and how restless hunger makes
    // it; the cinematic critic's anchors, 13 Dec.)
    Anchor { part: Part::SwarmFlinch, key: "swarm_flinch", real: 0.3, movie: 3.0, sim: false },
    Anchor { part: Part::SwarmBoil, key: "swarm_boil", real: 0.5, movie: 2.5, sim: false },
    // (The Accumulator's devices, an invented machine (game/src/acc_devices.rs;
    // the art director's parts and the cinematic critic's anchors, 17 Dec):
    // the furnace's drips, pour stream and pool; fusion's arches and an
    // escaping arch's whip; antimatter's strike flash and its annihilations
    // round it; how much the black hole's swallowed ground streams in as it
    // rises; the dust each footfall rolls out. Only what is drawn.)
    Anchor { part: Part::AccDrips, key: "acc_drips", real: 0.5, movie: 2.0, sim: false },
    Anchor { part: Part::AccArches, key: "acc_arches", real: 0.6, movie: 2.0, sim: false },
    Anchor { part: Part::AccAnnihilation, key: "acc_annihilation", real: 0.5, movie: 3.0, sim: false },
    Anchor { part: Part::AccSwallow, key: "acc_swallow", real: 0.3, movie: 10.0, sim: false },
    Anchor { part: Part::AccStamp, key: "acc_stamp", real: 0.5, movie: 2.5, sim: false },
    // (Its package glowing before it meets the air: none really (the
    // accuracy critic, 17 Dec: heating needs air), as Benjamin asked today
    // ("making the heat shield hot and incandescent"), hotter at the movie
    // end; read through `unreal`. And how big its waking beats are: the
    // slam, heaves and shudder, today's 4 m drop and heaves.)
    Anchor { part: Part::AccEntry, key: "acc_entry", real: 1.0, movie: 1.0, sim: false },
    Anchor { part: Part::AccWake, key: "acc_wake", real: 0.5, movie: 2.0, sim: false },
    // (Its parts engine (game/src/acc_parts.rs; the cinematic critic, 17 Dec): how fast its
    // media run through the glass, how long its chain's payoff flares, and how big its token is.
    // Only what is drawn.)
    Anchor { part: Part::AccFlow, key: "acc_flow", real: 0.8, movie: 1.5, sim: false },
    Anchor { part: Part::AccCascade, key: "acc_cascade", real: 0.7, movie: 2.0, sim: false },
    Anchor { part: Part::AccToken, key: "acc_token", real: 1.0, movie: 1.6, sim: false },
    // (The payoff's wave through the glass: none at the real end, every pane at the movie's.)
    Anchor { part: Part::AccWave, key: "acc_wave", real: 0.0, movie: 1.0, sim: false },
    // (The exotic devices (the cinematic critic, 18 Dec): fusion's lash (its rope's width, its
    // head, its splash, the keepers it burns; never its length, the simulation's), the births
    // (the black hole's beam's width, fusion's spark, the Cherenkov light's reach), and how hard
    // containment visibly fights (the star's bulge, the bristles, how often the scare comes).)
    Anchor { part: Part::AccLash, key: "acc_lash", real: 0.6, movie: 2.5, sim: false },
    Anchor { part: Part::AccBirth, key: "acc_birth", real: 0.5, movie: 2.5, sim: false },
    Anchor { part: Part::AccStrain, key: "acc_strain", real: 0.5, movie: 2.0, sim: false },
    // (The energy storage ships, an invented machine (game/src/eships.rs; the cinematic critic's
    // four, 20 Dec): the singularity's jet (its width, length, how long and how often), the
    // slosh, how hard containment visibly fights (fusion's flares, antimatter's flashes and
    // scorches, the keepers' burnouts), and a delivery's bloom. Only what is drawn; read
    // through `unreal`, so the anchors are unused.)
    Anchor { part: Part::StoreJet, key: "store_jet", real: 0.5, movie: 2.0, sim: false },
    Anchor { part: Part::StoreSlosh, key: "store_slosh", real: 0.5, movie: 2.0, sim: false },
    Anchor { part: Part::StoreContainment, key: "store_containment", real: 0.3, movie: 3.0, sim: false },
    Anchor { part: Part::StoreBloom, key: "store_bloom", real: 0.0, movie: 2.0, sim: false },
    // (The rigs, units/rigs.rs; the accuracy and cinematic critics, 28 Dec: rock a rig throws gets
    // a pull of its own on top of the body's, 9.8 m/s2 today, none at the real end, where it hangs
    // as a small body's pull says; the tiller's throw, the eater's pour from the exit and the
    // maw's spew off its boom.)
    Anchor { part: Part::RigFall, key: "rig_fall", real: 0.0, movie: 1.5, sim: true },
    Anchor { part: Part::TillerThrow, key: "tiller_throw", real: 1.0, movie: 2.5, sim: true },
    Anchor { part: Part::EaterPour, key: "eater_pour", real: 1.0, movie: 3.0, sim: true },
    Anchor { part: Part::MawSpew, key: "maw_spew", real: 1.0, movie: 2.0, sim: true },
    // (The cinematic critic's parts for the siphon and the helios flock, 28 Dec. The siphon's
    // drawdown cone: how steep the dimple it drinks in the sea is (the volume drunk is the same,
    // so steeper is deeper and narrower), and the slurp spray at its tip; real is a pump's own
    // gentle cone. The helios flock's flash: how far each kite's face lights and the glint it
    // throws on the ground; real is a mirror's specular flash, which is already blinding, so
    // only the movie end grows it.)
    Anchor { part: Part::SiphonDraw, key: "siphon_draw", real: 1.0, movie: 2.0, sim: true },
    Anchor { part: Part::HeliosGlint, key: "helios_glint", real: 1.0, movie: 2.5, sim: false },
    // (The maw's power and the shepherd's break-free, only what is drawn (the cinematic critic,
    // 28 Dec): the bow wave of earth rolling ahead of the maw's blade and the spoil plume off its
    // boom (half today's at the real end, where the cells go straight up its conveyor; three
    // times at the movie's); the dust ring and the glints when the shepherd's ball tears free (a
    // laser-cut ball parts with almost no dust: a fifth at the real end, three times at the
    // movie's).)
    Anchor { part: Part::MawBow, key: "maw_bow", real: 0.5, movie: 3.0, sim: false },
    Anchor { part: Part::ShepherdBreak, key: "shepherd_break", real: 0.2, movie: 3.0, sim: false },
    // (The fracker, from its reviews, 28 Dec. Its heave: how high the ground over each tentacle is
    // thrown (`fracker_heave_m`, 6 m today); a quarry blast's charge (0.3-0.6 kg/m3) lifts its
    // muck a metre or two (the real end, 1.5 m), the cinematic critic's 5-15 m curtains at today's
    // look and the movie end (15 m). Its curtains: the dust rising off each tentacle line as the detonation runs
    // under it, a little at the real end (a quarry's shot raises a low brown sheet), three times
    // as much and twice as long at the movie end. Its held beat before it fires: 1 s today, as
    // good as none really (a charge fires when its fuse says), 2 s at the movie end.)
    Anchor { part: Part::FrackerHeave, key: "fracker_heave", real: 0.25, movie: 2.5, sim: true },
    Anchor { part: Part::FrackerCurtain, key: "fracker_curtain", real: 0.4, movie: 3.0, sim: false },
    Anchor { part: Part::FrackerHold, key: "fracker_hold", real: 0.3, movie: 2.0, sim: true },
    // (The dowser's slam, from its reviews: the ground's own blocks jolting where its wave's front
    // runs out along the ground, and the dust leaping there. A seismic source moves the ground by
    // millimetres (a quarter of today's block at the real end, so none is drawn); three blocks
    // and a taller leap at the movie end; the cinematic critic, 28 Dec.)
    Anchor { part: Part::DowserJolt, key: "dowser_jolt", real: 0.25, movie: 3.0, sim: false },
];

/// Every part's factor and lever position at once, indexed by `part as
/// usize` (see `Tune::spectacle`, and the screen's cache in game tune.rs).
pub fn all(get: impl Fn(&str, f64) -> f64) -> (Vec<f64>, Vec<f64>) {
    let n = PARTS.iter().map(|a| a.part as usize).max().map_or(0, |m| m + 1);
    let (mut f, mut p) = (vec![1.0; n], vec![TODAY; n]);
    for a in PARTS {
        f[a.part as usize] = factor(&get, a.part);
        p[a.part as usize] = position(&get, a.part);
    }
    (f, p)
}

/// A part's anchors.
pub fn anchor(part: Part) -> &'static Anchor {
    PARTS.iter().find(|a| a.part == part).expect("every part has anchors")
}

/// Times today's value, for `part` at lever position `s` (0 to 1).
pub fn at(part: Part, s: f64) -> f64 {
    let a = anchor(part);
    let s = s.clamp(0.0, 1.0);
    if s <= TODAY {
        a.real.powf(1.0 - s / TODAY)
    } else {
        a.movie.powf((s - TODAY) / (1.0 - TODAY))
    }
}

/// Where the lever is for `part` (0 to 1): its own override, else the
/// master; read through `get` as `factor`.
pub fn position(get: impl Fn(&str, f64) -> f64, part: Part) -> f64 {
    let master = get("spectacle", TODAY);
    get(&format!("spectacle_{}", anchor(part).key), master).clamp(0.0, 1.0)
}

/// For a part whose real value is worked out on its own (not a share of
/// today's): `real` at 0, `today` at TODAY, `movie` at 1, evenly on a log
/// scale between.
pub fn blend(real: f64, today: f64, movie: f64, s: f64) -> f64 {
    let (real, today, movie) = (real.max(1e-9), today.max(1e-9), movie.max(1e-9));
    if s <= TODAY {
        today * (real / today).powf(1.0 - s / TODAY)
    } else {
        today * (movie / today).powf((s - TODAY) / (1.0 - TODAY))
    }
}

/// Times today's value for `part`, with the lever and any override for it
/// read through `get` (a tuning lookup: name, default).
pub fn factor(get: impl Fn(&str, f64) -> f64, part: Part) -> f64 {
    let master = get("spectacle", TODAY);
    let own = get(&format!("spectacle_{}", anchor(part).key), master);
    at(part, own)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lever_leaves_today_alone_and_reaches_both_ends() {
        for a in PARTS {
            assert!((at(a.part, TODAY) - 1.0).abs() < 1e-12, "{}", a.key);
            assert!((at(a.part, 0.0) - a.real).abs() < 1e-12, "{}", a.key);
            assert!((at(a.part, 1.0) - a.movie).abs() < 1e-12, "{}", a.key);
        }
        let get = |k: &str, d: f64| match k {
            "spectacle" => 1.0,
            "spectacle_shake" => 0.0,
            _ => d,
        };
        assert!((factor(get, Part::Shake) - 0.3).abs() < 1e-12);
        assert!((factor(get, Part::Sparks) - 4.0).abs() < 1e-12);
    }
}
