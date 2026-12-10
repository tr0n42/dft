Subject: a conventional charge's rising smoke cloud drawn as a fluid (build; a trial, behind a switch)

How real it is: "Real: It exists, and its effects are measured (tests, footage, craters on record). Science, at spectacle 0. Spectacle goes only on the lever, above 0" (docs/destructive-toybox.md, "How real each kind is"; conventional is in the Real row).

What it is meant to do (quoted, not summarised):
> "That fluid smoke system is fantastic. Can we retrofit it into other explosions? If so, should we do it now or later?" (Benjamin, 9 Dec 2026)
> "I like B for its subtle changes in density making it appear way more volume metric and alive than the A-frames. Treating smoke like a fluid with real gasses seems to be a great system if we can make it perform well. It looks so good that I would like to continue with this and retrofit it onto other explosion models." (Benjamin, 9 Dec 2026)
> "I do agree that we should finalize the fluid systems first before putting them back into other systems." (Benjamin, 9 Dec 2026)
The fluid system he chose is the ion cannon's plume (game/src/plume.rs); this is its first use on another kind of blast. Order agreed: conventional first, then buried, kinetic, fissure, nuclear's mushroom last.

Code: commit 233b009, game/src/cine.rs (the `Mushroom` beat: the block under `fluid_smoke`), game/src/plume.rs (`Style`, `Hill`, `style`, `carry`, `hill`, `fade`, `space`, `Source::tint`, `feed`, `draw`, `KNOT_FULL`), game/src/fluid.rs (the shared fluid core), game/src/look.rs (`SOOT`, `DUST`, `put_runs_cached`), src/spectacle.rs (`SmokeLean`). The switch: `fluid_smoke` in data/tune.toml (0 off, as shipped; 1 on). These films set it with the launch variable `DFT_TUNE=fluid_smoke=1` (game/src/tune.rs `forced`), which overrides data/tune.toml for the screen's numbers. Other settings read by it: `fluid_project` 0, `fluid_knot_area` 0. test-fluid-smoke.bat opens the game's blast panel with the switch on.

Evidence (time zero: the charge goes off. Body dev-planet-earth-g (Earth's pull, 600 m of drawn air) launched with --radius-km 30; spectacle lever 0.35 unless stated. The view is a cross-section of the ground; sky at top. The panel at the bottom left and the box at the top right are the game's interface (the "Sapper yield" box belongs to another tool and is not this charge's yield). Each sheet's frames are shrunk to 640 wide, so a sheet is at twice the view's metres a pixel; full-size frames (1280 wide) in <sheet>-frames/.)
- 1 kt conventional charge on the surface, fluid, its whole life: out/retro/r7-1kt.png at -0.5 (before), 2, 4, 8, 14, 22, 30, 38, 45, 52, 60 s; view 2.6 m a pixel (5.2 on the sheet).
- 100 t (0.1 kt), fluid: out/retro/r7-100t.png at 1, 2, 4, 8, 14, 22, 30, 38, 45 s; view 1.4 m a pixel.
- 10 kt, fluid: out/retro/r7-10kt.png at 4, 8, 14, 22, 32, 45, 55, 65 s; view 5 m a pixel.
- The same 1 kt shot with the spectacle lever at 0: out/retro/r7-1kt-lever0.png, and at 1: out/retro/r7-1kt-lever1.png (both at 4, 14, 22, 30, 38, 45 s; `DFT_TUNE=fluid_smoke=1,spectacle=0` and `=1`, which set the lever for the screen's parts, the cloud's among them).
- Motion, 1 kt fluid: out/retro/r7-1kt.gif, 0.5 to 60 s at 4 frames a second, shrunk to 480 wide (6.9 m a pixel), frames in r7-1kt-frames/; out/retro/r7-1kt-30fps.gif, 18 to 21 s at 30 frames a second, cropped to x 380-1020, y 40-600 of the 1280 frame and shrunk to 480 wide (3.5 m a pixel), frames in r7-1kt-30fps-frames/.
- Painted (switch off), for comparison: out/retro/conv1kt-a.png (1 kt; 1, 2, 4, 8, 14, 22, 32, 45 s; view 2.0 m a pixel); out/retro/conv100t-a.png (100 t; 0.5, 1, 2, 4, 8, 14, 22, 32 s; view 0.8 m a pixel); out/retro/final-painted.gif (1 kt, 1 to 50 s, 3 frames a second, crop x 280-1000, y 0-620, 420 wide; view 2.6 m a pixel).
- The pale box over the crater in the first seconds is drawn by another beat (the crater's dust), the same with the switch off.
- Cost (tools/perf/fluid_bench.py, perf/fluid.csv; 1280x720, real time, 10 kt surface at 2 m a pixel, first 20 s; measured on commit c66276a, before the last two commits): game work per frame 24.5 ms fluid against 10.9 ms painted; lowest second 25.0 fps fluid, 59.8 painted.

Scope: the rising cloud only (from about the end of the fireball on): its shape, motion, colour and texture, its stem and dust, how it fades; drawn as a fluid against today's painted cloud.
