# Round two: the existing weapons under the "how real is it" rule, 8 Dec 2026

Benjamin's rule (8 Dec, night): "When in doubt, think about how real of a
thing you are planning. If it is science fiction then you can defer to
spectacle and art. If it is real and has measurable effects then science
takes precedence. Art is always the arbiter of the visual representation
to ensure continuity."

The rule went into the critics' shared instructions (common.md, "How real
is it? Who leads") and into docs/destructive-toybox.md as four grades:

- **Real:** conventional, nuclear, kinetic.
- **Real physics, never built:** antimatter.
- **Invented device:** fissure.
- **Science fiction:** none of the five reviewed here.

Five kinds went to all three critics: 15 reviews, each blind, from a
facts-only brief. Each folder `2026-12-08-round2-<kind>/` holds the brief
and the three reviews, word for word.

Expectations were written before the reviews, outside the repo, and are
compared with the results below.

## How the answers changed

**1. The antimatter colour quarrel went away, as expected.**
- **Round one:** accuracy said buried orange was right (blackbody rock
  gas). Art said orange broke "never fire's colours" and rated it
  blocking. That was left for Benjamin to decide.
- **Round two:**
  - Accuracy: "violet for N₂ fluorescence is right" in the open.
  - Cinematic: "orange at lever 0 defers to science". It moved violet
    onto the lever as a new part, `plasma_tint`, from 0.35 up.
  - Art marked the colour **[defers to science]** and dropped it from
    blocking to major. Its own claim narrowed to what is drawing:
    antimatter's first instant in PLASMA white and lilac, and the kind's
    own light colour.
- Nobody needs Benjamin's ruling now.

**2. On real kinds, the cinematic critic put its wishes on the lever and
left lever 0 alone.**
- Nuclear: seven named parts (`lift_off`, `stem_draw`, `collars`,
  `afterwind`, `crater_glow`, `cap_glow`, `flash_shadows`), each with its
  real value at 0.
- Conventional: `fume_colour`, `vent_fire`, `frame`, `scorch`.
- It argued for a change at lever 0 only with a source: kinetic's impact
  flash, citing Suggs 2014.
- **New:** it asked for *less* spectacle where the lever hurts the show.
  The nuclear `fireball_size` movie end should fall from 2.2 to about 1.3,
  because at 1 the fireball fills the screen and the mushroom comes about
  20 s late. Conventional's `scour` and `big_pieces` should be held back
  until the crater is fixed.

**3. "Real physics, never built" made the accuracy critic stricter on
lever 0, not looser.**
- The antimatter accuracy critic gave spectacle only the trap (the
  prelude). It demanded that the glow, the lightning and the ground skin
  each last about one frame at lever 0, as physics says.
- It also found that antimatter has no row in the spectacle table at all.
- The cinematic critic independently asked for the same split: a
  `glow_life` part of its own, separate from `fireball_life`, reaching 6 s
  at 1. Accuracy wants milliseconds at 0. The two meet on the lever with
  nothing left to settle.

**4. "Invented device" split the fissure at the line the rule draws.**
- **Accuracy gave spectacle the device:** the dart, the drillers, an
  explosive pumped in 2 s, the glow and the fan's shape.
- **Accuracy kept the chemistry and the ground:**
  - the detonation runs at 244 m/s, which is the speed of burning, not of
    detonation (6-8 km/s);
  - a chemical charge can't vaporise rock;
  - the heave carries 0.005% of the yield.
- **The cinematic critic stayed on its side of the line:** "the ground's
  heave and slump at lever 0 belong to science". It asked for
  `slow_motion` timed to the detonation instead of a slowed detonation.
  That fits accuracy's fix exactly.

**5. Art held its line at every grade.** All five art critics said the
lever can't excuse a drawing fault. They deferred physics explicitly
("sizes and timings, which I defer"; "I have not judged physics").

**The one tension left** is conventional's colour.
- The cinematic critic wants orange-brown NOx fume as the kind's
  signature (AEISG colour scale).
- The accuracy critic points out that the game's slurry recipe
  (aluminium and oxygen, economy.toml:296) holds no nitrogen. It would
  smoke white, not brown.
