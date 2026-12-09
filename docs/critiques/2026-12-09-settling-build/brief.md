Subject: settling of loose rubble after blasts: slopes that fail in bulk, grains that rest only below a stop angle, dust from slides (build)

How real it is: shared by every kind. Rubble slumping and granular flow are real, measurable things. docs/destructive-toybox.md "How real each kind is" grades the kinds: real (conventional, nuclear, kinetic), real physics never built (antimatter), invented device (fissure).

What it is meant to do (quoted, not summarised):
> "We only need VISUAL accuracy, not sim accuracy. so we are less interested in per pixel perfection and more interested in a visual presentation because the user would never really know what was supposed to happen in the chaos. this is about destruction and mass conservation and not necessarily about pinpoint accuracy. research the web and look at what we can do to build a more entertaining sim and visual."
(Benjamin, 9 Dec 2026)
> "When in doubt, think about how real of a thing you are planning. If it is science fiction then you can defer to spectacle and art. If it is real and has measurable effects then science takes precedence. Art is always the arbiter of the visual representation to ensure continuity."
(Benjamin, 8 Dec 2026)

What was built (facts about the code):
- src/units/talus.rs (new): for 180 s after a blast, within its reach (`Sim::fresh_spots`), each tick, columns a metre apart along the ground; each column's top is its distance from the body's centre. A column whose top is loose broken rock (solid material, rubble or scorched look, in the `loose` set) and stands more than tan(37° ± 3°) × k m over a column k m away (k = 1 to 8, either way), with a drop of at least 12 m to the lowest of those columns, has its loose cells over the line tan(31° ± 3°) × k up from those columns lifted out into the pour (src/pour.rs) as grains, moving down the slope at sqrt(2 g h) (h the drop to the lowest of those columns, at most 60 m/s), aimed 31° under the level. Gaps and kept-open pores in that span are passed through and the pores released. Only columns shown and inside the simulation's attention box. At most 30,000 cells a tick. Each slide is reported to the screen (where it comes down, how many cells, the drop).
- src/pour.rs: a grain lying on ground with open space over it, which would otherwise stop, looks up to 4 cells along each way; where the ground there drops away under its level by more than tan(31° ± 3°) × the distance, it moves one cell toward it (at least 3 m/s along). The pull grains fall by is the pour's own (POUR_G, 45 m/s2), unchanged.
- game/src/fx.rs: each slide raises dust in the world's blocks (fx::dust_sized) in the DUST palette, a puff count from the cells moved and a spread from the drop, scaled by a new spectacle lever part `slide_dust` (src/spectacle.rs: real 1.0, movie 3.0).
- docs/art-style.md §7 and .claude/agents/critic-cinematic.md: readability rules added.
- Code: git diff 7c870a4 (the working tree); files src/units/talus.rs, src/pour.rs, src/swarm.rs, src/spectacle.rs, game/src/fx.rs, game/src/sim.rs, docs/art-style.md.

Evidence (all on body dev-planet-earth-g launched with --radius-km 30, a 30 km planet, overriding its data file's 5 km; thrown rock under Earth's pull, 9.81 m/s2; spectacle lever 0.35; the view centred on a wooded hill):
- Before (code at 7c870a4) and after (this build), the same films, in out/settle/before/ and out/settle/after/:
  - tail-kin-rod-shallow.png: 30, 60, 110, 160 s after impact (time zero: the rod hits). Kinetic strike, a 2,000,000 t tungsten rod (19,300 kg/m3), 15 km/s, 20 times as long as wide, 25° over the level. Sheet 3.0 m a pixel; full-size frames at 1.5 m a pixel in the -frames folder.
  - kin-rod-shallow.png: the same strike at -0.5, 6, 10, 20, 40 s (-0.5 is before it hits). Sheet 3.0, full-size 1.5 m a pixel.
  - tail-conv-buried-10kt.png: 10 kt conventional charge buried at the game's depth for 10 kt (about 79 m); 30, 60, 110, 160 s after detonation (time zero). Sheet 1.0, full-size 0.5 m a pixel.
  - tail-nuc-surface-1mt.png: 1 Mt nuclear on the ground; 30, 60, 110, 160 s after detonation. Sheet 6.0, full-size 3.0 m a pixel.
  - fissure-100kt.png: 100 kt fissure charge; its dart is shot at 0 and the charge fires at 5 s; frames at -0.5, 6, 10, 20, 40 s after the dart is shot. Sheet 2.0, full-size 1.0 m a pixel.
- After only:
  - out/settle/after/rod-20-40.png: the rod strike, frames every 2 s from 20 to 40 s after impact; sheet 3.0, full-size 1.5 m a pixel.
  - out/settle/after/slide-close.png: the rod strike close up, frames at 6, 6.1, 6.2, 6.3, 6.4, 6.5, 6.6, 6.8, 7, 7.5, 8, 9 s after impact, view centred 340 m along from the impact point; sheet 1.0, full-size 0.5 m a pixel.
  - out/settle/spire-close.png (this build) and out/settle/spire-close-off.png (the same with the new slope failure switched off, DFT_NO_TALUS=1): the rod strike at 30, 30.1, 30.2, 30.3, 30.4, 30.5, 31, 32 s after impact, view centred 535 m along from the impact point; sheet 1.0, full-size 0.5 m a pixel.
- Measured in the simulation (tests/sapper_blast.rs rod_probe, the rod at 60 s, slopes over 8 m along the ground against true down, within ±960 m of the impact point where the ground changed): with the change, 573 of 1,859 m steeper than 40°, steepest 87°; without it, 591 of 1,865 m, steepest 87°. A pillar 10 m wide and 60 m tall of loose broken rock on bare ground (heap_probe, HEAP_X=-1500), heights over the ground every 4 m at 1, 2, 4, 8, 16 and 32 s and the cells still pouring, with and without the change: docs/critiques/2026-12-09-settling-build/heap.txt.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top. The panel at the bottom left and any small text box are the game's interface.

Scope: the slope failure (talus.rs), the grains' stop rule (pour.rs), the slide dust and its lever part, and the readability rules (art-style.md §7).
