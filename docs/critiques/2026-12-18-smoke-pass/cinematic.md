## Cinematic critic: smoke long-haul pass (holds, clock, warp, burning ground, speed)

**Verdict:** pass with changes. The walls and the box pass. The long haul still ends in a dead grey ceiling, and fire's smoke still looks like anyone's smoke.

**Grade:** "Effects in the world", so the air's physics leads at lever 0. I lead on how smoke and fire hold interest over time, using Benjamin's rulings on smoke's life. My spectacle proposals go on the lever, and art decides the drawing.

What works: the box changes nothing you can see. On the 1 kt bench, box off and box on differ by a mean of 0.0 to 0.1 grey levels at all four times (blast-1kt-base-nobox-box.png). The fresh column at 45 s is the house style at its best (soak5-t045.png, right cloud).

### Findings
1. [major] **Long haul: a dead ceiling, and the final build isn't shown past 158 s.**
   - **Coverage:** I counted the share of each sheet frame's upper three quarters covered by grey smoke. With the holds and the new clock (soak-holds-sheet), 213 to 262 s are at 56-66%. The old build (soak-before) was at 24-44% over the same span.
   - **Flatness:** soak3-t250.png has a sheet about 500 x 200 m (300-800, 150-350 px) with luminance p5/p95 of 61/74. That is one flat tone half-burying the Accumulator, the early game's centrepiece (17 Dec).
   - **Rulings:** 14 Dec ("smoke stays for a lot longer than it should") and art-style §7 ("the aftermath holds events, not only things fading out").
   - **Cause I can see:** the module has no wind of its own. docs/design/smoke-module.md:27 promises "wind: the body's wind, growing with height, always". game/src/smoke and smoke.wgsl have only blast-front winds. The lever's `SmokeStir` and `SmokeWind` (src/spectacle.rs:161-162) are referenced nowhere in game/src.
   - **Fix:** wire both. Shear that grows with height plus slow large eddies would draw old smoke into banners and tear holes in it, so it leaves as an event, not a uniform fade.
2. [major] **Fire doesn't show in the fluid.**
   - **What the flames change:** burn_f against burn_0 at 15 s (0.6 m a pixel) differ mainly in the cloud's height: its top is at y 92 against about 200, so about twice as tall.
   - **No flame:** I can't see gas drawn in the fire's colours above the painted tongues (crop of 370-720 x 200-400).
   - **The light's reach:** red minus blue is ≥10 only within 20-30 px (12-18 m) of the ground. It is neutral by 50 px in all four columns I sampled. The stated reach is ≥30 m (50 px).
   - **The smoke's colour:** the cloud is neutral grey at 60-85 against a sky of about 15-25. A forest fire at night reads as daylit cotton, the same stuff as blast dust.
   - **Identity:** the director's rules 14, 15 and 25 and the "forest front at night" call for a dark soot wall, warm underneath, 5-20 times the flame's height.
3. [major] **The warp reads as a layer over the fluid** (10 Dec ruling).
   - **Default 1:** thin coarse smoke is scratched into 1-2 px dark slivers (soak5-t145.png, 420-640 x 280-420).
   - **3:** edges shatter into islands and slivers (ws3-t100, 700-1000 x 50-280), against smooth cotton edges at 0.
   - **Interiors:** the warp doesn't touch them. Coarse interiors stay flat (finding 1), while fine grids show swirls (soak5-t045). Inside clouds, Benjamin's "different resolutions at the same zoom" is still there.
4. [minor] **The fire's glow is a smooth orange haze** at the smoke's foot (burn_f-t015 crop) [defers to art].
5. [minor] **The furnace flame doesn't light its own smoke.** Smoke 25-55 px from the flame is neutral (red minus blue ≤5, soak3-t189 at x 800-830). The new light colours are fed only by burning ground. Lava does warm the smoke a little (red minus blue 13-22 within 45 px, soak5-t045).

### Lever
- **Wire `smoke_wind` / `smoke_stir` into the module.** At 1: smoke older than about 30 s is pulled into banners and torn open within a minute.
- **New `fire_glow`:** fire's light in its own smoke. At 1 it reaches half the column's height and swells and ebbs at the fire's puffing rate, 1.5/√D Hz, so about 0.5 Hz over an 8 m patch (smooth, per the 9 Dec "blending").
- **New `fire_soot`:** at 1, burning ground's smoke is a near-black wall.
- **New `fire_flare`:** at 1, a gust now and then throws one tongue 3-5 times the others' height, and its tip breaks off as a flamelet.
- **Light sources:** the furnace and lava feed the same smoke-light list.

### Challenge
Use one view grid: a fine grid locked to the camera at about block size, seeded from the coarse grids under it and feeding back into them. Off screen, smoke runs coarse and cheap. In view, all detail comes from a real fluid at one resolution. That ends the resolution complaint at its root, inside clouds too, with no noise layer. It follows the 13 Dec cheat rule (only what you see is detailed) and the 15 Dec "resume in progress" ruling. It can be seen through on a fast pan, where seeding would show as a softening, so tape a 3 km pan.

### What I'd need to see
- A tape of the final build's soak from 150 to 400 s, to see whether the ceiling still forms and whether it dies all at once (12 Dec: "sudden disappearing").
- A pan of 3 km away and back, beyond the 0.5-view hold.
- A tape of warp 1 drifting, to see whether the slivers crawl as the grain phases swap.
- The burning-ground smoke at 2 and 8 m a pixel.

### Confidence
Medium. It rests on stills and crops I measured. The soak runs differ from run to run, so the coverage comparison is indicative. The missing module wind rests on a grep (high confidence).

### Questions for the director
1. What value should smoke have against a night sky? Grey at three or four times the sky's value reads as daylit. Should it be dark, lit only by fire and blasts?
2. How should old smoke leave the screen: banners, holes opening, or settling into a low haze band?
