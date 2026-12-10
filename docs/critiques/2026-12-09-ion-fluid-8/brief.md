Subject: the ion cannon's smoke, ejecta and the beam's light in its smoke (build)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do (quoted, not summarised):
> "For the ion Canon, I think we should apply a bright blue light that emits through the heavy smoke after it makes impact. Kind of like shining a flashlight through smoke." (Benjamin, 9 Dec 2026)
> "Find a way to illuminate the smoke without it looking like a fatter version of the beam itself and scale it with the actual beam with." (Benjamin, 9 Dec 2026)
> "the smoke plume looks like a a weather balloon, and definitely is not cinematic enough. I believe the smoke should be bifurcated or at least have more outward ejection on the sides as well as lots of material blasting out from the area itself that is being affected. What doesn't get blasted out, gets melted and turned to glass. I'm imagining the ion Canon as an alternate digging mechanism in the long run so we want to give it more of a cinematic quality because we'll be seeing it a lot" (Benjamin, 9 Dec 2026)
> "Make the smoke from the ion beam far more chaotic. My thought is that a lot of material would be caught up in the smoke, disrupting it, and making it go in all kinds of directions. It would contrast nicely against a very ordered beam of energy to help demonstrate the chaos that It can unleash." (Benjamin, 9 Dec 2026)
> "Last thing I'd suggest is that the beam itself be contiguous. Thicker beams look like blobs" (Benjamin, 9 Dec 2026)

Code (commit fed1bdb): game/src/plume.rs (the plume: a grid fluid with `Knot`s carried by it; `draw`: the beam's light as a field on the plume's grid, the knots rasterised, the gas shown as gas), game/src/ion.rs (`paint_beam`: the beam as one continuous column, `pulse_out`, `Thermal` as what each pulse pours in, `Blob` (hero, slab, droplet), `Bolt`, the end, feeding the plume), game/src/look.rs (`Shaft`; `cloud`'s light catch), src/units/ion.rs (mouth funnel, crown).

Evidence (time zero: the test blast is called; the beam reaches the ground at 1 s; it switches off at 21 s). Beam straight down, 20,000 GW, 20 s on target, pulses every 0.8 s, on half of each; lever 0.35; body dev-planet-earth-g launched with --radius-km 30; view 2.0 m a pixel. The view is a cross-section of the ground; sky at top.
- out/ionchaos/w6.png, w20.png, w60.png: beam widths 6, 20 and 60 m. Frames at 4, 10, 14, 18 and 22 s. Each sheet shrinks its frames to 640 wide (4.0 m a pixel); full-size frames at 2.0 m a pixel in out/ionchaos/w<width>-frames/shot-<time>.png.
- out/gif/r14-w6.gif and r14-w60.gif (frames in out/gif/r14-w6-frames/ and r14-w60-frames/, every 0.1 s from 9 to 15 s: the default 6 m beam and the 60 m beam firing) and out/gif/r14-w20-end.gif (frames in out/gif/r14-w20-end-frames/, every 0.1 s from 19 to 27 s, the 20 m beam switching off): for motion. Full-size frames 1280x720 at 2.0 m a pixel; the GIFs are cropped to x 330-1030, y 0-560 and shrunk to 480 wide (and cut to 255 colours).
- The green line and the dark speck at its far end are a separate unit (a spotter drone and its laser), not under review. The panel at the bottom left and the text boxes are the game's interface.

Scope: the plume (now a fluid: its shape, motion and colour), the lightning, the material thrown out, the light in the smoke at each width, and the switch-off.
