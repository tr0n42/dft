Subject: the smoke module (build)

How real it is: smoke and dust of every kind of blast in the game. The blasts' grades are in docs/destructive-toybox.md, "How real each kind is": nuclear, conventional, buried and kinetic charges are real kinds; the ion cannon and the fissure charge are the game's fiction. The smoke is drawn by the game's art rules (docs/art-style.md) and moved along the spectacle lever (docs/spectacle-lever.md: 0 a real blast, 1 a movie's, 0.35 today's look).

What it is meant to do (quoted, not summarised):
> "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up. I think your fluid sim isn't running at the same speeds at all times. Also, smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected. I think you need to do a full pass again on fluid smoke to work on it's look, scale, and interaction with both itself and other plumes and blasts and shock fronts. I think that even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it. If you design it from the ground up to work like that, then things we implemnt will simply just work with it. Maybe it should be a dedicated code module."
(Benjamin, 11 Dec 2026)

Design: docs/design/smoke-module.md (after the design-stage reviews in docs/critiques/2026-12-11-smoke-module-design/).

Code: git diff 2ec03ec..758f1ee; files: game/src/smoke/mod.rs, game/src/smoke/gpu.rs, game/src/shaders/smoke.wgsl, game/src/shaders/smoke_draw.wgsl; callers game/src/drones.rs, game/src/air.rs, game/src/cine.rs, game/src/dustplume.rs, game/src/plume.rs; src/spectacle.rs (lever parts smoke_shove, mover_wake, fallout). Switch: tune smoke_v2 (data/tune.toml), off by default; the films have it on, with fluid_smoke on.

Evidence (all filmed with the game running at real speed, DFT_SHOTS_REALTIME=1; full-size frames 1280 wide in <sheet>-frames/; the sheets shrink each frame to 640 wide, twice the view's metres a pixel; times are game seconds after the first blast goes off at 0):
- out/smoke/two-1kt-lever0.png and out/smoke/two-1kt-lever1.png: two 1 kt surface conventional charges 300 m apart, the second 2 s after the first; frames at 1.5, 2.2, 2.6, 3, 4, 6, 10, 20 s; view 2.6 m a pixel; body dev-planet-earth-g (Earth's pull), radius 30 km; spectacle lever 0 and 1.
- out/smoke/1mt.png: a 1 Mt surface nuclear charge at -0.5 (before it), 5, 10, 30, 45, 60, 90, 120 s; view 20 m a pixel; same body; lever 0.35.
- out/smoke/10kt-frames.png: a 10 kt surface conventional charge, twelve frames 1/60 s apart from 5 s; view 5 m a pixel; same body; lever 0.35.
- out/smoke/ion.png: an ion beam 20 m wide, on for 20 s, at 2, 6, 12, 20, 30, 40 s after it starts; view 2 m a pixel; same body; lever 0.35.
- out/smoke/swarm-1mt.png: a swarm grown to 100,000 asked over 300 s, then a 1 Mt surface nuclear charge; frames at -1, 3, 10, 20, 40, 60 s; view 3 m a pixel near ground zero; lever 0.35.
- perf/stress2.csv, tag v2d: the stress bench with smoke_v2 on (scenes 1Mt, 10Mt close, 3 ion 5s apart, swarm 100k asked + 1Mt); tag list: the same scenes with it off.
- Measured from the game's own readback: a 1 Mt cloud's top about 2 km at 30 s, 3 km at 60 s, 4 km at 90 s; a blob 500 m across at 2,000 K over the air rising about 600 m in 24 s with its smoke mass the same to five figures.
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.)

Scope: the whole module as built: its step, the five ways things act on it as built (sources, blast fronts, bodies, heat, the atmosphere), how blasts, the ion beam, the dust fluid's pours and thrown rock feed it, its drawing, its cost, and the three new lever parts.
