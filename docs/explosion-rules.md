# Explosion rules: how every blast moves and looks (30 Nov 2026)

Benjamin, 30 Nov: the aim is a foundation, a set of rules, so new kinds of
charge and changes to them are quick to make and try, without a new system
each time: performance, realistic collapse physics (not ground moved in
steps), and one look that matches the game's art. A fix to how fire, dust
or a collapse looks or moves is made once and every kind gets it.

There are three parts: the **physics rules** (the simulation), the **look
rules** (game/src/look.rs) and the **beats** (game/src/cine.rs), which put
things on each blast's timeline.

## 1. Physics rules (the simulation)

1. **Everything that falls in bulk falls as a body under gravity.** Ground
   is never moved at once and then only shown falling, nor moved a step at
   a time on a timer. A column of loose ground over open space is lifted out
   of the grid and falls as one strip under the pour's pull (`POUR_G`), so
   it takes the time a fall takes and is drawn moving at the frame rate;
   grains slide down slopes and run out as a short-lived liquid (src/pour.rs).
2. **Voids cave in from above, and broken rock bulks** (src/units/cave.rs,
   `Sim::cave_in`). The rock over a void falls into it; broken rock takes
   about 1.35 times the room it did whole, so the collapse climbs only
   `CAVE_BULK` (2.9) times the void's height. The swollen rubble lands with
   the void spread through it as pores (`Pour::add_run_with`) and is
   cracked rubble, not loose, so the pores stay. Only a void near enough to
   the surface lets the ground sink. This is what mines and underground
   tests do (Rainier, 1.7 kt: a cavity 19 m across, a chimney 122 m tall
   that stopped underground; mine troughs follow the panel underneath).
   Use it for any charge that leaves open space underground.
3. **Matter is never made or lost**: it moves, is vented as gas (booked),
   or is sent up to the swarm.
4. **Plants buried in falling ground come down with it** (roots, cave
   plants: `tear_up_buried`, and in the sand's columns). A plant with
   nothing on it stays.
5. **Ground about to be worked in bulk is made cell by cell ahead, on all
   cores** (`World::prepare_leaves`), not one leaf at a time as it is
   touched.
6. **Out of sight it is worked out at once** (falls land straight away).

## 2. Look rules (game/src/look.rs)

1. **Hard-edged blocks on the world's grid**, as the ground is. No smooth
   gradients, soft discs, outline circles or thin lines. (The fireball was
   a smooth ball of triangles, a smudge; antimatter's glow a soft disc; the
   fissure's shocks outline circles.)
2. **A block's size follows what it belongs to** (`look::block_m`: about a
   given number of blocks over its area) **and the zoom** (never under a
   pixel). A cloud is a few thousand blocks at any size: never a smear,
   never a wall of tiles.
3. **Colour in steps down a named palette**, by how hot a block is:
   `FIRE` (white-hot, pale yellow, yellow, orange, red, dark red-brown,
   smoke, grey smoke), `PLASMA` (antimatter: white, lilac, violet, deep
   violet, dull purple, dusky, grey-violet), `DUST`, `FUME` (an explosive's
   pale grey-brown gas), `STEAM`. Opacity in quarters (`alpha_step`).
   Pure white only for the hottest instant.
4. **Slow churn, never spin**: what a cloud is made of drifts and boils by
   the game's clock (value noise in the cloud's own frame).
5. **Fast in, slow out**: full size quickly, a slow fade, breaking up from
   the edge into holes.
6. **One painter per kind of thing**: `look::cloud` for any fireball,
   plasma core, vent gas or puff (a palette and a shape: how tall over its
   middle, how flat under it, how ragged, how far broken up);
   `look::glow` for a big faint glow (lit air). Every kind of charge uses
   these, so a change here changes all of them.
7. **Light** goes through the shared light pass (`fx::emit`); the screen
   shake through `fx::flash_now` (smooth, in whole pixels).

## 3. Beats (game/src/cine.rs)

A blast's showing is a recipe: beats at times on its own timeline, by the
game's clock from when it went off, each a shared painter:

| Beat | What it is |
|---|---|
| `Skirt` | dust thrown up off the ground racing out along it (a shock reaching the surface; an air blast's dust wall) |
| `Jets` | dust and gas jetting out of cracks across a stretch of ground (a dome cracking; hot gas as it bursts) |
| `Wilson` | the condensation shell: white blocks in the air just behind the air blast's front, there for about a second, clearing from below |
| `Shake` | the screen shaking, dying away |

`cine::recipe` builds each kind's list from the blast's numbers (yield,
depth, when the shock reaches the ground, when the dome bursts, the
fireball). **To add a kind:** give it a recipe of beats and a palette for
its clouds; add a new beat or painter only for something no kind has yet,
and then every kind can use it.

## 4. The timeline of each kind (what really happens)

Sources: Glasstone and Dolan, *The Effects of Nuclear Weapons* (1977);
nuclearweaponarchive.org; the Sedan, Buggy and Rainier reports; Beirut 2020
studies (Aouad, Rigby); pre-split and line-charge blasting guides (OSMRE,
Dyno Nobel); mine subsidence engineering. Times scale as the cube root of
the yield unless said.

**Buried (nuclear, conventional, antimatter).** 0: flash in the rock. The
shock reaches the ground (about 0.1 s at 10 kt): the ground jumps (spall,
about 45 m/s), dust off the whole zone at once (`Skirt`), a thump. The dome
rises; dust jets from its cracks (`Jets`). The dome bursts (about 0.85
W^1/3 s nuclear, half for conventional): gas out of it (a cloud, glowing
for nuclear), a second thump. Ejecta fly and fall back within about two
crater radii; the lip forms as they land (10 to 20 s at 100 kt). The base
surge rolls out along the ground for a minute or more.

**On or over the ground.** Flash; the fireball (full size at about
0.0417 W^0.44 s for its heat peak); colour white, yellow, orange, red-brown
to smoke; the air blast's front leaves the fireball and runs on at about
the speed of sound; the condensation shell flashes into being just behind
it for about a second (in moist air); the cloud rises.

**Fissure charge (a line charge, our own).** Detonation runs out from the
dart along every crack (slowed to be seen; real cord runs 7 km/s). Every
point sends its own shock: together two walls either side of each crack,
trailing its front in a V (never one ring from a middle). The cracks burn,
their gas goes to a pale fume, and a moment after the detonation has
passed (`FISSURE_CAVE_S`) the rock over each stretch caves in (physics
rule 2), dust puffing out along it. The ground over cracks running near
the surface throws dust up as the detonation passes under, and sinks where
a crack's cave-in reaches it. No central flash, no fireball, no bowl of
the whole.

## 5. Tools

- `tools/film/film.sh <sheet.png> "<t1,t2,...>" <game args>`: films a test
  blast in the game (in the corner window) at those game seconds after it
  goes off, and lays the pictures out on a labelled contact sheet. The
  game's `--shots` does the pictures.
- `tools/prof` `SHOT=kind,kt` and `SHOT_COLLAPSE`: pictures of the cells
  without the screen; `COLDUMP` prints columns.
- `tools/bench-night/matrix.sh`: every kind at 10 Mt, 100 Mt and 1 Gt in
  the game, frame rate and simulation cost.
