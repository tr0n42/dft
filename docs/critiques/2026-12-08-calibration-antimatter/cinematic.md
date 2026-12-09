## Cinematic critic: Antimatter charge, buried (build)

**Verdict:** rework. Buried, this is a buried nuclear blast with a faint violet tint on one light. At both ends of the lever it shows none of the white-violet look the toybox promises, and its first second is empty.

### Findings
1. [blocking] **No identity: it is orange, not white-violet.** I counted pixels in the blast region (x 230–410, y 20–150 of each frame). Added violet is zero in every frame: the counts stay at the 15–55 that the purple minerals already give. Pure white is 0 in 15 of 16 frames. Orange rises to 2,943 px (lever 0) and 3,538 px (lever 1) at 2 s, where the vent reads as an erupting volcano. The cause is in the code. `antimatter::draw` runs only when `glow_m > 0` (game/src/antimatter.rs:65), and sapper.rs:1143 sets that to 0 for a buried charge. So the glow, lightning, needles, sparks, rust haze and camera speckles never fire. What does draw is the shared buried path: Cavity and Jets in `FIRE` (game/src/cine.rs:113, 133, 479, 641), and the same crater rule as nuclear (sapper.rs:5337, `time.nuclear`). The only antimatter-specific thing left is the colour of a 0.8 s light (drones.rs:1380). antimatter.rs:3-4 says "never orange", which is false for this delivery.
2. [blocking] **The first second doesn't land.** Lever 0: nothing at 0.02 s, and at 0.1 s one orange block about 4 m wide. Lever 1: at 0.02 s a beige ring of crumbling rock about 51 m across (measured 85 px wide in my 3x crop, about 28 px in the original, at 0.6 m/px); at 0.1 s nothing at all. A buried charge gets no screen flash at any lever position (drones.rs:1150-1157), so the lever's `flash` and `light` parts don't reach it. The weapon's headline, the gamma flash, is missing at the movie end, which is where it belongs.
3. [major] **The movie end barely differs.** The 0.8 s frames at lever 0 and lever 1 are almost the same. The only parts that reach this charge are shake, slow_motion, crater, ejecta, big_pieces and shock_ring, which are all generic. The unreal antimatter parts (needles, `sparks` in antimatter.rs:168-197) are all behind `glow_m`, so moving them does nothing here.
4. [major] **The scar reads as two peaks, not a crater.**
   - Lever 0 at 20 s: a V-shaped notch about 44 m wide and 23 m deep, next to a pointed peak 16 m high.
   - Lever 1 at 20 s: a rubble spire whose top is 17 m above the old ground. It is 31 m tall on a base about 30 m wide, with faces at about 64°.
   - I measured these on 3x crops against the 0.02 s frame. The toybox (docs/destructive-toybox.md:65) promises "a crater twice a nuclear one's". The player sees a mountain range with a notch, and the spire looks like a glitch.
5. [minor] **The glowing pocket doesn't cool.** At the charge point, a dull orange pocket about 9 m across keeps exactly the same colour, (163,78,25), from 0.8 s to 20 s, under rock layers that look intact. It looks like a stuck sprite. It should cool and dim through the aftermath, ending in a dusky violet.
6. [minor] **The aftermath goes flat.** By 10–20 s a beige ceiling with no shape covers the top of the frame at both levers. There is no column and no cap, and no rust nitrogen-dioxide haze, because that is drawn only for a charge in the open (antimatter.rs:236).
7. [minor] **Slow motion misses big buried charges.** The hold is 1 + 0.4·log10(kt) s (drones.rs:1136), but the vent time grows as kt^1/3. At 1 Mt the hold is about 2.2 s and the dome bursts at about 8 s, so slow motion is over before the moment worth slowing. It should be timed from `t_vent` for buried charges.

**Parts to add to the lever** (all in blocks):
- `anti_palette` (0 `FIRE`, the rock vapour glowing by heat; 1 all `PLASMA`): one blend that colours the Cavity, Jets, vent gas and shock ring for this kind.
- `vent_glow` (0 none, 1 a `look::glow` of lit air about 150 m round over the crater mouth for 1 s, cut off at the ground): the toybox's "air glowing" at the moment the dome bursts.
- `vent_lightning` (0 none, 1 eight bolts over 1.5 s from the dome's cracks up into the vent cloud): reuse antimatter.rs:98-163.
- `buried_glow` (already item 8 in the "still to wire" list): for antimatter, violet light in the open cells and cracks, 1.5x at the movie end.

### Challenge
**Give the buried charge its own first beat: a white-violet jet up the sapper's shaft at t ≈ 0.03 s, long before the dome moves.** Nuclear vents through its dome at about 1 s, and conventional through its fume. A jet 3–5 blocks wide, filling the open shaft's cells (look rule 12), with a `PLASMA` cap of `look::cloud` where it leaves the ground, would make the hit in the first frames. It also shows the player exactly where the charge is, and no other kind in the toybox has it. Real underground tests sometimes vented this way when the fill in the shaft failed; Baneberry (1970) vented through a fissure instead. That makes it believable at the movie end, and at 0 it can be none: a properly filled shaft holds. Call it `shaft_jet` (0 none, 1 a column 2x the burial depth lasting 0.4 s). It fixes findings 1 and 2 with one painter that already exists.

### What I'd need to see
- A buried 10 kt **nuclear** charge at the same depth, same body, both levers, side by side with this one. From the code I expect them to look the same apart from the light's tint.
- Dense frames from 0 to 0.4 s at lever 1, and whether the time labels are game seconds or real seconds under slow motion. Lever 1 shows nothing at 0.1 s where lever 0 shows the core.
- The trap-failing prelude before t = 0 (not shown).
- A 1 Mt buried run, to check finding 7 on screen.

### Confidence
Medium-high on 1–3: code paths plus pixel counts. Medium on 4–6: eight still frames, with no view of motion, shake or how the spire forms.
