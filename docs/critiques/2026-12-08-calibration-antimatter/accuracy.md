## Accuracy critic: Antimatter charge, buried, 10 kt (lever 0 and 1)

**Verdict:** rework. At lever 0 the crater that's left behind is not the cratering shots' crater. It has a cone of fallback in the middle, about half the depth it should have, and unbroken rock still sitting over the charge's melt.

**Scale note:** the sheets are 1.2 m a pixel, not 0.6. film.sh renders at 1280x720 at 0.6 m/px, and sheet.py:18 shrinks each frame to 640 wide. This checks out against the film: the charge glow (frame px 315,132) is 64 px below the hilltop (y 68), which is 77 m at 1.2 m/px. `test_blast_depth` gives 36.8 × 10^(1/3) = 79 m. Every measurement below uses 1.2 m/px.

### Findings
1. [blocking] **The crater at lever 0 is a cone and half as deep as it should be.** The depth is λ' = 79/10^0.294 = 40. The code's own table (SHOT_CRATER, sapper.rs:546) then gives an apparent crater of 91 m half-width and 51 m depth. That is Sedan scaled (λ' 49, 47 and 25 per W^0.294) and Danny Boy (λ' 43, 42 and 24.5).
   - **What's left (cal-0, 10 s and 20 s):** a sharp debris cone stands right over ground zero, its top only about 17 px (20 m) below the old ground. Two notches flank it, 23 m and 34 m deep and about 94 m apart.
   - **Why:** the 33 to 44 m of hill removed at ground zero was refilled into a peak. `buried_crater` sizes the excavation to the shots' apparent crater, which already includes their fallback. Our fallback then lands on top of that, so it is counted twice.
   - **Real craters:** buried shots leave a smooth bowl (Sedan, Danny Boy and Schooner profiles; Nordyke 1962, UCRL-6578). Central peaks appear only in complex impact craters more than about 2 to 4 km across on Earth (Melosh 1989, *Impact Cratering*, ch. 8).
2. [major] **Unbroken rock over the melt at a depth that should make a crater.** At 20 s, at both levers, the light-grey bed and the dark bed (with its black seam) run unbroken over the glowing pocket. Only about 25 to 30 m of them was removed. At λ' 40 the true crater reaches through and below the charge point, and the cavity vents into it. A sealed melt pocket under intact layers is a contained-shot picture (λ' above about 90, per the code's own MOUND_TO).
3. [major] **Loose rock stands at 62 to 74 degrees at lever 1, and a tree hangs in the air.** At 20 s in cal-1 a debris spire stands 28 m above the original ground (zoomed crop: apex at frame 375,70, flanks at 74° and 62°). It was 74 m tall at 10 s. Loose rock comes to rest at 30 to 40°. A tree crown hangs unmoving about 35 m over open air at frame (395,68), from 5 s through 20 s. The crater also doesn't look 1.3 times bigger, as `crater` at 1 promises. The lever may only change sizes, not let rubble stand vertical or float.
4. [major] **Glowing gas vents for seconds at lever 0.** At 2 s and 5 s in cal-0, orange and yellow "flames" up to about 43 m tall boil out of the crater mouth. This is cine.rs Cavity: opaque FIRE palette until `cool` reaches 1 at about 6.9 s (cine.rs:592 and 631-641). The burst's jets are also `hot` 0.35 (cine.rs:133). Neither has a lever factor.
   - **Real shots:** footage of Sedan and Danny Boy shows the dome breaking into dust columns and a base surge, with no luminous venting. At this depth the vented gas has expanded and cooled.
   - **Fix:** at 0 there should be a brief glow at the vent at most. Put the rest on `light` or `flung_fire`.
5. [minor] **The flash comes in the wrong order.** In cal-0 there is nothing at the charge at 0.02 s, an orange blob at 0.1 s, white-pink at 0.3 s, then dark orange at 0.8 s. The code means the flash to be brightest at 0 and fade over 0.8 s (drones.rs:1377), and physically it peaks within microseconds. Something is delaying or blending it.
6. [minor] **The game's own documents are wrong in places.**
   - **Shock arrival:** explosion-rules.md:374 and :387 put the shock at the ground at 0.1 or 0.3 s at 10 kt. At 79 m through rock at 3 to 5.5 km/s (the code's own speeds) it arrives in 15 to 26 ms.
   - **Crater size:** destructive-toybox.md:65 says "a crater twice a nuclear one's" with no condition. Buried, it equals a nuclear one's (explosion-sequence.md:872, and correctly so: gamma rays and pions deposit their energy within about 1 m, well inside a cavity of about 25 m). The doubling applies on the ground only.
   - **Colour:** a buried "white-violet flash" (explosion-sequence.md:872) and "No fire's colours" (:894) have no physical basis in rock. There is no nitrogen there to fluoresce, so the hot rock vapour and melt glow as a blackbody: white, then yellow, orange and red. The code's orange is right here. The doc is wrong.
   - **Buried glow:** spectacle-lever.md:73 says the buried glow is "real 0". A cut through melt really does glow orange for hours, so the persisting pocket is defensible. Its size is right: about 15 px (18 m) across, against about 700 t of melt per kt, which makes about 2,700 m³ and an 17 m sphere.
   - **The brief's grams:** "0.23 g" assumes all the energy stays. Under the code's own rule, that a third leaves as neutrinos (sapper.rs:815), 10 kt left in the ground needs about 0.35 g of antimatter.

What works: no air glow when buried (gamma rays stop within about 10 cm of rock), the spall rise (about 20 m by 0.8 s against v0 ≈ 42 m/s; Sedan scaled), the vent time (1.83 s; Sedan scaled gives 1.4 s), and the melt pocket's size.

### Challenge
Calibrate the crater on its final shape, not on what is thrown out. Excavate the true crater, which reaches below the charge point (Nordyke: true radius about 1.2 times the apparent one). Then let the fallback land as a breccia lens: spread sideways as it lands, lining the floor rather than stacking where it falls. Add a test that films or simulates the settled profile at λ' 20, 40 and 60, and checks its apparent radius and depth against SHOT_CRATER within about 20%. That test would have caught both the cone and the halved depth. It also turns the lever's `crater` into a promise you can check, where today you have to eyeball it.

### What I'd need to see
- The settled surface profile (a height per column, before and after) at 60 s, at both levers. It would settle the depth, the width, the lip height and position (I couldn't separate the lip from the forest debris at about 180 m), and the mass balance. In-frame ejecta can't be totalled from the sheet.
- A wider view (1.5 to 2 m/px) showing ejecta beyond 380 m.
- Frames at 0.005, 0.03 and 0.06 s, to pin down the flash timing.

### Confidence
Medium-high on findings 1 to 3 (measured from the sheets, cross-checked against the known depth). Medium on finding 4: it rests on my reading of the Sedan and Danny Boy footage, not on a quoted record. High on the arithmetic in finding 6.
