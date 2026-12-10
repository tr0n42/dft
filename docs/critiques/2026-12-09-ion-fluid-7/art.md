## Art critic: the ion cannon's fluid plume, ejecta, lightning and beam light (a6899af)

**Verdict:** rework. The smoke's body now belongs to the game, but the beam's light in it is drawn as flat blue paint with a dark rim, and the plume's shading breaks into a banded gradient wherever the screen's top edge cuts it.

**Grade:** real physics, never built. Science leads on what is there (dust, molten ejecta, light scattered by smoke). I lead on how it is drawn: blocks, palettes, painters, light, motion.

What works: the unlit dust is at the ground's grain (1 px = 2 m), dithered, in quarter opacities, and torn at its edges. At w60 it forks into lobes (w60.png, 14-18 s).

### Findings
1. [blocking] **A banded gradient tied to the screen's edge.** At 20.5 s (r13-w6-end-frames/shot-020.50.png, x 600-690) the plume's top is a rectangle of flat horizontal bands. Mean brightness rises from 108 at y=120 to 175 at y=0, with only 5-8 colours per row (24 per row lower down, at y=300). The same thing shows at w20, 22 s, y 0-8. Cause: `dd` (plume.rs:852-855) reads knot density only inside `kd`, and `kd` is clipped to the view (plume.rs:619, 730). The "over" samples at 8-250 m (plume.rs:863) therefore find nothing above the screen and lighten in steps toward it. The 250 m reach matches the ~125 px band. The shading moves with the camera. Fix: compute `kd` over the plume's own extent (or at least 250 m past the view) for the shading.
2. [major] **The lit smoke is flat ION fill with a dark outline, not the smoke catching light.** plume.rs:892-898 replaces the block's colour outright with ION.0[5]/[3]/[2]/[1]. The comment's "its shade kept" (plume.rs:883-885) and the header's "keeping its own colours with a blue cast" (plume.rs:21) are not what the code does. In w6-frames/shot-014.00.png (crop 560-720 x 180-460) the lit area uses exactly 4 colours, against about 40 shades in the unlit dust. The most common is ION.0[5] (82,92,115), brightness 92, which is darker than the unlit smoke beside it (95-130). The first step of light therefore darkens the smoke and rings every lit patch. This goes against the 9 Dec rulings (density variation is what makes it read as volume; light is shown by the medium's own blocks changing). It also differs from how all other smoke catches light: look.rs:450-471 adds the light to the smoke's own colour. Fix: add stepped ION light onto the DUST shade so the texture and the volume shading survive. The lowest step must never be darker than the smoke it lights.
3. [major] **The bolt's glow reads as a fat second bolt.** The bolt core is ION.at(0.2) (ion.rs:798), the same (217,237,255) as the top lit-smoke step. Its glow is a 25-30 m pale zigzag around a 2-block bolt. The core is drawn for 0.15 s (ion.rs:784), but the glow holds for about 0.4 s (LIT_FADE_S, plume.rs:143), so the fat zigzag hangs with nothing inside it (r13-w6 11.4-11.7 s; end 20.5-21.2 s). This extends the 9 Dec "two different width" ruling from the beam to the bolt. Fix: keep the lit smoke at least a step below the bolt's core.
4. [major] **The beam is dimmer than its own glow.** At w6 the beam inside the plume is translucent over the cleared slit: (101,93,131) to (104,137,197). Next to it the lit smoke reaches (217,237,255) (shot-014.00, y=250 and y=400). The ordered beam reads as a dull lavender stripe through brighter blue, which inverts art-style.md §7 "One focus". The beam's core needs full opacity in the smoke and a step above the brightest lit smoke.
5. [major] **A second light engine.** The beam's light in the smoke is its own flood fill on the plume grid (plume.rs:624-709). The ground is lit separately by `fx::emit` spots every 6w (ion.rs:603-612). This breaks art-style.md §2 ("One lighting engine"). The two can disagree, and it won't carry over when the fluid smoke is retrofitted to other blasts.
6. [minor] **A soft round disc.** About 40 m across, translucent and grey, it washes over the blocks at 11.4-11.5 s (r13-w6, around x 667, y 346). There are 298 distinct colours in 750 px there, so it is a continuous blend and not quarter steps. I couldn't pin down what draws it.
7. [minor] **The beam is beaded, and its sheath is coarse.** At w60 the beam is stacked translucent puffs with a lighter rim on each, so it reads as a string of beads (w60 10 s, x 590-660). The sheath's blocks are 3-4 px (6-8 m) next to 1 px ground (`fm_sheath`, ion.rs:556).
8. [minor] **Diagonal hatching.** A regular diagonal grating shows in the dust (w20-frames/shot-022.00.png, x 530-580, y 25-75), probably from `fine` with phase `lump*9` (plume.rs:804-805). Rock dither has no such pattern.

### Challenge
Make the beam's light an `fx` emitter shaped as a line segment, and let the light pass treat smoke density as a partial occluder, the way it already treats rock as a full one. The plume then only reads the shared `LightField` through the existing SMOKE_CATCH path (plume.rs:900-911), which already keeps the smoke's own colour. Findings 2, 3 and 5 go away together: one engine, one way of catching light, and the ground and smoke always agree. Every retrofitted fluid smoke then gets the flashlight effect without extra work.

### What I'd need to see
- The 11.4 s w6 frame with the light pass, sparks and dust hidden (the `hidden()` keys), to find the disc (finding 6).
- A frame where the plume crosses the screen's left or right edge, to check that the clipping also bends the side shading.
- Frames at 30 fps around one bolt, to judge its strike and fade.

### Confidence
High on findings 1, 2 and 4, which rest on pixel counts and the cited lines. Medium on 3 and 5. Low on where the disc in finding 6 comes from.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ionfluid7\.
