# The spectacle lever

Benjamin, 8 Dec: "a Michael Bay lever that lets us size explosions somewhere
between scientific accuracy and the bombastic cinematic explosions that defy
reality, so when I ask for something to be more spectacular, you have
quantitative ways to do that."

## How it works

- One number, `spectacle`, 0 to 1, in `data/tune.toml` (F1 > tuning has a
  slider). **0** = what the blast would really show. **1** = a movie's.
  **0.35** = today's look, so nothing changes until it moves.
- Every part it moves has two anchors, as times today's value: `real` and
  `movie`. Below 0.35 a part slides towards `real`, above towards `movie`,
  evenly on a log scale. Code: `src/spectacle.rs` (`PARTS`, `factor`).
- One part on its own: add `spectacle_<part>` (0 to 1) to data/tune.toml.
  It overrides the master for that part only.
- Parts marked **sim** change the world (where rock lands, how many big
  pieces fly): they are kept in recordings. The rest only change the
  drawing.

## When Benjamin asks for "more spectacular"

1. Ask (or judge from his words) which kind: bigger and longer fire, more
   stuff flying, more punch (shake, flash), more lingering smoke.
2. Move the master by 0.15 for "more", 0.3 for "much more"; or move only
   the parts he named (`spectacle_<part>`), one step at a time.
3. Film before and after at the same yield (film-review skill), on
   `dev-planet-earth-g` for comparing with real footage.
4. Say the numbers: "fireball 1.6x today's size, lasting 2.1x".

## The parts (wired now)

