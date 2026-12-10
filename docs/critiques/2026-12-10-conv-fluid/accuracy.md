## Accuracy critic: conventional charge's rising cloud as a fluid (7bb8b7a, `fluid_smoke`)

**Verdict:** pass with changes. The rise is right, but the fluid makes its own soot and then deletes it, and the cloud's fire is not tied to the lever.

**Grade:** Real, so I lead at spectacle 0 on what the cloud is: how high, how wide, how long, how hot and what it is made of. Anything above 0 goes on the lever. Art decides how it is drawn.

What I checked and found sound: the rise still follows `thermal_rise`. With Earth's pull at 1 kt the model gives a cap centre of 297, 467, 639 and 804 m at 8, 14, 22 and 32 s, with radius 95 to 161 m. On the full frames (2 m a pixel, ground at y≈515) the fluid cloud's top is at 368, 534, 718 and 898 m, which is the centre plus about a radius. The 100 t run agrees within about 15%. The rolling pair turns the right way (up the middle, down the outside, in underneath), and the dented underside with lobes at 22 to 32 s is a thermal's ring seen in a slice. The width at 32 s is about 430 m, so R/z ≈ 0.27, which is the measured spread of a real thermal (α ≈ 0.25). The soot colour is right for TNT (see 3).

### Findings
1. [major] **The cloud burns for seconds, and the fire is not on the lever.** The 18 knots of fireball gas are poured in at `heat: 1.0` whatever the lever says (cine.rs:1107, at 7bb8b7a). Only the later rim knots use the lever-scaled `glow` (cine.rs:1092). A knot is drawn as fire while `exp(-age/1.6)` is above about 0.15 to 0.33 (plume.rs:844, 977, 986), so these knots show fire until about 2.3 to 3.5 s. Frames: at 2 s the whole top of the 1 kt cap is bright orange (conv1kt-d-frames/shot-002.00.png), and at 4 s there are still red patches (shot-004.00.png). The painted run has dull red specks at most. The game's own real anchor is a fireball life of 0.32 s at 1 kt (0.4 × 0.8 s, drones.rs `fireball_life`), and the lever doc says "A real HE fireball is gone in tens of ms" (docs/spectacle-lever.md, fireball_life row). Cube-root scaling from small charges gives a few tenths of a second at 1 kt. So at lever 0 the fire lasts about 10 times too long. Fix: scale the 18 knots' heat by `glow`, or give the knot's own cooling time the `FireballLife` factor.

2. [major] **Soot and dust vanish in seconds, so the cloud is a moving emitter, not a body of matter.** The cap plume's thinning time is 5 s and the stem's is 8 s (cine.rs:1173, 1169). The plume's own default is 70 s (plume.rs:43). Meanwhile new gas is fed in at the cap for most of its life (cine.rs:1113). What you see:
   - The stem and wake are gone by 22 s at 1 kt and by 14 s at 100 t. The painted cloud keeps its stem to 32 s.
   - The cloud is see-through at 45 s (shot-045.00.png: the sky's streaks show through).
   - The cloud gets narrower while it rises: about 430 m wide at 32 s and about 360 m at 45 s, measured across the widest row of the crops. A thermal only takes in air, so it can only grow.

   The sums: TNT breaks down as 2 C7H5N3O6 → 3 N2 + 5 H2O + 7 CO + 7 C, so 18.5% of the charge's mass leaves as free carbon, about 185 t at 1 kt. If 99% of that burns off, 1.85 t is left. At about 7.5 m²/g for soot (Bond and Bergstrom 2006, Aerosol Sci. Tech. 40:27) that is 1.4e7 m² of cross-section, spread over a cloud about 1.5e5 m² across: an optical depth near 90. A real 1 kt surface-burst cloud stays opaque for minutes and fades by spreading and drifting, not by thinning on the spot. This is the conservation rule applied to what the player sees (taste, 9 Dec: "mass conservation is never negotiable").

3. [minor] **The palette contradicts the game's own lever doc.** The code uses SOOT for every conventional charge (cine.rs:1173). docs/spectacle-lever.md:69-70 says "Real HE white-grey dust; movie black and orange". The game's charge is TNT (sapper.rs:893), which is heavily short of oxygen and makes black smoke, so the code is right and the doc is wrong for TNT (it is right for ANFO or RDX). Correct the doc. Also, `smoke > 0.66` is an on/off switch, so the planned "black smoke share" part has nothing to turn in the fluid path.

4. [minor, defers to the 9 Dec ruling] **The fluid path ignores the fade into space and the beat's own fade.** `space` and `alpha` (cine.rs:1025, 1043) are worked out but never used after cine.rs:1065. The sky here is 600 m deep, so by Benjamin's 9 Dec ruling the painted cap would be at 0.77 strength by 32 s, but the fluid cap is not faded at all. And at `tt > life` (cine.rs:1014; 53 s at 1 kt) the plume simply stops being drawn, so whatever is still visible disappears in one frame.

### Challenge
Pour in a fixed load once and keep it: the fireball's soot plus a share of the crater's fine rock dust, sized from the charge and the crater as above. Set the thinning time to at least the plume's 70 s and stop feeding the cap with new gas. Let the cloud's opacity fall only as it grows and drifts, and add the space fade on top. Then the cloud's darkness, its trail, its widening and how it fades all come from one set of conserved numbers rather than three hand-set timers. The lever's `smoke_life` would then stretch a real quantity, instead of hiding a gap.

### What I'd need to see
- Frames of the 1 kt run at spectacle 0, at 1, 2 and 3 s, to confirm the fire time in finding 1.
- Frames at 48 to 56 s, to see whether the cloud cuts off at its end of life.
- A real record of the cloud from a hundreds-of-tonnes or kilotonne TNT surface shot (Snowball, 1964; Sailor Hat, 1965): cloud width and stem against time. This would settle whether a real HE stem lasts past 20 s. I could not find a figure.

### Confidence
Medium-high. Findings 1, 2 and 4 rest on the code at 7bb8b7a and on measurements from the frames. The soot sum is an order-of-magnitude estimate. The real HE stem lifetime is not established.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs (lines as at 7bb8b7a; the working copy has moved on), C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\spectacle-lever.md, crops in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-conv-fluid\