- The grade settles it: the colour follows the recipe. Real slurry
  explosives are ammonium nitrate gels with aluminium. Making the recipe
  one gives the NOx colour honestly, at lever 0.

## Consistency with round one

The kinetic and antimatter faults from round one were found again, blind,
by fresh critics:

| Fault (round one) | Found again in round two by |
|---|---|
| The rod's crater model switched off over IMPACT_CELLS (kinetic.rs:471) | kinetic accuracy (blocking, with the full Collins sum) |
| The rod's tungsten never put into the world | kinetic accuracy |
| The rod's rubble far past its angle of repose | kinetic accuracy (70° at 160 s) |
| The trail's blocks grow with age and with off-screen puffs | kinetic art (7-18× the ground's grain) |
| The rod's head as a hard-coded white block | kinetic art (pops in, no fade) |
| Antimatter's haze a soft disc in no palette | antimatter art (now measured in the sky) and cinematic |
| Buried antimatter drawn in FIRE | antimatter art and cinematic (now graded) |
| Spires after the blast | antimatter accuracy (a 70° fallback spike at lever 0, on the surface) |

## Faults found by several critics across kinds

Reviewing five kinds at once showed which faults are shared. These are
worth more than any one kind's list. Each line was checked in the code.

1. **Crater sites end as peaks.**
   - Who found it:
     - conventional cinematic ("the bomb built a mountain");
     - conventional accuracy (a rubble cone 16-29 m tall over the charge);
     - nuclear cinematic ("a summit, not a crater");
     - kinetic accuracy (a 70° face);
     - antimatter accuracy (a 70° spike);
     - fissure accuracy (a heap at 72° at 10 s).
   - Likely cause, proposed by the conventional accuracy critic: ground
     at the middle is thrown at 82-89° (sapper.rs:7873-7874, checked), so
     it lands back on the centre.
   - Its challenge: dig the true crater, not the apparent one. Fallback
     is now counted twice. Then lock the end state with a test against
     Scooter and Snowball.
   - This is the rod's open peak, seen at every kind.
