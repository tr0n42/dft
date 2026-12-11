Subject: the smoke module (design proposal)

How real it is: smoke and dust of every kind of blast in the game. The blasts' grades are in docs/destructive-toybox.md, "How real each kind is": nuclear, conventional, buried and kinetic charges are real kinds; the ion cannon and the fissure charge are the game's fiction. The smoke is drawn by the game's art rules (docs/art-style.md) and moved along the spectacle lever (docs/spectacle-lever.md: 0 a real blast, 1 a movie's, 0.35 today's look).

What it is meant to do (quoted, not summarised):
> "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up. I think your fluid sim isn't running at the same speeds at all times. Also, smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected. I think you need to do a full pass again on fluid smoke to work on it's look, scale, and interaction with both itself and other plumes and blasts and shock fronts. I think that even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it. If you design it from the ground up to work like that, then things we implemnt will simply just work with it. Maybe it should be a dedicated code module."
(Benjamin, 11 Dec 2026)

Proposal: docs/critiques/2026-12-11-smoke-module-design/proposal.md

Code: none yet. The present fluids it would replace: game/src/plume.rs, game/src/flow.rs, game/src/dustplume.rs, game/src/fluid.rs, game/src/fluidpic.rs (drawing), game/src/shaders/fluidpic.wgsl; callers in game/src/cine.rs, ion.rs, drones.rs, fissure.rs, fx.rs, air.rs. Commit bb11ccf.

Evidence:
- out/perf/iseq1.png and out/perf/iseq1-frames/: the ion beam's plume as drawn now, frames 1/60 game s apart from 12 s after the beam starts; the view at 2 m a pixel (full-size frames 1280 wide), the sheet at 6 m a pixel (shrunk to 320 wide); body dev-planet-earth-g (Earth's pull for flying rock), radius 30 km; spectacle lever 0.35; settings: ion beam, 20 s on, 20 m wide.
- out/perf/glow2.png and out/perf/glow2-frames/: a 10 Mt surface nuclear blast at 5, 10, 20, 30, 40 and 50 s after it goes off (0 s); view at 2 m a pixel, sheet at 4 m a pixel; body dev-planet, radius 20 km; lever 0.35; fluid smoke on.
- out/perf/mt1.png and out/perf/mt1-frames/: a 1 Mt surface nuclear blast at 3, 10 and 25 s after it goes off; view at 20 m a pixel, sheet at 40 m a pixel; body dev-planet-earth-g, radius 30 km; lever 0.35; fluid smoke on.
- out/perf/lever-1.png: the same 1 Mt blast at 3, 8 and 16 s with the lever at 1.
- out/perf/clock.txt: one line a frame for each fluid on screen over 25 s of a 10 kt surface conventional blast ("FLUIDCLOCK <fluid> now <game time shown> pic <game time of the smoke's picture>").
- perf/stress2.csv: the stress bench's rows; tags `gpu` and `cpu` compare today's drawing on the card with the processor's; tag `list` is the latest full run (plume_lag and dust_lag: how far behind the game each fluid got, s).
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.)

Scope: the whole proposal: one smoke module on the graphics card at a fixed step, its three-scale grid, its step, the five ways anything acts on it (source, pulse, mover, heat, wind), its scale (no set churn), its drawing, its cost budget and the order of work.
