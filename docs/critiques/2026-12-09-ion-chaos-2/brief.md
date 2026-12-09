Subject: the ion cannon's smoke, ejecta and the beam's light in its smoke (build)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do (quoted, not summarised):
> "For the ion Canon, I think we should apply a bright blue light that emits through the heavy smoke after it makes impact. Kind of like shining a flashlight through smoke." (Benjamin, 9 Dec 2026)
> "Find a way to illuminate the smoke without it looking like a fatter version of the beam itself and scale it with the actual beam with." (Benjamin, 9 Dec 2026)
> "the smoke plume looks like a a weather balloon, and definitely is not cinematic enough. I believe the smoke should be bifurcated or at least have more outward ejection on the sides as well as lots of material blasting out from the area itself that is being affected. What doesn't get blasted out, gets melted and turned to glass. I'm imagining the ion Canon as an alternate digging mechanism in the long run so we want to give it more of a cinematic quality because we'll be seeing it a lot" (Benjamin, 9 Dec 2026)
> "Make the smoke from the ion beam far more chaotic. My thought is that a lot of material would be caught up in the smoke, disrupting it, and making it go in all kinds of directions. It would contrast nicely against a very ordered beam of energy to help demonstrate the chaos that It can unleash." (Benjamin, 9 Dec 2026)

Code (commit 55291c6): game/src/ion.rs (`plume_field`, `Puff`, `Field`, `Bolt` and the lightning drawing, `pulse_out`, `Thermal`, `Blob`, the thermals' drawing and the lights at their middles, the end: exhale, `STEM_S`, `AFTERGLOW_S`), game/src/look.rs (`cloud`: the block under "Lit by the one light pass", `SMOKE_CATCH`, `SMOKE_CAP`), game/src/fx.rs (`LightField`), src/units/ion.rs (mouth funnel, crown).

Evidence (time zero: the test blast is called; the beam reaches the ground at 1 s; it switches off at 21 s). Beam straight down, 20,000 GW, 20 s on target, pulses every 0.8 s, on half of each; lever 0.35; body dev-planet-earth-g launched with --radius-km 30; view 2.0 m a pixel. The view is a cross-section of the ground; sky at top.
- out/ionchaos/w6.png, w20.png, w60.png: beam widths 6, 20 and 60 m. Frames at 4, 10, 18, 22 and 30 s. Each sheet shrinks its frames to 640 wide (4.0 m a pixel); full-size frames at 2.0 m a pixel in out/ionchaos/w<width>-frames/shot-<time>.png.
- out/gif/ion-w6-field.gif (frames in out/gif/ion-w6-field-frames/, every 0.1 s from 8 to 14 s, full-size 1280x720 at 2.0 m a pixel; the GIF is cropped to x 380-980, y 40-520 and shrunk to 480 wide) and out/gif/ion-w6-end.gif (frames in out/gif/ion-w6-end-frames/, every 0.1 s from 19.5 to 25 s): the 6 m beam, for motion.
- out/smokecheck/before.png (commit 5450c19) and now.png (commit 05744af): a 10 kt surface blast on the same body, frames at 1, 5, 20 and 40 s, 4.0 m a pixel in the full-size frames, to compare other kinds' smoke before and after the shared painter's change.
- The green line and the dark speck at its far end are a separate unit (a spotter drone and its laser), not under review. The panel at the bottom left and the text boxes are the game's interface.

Scope: the smoke (now painted as one field: its shape and motion), the lightning in it, the material thrown out, the light in the smoke at each width, the switch-off (22 s frame and the end GIF), and the shared cloud painter's effect on the 10 kt blast.
