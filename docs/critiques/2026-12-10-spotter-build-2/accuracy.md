## Accuracy critic: the spotter drone (build)

**Verdict:** pass with changes. The drone does not hover where the code says it does, and at the ion cannon it sits inside the ion's own spray of molten rock. The comment claims it is "above the ejecta"; the films show otherwise.

**Grade:** The drone has no grade of its own. I treat it as an invented device: spectacle leads on the machine (its speed, its look), and science leads on what it meets (ballistic ejecta, air shocks, light). It calls in a kinetic strike (real) and the ion cannon (real physics, never built).

What works: the kinetic placement sits uprange at about 68°, above the kinetic's own 45° ejecta (kinetic.rs:94). The laser stops at rock. The spot is frozen when the strike is called.

### Findings
1. [major] **Its height is measured from the ground under the drone, not from the spot.** At units.rs:1750-1754 the hover height `h = d·tan(elev)` is added to `gh = top(a_h)`, the ground below the drone. When the spot is on a ridge, the angle seen from the spot falls below 60°.
   - wide-frames/shot--01.00 (1 m a pixel): drone at (508,180), spot at (790,548). That is 282 m across and 368 m up, so **52°**.
   - two-frames/shot-014.00 (2 m a pixel): the second drone sits about **50°** over its spot.
   - Fix: hover radius = max(g0 + d·tan(elev), gh + clearance), where g0 is the ground at the spot.
2. [major] **The ion's own spray is launched steeper than the drone hovers.** ion.rs:261-262 throws blobs at 25-70° above the level, at 40-110 m/s (hero blobs up to about 154 m/s), times the spray factor (1.0 at the lever's real end, src/spectacle.rs:108).
   - For a 60° launch, y = x·tanθ − g·x²/(2v²cos²θ) gives v = 114 m/s to pass exactly through the drone at (282 m, 368 m). That speed is inside the table even at lever 0.
   - Seen in close-linger-sheet at 23.0 s: an orange blob about 5 m below the tendrils (0.2 m a pixel). In two-frames t=14 s, blob trails pass within about 50 m of the second drone, at and above its height.
   - The 60° rule (units.rs:1645-1648, 1693) holds only for 45° ejecta. Pass each kind's steepest launch angle in `SpotTarget` and hover at least 10° above it. For the ion that is about 78-80°. The plume's half-angle is about 7° (Morton, Taylor and Turner, b ≈ 0.12z), so 80° still clears it.
3. [minor] **The air shock arrives late and pushes the wrong way.**
   - In the code (units.rs:1780, 1783), the jolt arrives at slant range ÷ 340 m/s and pushes sideways only. The slant range there is measured from the ground under the drone (see 1).
   - In kinetic-frames, the drone's centre holds until 1.1 s, jumps +6 px at 1.2 s, then −9 px. Vertical movement stays under 0.5 px.
   - Physics: a 1 kt surface burst at 359 m gives 45 kPa (Collins, Melosh and Marcus 2005, airblast equation) to 88 kPa (Kinney-Graham, TNT, ×1.8 for a surface burst). Integrating the shock's speed from the Rankine-Hugoniot relations gives arrival at **about 0.46-0.51 s**.
   - The shock travels along the line from the spot (68° up), so the push should be about 93% upward and 37% sideways.
4. [minor] **The ion cannon rocks nothing (`blast: false`, ion.rs:218), and the toybox doc's claim behind that is physically wrong.** docs/destructive-toybox.md:76 says "No shock front: steady, not a blast."
   - Defaults: 20 TW, 0.8 s period, half on, 90% to the ground (src/units/ion.rs:31, 87). Each pulse puts 1.44×10¹³ J, **3.4 kt TNT**, into the ground in 0.4 s, plus 1.6×10¹² J into the air channel.
   - At first contact, 0.4 s is long against a heated zone's hydrodynamic time of tens of milliseconds, so the pulse acts as a blast.
   - At the drone's 464 m: about 120 kPa with full coupling, and about 25 kPa even at 10% coupling, every 0.8 s.
5. [minor] **For a kinetic strike, smoke never stops the laser.**
   - kinetic.rs:34 builds the drone's id from a hash (0x5907).
   - `plume::density` (plume.rs:650-653) looks plumes up by id, but blasts feed theirs under `seed ^ 0xF1D0_5E0E` (cine.rs:1066). So the density is always 0, and the laser runs into the dust until t_hit + 0.3 s.
   - When two beams are on, each drone checks only its own beam's plume.
6. [minor] **The lead time is fixed at 4 s on every body** (blast.rs:44). At 10 km/s, the rod was fired no more than 40 km away. That works on this 30 km body. From orbit around an Earth-sized body, the path down from 100 km at 45° is 141 km, at least 14 s. Lasing starts 1.6 s out (kinetic.rs:36), so the rod is already 16 km into its fall when the spot is marked. **[defers to spectacle]**
7. [minor] **The rings are a glowing half-dome inside the rock** (units.rs:2012-2035). In the cross-section this reads as light 60-133 m deep in rock: wide-frames t=−1 shows a green arc about 100 m down. A laser spot lights only the surface. **[defers to art]**
8. [minor] **It flies in at 549 m/s, about Mach 1.6** (units.rs:1775: 180 m and 90 m eased by (1−q)³ over 1.1 s), braking at about 91 g at the start. A 27 m body that fast in air makes a sonic boom; nothing marks it. **[defers to spectacle]**

### Challenge
Make the mark a forecast. The sim already works out the crater ahead (docs/destructive-toybox.md, "lead time"), so the last ring's radius should be the crater's rim, and the tint under the ground should be the cavity the strike will dig. The mark then shows real physics, and the "light in rock" problem (7) becomes a true picture of the rock about to go. It also gives the player a real reason to watch the rings. Today rmax = 0.6·reach (at least 60 m), which has no physical meaning.

### What I'd need to see
- A kinetic close-up at 0.05 s steps from 0 to 1.5 s, at 0.12 m a pixel, to time the jolt exactly.
- An ion film at lever 0 with the spray lever at its real end, with each blob's closest distance to the drone logged.
- A spot on a 100 m ridge, to show the angle error in (1) at its worst.

### Confidence
High on 1, 2 and 5: they rest on code plus pixel measurements. Medium on 3 and 4: published blast scaling, with the impact's and the beam's coupling to the air assumed.
