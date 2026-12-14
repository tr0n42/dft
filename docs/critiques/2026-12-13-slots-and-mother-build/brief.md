Subject: Cutters as slots (stages 2 to 5) and the mother swarm's second pass (build)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised):
- The design these were built to: docs/critiques/2026-12-13-statistical-cutters/design-v2.md
  (stages, lines 39-52) and the answers to the design critics in
  response.md in the same folder; the mother swarm's design:
  docs/critiques/2026-12-13-mother-swarm/proposal.md and response.md.
- Benjamin, 13 Dec 2026, on cutters: "cutters should behave like ravenous
  insects, locusts would be the closest thing, but we want some elegance and
  artistry in their formations and flight patterns. terrifying elegance with
  some primal hunger mixed in."
- Benjamin, 13 Dec 2026, on the mother swarm: "redesign the mother swarm to
  fall in line with the established art style. it should also use those
  statistical mechanics the flocks themselves use along with some varied
  behavior within the mother swarm." / "I'm skeptical of the tendrils because
  the mother swarm isn't a single entity but more like a cellular structure.
  are the tendrils going to be groups of couriers or other machines?" /
  "ansure that flinch and other reactions can temporarily break apart the
  swarm instead of just stretch it. it can coalesce back together a bit
  later." / "if a blast or something else engulfs the mother swarm too much,
  it can get immolated and lose part of itself. if any stored material is
  lost in the way of any matter-carrying ships or facilities, have it get
  destroyed, fall apart, and distribute it's material on the ground below.
  The swarm should then recoalesce, thinning itself a bit to re-establish
  coverage." / "I'm also seeing the swarm react AFTER a blast front hits
  them, about a half second afterwards." / "the flinch is moving faster than
  the blast front. it should flinch outwards with the blast front moving
  past it, imparting energy"

Code: git diff ce96654..4d37483; files: src/units/slots.rs (the slot model:
waves, trips, heat, fuel, wear cohorts, deaths, joins, saves),
src/units/immolate.rs (a blast engulfing the mother swarm), src/units/sapper.rs
(blast hits on slots; storage wreck reach), src/swarm.rs, src/bodies.rs,
src/fauna.rs, src/spectacle.rs (lever parts swarm_flinch, swarm_boil),
game/src/swarmview.rs (the mother swarm drawn), game/src/drones.rs (slots
drawn, feeding streams, flinch timing, death beats), game/src/storage.rs
(storage ships broken), game/src/machines.rs (hauler arms), game/src/sim.rs,
game/src/main.rs; tests in tests/swarm.rs (slot_* and
a_blast_engulfing_the_mother_swarm_*). Slots are off by default
(data/economy.toml units.slot_cutters = false); the films set
DFT_SLOT_CUTTERS=1 where said. run-game-slots.bat starts the game with them.

Measurements (tests/swarm.rs, tutorial body, release build, this PC):
- Simulation time per cutter per game minute, 5-15 min: slots 72 us, flown
  cutters 91 us (one run; an earlier run gave 59 and 82).
- Mined, slots / flown cutters: 120 s 17.6 / 18.7 kt; 300 s 79 / 84 kt;
  600 s 226 / 232 kt (slot_early_pace).
- By 30 min, slots / flown: crushed 126 / 134, burned 0 / 0, recycled
  (worn out) 2,634 / 4,026.
- Saved and loaded at 400 s: 51.0 kt dug in the next 2 min against 50.9 kt
  for the run not saved.
- Mass books balance in every slot test (ledger imbalance under 1e-6 of the
  body's mass).

Evidence (spectacle lever 0.35, today's default, in every film; the view is a
cross-section: a slice through the planet, the rock under the surface line is
drawn; frames are 1280 x 720; on each contact sheet a frame is shrunk to 640
wide, so the sheet is at twice the view's metres a pixel; full-size frames in
<sheet name>-frames/):
- out/crit-slots/blast.png: slots on. Body Dev planet (radius 5 km). View
  centred at 4279,-3071, 0.2 m a pixel (0.4 on the sheet), on a working flock
  (two haulers with their clouds). A 0.05 kt nuclear charge buried 3 m under
  the middle of the view, set off at 130 game s; frames at -1, 0.1, 0.4, 1,
  3, 8 s after it is set off. (The view drifts between frames: the camera
  flies to the charge during its countdown.)
- out/crit-slots/work.png: slots on. Same body and place, 0.1 m a pixel (0.2
  on the sheet); a 1 t test charge buried 2 m at the middle of the view at
  130 game s is in frame (the film tool needs one to time its shots); frames
  at 0.5, 1, 1.5, 2, 3, 4, 6, 8, 10 s after it. A pale and dark grey shape in
  the air right of centre is a chunk of rock cut free, drifting.
- out/crit-slots/work-mid.png: slots on. Same place at 0.4 m a pixel (0.8 on
  the sheet), 1 t charge at 402 game s, frames at 0.5, 2, 4, 6, 9, 12 s.
- out/crit-slots/work2/snap-2.png, snap-4.png (0.1 m a pixel) and snap-6.png,
  snap-8.png (0.3 m a pixel), sheet.png (the four at half size): slots on,
  no charge, the busiest flock at four moments a few game minutes in (game
  times not recorded; the swarm's mass, top right, reads 9.6, 13.2, 18.4 and
  23.1 kt; the game ran at 30x between pictures).
- out/crit-slots/flinch.png: slots off. Body Dev planet with its radius set
  to 30 km (--radius-km 30). View 24950,-18160 at 1.5 m a pixel (3 on the
  sheet). A 10 kt nuclear charge at ground level under the middle of the
  view at 32 game s; frames at -0.5, 0.4, 0.8, 1.6, 2.5, 4, 8, 14, 25 s. The
  mother swarm is the long grey band in the air right of the ground.
- out/crit-slots/immolate.png: slots off. Same body (30 km), view
  25050,-18250 at 1.5 m a pixel. A 30 kt nuclear charge 300 m above the
  ground under the middle of the view at 402 game s; frames at -0.5, 0.05,
  1, 3, 6, 12, 25, 45, 90 s. The game printed for this blast: "a blast
  engulfs the mother swarm" with the share burnt, the share of storage torn
  apart, resting cutters lost and tonnes of stockpile fallen (see
  src/units/immolate.rs:107 for the message). "Swarm matter" at top right is
  the swarm's whole mass.
- Earlier films of the same features: out/mother/blast/, out/mother/immolate2/,
  out/mother/streams/, out/units/arms/, out/units/waves3/, out/units/slots/.

Scope: what was built after the design reviews: slot stages 2 to 5 (waves,
hand-over arms, heat, fuel, wear, deaths and their beats, blasts and slides
and lava and animals on slots, joins from the mother swarm, saves, the
re-routing of loaded slots and surplus slots), and the mother swarm's second
pass (feeding streams, the flinch timed by the blast front, the flash
lighting it, immolation: burning, storage torn apart, the stockpile falling,
thinning and re-forming). Not built and not under review: the far field at
flock grain, removing the flown-cutter model, slots in tunneler shafts, slots
catching thrown rock.
