Subject: the Accumulator after the changes of 20 Dec 2026 (build), and the energy storage ships with a proposal for them
(design)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science**
for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised; Benjamin, 20 Dec 2026, in this order):
> "i think we need to add some sort of anti-aliasing to the accumulator legs. as they move slightly, they appear to
> flash and shimmer as the textures seem to change several times a frame."

> "I also made a small recording of the flames coming from the accumulator. we need to work on that. it obscures the
> smokestacks, looks like a fireball, and blends poorly with the smoke."

> "while you work on legs, add more bend to thm in general. they seem to only really have one joint and over 70 percent
> of the leg looks straight. The legs should work like independent snakelike appendages but attempting to maintain the
> current stnce while trying to seek out a new foothold. the feet themselves should be larger claws whose toes also
> rest evenly on the surface in wherever would be most secure."

> "also, alter the math around power generation. the accumulator is just a visual representation of what's happening in
> the overall power economy. numbers shouldn't rely on whether a specific reactor is considered running or not. we
> won't need to sim that deep."

> "the feet of the accumulator are still sinking into loose rubble. they should sit atop loose rubble and try not to
> attach to it if there's a chance of it moving. also, the legs should not unulate if anchored to the ground, only the
> leg seeking a new foothold. other legs can flex and tilt, but not slither about."

> "make a unified testbed where I can summon different types of units (like we implemented earlier), but let me choose
> an accumulator and then it's type."

Proposal: docs/critiques/2026-12-20-accumulator-and-storage/proposal.md (the energy storage cap and procedural energy
storage ships; design stage).

The art direction the Accumulator was built from: docs/art-direction/2026-12-16-accumulator/,
docs/art-direction/2026-12-17-accumulator-devices/, docs/art-direction/2026-12-18-exotic-devices/.

Code: git diff 29a2603..1e67de2; files: game/src/machines.rs (Raster: `put_at`, layers), game/src/energy_art.rs (legs:
`draw_one_leg`, `bend_leg`, the claw; the Furnace's stack flame numbers), game/src/watch.rs, game/src/camera.rs,
game/src/sim.rs (the testbed's Drop), src/units/accumulator.rs (power booked by the economy; `drop_accumulator`;
`acc_secure`; feet set on top of what is under them each second; energy ships' rule), src/replay.rs, data/tune.toml
(sliders: acc_leg_bend, acc_toes, acc_toe_len, stack_fire_*), tests/accumulator_devices.rs.

What the code does now (facts):
- Legs: each leg is a curve through hip, knee, ankle and sole, sampled every 0.6 m (times the drawn cell size) from the
  hip, each sample a row of blocks across the leg; a cell takes the colour of the sample whose exact point is nearest
  its middle. Two and three half-waves are laid along the leg (5% and 3% of its length, more when lifted), pinned at the
  hip and easing to nothing over the last 18% before the foot. Planted, a leg's bends are fixed per leg; lifted, they
  move with time, faded in by how high the foot is, with a travelling ripple of up to 0.58 m.
- Feet: a pad 13 m wide; four talons 9 m long arching from it; on the ground each talon's tip is set on the ground at
  the one of three places along its reach most level with the pad, 0.6 m into it; in the air they hook under the foot.
- Feet in the simulation: every game second each planted foot is set on top of whatever is under it (rock, rubble,
  sand). A stride's target is the nearest place within a fifth of a stride whose top is a material that does not move
  and is not moving; if there is none, the top of the rubble. Over ten walking minutes, checked every 5 s, 6 of 368
  planted feet had ground over them, the deepest 1 m.
- Power: once a game second each landed Accumulator takes `burn_kg_per_s` (500 kg/s, times its device's factor) of the
  best fuel its device takes from the fuel bunker and books its energy on the grid at once, as far as the reserve has
  room. Its hopper, buffer and couriers are drawn from the same numbers and change none of them. The black hole's
  eating books its energy on the grid at once too.
- The Furnace's stack flame: fluid fire poured 6 m over each stack's mouth at up to 8 times a second, rising at 32 m/s;
  fuel 0.0012-0.0072 a pour (0.015 on a belch), soot 0.03, heat 900.
- Leg drawing in one walking shot (1280 x 720, 0.3 m a pixel, 3 s at 60 frames a second): pixels that change and change
  back between consecutive frames, median 408 a frame (891 with the drawing before 20 Dec).

Evidence (all in out/critic-tmp/2026-12-20-accumulator-and-storage/):
- walk-sheet.png: the game (1280 x 720 frames, lighting and fluid smoke on), the Furnace Accumulator walking on the
  dev planet made 25 km in radius (`--body dev-planet --radius-km 25`, its own gravity), 8 frames left to right then the
  second row at t = 0, 3, 6, 9, 12, 15, 18, 21 s; time zero is game time 200 s (it lands about 14 s after the game starts and wakes 22 s
  later). View 0.35 m a pixel; on the sheet 0.7 m a pixel (each frame halved). The camera follows its body; the feet are
  mostly below the frame's bottom edge. Spectacle lever 0.35. Full-size frames, one a second: walk-frames/ (named by
  seconds after time zero). The panel at bottom left and the numbers at top right are the game's interface: the
  "Energy" line reads the grid's delta (E/s) and the reserve against its cap.
- acc-walk-anim.png: the machine viewer (game/src/bin/machineview.rs, the game's own drawing code, no lighting pass, no
  fluid smoke: smoke as grey squares), the Furnace Accumulator walking on flat ground, 8 frames side by side over one
  loop of its walk, 0.6 m a pixel. Flat ground: the claws' ground is level with each foot here.
- flame-frames/: the game, the Furnace's stack flame, 30 frames each of two 40 s takes at one frame every 1.33 s (time
  zero game 230 s), 0.5 m a pixel, same body. a-*: the flame before 20 Dec (stack_fire_fuel 1, soot 0.004, 3 m over the
  mouth, 24 m/s); b-*: the flame now (fuel 0.3, soot 0.03, 6 m, 32 m/s). Frames scored by bright flame pixels (red over
  230, green over 180, blue under 170): before, median 3,059 a frame; now 1,928.
- ship-anim.png: the machine viewer's energy storage ship as built today, 6 frames side by side, 0.25 m a pixel (the
  first ship grown and filling, a second growing).
- ships-wide-600s.jpg: the game at 600 s on the same body, 6 m a pixel, the view over the mother swarm (the grey-green
  band); the storage ships fly in it and are a few pixels at this scale. The interface reads Energy -50 E/s, 9 of
  50,000 E: no ship had been built since the start (2 ships).
- Numbers from tests/swarm.rs the_accumulator_feeds_the_swarm (the tutorial body, 2 km): over 1,200 s the reserve stays
  within 1% of its cap; 28 ships by 1,200 s (2 at the start), each 400,000 kg; 290 t of fuel burnt.
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the
  top.)

Scope: new and under review: the legs' drawing (cells, bends, planted against lifted), the claw feet, the feet's
footing in the simulation, the power booked by the economy, the Furnace's stack flame, the testbed's Accumulator drop,
and the proposal (an upgradeable storage cap; procedurally generated energy storage ships of varying capacity). The
current energy storage ships are under review as they are drawn and built today. Not under review: the five devices'
hearts and effects, the body's massing.