2. **The full-screen flash lights rock hundreds of metres down.**
   - fx.rs:246 draws one window-sized sprite at `f*0.55`, checked.
   - Found by conventional art, nuclear art and antimatter art (each with
     before and after pixel values), and nuclear cinematic (a pale veil
     the lever can't move: `f` is capped at 1).
   - The fix all four point to is a light through `fx::emit`.
3. **Embers are smooth lines.** drones.rs:1630 uses `paint::line`,
   checked. Found by conventional, nuclear and antimatter art.
   `block_line` exists for exactly this.
4. **Outline rings.** The rock shock ring (drones.rs:1389-1442) was found
   by conventional art and cinematic, kinetic art and antimatter art.
5. **The dust flow blanks whole squares.** flow.rs:149 judges a coarse
   cell by the world cell at its middle, checked. Found by nuclear art
   (a 140 m clear rectangle at 30 s) and conventional art (a sky gap
   round every face).
6. **Rock in the air drawn as rotated squares** (air.rs). Found by
   conventional and kinetic art.
7. **Clouds rise at the wrong speed, from one line.** Found by nuclear
   cinematic, nuclear accuracy and antimatter accuracy. drones.rs:1476,
   checked.
   - The nuclear fireball rises at 0.12 of its radius a second: too slow,
     so there is no mushroom on screen (nuclear cinematic).
   - Antimatter's core accelerates at 17 g: too fast, and it leaves no
     cloud (antimatter accuracy).
   - All three ask for a real buoyant rise. Nuclear accuracy gives the
     sum: a thermal in stratified air tops out near 4.6 km at 10 kt
     (G&D: 5.8 km), against today's 1.8 km.
8. **The air-blast front runs at a fixed 340 m/s.** sapper.rs:681 and
   :1916, checked. The conventional and nuclear accuracy critics found
   this separately, each stepping Rankine-Hugoniot through the code's own
   pressures. Both get about 600-700 m by 0.8 s, against the sim's 272 m.
   For the 100 kt air burst, the fireball glazes the ground before the
   shock arrives.
9. **Black soot where nothing burns.** FIRE's smoke steps give a nuclear
   fireball and cap near-black billows at lever 0. Found by nuclear
   accuracy (it should cool to NOx brown, then white condensation) and
   nuclear cinematic ("reads as a fuel fire").

## New faults, by kind

Checked against the code, except where noted.

- **Conventional:**
  - the surface bowl uses the nuclear table, 3.5× too small against
    Snowball (OPEN_CRATER_R, checked);
  - the fireball is 26 m per kt^⅓, against 150-320 m from large C-4
    shots scaled up (checked; the source not re-read);
  - the air-blast front runs at a fixed 340 m/s (checked);
  - FUME is DUST under another name;
  - the lever's crater shrinks from 0 to 0.35, then grows;
  - the recipe upgrade has no code.
- **Fissure:**
  - the detonation runs at reach/0.8 s (checked);
  - `fissure_open` vents rock as gas (checked);
  - the loosened rock doesn't bulk, so a 90 m void stands under a rubble
    roof;
  - beds are dragged down in fingers;
  - the cracks vanish once filled, so the signature is gone when it
    fires (found by cinematic and art);
  - the pools add energy on top of the yield.
- **Kinetic:**
  - the impact model takes one cell 1.5 m down as the whole target, so
    the slug's crater is right by accident;
  - the strength-regime formula divides by the projectile's density
    (checked; the claim about Holsapple's exponent is plausible, not
    verified);
  - the energy comes to more than 100% (BLAST_LEAST, checked), which
    gives the slug two pits.
- **Nuclear:**
  - the cloud is capped by the drawn sky (600 m deep on the dev planet,
    cine.rs:184, checked), while the blast uses Earth's air;
  - the early fireball is half Taylor's size at 0.02 s;
  - the fireball constants are about 1.2× G&D's, so the sim glazes beyond
    the drawn ball;
  - the flash can't move on the lever (`f` capped at 1);
  - a white wedge with a colour ramp at 0.3 s.
  - Checked and right: the thermal pulse, the overpressure at 4.4 km for
    1 Mt, and the open crater against the Sugar shot.
- **Antimatter:**
  - the trap prelude is dead code (`PRELUDE` is never set);
  - the ground skin reaches 450-910 m, where the gamma sum gives tens of
    metres;
  - a Sedan-depth burst vents fire;
  - lightning and glow are not on the lever.

## What the rule bought

- **The one disagreement round one left for Benjamin was settled without
  him.** The grade decided it, and all three critics reached the same
  ruling separately.
- **Cinematic proposals now come as named lever parts with a real value
  at 0,** not as changes to the default. This is the form
  spectacle-lever.md asks of new weapons.
- **Accuracy critics now say where physics stops,** and leave the rest
  to spectacle: the fissure's device, antimatter's trap.
- **Critics marked findings outside their lead [defers to ...].** One
  broke the cap: common.md ranks such findings no higher than minor, but
  the antimatter art critic rated its deferred colour finding major.
  That is a small slip, and its text still deferred the call to science.

## What went wrong in the briefs

The fissure brief timed its frames from the dart being shot. The charge
goes off 5 s later, so the frames 0.02-0.8 s showed the dart, not the
blast. The accuracy, cinematic and art critics all noticed and said
they couldn't judge the detonation. The skill now asks every brief to
say what time zero is.

## Where the critics read the pictures differently

- **The nuclear 10 kt crater at 20 s.** Accuracy measured a bowl about
  70 m wide and 10-13 m deep, matching the Sugar shot. Cinematic saw a
  notch about 33 m wide next to a peak at the old crest's height.
- These can both be true: a bowl with a heap on its rim. Whether a player
  reads it as a crater is the cinematic critic's question.
- It is the same peak fault as in the shared list, but here smaller.

## The one question left for Benjamin

**How thick is a planet's air?**
- The dev planet's sky is drawn 600 m deep (`atmosphere_m`), and the
  mushroom is capped to it. A 100 kt cloud once stood 7 km up in black
  space.
- The blast is computed in Earth's air at the ground, whose scale height
  is 8.4 km.
- The nuclear accuracy critic is right that the two disagree. Which one
  gives way is a choice about the game's worlds, not something physics
  settles:
  - thin air: weaker blasts, low clouds, for a real reason;
  - Earth-like air: the sky drawn kilometres deep, so a real cloud has
    somewhere to go.

## The shared faults, answered (9 Dec)

Each was fixed once for every kind, then checked on films (out/fix9/) and,
where it is a number, in a test.

1. **Crater sites ending as peaks.** Not fallback, as first thought. The
   game plans every blast's crater during its 5 s countdown, and with it
   the shock's work, so the shock turned the crater's own ground to loose
   rubble at 0.1 s, before the crater's deeper layers had been thrown.
   That rubble slid and poured into the holes the upper layers left, and
   was skipped as gone when its turn came: a fifth of a 10 kt crater
   (1,300 cells) stayed in the hole as the mound. The probe that measured
   craters didn't prime its charge, so it never saw it. Now the shock
   leaves the ground its crater will throw as it is (`BlastJob::will_throw`),
   and ground the blast can't throw past the rim at its fastest is thrown
   flatter, at the steepest angle that clears it. At lever 0 under Earth's
   pull: conventional 10 kt buried 59-61 m deep and about 100 m in radius
   (the shots: 88 by 55; Scooter scaled, about 99 by 57), nuclear and
   antimatter buried 54 m by about 88 m, no mound in any. Locked by
   `a_buried_crater_ends_as_a_bowl` (primed, as the game does), which fails
   on the old code (a 21 m mound in a 40 m hole). The kinetic rod's heap is
   its own crater model's (a near-vertical wall 420 m tall), left for the
   line-charge rework the kinetic critics asked for.
2. **The full-screen flash.** Gone. A blast's flash is a light in the one
   lighting engine (`fx::emit`), from the blast, reaching three times past
   the screen's far corners: it lights the ground's face and the air, and
   rock only its 3 m skin. No cap at 1, so `flash` on the lever raises it.
3. **Charge-only drawing in drones.rs.** Embers and flung plasma in
   `block_line` (no smooth lines), antimatter's colours in PLASMA's steps
   (`violet()` removed), every opacity there in dithered quarters, the dust
   ring in DUST, the buried shock ring as dust in the rock at most half
   opaque (no fire colours over strata, none round antimatter), and the
   swarm's falling lights fading instead of blinking. Not moved into
   `cine::recipe` beats as such: the faults were in how they draw, which
   is fixed where they are.
4. **The air-blast front at 340 m/s.** Now `AirFront`: Rankine-Hugoniot
   speed from the front's own strength, added up along the way, shared by
   the simulation (when trees fall, machines are thrown) and the screen
   (the dust wave, the condensation shell). 10 kt of TNT on the ground:
   221 m at 0.1 s, 399 m at 0.3 s, 674 m at 0.8 s, against the critics'
   226, 403 and 681 (unit test). The dust it raises is per metre of ground,
   as before.
5. **Cloud rise.** One buoyant thermal for the fireball, its cloud and
   antimatter's core (`cine::thermal_rise`): buoyancy from the heat its gas
   keeps, pushed up no faster than 2 g, rising as a thermal (z ~ (B t^2)^1/4)
   and levelling off at 3 (B/N^2)^1/4. Nuclear 10 kt: about 600 m by 10 s,
   2.1 km by a minute, 4.3 km at its top; a mushroom on a stem by 20 s
   (out/fix9/f5/nuc10-wide.png). Antimatter's core no longer races off at
   17 g. The drawn sky still caps it (the open question for Benjamin).
6. **Dust and rock in the air.** The dust's grid cells are solid only when
   mostly ground (three of four places), and blocks in the open in a cell
   mostly ground take their neighbours' dust: no square holes, the dust
   meets the hill's faces. Thrown rock is drawn on the world's metre grid,
   never turned, its fire tint in dithered quarters. Still open: the air
   blast's dust hangs some way over the ground downhill of a 1 Mt blast at
   30 s.
