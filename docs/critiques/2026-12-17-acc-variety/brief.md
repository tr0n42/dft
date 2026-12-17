Subject: The Accumulator's look across its five power devices, and a procedural generation engine for it (build review of
what stands; design stage for the engine)

How real it is: "Invented device" (docs/destructive-toybox.md, "How real each kind is": "the swarm's machines (cutters,
haulers and every other bot: made-up machines mining real ground; 13 Dec)": "Science for the chemistry and the ground.
Spectacle for the device"). At every grade art decides how it is drawn.

What it is meant to do (quoted, not summarised):
> "Run through the critics again. I think it is mostly good, but I want more variation between the different models and
> reactors. I think I want different technology coursing through each of them to further delineate them from one
> another. I think the internal piping and mechanisms can remain the same between seeds, but I think that the external
> parts need to have both a shared library and pieces that are unique to each reactor type. Again, I think that this
> accumulator drone should be a visual centerpiece in the early game before many of them get created. That means it is
> more important to establish A good procedural generation engine that we can then take to other units in the game. You
> may want to look at the mockup page for all of the in-swarm factories and such and look at how varied and colorful
> those are compared to some of the more or less bland look of the accumulator chassis"
(Benjamin, 17 Dec)
Earlier the same day, on the same machine: "the power production methods need to be way more unique and entertaining
along with upper level internals unique to each" (the five devices: furnace, fission, fusion, antimatter, black hole);
"think logically about the piping and wiring and mechanisms to route exhaust into it's smokestacks"; "make the furnace
reactor more technologically appropriate"; "hardcode the bot to never flip it's sprite.. this will be true of all
walkers". Standing rules: docs/art-style.md; memory notes on biomechanical machines and a shared parts library are
reflected in mockups/swarm-foundry.html (FEATURE_CLASS, PLANETS, wpick, GRAFTS, LIFE_WORKS).

Code (as it stands, commit 1a6fc35): game/src/energy_art.rs (`acc_vox_geo`: the chassis model, lobes, core, collar,
stacks per tier; `draw`: the bay, piping, stalk, legs, lamps); game/src/acc_devices.rs (the five devices: `furnace`,
`fission`, `fusion`, `antimatter`, `black_hole`; `skin`, `vent_colour`); data/machines.toml [accumulator] (the model's
numbers, `_min`/`_max` pairs per design seed). The in-swarm factories' generator: mockups/swarm-foundry.html.

Evidence (all in out/critic-tmp/2026-12-17-acc-variety/):
- all-tiers.png: one still of each device left to right (0 furnace, 1 fission, 2 fusion, 3 antimatter, 4 black hole),
  each 600x720 crops at 0.5 m a pixel, game time about 92 s (the machine landed at 14 s, woke by about 35 s, walking).
- tier0.gif ... tier4.gif: each device walking, game time 90 to 99 s, real speed, 10 frames a second, 640 wide (the
  film is 1280x720 at 0.5 m a pixel, so the GIF is at 1 m a pixel). tier0-still.png ... tier4-still.png: full frames.
- mockup-foundry.png: the factories mockup page (mockups/swarm-foundry.html), refineries on nine planet types, as
  rendered headless at 1600x3000; mockup-foundry-zoom.png: its machines enlarged 2x (nearest neighbour).
- Body: the dev planet at 25 km radius, with air. Spectacle lever at its default. One design seed (the game's one
  Accumulator); the device chosen by DFT_ACC_TIER.
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky at top.)

Scope: the Accumulator's external look per device and across seeds (chassis, lobes, stacks, collar, belly, bay, pipes,
devices); how a generator might give it a shared parts library plus device-unique parts and a "technology coursing
through" each; the same engine's reuse for other units. Not under review: its walk, legs' motion, landing, fire.
