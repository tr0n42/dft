## Art critic: the Accumulator's entry (package, impact, waking, snake legs)

**Verdict:** rework. The machine and its legs stay in style, but the new delivery effects break the core rules at the headline moment. The glowing shield vanishes in one frame, the trail is drawn as hair-thin lines and a string of beads, light is painted on empty space, and the sheath shimmers like static.

**Grade:** invented device. Spectacle leads on the package and the waking, and science leads on the ground. Art decides how all of it is drawn, which is everything below.

**Style choices:** docs/art-direction/style-choices.md holds none yet. There is no direction for the entry itself. The 2026-12-17-accumulator-devices folder covers the devices and the legs, so I hold the legs to it, plus answers.md choice 54.

### Findings
1. [blocking] **The shield pops out.** At 13.983 s the shield is a 116 m glowing mass (shield_r 58). At 14.017 s it is gone, with no fireball and no mass of plates (out/critic-tmp/art-entry/hit3.png). What replaces it is 60 specks of 1-3 m that you can barely see at 0.9 m a pixel (plates.png, 14.3 s).
   - The specks have pops of their own. At 2.5 s they jump from FIRE 0.8 to Metal Dark in one frame (energy_art.rs:1766). At 8 s they all vanish in mid-air (1653).
   - Their paths ignore the ground, so they fall through rock.
   - This breaks "Nothing pops" (explosion-rules §2.11) and "One explosion, not parts" (§2.10).
   - **Instead:** the shield's own blocks are what bursts. Hand each shield block to the plates over 2-3 frames, so plates of 4-8 m peel off the real shape. Cool them down FIRE steps 3→5, then SOOT, eased. Let them land on the real surface and stay as scorched debris, not expire.
2. [major] **The streaks are thin lines, and they pop.** There are 18 lines, each 1 block wide and up to 300 m long, with their last 30% in FIRE 6 smoke-grey (1716-1727).
   - At pixel level (fall10_crop.png) they read as hairs or wires drawn over the hull.
   - Their length is re-rolled 8 times a second (`now * 8.0`, 1720). In streak_seq.png (1/30 s apart) they jump in length frame to frame.
   - This breaks "no thin vector lines" (art-style §1) and the 4 Dec "blinking" ruling.
   - **Instead:** a wake 3-6 blocks wide, peeling off the shield's shoulders and left behind in world space so it does not travel with the package, cooling FIRE 2→5 along its length.
3. [major] **The fire sheath reads as static.** It is a 1-block line of FIRE 0, pure white for every frame above heat 0.83, detached about 3 m under the shield (fall10_bottom.png).
   - Each column's height is re-rolled at 30 Hz, and the second shell blinks on and off at 20 Hz (1704-1708).
   - This breaks "pure white only for the hottest instant", the 12 Dec ruling ("looks like static"), and nothing blinks.
   - **Instead:** a crescent cap 3-6 blocks thick, hugging the shield's foot with no gap, FIRE 0-1 at the front stepping to 3 at the edge. Its edge churns slowly with value noise on game time, as `look::cloud` does.
4. [major] **Light is painted on empty space.** While it falls, a stepped disc about 126 m across (radius about 140 px) sits round the package in vacuum. Its rings reach an olive colour, (63,63,46), that belongs to no palette (pixel samples from t+10.450).
   - At the hit, the 500 m flash draws concentric bands across the sky (impact_sheet.png, 14.0-14.7 s).
   - I am extending answers.md choice 54 ("light lands on blocks, not on sky") from the heart to every light this unit sends through the light pass. If the pass does this for every unit, the fix belongs there.
5. [major] **The trail is smoke beads.** `due(..., 6.0)` in accumulator.rs pours a puff at most 6 times a second at each of two fixed points, while the package moves fast. The result is two parallel strings of round blobs about 50 m apart. They hang unshaded and still for more than 10 s (sheet-wake 15-18 s, plates.png).
   - This breaks the 9 Dec rulings ("never a string of round puffs", "weather balloon") and the 12 Dec flat-silhouette ruling.
   - **Instead:** pour a line source along the whole path covered since the last frame.
   - The trail is also gated on whether the body has air (`a.air_m`), not on the package's height. It smokes from 4 km, although the air ends at 600 m. [defers to science]
6. [major, shared code, outside this diff] **The crater appears whole in one frame and reads as a lit window into rock.**
   - It is fully cut at 14.017 s, with no growth across frames (§4, "ground moves smoothly").
   - Its back wall is lit while the rock round it is black. The rim is a soft, anti-aliased pale outline, off the grid (rim_px.png).
   - The Accumulator, standing in front of the wall, reads as embedded in solid rock (legs-sheet 16-22 s).
7. [minor] **Two hard-coded light tints.** [255,180,110] and [255,225,180] (energy_art.rs:1737, 1744) should come from FIRE steps.
8. [minor, conflict to settle] **How wide the legs are.**
   - The legs taper from 9 m at the hip to 2 m (`thigh_w 9`, `waist_w 2`). At 0.9 m a pixel they are 2-3 px hoses on a machine about 250 m tall (sheet-walk).
   - Director choice 40r asks for 11/7.5/13 m. Benjamin's later snake and harvestman rulings (17 Dec) ask for "long thin legs".
   - These conflict, and I am not choosing between them silently. The plates and the grid themselves are clean: 1 m blocks through Raster, palette colours.

**What works:** the shield's FIRE gradient up from its foot, dithered per block, and the machine itself in grain.

### Challenge
Make the shield the explosion. It is the biggest, hottest object on screen, and today it is deleted at the hit and replaced by a flash and specks. If its own blocks shatter along their brick seams, are flung, cool down the FIRE ramp, and settle in the crater as glowing wreckage, the impact, the break-up and the "crawls out of its crater" beat become one event. The wreckage the machine climbs over is the evidence of its own arrival.

### What I'd need to see
- A tape of the feet at 0.2 m a pixel through the crash (20.9-23 s game time). crash.png at 0.4 m a pixel is too small to judge the jerk Benjamin reported.
- The hit at 1/120 s steps.
- One frame at 8 m a pixel during the fall.

### Confidence
High on findings 1-5, which rest on code lines and pixel crops. Medium on 6: I don't know which painter owns the crater's rim.

### Questions for the director
1. What should the shield's break-up look like at 14.0-16 s: plates peeling from the real shape, how big, what colour as they cool, and where they come to rest?
2. Which do you want for the trail and sheath: a world-space wake, or a cap only? Picture it at 0.9 m a pixel at 10 s.
3. How should an open crater's back wall read so it isn't mistaken for solid rock (darker, hazed)? Look at legs t+20.617.
4. Leg widths: should the snake legs keep 9→2 m, or take 40r's 11/7.5/13 m?
