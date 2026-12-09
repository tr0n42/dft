Subject: the ion cannon's light through its own smoke (build)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do (quoted, not summarised):
> "For the ion Canon, I think we should apply a bright blue light that emits through the heavy smoke after it makes impact. Kind of like shining a flashlight through smoke." (Benjamin, 9 Dec 2026)
> "I'm not sure about the art style of the shining through the smoke. It makes it look like the beam is two different width. Find a way to illuminate the smoke without it looking like a fatter version of the beam itself and scale it with the actual beam with. Try it on several different settings for being with to see if the art critic approves of the way it looks." (Benjamin, 9 Dec 2026, about an earlier version that drew a second, wider ION-palette column where the beam crossed smoke)

Code (working tree, uncommitted): game/src/look.rs (`Shaft`, the `lit` field of `Cloud`, and the block in `cloud` under "Lit by a beam through it"), game/src/ion.rs (`shafts` and the thermals' `lit`; the beam's core and sheath drawn after the thermals).

Evidence (time zero: the test blast is called; the beam reaches the ground at 1 s; it switches off at 21 s). Beam straight down, 20,000 GW, 20 s on target, pulses every 0.8 s, on half of each; lever 0.35; body dev-planet-earth-g launched with --radius-km 30; view 2.0 m a pixel. The view is a cross-section of the ground; sky at top.
- out/ionlit/w3.png, w6.png, w20.png, w60.png: beam widths 3, 6, 20 and 60 m. Frames at 10 and 18 s. Each sheet shrinks its frames to 640 wide (4.0 m a pixel); full-size frames at 2.0 m a pixel in out/ionlit/w<width>-frames/shot-010.00.png and shot-018.00.png.
- The green line and the dark speck at its far end are a separate unit (a spotter drone and its laser), not under review. The panel at the bottom left and the text boxes are the game's interface.

Scope: how the smoke is lit by the beam, at each width.
