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
2. **Voids cave in from above, in blocks, and broken rock bulks** (src/units/cave.rs,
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
   touched: nearest first, a slice a tick, from the countdown or the dart
   on (`GroundPrep`, `Sim::ground_prep`), and the work goes no further out
   than the ground made. And what each cell comes to is decided on all
   cores where it can be (a blast's column and cracks, a fissure charge's
   loosening), then written in order. Loosened rubble is queued to settle
   only where it could move as things stand (`could_settle`); deep in the
   ground it is woken when something round it opens.
6. **Detail follows the eye: three levels** (Benjamin, 1 Dec: the eye can
   only take in so much; cell by cell only where cells can be seen; build
   for a player watching the destruction, not for the computer).
   - *Cell by cell* in the attention area (on screen, 2 m a pixel or
     closer): everything as it is.
   - *In blocks* on screen further out (`sandbox::Shown`, its block about a
     pixel, a power of two up to 32 m: `block_for_mpp`; ask
     `Sandbox::detail` / `shows`): ground still moves in bulk where it can
     be seen (thrown, pouring, caving in, settling), but in bigger pieces.
     A crater whose clumps would be 4 cells a side or more (by its size,
     about 4,000 pieces at most, or the screen's block) is worked out a
     block at a time (`crater_blocks`): each cell found once, each block
     flown as one clump of up to 16 x 16 cells, the whole bowl however
     deep. A flying clump is drawn as
     squares about a screen block across, each in one of its cells'
     material (one square when the clump is a pixel or two; cell by cell
     close in). Loose rubble falling through open space zoomed out moves
     all the way at once in the grid, only the column's ends told, and is
     shown falling there (`fall_column_shown`, `Pour::show_fall`), not
     lifted out and set down cell by cell; and a loose column standing over
     a drop beside it slumps in a block, its top half of the difference
     moving across onto the drop's foot at once (`slump_shown`), so heaps
     settle to slopes in a few ticks, not a cell a tick (fallen-back
     rubble stood as spires for minutes). Anything new that moves ground
     in bulk should do the same: ask the detail where it is and work in
     blocks of that side, or move it at once and show it moving. What the
     eye can't see at that level isn't worked out cell by cell: a nuclear
     blast's molten heart seen from far out glows and cools on its timer
     without the sandbox stepping its heat.
   - *At once* out of sight (falls land straight away, thrown ground comes
     down where it would land).
   Whatever the level, every cell is kept: a block is its cells, moved
   together, set down cell by cell.
9. **Matter is kept; where it goes may cheat a little.** Mass is never made
   or lost, but where something has no room it may be put somewhere near
   rather than exactly where it would be: what of a landing clump finds no
   open cell within reach is looked for four times as far round, then
   heaped on top of the ground over where it hit (`bodies::open_above`, one
   look up for the clump, not one per cell),
   not lost to space (a 1 Gt crater lost some 3% of its thrown cells that
   way until 1 Dec). (Only what really leaves,
   thrown faster than the body's escape speed or drifting three radii off,
   is lost, booked as such.)
7. **Ground lifted by gas swells; it doesn't pull apart.** A buried blast's
   dome rises as one blister: each piece the deeper the slower only by as
   much as opens it up about a third of how deep it lies by the time it
   bursts (`DOME_SWELL`, broken rock's bulking), held at the crater's edge
   (it bulges, never lifts off as a slab). A fissure charge's heave rises at
   most a third of the depth it lifts (`HEAVE_SWELL`), the deeper less.
   (Each layer rising at its own speed pulled the dome into stripes; a thin
   sheet thrown high floated over the sky.)
10. **What can be worked out before a blast goes off is** (Benjamin, 1 Dec:
   we always know when a blast is about to go off). A charge counting down
   (the test-blast panel's countdown, 5 s, longer past 1 Gt: `count_s`; a
   test run's charges too) has worked out during the countdown
   (`Sim::prime_test_blast`, `prime_blast`, `primes_advance`), on the
   ground as it is: its crater (the screen's block taken from the zoom the
   view is flying to), the ground it kicks up, its shock's field, and the
   plant overlay over its reach. A fissure charge's heave is worked out
   while its dart goes in, and the ground it will loosen is made (a slice
   a tick, as long as the countdown's time allows: crammed into the dart's
   5 s all at once, 1 Dec, it put the game 3 s behind real time). A
   buried charge's ground its shock will break is made during its
   countdown too (`GroundPrep`: all of it up to 10 Mt; at 1 Gt a tenth,
   the rest made on ahead of its front). The ground a crater throws is watched
   (`World::watch`); when the charge goes off its plan is used if little of
   that ground changed meanwhile (`PRIMED_CHANGED`), else worked out again.
   Mass is safe either way: each planned cell is lifted as it is then, or
   not at all if gone. The countdown's work is held, in the game, to a
   time a tick (`Sim::prime_time_s`; in the simulation alone, to its
   budget: results must not depend on the machine), in small slices. What can't be done ahead is moving
   the ground (that is the cost, and a recording goes stale). Anything new
   a blast works out from the ground before it moves belongs here too; and
   whatever `blast_start` sets on a plan must be set by `prime_blast` before
   the plan is worked out (a planned crater worked out before its dome's
   speeds were set rose not at all, and its 10 Gt dome came down at once
   when it burst).
11. **Things happen when they physically would, together, not in
   stages** (Benjamin, 2 Dec: "everything happens in stages instead of
   when they would physically occur": the dome rose over rock its shock
   hadn't touched yet; a fissure charge's tunnels caved in 20 s before the
   ground over them could slump). A buried blast's shock breaks, loosens
   and cracks the rock all the way to the ground about when it gets there
   (10 Mt: by 0.9 s, the shock there at 0.18 s; until 2 Dec at 16 s, just
   before the dome burst), so the cavity's rubble settles while the dome
   rises: its ground is made ahead on all cores (`GroundPrep`, during the
   countdown and on ahead of the front), its cracks are decided on all
   cores (`blast_cracks_many`), and its front has its own budget a tick
   (`FRONT_BUDGET`). A fissure charge's loose rubble is let settle as soon
   as its cracks have all caved in (`let_go`), not once its loosening has
   reached its edge, and its loosening runs on ground made ahead too. Work
   that would lag what it shows gets made cheaper or done ahead, not put
   off: a stage that waits on another must be one that physically waits.
12. **An air blast moves the ground, not just what stands on it**
   (Benjamin, 3 Dec: a big air burst "displacing just a tiny amount of
   matter", "a visual flair having little effect on the planet"). Where
   its overpressure is high enough it tears up the top of the ground and
   throws it downwind as its front passes (`SCOUR_KPA` and the rest in
   sapper.rs): loose ground from 25 kPa, rock by its hardness (basalt three
   times that), each metre down 1.4 times more, up to 8 m; thrown out to
   the sides at a quarter of the wind behind the front (at most 160 m/s),
   lifted a little by its reflection off the ground; roots go with their soil, molten ground and
   water as spray. Walked out along the ground from right under the
   blast, on the plants' walk; in sight only (out of sight the ground is
   left, as a crater's is), and not under or beside a plant left standing
   (torn from under it, it hung in the air). A 1 Mt burst 300 m up tears
   up some 35,000 cells out to 5 km (`an_air_burst_tears_up_the_ground_under_it`). A
   scaled game rule: real blast winds strip centimetres of soil and raise
   it as dust; in metre cells what shows is the top metres going.
13. **A kinetic strike is all its motion** (src/units/kinetic.rs;
   Benjamin, 3 Dec: spotter drones will call in kinetic artillery from
   space, its mass, shape and speed set freely). Its energy is ½mv². It
   really goes in (Benjamin: "an actual projectile that buries itself and
   displaces material before melting and breaking up"): as far as its
   length times the square root of how much denser it is than the ground
   (hydrodynamic penetration; less below 3 km/s), boring at the Tate speed
   v / (1 + sqrt(ground / it)) (7 km/s for tungsten at 10), cutting a
   channel twice its width whose rock is blasted back out of the hole and
   whose walls melt (`KineticJob`); where it stops it breaks up and its
   energy goes off there: a long rod's deep, as a buried charge (a dome,
   a vent), a ball's near the surface (a crater). Its crater runs along its
   channel (Benjamin: "the geometry of the crater and bowl doesn't match
   the angle of penetration"): its middle half way between where it went in
   and where it went off, as much longer, deeper at the end it went off at
   (`BlastTimeline::run_m`, `Crater::trough`, `Boom::hole_x`). Its impact
   crater is an impact's, not a blast's (Benjamin: "a pushing out and down
   kind of thing emanating from the impact point and along the shaft";
   asteroid impact cross-sections; `kinetic_crater`): the transient crater
   sized by the smaller of gravity-regime pi-scaling (Collins, Melosh and
   Marcus 2005) and strength-regime scaling (Holsapple 1993; on a small
   body strength rules: a 12 kt slug, 70 to 80 m across), growing over
   time (Benjamin: made at once it was a hole with straight up-and-down
   seams, its throw not to be told from the ground it deformed): its
   half-width R t^0.4 of its full over its growth time (the time to fall
   its size, or where strength stops it twice its size over the rock's
   strength speed: 2 to 4 s here); the cavity reaching what began over its
   flow centre (the excavation zone, Maxwell's Z-model) throws it at the
   ejecta speed for there, at 45 degrees, faster near the middle; what
   began under it is pushed to the cavity's edge, and the room it takes
   pushes the ground round it by the flow of a source under a free
   surface (the source and its image sink: out and down under the
   crater, straight up at the surface, falling off as the distance
   squared), each cell following its place exactly and all that move in a
   tick lifted and set down together (outermost first, or the nearest free
   cell further out): a bowl, its rim's layers bent up, the layers under
   it pushed down into a dish. Once grown, the gaps its flow left in the
   ground it moved are closed, deepest first, the ground over each moved
   down a cell into it (its surface sinks by as much), and its walls are
   loosened and slump in (the breccia lens). Every cell kept. The crushed
   band round its channel (three channel half-widths where it went in,
   narrowing by 45% to where it stopped, wandering in and out by 30% and
   ragged by a metre or so) is loose: the blast where it stops (the
   rest of its energy, at least a fifth) breaks and throws it the more
   easily. Bigger than 300,000 cells in cross-section, the crater is left
   to the blast. Coming in at an angle, its crater reaches further downrange than up and what it throws goes downrange, faster and flatter, little of
   it uprange (`BlastTimeline::lean`, on both the crater's throw and the
   rock its shock breaks; `KINETIC_REACH`, `KINETIC_TILT`, `KINETIC_THROW`,
   `KINETIC_CARRY`): at 30 degrees, 90% of what it throws goes downrange.
   No radiation, no uranium; from 12 km/s it vaporises and glows. It is
   called in with a lead (`Sim::kinetic_call`): its crater is worked out
   meanwhile, the screen is told it is coming (`Sim::strikes`) and draws it
   coming down at its angle, its trail through the air cooling to smoke,
   and the spotter's mark on the target.
14. **Salvos** (src/units/salvo.rs; Benjamin, 3 Dec: a MIRV, "multiple
   objects at varying numbers, spread, and heights", "we'll need the
   functionality later for more than just this"). `Salvo::drops` works out
   where each of many things goes: how many in a payload, how far either
   side of the aim (scatter, an even line, or bunched to the middle), at
   what heights, over how long; and in sequence, how many projectiles from
   orbit, how far apart in time (each with its own payload). It is apart
   from what is sent, for anything that comes down in numbers.
   `Sim::salvo_call` sends charges with it: kinetic projectiles as kinetic
   strikes, any other charge as a blast at each height, each seen coming
   in. At most 64 to a payload, 32 projectiles, 256 in all.
8. **The screen is told, not left to guess.** Where the look depends on
   what the simulation is doing (when a crater's ground starts to go, how
   long it takes), the simulation sends it (`Lift`, `Vent`, `Surge`), and
   the screen draws from that. (Guessed, the gas under a big dome was drawn
   over rock still in place.)

15. **Ground moves through the world, and is seen moving** (game/src/live.rs;
   Benjamin, 3 Dec: "a one size fits all solution that we can apply to
   terrain deformation in general"). Whatever moves ground (a crater's
   flow, settling, a slump, a heave) moves its cells through the world
   (`swap_cells`, `shift_cells`, `World::move_cell`, or `World::note_move`
   after lifting and landing a cell itself), which notes each move; the
   screen slides each moved cell from where it was to where it went over
   the tick after it moved, and paints each changed 8 x 8-cell square
   again at once. Nothing moves ground silently.

## 2. Look rules (game/src/look.rs)

1. **Hard-edged blocks on the world's grid**, as the ground is. No smooth
   gradients, soft discs, outline circles or thin lines. (The fireball was
   a smooth ball of triangles, a smudge; antimatter's glow a soft disc; the
   fissure's shocks outline circles.)
2. **The world's own grain** (`look::block_m`, `look::fine_m`): blocks
   are the ground's cells as drawn (a metre; zoomed out, a pixel's worth
   of whole metres), coarser only as far as keeps what is on screen of one
   thing to a set number (160,000 for a fireball or smoke cap, 150,000
   for the condensation shell, fewer for small things). The churn goes
   down to about three blocks across in finer and finer turns, and each
   block's colour is dithered a step either way, as the ground's rock
   is. (Until 3 Dec a block was a share of the thing's size, a few
   thousand to a cloud: a 10 Mt fireball's blocks were 15 to 30 pixels
   across and a 1 Gt cloud's smoke a wall of grey tiles, against ground
   drawn a pixel a cell. Benjamin: "jarring against the detail built into
   the world itself".)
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
6. **Lit from above**: a cloud's top a step lighter, its underside a step
   or two darker (in its own shadow), more so once cooled (fire lights
   itself). Done after the palette, so it works for any palette.
7. **One painter per kind of thing**: `look::cloud` for any fireball,
   plasma core, vent gas, smoke cap, stem, surge puff (a palette and a
   shape: how tall over its middle, how flat under it, how ragged, how far
   broken up); `look::glow` for a big faint glow (lit air); `look::puff`
   for a small puff of dust, steam or fire (the dust skirt, the dome's
   jets, the air blast's dust wall: each a ragged blob of fine blocks, not
   one big square); `look::paint_rows` under all of these that work row by
   row (on all the drawing threads, a row's blocks of one colour sent as
   one rectangle; the cloud and the condensation shell). Every kind of
   charge uses these, so a change here changes all of them. How see-through
   a cloud is, is its caller's (`alpha`): a fireball thins as it cools, its
   smoke doesn't.
8. **Layers**: effect blocks go over everything (rects.rs), or under the
   rock in the air (`paint::cell_block_under`, depth 8.5: over the ground,
   under thrown rock) for what fills the room under it, or (a blast's gas)
   in the ground's open cells only (`rects::put_all_gas`, depth 4.2: over
   the ground's pictures and the air's haze, under ground on the move).
9. **Light** goes through the shared light pass (`fx::emit`); it lights
   solid ground only near open space (`fx::SKIN_M`, 3 m, fading), so rock
   glows at its face, never through the rock (a blast's light at its
   charge shone up through 80 m of rock as a cone until 4 Dec). A buried
   blast has no light at its charge after its flash. The screen
   shake through `fx::flash_now` (smooth, in whole pixels). A fireball's
   light is blinding as it forms and dims fast after (as the cube of how
   far it has cooled): at full strength all its life, a big one washed
   the ground for two and a half of its radii pure white for ten seconds
   and more, and what its blast threw was lost in it.
10. **One explosion, not parts** (Benjamin, 3 Dec: "look at the explosion
   holistically and not as a series of parts"). What a blast throws along
   the ground is a wave of material (`look::Wall`: an air blast's front,
   a crater's base surge): a tall rolling front, ragged at every size,
   leaning forward as it rolls, rock flung up off it; its body of dust
   behind it back to where it started (a fireball's foot: never painted
   over a fireball's middle) or the crater, thinning as it is left
   behind; one piece across its middle, each side its own height and reach
   (never a mirror image). It is painted over fireballs: the dust is in
   front of a fireball's foot. A buried blast's crater stays full of its
   gas and dust from the moment its dome bursts until its base surge has
   cleared (white-hot at its bottom, cooling to smoke), with a boiling
   root up into its cloud; the jets out of a burst crater come up from its
   bottom, not from where the ground was. A nuclear air burst low enough
   for its blast to raise the ground's dust (within six fireball radii)
   has a dust stem from the ground up into its cloud, drawn up off the
   ground over some seconds. The air blast's shock shows as a whole
   sphere (the condensation shell) on the simulation's own front, cut off
   only by the ground: where it meets the ground is where the ground is
   torn up and the wave sets off.
11. **Nothing pops** (Benjamin, 3 Dec: "certain elements just jarringly
   stop or start", "I can clearly see the steps of the explosions as they
   end"). Everything comes in and goes out over time, eased at both ends
   (`look::envelope`); nothing is at full strength in its last frame. Its
   opacity, still in quarters, is dithered block by block
   (`look::alpha_dither`), so as it fades the blocks go down a quarter one
   by one in their own order: a cloud thins out, it doesn't dim in four
   steps over the whole of it.
12. **Effects take the ground's real shape** (Benjamin, 4 Dec: the crater
   art "static components that aren't conforming to the new shape",
   "plasma should fill every gap", the side plumes "don't conform to the
   terrain"). Nothing is drawn to a set shape where the ground is meant to
   be: a buried blast's gas fills every open cell in its reach as the
   screen's copy of the world has it that frame (the room round the
   charge, gaps in the rubble, the shaft, the room under the dome, the
   crater; `paint::Ground::open`), and boils up out of the crater only
   where its mouth is open; jets rise from the crater's real floor; a wave
   along the ground (`look::wall`) rolls over the ground's real top,
   column by column (smoothed over a quarter of its height), never into
   the ground's own top.
13. **Steady while it changes** (Benjamin, 4 Dec: "lots of blinking",
   "sprites that rotate by small amounts"). A thing's block size and the
   scale of its churn are set once for its life (`Cloud::grain_r`,
   `churn_r`; waves by the zoom alone), never by how big it is that frame;
   anything laid out along the ground is on a fixed grid, not one that
   moves with its front; the screen shakes at 4 to 8 swings a second.
14. **Dust on the ground flows** (game/src/flow.rs): a base surge is a
   fluid with the ground its walls, so it floods over and round the
   terrain because the ground stops it; its detail is carried with it.

## 3. Beats (game/src/cine.rs)

A blast's showing is a recipe: beats at times on its own timeline, by the
game's clock from when it went off, each a shared painter:

| Beat | What it is |
|---|---|
| `Skirt` | dust thrown up off the ground racing out along it (a shock reaching the surface; an air blast's dust wall) |
| `Jets` | dust and gas jetting out of cracks across a stretch of ground (a dome cracking; hot gas as it bursts) |
| `Cavity` | the hot gas and broken rock filling the room under a buried blast's rising dome (out past its crater's edge, up to the dome's underside), from when the simulation starts lifting its ground (`Lift`); once it bursts, the gas and dust filling the whole crater from its bottom to over where the ground was, until its base surge clears (`crater_fill_s`); drawn under the rock in the air, so it shows under the dome and through its cracks |
| `Mushroom` | what a fireball leaves: its cap of smoke rising on, slowing, spreading and thinning over half a minute or more (lit from above), on a stem of dust drawn up off the ground (where the fireball touched it, or under a nuclear air burst within six of its radii); an explosive's smoke black |
| `Wilson` | the condensation shell: a band of white cloud clumps (at least a fourteenth of its radius deep: never a line) just behind the air blast's front, a whole sphere cut off by the ground, on the simulation's front (sound speed from when it went off); there a second or more, and over an air burst until well after it has met the ground; thinning evenly |
| `Shake` | the screen shaking, dying away |

A blast is kept on the screen as long as its last beat (`cine::life`).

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
rises as a blister held at its edge, its rock breaking into slabs; hot gas
and broken rock fill the room under it, glowing for nuclear (`Cavity`);
dust jets from its cracks (`Jets`). (Sedan, 104 kt: the dome rose 90 m in
3.7 s.) The dome bursts (about 0.85 W^1/3 s nuclear, half for
conventional): a cloud of the ground's dust out of it, a nuclear charge's
glowing a moment at its heart, and dust jets; a second thump. Ejecta fly
and fall back within about two crater radii; the lip forms as they land (10
to 20 s at 100 kt). The dust cloud hangs over the crater (tens of seconds)
and the base surge rolls out along the ground as low banks of dust for a
minute or more.

Seen at 10 kt: shock at the ground 0.3 s, dome up 0.6 to 1.9 s, burst at
about 2 s. At 10 Mt (793 m down; 2 Dec, counted down): shock at the
ground at 0.18 s and the dome rising from then, the rock under it broken
and loosened all the way up by about 1 s, its rubble falling into the
cavity as the dome rises, the cracks round it done by 3 s, the dome
bursting at about 18.3 s, the crater open by 26 s, surge banks to 45 s.

**On or over the ground.** Flash; the fireball (full size at about
0.0417 W^0.44 s for its heat peak); colour white, yellow, orange, red-brown
to smoke; the air blast's front leaves the fireball and runs on, faster
than sound close in by its strength, slowing to it (`AirFront`); the
condensation shell flashes into being just behind
it for about a second (in moist air); the fireball cools to a cap of smoke
that rises on, slowing and spreading, on a stem of dust drawn up off the
ground (`Mushroom`), thinning out over half a minute or more (a nuclear
cloud grey-brown, its glow gone in a few seconds; an explosive's black).

Seen at 10 kt on the ground: fireball to about 3.5 s, cap over it from
about 2 s, stem from about 10 s, thinned out by about 30 s in the game
today. That is a game choice, not the real thing: a real cloud stabilises
over minutes and stays visible far longer (Glasstone and Dolan 1977, §2.16,
for nuclear clouds; turbulent spreading of a cloud a few hundred metres
across takes some 7 to 10 min). How long it lasts at the lever's real end
(`smoke_life`) is Benjamin's call (the accuracy critic, 10 Dec).

**Fissure charge (a line charge, our own).** Detonation runs out from the
dart along every crack (slowed to be seen; real cord runs 7 km/s). Every
point sends its own shock: together two walls either side of each crack,
trailing its front in a V (never one ring from a middle). The cracks burn,
their gas goes to a pale fume full of rock dust, and a moment after the
detonation has passed (`FISSURE_CAVE_S`) the rock over each stretch caves
in (physics rule 2), dust puffing out along it; the fume lasts until the
rock has fallen in (never empty black cracks). The ground over the charge
swells up a few metres and settles (physics rule 7); over cracks running
near the surface it throws dust up as the detonation passes under, and
sinks where a crack's cave-in reaches it. No central flash, no fireball, no
bowl of the whole. The rock round the cracks is loosened as the detonation
passes (a 100 Mt charge's all of it by 5.5 s; until 2 Dec, 23 s), and its
loose rubble settles from the moment the cracks have all caved in (1.7 s
at 100 Mt), so the ground over them slumps as they collapse (until 2 Dec
it was held until the loosening reached the edge).

The room the cracks leave stays in the ground (their rock went as gas):
as gaps in the caved rubble, gathered in pockets under the roof each
column fell from, as gaps under rock wedged in blocks, or as ground sunk
where a cave-in reaches the surface. Columns over the same stretch of a
crack (`CAVE_BLOCK`, 4 m) fall the same distance and jam, so the beds
break into blocks (each one-metre column falling by its own void sheared
them into vertical streaks).

## 5. Known gaps

- A big fissure charge's caved cracks left a dark web of gaps, zoomed
  out as close in. Tried 1 Dec: closing that room after the cave-ins
  (`FISSURE_CLOSE`, written, off): at 100 Mt it is half a million cells,
  closed column by column the ground over the charge sank 100 to 150 m into
  a comb of spikes; spread sideways first it showed for seconds as
  speckle. Done 1 Dec (daytime): the cracks are blown open at most 4 m
  wide up to 100 Mt, past that as the square root of the reach (6 m at
  1 Gt; `FISSURE_WIDE_MAX`; 11.7 m at 100 Mt, 25 m at 1 Gt before), so
  there is less room to leave: they show as fine cracks through the
  rubble, and the ground over the charge sinks a little less.

- A big crater set off with no countdown is worked out after it goes off
  (a sapper's 10 kt crater is ready in a tick or two, so sappers aren't
  planned ahead): measured
  1 Dec, a 100 Mt crater went 4.2 s late, 1 Gt 9.5 s, 10 Gt 26 s. Counted
  down, it is planned ahead (rule 10): see HANDOFF.md for the numbers.
- In the 20 s after a 10 Gt dome bursts the simulation runs at 40 to 70%
  speed when the blast was worked out ahead (rule 10), about five times
  as long as without; not yet found why (likely more loosened rock round
  the bowl settling at once, the front no longer held back by the crater's
  work).
- In the biggest blasts (10 Gt and over) the largest costs left close in
  are the sandbox's heat of the hot rock round the charge (each neighbour
  in ground as generated worked out by the generator, plants and all) and
  the swarm's own bookkeeping of opened ground (open space, dig faces),
  both cell by cell; a 100 Gt blast's busiest minutes run a little behind
  real time even far out.

## 6. Tools

- `tools/film/film.sh <sheet.png> "<t1,t2,...>" <game args>`: films a test
  blast in the game (in the corner window) at those game seconds after it
  goes off, and lays the pictures out on a labelled contact sheet. The
  game's `--shots` does the pictures. On the dev planet the ground at x 0
  is near y 5,000 (`--view 0,5050,0.3` for a small blast on the surface,
  `--view 0,5000,2.0` for 10 Mt buried). A test charge goes off under the
  middle of the view at any zoom.
- `tools/prof` `SHOT=kind,kt` and `SHOT_COLLAPSE`: pictures of the cells
  without the screen; `COLDUMP` prints columns.
- `tools/bench-night/matrix-far.sh`: the same seen from far out, where
  ground moves in blocks (100 Mt at 5 m a pixel, 1 Gt at 10, 10 Gt at 24 on
  a 60 km body, a 1 Gt surface burst).
- `tools/bench-night/matrix.sh`: every kind at 10 Mt, 100 Mt and 1 Gt in
  the game, frame rate and simulation cost.
- `tools/bench-night/late.sh` (`CASES="10m 100m 1g 1gc 10g 1gs fis"`):
  how late each blast's crater and kicked-up ground go, with frame rate.
  The game with `DFT_BLAST_LOG=1` prints that, whether a countdown's plan
  was used, how long a fissure charge's loosening took, and any slow tick
  of blast work; `DFT_NO_PRIME=1` turns working ahead (rule 10) off.
  It also prints, every 5 s while a blast goes on, how many cells the sand
  stepped and how many are hot, settling, loose and in the air; when each
  of a blast's stages happens against when its shock got there (`stage
  at`: the rock worked out up to the ground, the rays done, the column
  loosened, the crater thrown, the dome burst, the cavity's roof falling
  in, the front done, with the front's work so far by part); a fissure
  charge's stages (blown open, let go, caved in, all loosened); and any
  slow tick of blasts by part (`slow blast tick`: fissure charges,
  countdowns, blasts, thrown ground, settling and pouring, with how many
  cells settling looked at, fell and slumped). `DFT_SLOW=1` prints
  slow simulation steps (with a breakdown), slow steps of the flying
  ground (how many clumps and cells landed), and a slow list of what is
  drawn in the air. The sampler (`DFT_SAMPLE=from,to`, a build with line
  tables) takes `DFT_SAMPLE_DEPTH` for longer call chains.
