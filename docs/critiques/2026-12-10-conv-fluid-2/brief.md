Subject: a conventional charge's rising smoke cloud drawn as a fluid (build; a trial, behind a switch)

How real it is: "Real: It exists, and its effects are measured (tests, footage, craters on record). Science, at spectacle 0. Spectacle goes only on the lever, above 0" (docs/destructive-toybox.md, "How real each kind is"; conventional is in the Real row).

What it is meant to do (quoted, not summarised):
> "That fluid smoke system is fantastic. Can we retrofit it into other explosions? If so, should we do it now or later?" (Benjamin, 9 Dec 2026)
> "I like B for its subtle changes in density making it appear way more volume metric and alive than the A-frames. Treating smoke like a fluid with real gasses seems to be a great system if we can make it perform well. It looks so good that I would like to continue with this and retrofit it onto other explosion models." (Benjamin, 9 Dec 2026)
> "I do agree that we should finalize the fluid systems first before putting them back into other systems." (Benjamin, 9 Dec 2026)
The fluid system he chose is the ion cannon's plume (game/src/plume.rs); this is its first use on another kind of blast. Order agreed: conventional first, then buried, kinetic, fissure, nuclear's mushroom last.

Code: commit a24e254, game/src/cine.rs (the `Mushroom` beat: the block under `fluid_smoke`), game/src/plume.rs (`Style`, `style`, `carry`, `fade`, `feed`, `draw`), game/src/fluid.rs (the shared fluid core), game/src/look.rs (`SOOT`). The switch: `fluid_smoke` in data/tune.toml (0 off, as shipped; 1 on).

Evidence (time zero: the charge goes off. Body dev-planet-earth-g (Earth's pull) launched with --radius-km 30; spectacle lever 0.35. The view is a cross-section of the ground; sky at top. The panel at the bottom left and the box at the top right are the game's interface (the "Sapper yield" box belongs to another tool and is not this charge's yield). Each sheet's frames are shrunk to 640 wide; full-size frames in <sheet>-frames/.)
- 1 kt conventional charge on the surface, fluid: out/retro/conv1kt-l.png at 1, 2, 4, 8, 14, 22, 32, 45 s, 2.0 m a pixel (4.0 on the sheet). Today's painted cloud for comparison: out/retro/conv1kt-a.png (1, 2, 4, 8, 14, 22, 32, 45 s, same view).
- Motion, fluid: out/retro/conv1kt-fluid2.gif, 0.5 to 60 s at 4 frames a second, 2.0 m a pixel, shrunk to 480 wide (5.3 m a pixel), frames in conv1kt-fluid2-frames/; and out/retro/conv1kt-fluid2-30fps.gif, 20 to 23 s at 30 frames a second, cropped to x 400-1000, y 40-460 of the 1280x720 frame and shrunk to 480 wide (2.5 m a pixel), frames in conv1kt-fluid2-30fps-frames/. Painted for comparison: out/retro/conv1kt-painted.gif (0.5 to 40 s at 4 frames a second).
- 100 t (0.1 kt), fluid: out/retro/conv100t-i.png at 0.5, 1, 2, 4, 8, 14, 22, 32 s, 1.0 m a pixel (2.0 on the sheet); painted: out/retro/conv100t-a.png (same times, 0.8 m a pixel).
- The white ring at 0.5 s is the condensation shell, the same in both and not under review.

Scope: the rising cloud only (from about the end of the fireball on): its shape, motion, colour and texture, the dust over the crater, how it fades; drawn as a fluid against today's painted cloud.
