Subject: a conventional charge's rising smoke cloud drawn as a fluid (build; a trial, behind a switch)

How real it is: "Real: It exists, and its effects are measured (tests, footage, craters on record). Science, at spectacle 0. Spectacle goes only on the lever, above 0" (docs/destructive-toybox.md, "How real each kind is"; conventional is in the Real row).

What it is meant to do (quoted, not summarised):
> "That fluid smoke system is fantastic. Can we retrofit it into other explosions? If so, should we do it now or later?" (Benjamin, 9 Dec 2026)
> "I like B for its subtle changes in density making it appear way more volume metric and alive than the A-frames. Treating smoke like a fluid with real gasses seems to be a great system if we can make it perform well. It looks so good that I would like to continue with this and retrofit it onto other explosion models." (Benjamin, 9 Dec 2026)
> "I do agree that we should finalize the fluid systems first before putting them back into other systems." (Benjamin, 9 Dec 2026)
The fluid system he chose is the ion cannon's plume (game/src/plume.rs); this is its first use on another kind of blast. Order agreed: conventional first, then buried, kinetic, fissure, nuclear's mushroom last.

Code: commit 7bb8b7a, game/src/cine.rs (the `Mushroom` beat: the block under `fluid_smoke`), game/src/plume.rs (`style`: a plume's palette, drag, knot stretch, knot growth, knot life and thinning; `feed`, `draw`), game/src/fluid.rs (the shared fluid core), game/src/look.rs (`SOOT`). The switch: `fluid_smoke` in data/tune.toml (0 off, as shipped; 1 on).

Evidence (time zero: the charge goes off. Body dev-planet-earth-g (Earth's pull) launched with --radius-km 30; spectacle lever 0.35. The view is a cross-section of the ground; sky at top. The panel at the bottom left and the box at the top right are the game's interface. Each sheet is 8 frames, each shrunk to 640 wide; full-size frames in <sheet>-frames/.)
- 100 t (0.1 kt) conventional charge on the surface: out/retro/conv100t-a.png (today's painted cloud, switch off) and out/retro/conv100t-h.png (the fluid, switch on), at 0.5, 1, 2, 4, 8, 14, 22, 32 s. View 0.8 m a pixel for -a (1.6 on the sheet) and 1.0 m a pixel for -h (2.0 on the sheet).
- 1 kt conventional charge on the surface: out/retro/conv1kt-a.png (painted) and out/retro/conv1kt-d.png (fluid), at 1, 2, 4, 8, 14, 22, 32, 45 s; 2.0 m a pixel (4.0 on the sheet).
- Motion: out/retro/conv1kt-painted.gif and out/retro/conv1kt-fluid.gif, the 1 kt charge from 0.5 to 40 s at 4 frames a second, 2.0 m a pixel, shrunk to 480 wide (5.3 m a pixel); frames in <gif>-frames/.
- The white ring at 0.5 s is the condensation shell, the same in both and not under review.

Scope: the rising cloud only (from about the end of the fireball on): its shape, motion, colour and texture, its stem, how it fades; drawn as a fluid against today's painted cloud.
