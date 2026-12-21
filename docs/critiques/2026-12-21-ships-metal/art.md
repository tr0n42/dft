## Art critic: energy storage ships in machine metal (colour only)

**Verdict:** rework. The materials are right, but the lighting is missing. Every hull block now uses the shared `Metal` steps, with the same cold tint as the haulers. But the ships are painted flat: they read as the grey slab Benjamin ruled out on 20 Dec at night, not as the haulers' shaded carapace.

**Grade:** invented device, so art leads on all of it here: materials, steps and light. I defer only the fluid's own colours, which are out of scope.

**What works:** the tint matches. The ships measure G−R +4.1 and B−R +3.1 to +4.1; the haulers measure +3.2 to +4.6. Vents use VENT_FLAME, the mast lamp is the swarm's green, and the bellows are Sinew.

**Direction:** no art-direction folder covers this return to metal. Benjamin's 21 Dec words replace choices 7–9 of 2026-12-20-ship-redesign (liveries, rust, brass). Its answers on lamps still stand. style-choices.md holds only the exotic family (E6 applies to the glow).

### Findings
1. [blocking] **No light ramp, so the hull is grey and flat.**
   - The haulers are shaded from their 3D surface, lit from above and in front (machines.rs:1853-1862). Down hauler 1's body the rows step 138 → 100 → 74 → 50 (mean luminance; machines-sheet.png x30-92).
   - The ship's lstep (eships.rs:1117) lights only the top row and shades only the bottom row. Down ship 1's shield, ships-0.5mpp.png x80-105, the rows sit flat at 87-115, broken only by seams.
   - Dark blocks (L<45) are 26-37% of a hauler's body and 0% of the ship's plating. This also breaks the 20 Dec night ruling ("just kind of gray and that flat art style").
   - The two rulings don't conflict. 21 Dec asks for the haulers' hue, and the haulers are not flat.
   - **Fix:** use the haulers' rule on the ship's own cross-section, from each column's hull extent (`ext`, already built for the roll): h = 2(w−lo)/(hi−lo)−1, l = 0.7h + 0.7√(1−h²) + a ±0.04 patch keyed to 3×3 blocks. The step is +1 if l > 0.82 and −1 if l < 0.6. Factor it out of vox_turn so there is one rule for both.
2. [major] **The end caps are Strut, the brightest large surfaces.**
   - The shield's median is L 96, with 48% of its blocks in the 95-125 band and none dark.
   - On haulers, Strut is only for thin frames.
   - **Fix:** paint the caps Armour, shaded by the ramp from finding 1. Keep Strut for the cowl grille's frame only (eships.rs:1135).
3. [major] **The whole of each lap is Light.**
   - Laps measure L 131-143 at row 110 against 92-112 for the plates. That is the haulers' rim value (max 138-139), stretched into 3-5-block pillars between every window.
   - **Fix:** paint the lap body Armour, under the ramp. Only the F_OVER front column is `Metal::Light.lit(gm,0)`; keep the Dark shadow (eships.rs:1136).
4. [minor] **The seam grid reads as masonry.** Square plates with grout lines at Armour −1 (L ~55, eships.rs:1141) look like brickwork. The original storage ships had overlapping plates: a lit lip, then a Dark shadow under each plate (`ship_vox_at`).
   - **Fix:** use `Metal::Dark` on the row under each plate's bottom. Draw vertical joints at Armour −1 on alternate courses only, with rivets on the horizontal lines only.
5. [minor] **The soot is lighter than what it sits on.** SOOT step 3 is (79,71,66), L 72. The belly plate's median is L 66. The result is warm brown 2×2 blotches that read as rust or mud (belly crop at y170-189).
   - **Fix:** mix SOOT step 5 50% into the block's own colour, so soot always darkens (eships.rs:2725).
6. [minor] **The sight glass reads as rust flecks.** Two-block FIRE 5/4 dashes every 9 blocks on the crown, (115,38,20) and (209,69,20). They look like rust chips at 0.5 m a pixel and as red speckle in in-game-sheet.png.
   - **Fix:** when idle, draw the glass as `Metal::Dark` with one block of `lit(k)`. Run the slug only on outflow.
7. [minor] **The globes are outline circles.** Each is a solid 6×6 disc of ION 4 inside a ring of Light (crop around x426-463, y80-90). They are the largest saturated area on the ship outside the fluid. This breaks the director's answers (2026-12-20-ship-redesign/answers.md:22: "lit only as 1-block lines or 2x2 lamps").
   - **Fix:** keep Glow on the centre 2×2 only. Paint the rest of the bulb `Metal::Dark` and the ring Strut.
8. [minor] **The hanging parts are pale.**
   - The belly parts are Strut, and Bright is Light +1, about L 150. That is above anything on a hauler, and the haulers' hanging limbs are Sinew.
   - **Fix:** for F_HANG parts, paint Body `Metal::Sinew.lit(gm,lstep)` and Bright `Metal::Bone.lit(gm,0)` (eships.rs:1155).
9. [minor] **Colours outside `Metal` are left in metal mode.**
   - the closed slit, `STEEL[2]×0.45` (2691);
   - the gap fill in the roll, `STEEL[2]×0.4` (2845);
   - the far colour, `STEEL[2]×0.5` (1298);
   - the OIL fallback (1373).

   **Fix:** use `Metal::Dark.lit(…,0)`, or `Metal::Strut.lit(0.5,−1)` for the far colour.

### Challenge
Stop painting the hull in 2D. Build the ship as a `Vox` and run it through `machines::vox_turn`, as the original storage ships did (`ship_vox_at`).
- Light steps, flank shade, grime and the turn would then come from the haulers' own code: one painter per kind of thing. Any later change to the haulers' light would carry over by itself.
- Findings 1-3 would close without hand-tuned rules.
- The cost is moving the shell, lap and window layout into voxels, but the turn rendering also gets parity.

### What I'd need to see
- A hauler and a ship in one game frame at 0.5 and 1.5 m a pixel. Not shown: the in-game sheet has no hauler.
- The 16-20 Dec ship rendered. Not shown; I read its code only.
- Ships when empty, and with furnace power only.

### Confidence
Medium-high. It rests on pixel measurements (scripts and crops in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ships-metal\) and on reading the diff and paint paths of eships.rs. It is lower on how the ramp will look across the windows, which I could not test.

### Questions for the director
1. With rust, oil and chips gone, what wear should the ships carry in `Metal` steps only (for example, Bone scuffs on the crest, Dark streaks under seams), and how much, so they meet the 20 Dec "grimy" bar without breaking 21 Dec?
2. Should the ship shade as one cylinder through its full height (the window frames following the curve), or as a flat side with only the plate band lit and the belly shadowed?
3. Should the Accumulator get the same ramp, since it measures just as flat (m7-accumulator.jpg, median L 80, p90 99)? Otherwise the three machines still don't match.
