Subject: the ion cannon's plume, its mouth's ejecta, and its light through its own smoke (build)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do (quoted, not summarised):
> "For the ion Canon, I think we should apply a bright blue light that emits through the heavy smoke after it makes impact. Kind of like shining a flashlight through smoke." (Benjamin, 9 Dec 2026)
> "I'm not sure about the art style of the shining through the smoke. It makes it look like the beam is two different width. Find a way to illuminate the smoke without it looking like a fatter version of the beam itself and scale it with the actual beam with. Try it on several different settings for being with to see if the art critic approves of the way it looks." (Benjamin, 9 Dec 2026)
> "the smoke plume looks like a a weather balloon, and definitely is not cinematic enough. I believe the smoke should be bifurcated or at least have more outward ejection on the sides as well as lots of material blasting out from the area itself that is being affected. What doesn't get blasted out, gets melted and turned to glass. I'm imagining the ion Canon as an alternate digging mechanism in the long run so we want to give it more of a cinematic quality because we'll be seeing it a lot" (Benjamin, 9 Dec 2026)

Code (working tree, uncommitted; the work before it is in commit 5450c19): game/src/look.rs (`cloud`: the block under "Lit by the one light pass", `SMOKE_CATCH`), game/src/fx.rs (`LightField`, the light pass), game/src/ion.rs (thermals: `Thermal`, `plume_grain`, their spawning each pulse and after the beam ends (`STEM_S`), their drawing; `Blob`, the molten blobs; the lights placed where the beam passes through smoke), src/units/ion.rs (the mouth's funnel: `MOUTH_DEEP_W`, `E_BREAK_J_KG`, `flare`; the crown: `CROWN_SHARE`), src/spectacle.rs, docs/spectacle-lever.md.

Evidence (time zero: the test blast is called; the beam reaches the ground at 1 s; it switches off at 21 s). Beam straight down, 20,000 GW, 20 s on target, pulses every 0.8 s, on half of each; lever 0.35; body dev-planet-earth-g launched with --radius-km 30; view 2.0 m a pixel. The view is a cross-section of the ground; sky at top.
- out/ionlit/w3.png, w6.png, w20.png, w60.png: beam widths 3, 6, 20 and 60 m. Frames at 4, 10, 18 and 30 s. Each sheet shrinks its frames to 640 wide (4.0 m a pixel); full-size frames at 2.0 m a pixel in out/ionlit/w<width>-frames/shot-004.00.png, shot-010.00.png, shot-018.00.png, shot-030.00.png.
- Measured in the simulation (tests/ion.rs, 6 m beam, 6 s): straight down the shaft is 386 m along its way with 529 glass cells; at 40°, 416 m, open along all of it, 423 glass cells; the mass books balance to 3e-5 kg of 1.1e13 kg.
- The green line and the dark speck at its far end are a separate unit (a spotter drone and its laser), not under review. The panel at the bottom left and the text boxes are the game's interface.

Scope: the plume's shape and motion, what is thrown out of the mouth, the mouth itself, and how the smoke is lit by the beam at each width.
