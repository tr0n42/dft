## Art critic: the smoke module's long-haul pass

**Verdict:** pass with changes. The walls count is down to zero, and the box looks no different from no box (rows 2 and 3 of blast-1kt-base-nobox-box.png match pixel for pixel at the sheet's scale). But the warp, the fire's light and the held smoke each add a look the rules forbid.

**Grade:** an "Effect in the world" (visual only). Science says what is in the air. At every grade, how it is drawn is mine: blocks, palettes, light, motion. There is no art direction for "smoke". For the flames I hold to docs/art-direction/2026-12-17-fluid-fire/direction.md, which Benjamin has not chosen yet (no choice.md).

### Findings
1. [major] **The warp folds the cloud over itself, and its strength changes with zoom.**
   - The noise has a period of 1.6 cells and pushes up to about 1.7 cells, so its slope often passes 1. Each fold copies the cloud's edge. In soak5-t095 at (1056-1062, 132-154) there is a 1-3 px sliver of full smoke (luminance 88) cut off from the cloud by 2-3 px of sky (luminance 15). There are slits at (588,210) and (534,239). At smoke_warp 3 (ws3-t100) the cloud becomes lichen, full of holes.
   - The coarse cloud now reads as torn paper with a flat inside. The fine cloud at the same zoom reads as billows (soak5-t045, 1000-1250 × 190-346). Two looks at one zoom remain, which was Benjamin's complaint.
   - The strength is `(cells/m − 1)/3` (smoke_draw.wgsl:222). m is `ceil(mpp)` (look.rs:143). On 4 m cells, zooming past 1.0 m a pixel drops the push from 6.4 m to 2.1 m in one frame, so the whole outline pops. That breaks "nothing pops" (4 Dec) and extends the 14 Dec ruling (zoom may change resolution only) to smoke.
   - Where the pushed read lands in rock, the weights are zero (:123, :237), so the smoke gets holes within a fold of the ground. On 8 m cells it can also read smoke from across a 13 m ridge. Not shown.
   - Fix: keep the slope under 1 (no folds), and set the push in metres for each grid, not by zoom.
2. [major] **Fire lights the smoke and nothing else.** The new light is the smoke's own (`light_col`), not `fx::emit` (art-style §2: one lighting engine).
   - In burn_f-t008 the ground at (560-572, 330-342) is pure 030304, right beside FIRE 3 at (584,330), under smoke lit warm.
   - Tongues are poured over every patch in the top 24 (mod.rs:940-952) with no check for open sky. FIRE 1-3 blocks float in black at (426-436, 295-304), 33-42 px (20-25 m) under the surface line at y=262. They are absent in burn_0. Fluid-fire choice 16: no flame shown under the surface. If these are open pockets, their walls are unlit, so the flames read as fire inside rock.
3. [major] **The light's shape and colour.**
   - In the warmth map of burn_f-t015 (R−B), each flame has a soft round halo 5-8 px across. That is a point light's disc, not the smoke's own form (9 Dec ruling; fluid-fire choice 15: "never a halo shape").
   - One colour per grid is averaged from its lights (mod.rs:1874). Fire (FIRE 3) with the ion's light (ION 1) gives beige, which is in no palette, over all the lit smoke in that grid.
   - The lights go on and off in one frame as patches cross rank 8 (:933), with no easing. Fluid-fire choice 17 asks for smoothing over at least 0.15 s.
   - The code uses `energy_art::FIRE`, a copy of `look::FIRE`.
4. [major] **The tongues are re-rolled 12 times a second** (mod.rs:926). They jump ±3 m across and 2-5 m up. That is habit 23 and fluid-fire choice 11, which asks for about 0.5 Hz on an 8 m patch. A tongue is drawn as a round blob: FIRE 3 in the middle, ringed by FIRE 3/4 and then 4/5 blends (burn_f-t008, 584-596 × 327-336). That is the bullseye of choice 4, not the tongue of choice 9. Motion not shown.
5. [major] **Held smoke becomes a flat grey ceiling.**
   - Sky covered by grey, measured on the sheets: from 213 to 274 s, a mean of 0.56 with the holds against 0.30 before; 0.66 at 250 s.
   - In soak3-t250, over a 700 × 300 px block, the middle half of luminance spans only 62-65. Compare 93-121 in a fresh cloud (soak5-t045). That breaks 12 Dec: a big cloud needs light and shade inside at every size, or it reads as a container being filled.
   - The final build is filmed only to 158 s.
6. [minor] **Thin old smoke draws as 1 px scratches** (soak5-t145, 480-600 × 310-400). It is the same with smoke_warp 0 (ws0-t100, 230-330 × 190-260), so it predates the warp. It is static-like (12 Dec). The warp reads the same stretched grain.

### Challenge
Draw smoke in view at the block's grain whatever grid it is on. Carry one detail field of density over the view's box only, moved by the coarse wind and seeded from the coarse density and the grain, as in wavelet turbulence (Kim, Thürey, James, Gross, "Wavelet Turbulence for Fluid Simulation", SIGGRAPH 2008). It adds no pressure solve, only one transport pass at the view's size. Then "the same zoom, the same resolution" holds by construction, and the warp, its folds and its zoom pop all go. The trick shows through on a fast pan into new smoke, where the first frames are coarse; seed from the warp there and test it.

### What I'd need to see
- A tape at 1 m a pixel of a 4-8 m cell cloud's edge and its ground contact, 30 frames at 1/30 s, at warp 1. Plus a zoom crossing 1.0 m a pixel.
- A tape of the burning slope, 1 s at 1/30 s.
- The final build soaked 300 s.
- burn_f with the ground lit, or a mask of open cells, to show whether the buried flames are in pockets.

### Confidence
Medium. The fold, the zoom pop, the colour average and the 12 Hz re-roll are read off the code and certain. The halos, the buried flames and the ceiling are measured on stills. Motion is not shown.

### Questions for the director
1. At 1 m blocks, what should a cloud on 4-8 m cells look like? The fine cloud's billows (s5-045-edge), a deliberate look of its own, or neither of ws0-t100 and ws3-t100?
2. A forest fire at night at 0.6 m a pixel (burn_f-t015): how far should its light reach on the ground and up the smoke's underside? Should the glow follow the burning gas in the fluid rather than a point at each patch?
3. Fires in buried pockets and tunnels: draw them with their walls lit, or hide them until the pocket opens to the surface?
4. When held smoke covers half the view (soak3-t250), what should it become: thinner, layered in bands like an inversion, or darker with a lit top?