| part (`spectacle_…`) | real | movie | sim | what moves | why these anchors |
|---|---|---|---|---|---|
| fireball_size | 0.8 | 2.2 | | fireball radius (drones.rs) | High explosive makes a small, brief fireball; films use fuel (petrol, naphtha) for huge rolling ones |
| fireball_life | 0.4 | 3.0 | | how long it burns (`fireball_life`) | A real HE fireball is gone in tens of ms; ours is already stretched to be seen; a fuel fireball rolls up for seconds |
| flash | 1.0 | 1.6 | | screen flash strength (capped at full white) | The real flash is already near full; films add a bit of bloom |
| shake | 0.3 | 2.5 | | screen shake (cine.rs) | A real camera far off barely moves; films shake hard on every hit |
| flung_fire | 0.3 | 3.0 | | burning blocks flung out | Real HE throws little burning matter; films are full of it |
| embers | 0.5 | 4.0 | | embers arcing out with trails | Film signature: spark showers and burning debris arcs |
| sparks | 0.5 | 4.0 | | hot flecks (fx::spark, every blast) | Same |
| light | 1.0 | 2.0 | | how far the blast's light reaches | Films light whole sets with each blast |
| smoke_life | 1.0 | 1.8 | | how long the mushroom/smoke cloud lasts (today's life is not the real anchor: a kiloton HE cloud's dust stays for minutes; the accuracy critic, 10 Dec) | Films linger on thick black smoke |
| condensation | 1.0 | 1.6 | | condensation shell's thickness and life | Real ones show only in moist air; films keep the shell longer |
| ejecta_speed | 0.75 | 1.8 | sim | how fast crater rock is thrown | Our rim ejecta is already faster than real (`EJECTA_RIM_SHARE`) |
| big_pieces | 1.0 | 3.0 | sim | big whole pieces thrown (CHUNKS_MAX 24) | Films throw hero chunks (cars, slabs) |
| scour | 0.05 | 1.5 | sim | how deep the air blast tears up the ground (SCOUR_KPA / SCOUR_DOWN: from 1/k the strength, k times as deep) | Real winds strip centimetres; today's metres are a game rule (Benjamin, 3 Dec) |
| crater | shots' | 1.3x | sim | a buried charge's crater (sapper.rs `buried_crater`): not a multiplier. At 0 the cratering shots' size by scaled depth (SHOT_CRATER, docs/explosion-sequence.md), today's at 0.35, 1.3 times the bigger at 1; the bigger it is than today's, the further its ground is spread round it (to four radii) | Today's is the loosened column's (41 m by 16 m at 10 kt, 7 m deep once its fallback is in); the shots make 88 m by 55 m |
| bursts | 0 | 5 | | secondary bursts round a conventional charge's fireball (cine.rs `Burst`): a count, none up to 0.35, five at 1, staggered over its fireball's life | A movie's fuel and debris going off; nothing real |
| slow_motion | 1.0 | 0.35 | | the game's speed in the first second or so of a blast of 1 kt or more in view, at 1x and 2x (drones.rs sets it, sim.rs `SLOW` paces by it) | Real time is real; the slowed peak is the most "movie" thing there is |
| slide_dust | 1.0 | 3.0 | | the dust a slope of loose rubble raises when it slides (talus.rs reports each slide; drones.rs makes it a small base surge, flow.rs), its reach and life | A real slide's dust is as its mass and drop give; a movie's rolls out far and slow |
| ion_beam | 1.0 | 2.5 | | the ion cannon's beam and air sheath, how wide and bright (game/src/ion.rs) | A real beam is as its width; a movie's is fat and blazing |
| ion_contact | 0.2 | 3.0 | sim | the dust ring at a beam's first touch, and its screen shake | The air channel's real blast is small beside its boring |
| ion_lining | 1.0 | 4.0 | sim | the shaft's glass lining, in cells (only 5 mm is paid for: src/units/ion.rs SKIN_PAID_M) | A real glazed skin is millimetres; a movie's is a thick glassy wall |
| ion_spray | 1.0 | 1.5 | sim | how fast what it takes out leaves the mouth (JET_MPS, about 300 m/s at 1), and the molten blobs flung out either side | The vapour's recoil gives some 300 m/s |
| ion_plume | 1.0 | 1.8 | | the thermals each pulse lets go: middle column, two side lobes, ground runners (game/src/ion.rs) | Real buoyant rise; a movie's taller and wider |
| ion_mouth | 2.0 | 4.0 | sim | how far the mouth is blown out into a funnel, over the beam's radius at the ground (MOUTH_DEEP_W widths deep) | A jet at some 1e8 Pa flares the mouth by tens of metres |
| ion_arcs | 0.5 | 3.0 | | lightning in the ion cannon's plume: the chance of a bolt each pulse (game/src/ion.rs `Bolt`) | Volcanic ash plumes make their own lightning; a movie's crackles |
| smoke_lean | 0.1 | 2.0 | | how lopsided a blast's fluid cloud rolls: one side of its rolling ring stronger, which side by the shot (was game/src/cine.rs's fluid cloud, removed 12 Dec with the old smoke: unused now) | In still air a thermal has no preferred side (the accuracy critic); films lean and tear their clouds |
| smoke_wake | 0 | 2 | | a blast's fluid cloud: the wake drawing its stem up into its cap (1.6 times the cap's speed today) and a second thermal up the stem at 8-15 s (game/src/cine.rs); read through `unreal`, none at the real end | A TNT charge's heat is spent in its first tenth of a second: nothing real drives either (the accuracy critic, 10 Dec); films keep the stem fed and send up more bubbles |
| smoke_stir | 0.25 | 2.5 | | how hard the air's eddies tear a fluid cloud as it breaks up (game/src/plume.rs `air_wind`): eddies its own size, 2.5 and 5 times smaller, each as fast as (eps L)^1/3; today's four times a real day's (eps 0.0043 m^2/s^3, about 1.2 m/s across 400 m: Stull 1988) | A real cloud's dust stays for many minutes and the air takes it slowly (the accuracy critic, 10 Dec); today's break-up takes a minute, so its air churns faster; films tear clouds hard |
| smoke_wind | 0.7 | 3.0 | | the body's wind on a fluid cloud, one way round the whole body, still at the ground and growing with height (1/7 power): today's 10 m/s at 1 km | 7 m/s at 1 km is a typical day's; films drag clouds into long banners (the cinematic critic, 10 Dec) |
| smoke_churn | 1.0 | 2.0 | | a blast's rising fluid cloud's own churn (game/src/plume.rs `churn`): eddies half, a third and a sixth of its cap in its cap and stem, the biggest at 0.6 of its rise speed | A thermal's inner motion runs at about its rise speed (the accuracy critic, 10 Dec); films boil their clouds harder |
| shock_ring | 0.1 | 3.5 | | the ragged band of crumbling rock the shock makes round a buried charge (drones.rs) | A shock in rock isn't seen; today's is kept faint so it doesn't read as a drawn circle |
| surge_size | 1.0 | 1.5 | | a crater's base surge as drawn: its reach, how long it takes to slow, how long it is seen (game/src/drones.rs; the crater it comes out of unchanged) | Today's is the real one's as the shots' surges scale; a movie's rolls out half as far again (the cinematic critic, 11 Dec) |
| debris_trails | 0 | 2 | | dust streaming off fast thrown rock into the dust fluid along its way (game/src/air.rs; a fixed one in eight of what flies over 15 m/s in or near the view, at most 400); read through `unreal`, none at or below today's | Nothing real trails visible dust off a falling block; films do (the cinematic critic, 11 Dec) |
| rig_fall | 0 | 1.5 | yes | the pull of its own a rig's thrown rock gets on top of the body's (9.8 m/s2 today; src/units/rigs.rs `rig_throw`) | None at the real end: on a small body thrown rock hangs for tens of seconds; today's falls back as on a bigger world (the accuracy critic, 28 Dec) |
| tiller_throw | 1.0 | 2.5 | yes | how far the tiller throws its spoil over its shoulder (src/units/rig_tiller.rs) | The cinematic critic, 28 Dec |
| eater_pour | 1.0 | 3.0 | yes | how wide the Eater of Worlds' exit spreads what falls out of it (src/units/rig_eater.rs) | The cinematic critic, 28 Dec |
| maw_spew | 1.0 | 2.0 | yes | how far the maw's boom throws its spoil back (src/units/rig_maw.rs) | The cinematic critic, 28 Dec |
| maw_bow | 0.5 | 3.0 | no | the bow wave of earth rolling ahead of the maw's blade and the spoil plume off its boom, only what is drawn (game/src/rigs/maw.rs) | Half today's at the real end, where the cells go straight up its conveyor (the cinematic critic, 28 Dec) |
| shepherd_break | 0.2 | 3.0 | no | the dust ring and glints when the shepherd's ball snaps free (game/src/rigs/shepherd.rs) | The cinematic critic, 28 Dec |
| siphon_draw | 1.0 | 2.0 | yes | how steep the drawdown cone the siphon drinks in the sea is (same volume: steeper is deeper and narrower), and the spray at its tip (src/units/rig_siphon.rs) | Real is a pump's gentle cone (the cinematic critic, 28 Dec) |
| helios_glint | 1.0 | 2.5 | no | how far each helios kite's flash spreads over its face, and the glint it throws on the ground (game/src/rigs/helios.rs) | A mirror's flash is already blinding, so only the movie end grows it (the cinematic critic, 28 Dec) |
| fracker_heave | 0.25 | 2.5 | sim | how high the fracker throws the ground over each tentacle (`fracker_heave_m`, 6 m today), its top two cells a metre (src/units/rig_fracker.rs `fracker_heave`) | A quarry's 0.3-0.6 kg/m3 charge lifts its muck a metre or two; the cinematic critic's 5-15 m curtains (28 Dec) |
| fracker_curtain | 0.4 | 3.0 | | the grit leaping off the ground over each tentacle as the detonation runs under it (`fracker_curtain_m`, 6 m today, times the lever's root), and the dust rising there (game/src/rigs/fracker.rs `curtains`) | A quarry shot raises a low brown sheet; a movie's taller and longer (the cinematic critic, 28 Dec) |
| fracker_hold | 0.3 | 2.0 | sim | the fracker's held beat before it fires, its tentacles pulsing full (1 s today; the sim steps a rig once a second, so it fires at the first step past it) | A charge fires when its fuse says; the cinematic critic's 2 s (28 Dec) |
| dowser_jolt | 0.25 | 3.0 | | the dowser's wave along the ground: how many blocks the ground jolts at its front (rounded: none at the real end) and how high blocks of it leap (game/src/rigs/dowser.rs `slam_and_wave`) | A seismic source moves the ground by millimetres; the cinematic critic's 3 blocks (28 Dec) |

## The parts still to wire, in order of how much they'd show

From the 8 Dec inventory of every blast component (numbers with file:line
are in the session's inventory; the main ones):

1. **Slow motion at the peak**: wired (`slow_motion` above).
2. **Secondary bursts**: wired for conventional charges (`bursts` above).
3. **Black smoke share** (cine.rs `smoke`, look.rs FUME): how much of the
   cloud is black. Real TNT black smoke (it is short of oxygen: its carbon
   leaves as soot; ANFO and RDX burn cleaner, white-grey); movie black and
   orange (accuracy critic, 10 Dec).
4. **Dust skirt and base surge size**: the base surge wired
   (`surge_size` above, 11 Dec); cine.rs's Skirt still today's.
5. **Crater size**: wired for buried charges (`crater` above); a charge
   in the open's bowl is still today's (OPEN_CRATER_R, already real). Careful: the screen works a blast's yield out from its size
   (`(size_m/2.2/14)^3`, cine.rs:78, drones.rs:1131 and 1436), so pass the
   yield in `Boom` first, or every screen beat grows with it.
6. **Plume height** (sapper.rs `blast_plume`, fx.rs plume, sim): real 1.0,
   movie 1.6.
7. **Hang time of debris** (a lower effective pull on flying rock, sim):
   real 1.0, movie 0.6.
8. **Buried glow** (drones.rs, the flash at the charge): real 0, movie 1.5.
   (The shock ring is wired now: `shock_ring` above.)
9. **Air blast dust wall, flattening plants** (sapper.rs SCOUR_*, STRIP_KPA,
   sim): real 1.0, movie 1.5.
10. **Colour**: fire palette hotter (more yellow-white at movie, duller
    orange-red at real).

## Future destructive features

Every new weapon (toybox: annihilation beam, ion cannon, solar lance,
plasma bolt, gravity collapse, singularity seed, acid, seismic resonator,
asteroid hammer, lance barrage) should name its parts on this lever when
it's built: at least its fire/glow size and life, its flung matter, its
shake and flash. Then one lever moves every weapon the same way.
