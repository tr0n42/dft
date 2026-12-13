Subject: the smoke module's drawing, inside the cloud and frame to frame; lightning and light in the smoke (build)

How real it is: the smoke of real blasts (conventional, nuclear): "**Real** | It exists, and its effects are measured (tests, footage, craters on record) | **Science**, at spectacle 0." The ion cannon: "**Real physics, never built** | ... **Spectacle** where physics leaves it open (the device itself, how it fails, what it looks like coming in)." (docs/destructive-toybox.md:42-43). How anything is drawn: the art style (docs/art-style.md).

What it is meant to do (Benjamin's words, 12 Dec 2026, in order, while watching the game):
> "let's make the smoke desaturated. the colors are too bold and it looks like candy. I like the variation in density and color, but it probably just needs to be grayscale with maybe the smallest hint of color."
> "okay now work on blending the layers. the striation within the cloud look very artificial."
> "im seeing pulses where the smoke changes texture. work on blending and preventing pop in, pulsating textures, and patchiness. run through multiple types of explosions and observe the frame to frame. ... the physics are pretty good but we need to get it looking better inside."
> "also, re-implement lightning where applicable and it's associated lighting"
Earlier the same day: "I see that the smoke can be mottled particulate. we need to blend it better because it looks like static"; "what's this speckling at ground level?".

Code: git diff 7789547..d6c682b -- game/src/shaders/smoke_draw.wgsl game/src/shaders/smoke.wgsl game/src/smoke/ game/src/ion.rs; files: game/src/shaders/smoke_draw.wgsl (the drawing), game/src/shaders/smoke.wgsl (`light`, `coarse_map`), game/src/smoke/mod.rs (`light`, `LIGHTS`, `MAPS`, SLOT_FINE), game/src/smoke/gpu.rs (the read-back), game/src/smoke/pour.rs (`thick_at`), game/src/ion.rs (beam shaft and bolt lights). Tunes in data/tune.toml: smoke_colour 0.12, smoke_light_every 1, smoke_thick_m 200, smoke_light_glow 1.

Evidence (all on body dev-planet-earth-g made 30 km in radius, Earth's pull, spectacle lever 0.35, filmed at the game's real pace; frames 1280 x 720, 30 a second; the view is a cross-section: a slice through the planet, the rock under the surface line drawn; sky at the top; time zero is when the blast goes off):
- out/seq/s-nuke/: 60 frames, 25.0-27.0 s, 1 kt nuclear on the ground, 3 m a pixel. Sheet out/seq/s-nuke-sheet.png (every 10th frame, halved: 6 m a pixel).
- out/seq/s-nuke-early/: 60 frames, 3.0-5.0 s, the same blast, 2 m a pixel (the fireball drawn as it hands over to the smoke). Sheet s-nuke-early-sheet.png.
- out/seq/s-conv/: 60 frames, 20-22 s, 1 kt conventional on the ground, 2.6 m a pixel.
- out/seq/s-buried/: 60 frames, 8-10 s, 10 kt conventional buried 25 m, 4 m a pixel.
- out/seq/s-3mt/: 60 frames, 60-62 s, 3 Mt nuclear on the ground, 20 m a pixel.
- out/seq/s-ion/: 60 frames, 14-16 s, ion cannon (20 GW, 20 m wide, 20 s, from 90 degrees), 2 m a pixel; out/seq/ion2/ 120 frames 12-16 s of the same, in which frames 76-80 hold a lightning bolt (out/seq/ion-bolts2.png: four of them, cropped).
- out/seq/s-two/: 60 frames, 20-22 s, two 1 kt nuclear blasts set off 5 s apart at the same place (the second's front through the first's cloud), 3 m a pixel.
- Each folder's pop-map.png: where, over the 60 frames, a pixel's brightness jumped (second difference over 12 of 255) — brighter, more often. Measured (mean over moving pixels): s-nuke change 0.23 a frame, jumps 0.30% of pixels; s-nuke-early 0.99 / 5.06%; s-conv 0.23 / 0.59%; s-buried 0.65 / 2.87%; s-3mt 0.44 / 0.43%; s-ion 1.59 / 4.21% (15.7% on a bolt's frame); s-two 0.30 / 0.46%. Before this work (out/seq/nuke1kt/, the same 1 kt at 30-32 s): change 0.33, jumps 0.51%, the change alternating 0.2 and 0.5 frame by frame.
- Stills before and after: out/quiet/grey-compare.png (left of each pair before desaturating), out/quiet/blend.png (left before blending), out/quiet/static-zoom.png, out/quiet/ground4-crop.png.
- Cost, 3 Mt at 40 s: the card's smoke step 0.36 ms a frame (sky light 0.05 of it), the processor 0.14 ms (worst 0.32); the 2D transparent pass with the ion cannon 0.074-0.091 ms.

Scope: what is drawn inside a cloud (shade, opacity steps, texture, colour), how it changes from frame to frame (texture phases, light, edges), smoke meeting the ground, and the light of lightning and the ion beam in the smoke. The smoke's physics (how it moves) is not under review.
