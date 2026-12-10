## Accuracy critic: conventional charge's rising cloud drawn as a fluid (round five)

**Verdict:** rework. The cloud's height, rise and width match buoyancy, but at lever 0 the whole cloud is erased within about a minute at every yield. That includes dust lying low over the crater, which vanishes in place rather than settling. A second updraft with no heat behind it runs at every lever.

**Grade:** Real, so physics rules at lever 0 and spectacle belongs only on named parts above 0. Benjamin ruled on 9 Dec that clouds fade into space past the drawn sky (cine.rs:183-186), so that fade is not counted against the cloud. The taste file's 9 Dec rulings say only vapour may be lost to space and everything else is kept.

What holds up, measured from the 1 kt frames at 2.6 m a pixel with the ground at y≈590:
- **Cloud top:** 468 m at 8 s, 686 m at 14 s, 884 m at 22 s and 1,079 m at 30 s. This matches `thermal_rise`, which I re-derived: B = 3.5e7 m⁴/s², tc = 2.9 s, centre 300 / 468 / 639 / 775 m at those times.
- **Cap width:** about 480 m at 14 s and 585 m at 22 s, so cap radius over top height is about 0.33. Glasstone & Dolan Table 2.12 gives 1.5 mi over 4.5 mi at 1 min for 1 Mt.
- **Hill's vortex:** the formulas at plume.rs:801-808 are correct against Batchelor §7.2 in the lab frame.

### Findings

1. [blocking] **The cloud's life at lever 0 is about ten times too short.**
   - **What happens:** `fa = envelope(tt, life+15, 1.2, 0.75·life+15)` (cine.rs:1257). For 1 kt (life 53 s), fading starts at 13 s, the cloud is down to 0.78 at 30 s and 0.38 at 45 s, and it is gone at 68 s. The sheets agree: 100 t is gone by 45 s, 1 kt by 52 s and 10 kt by 55 s. A hundredfold range of yield gives the same one-minute cloud.
   - **The real anchor:** `smoke_life` is still `real: 1.0` (src/spectacle.rs:75). docs/spectacle-lever.md:44 already says "today's life is not the real anchor: a kiloton HE cloud's dust stays for minutes". The code and the doc disagree.
   - **The sum (soot alone):** take just 1% of 1e6 kg of TNT left as soot, 1e7 g. Spread through a cap of about 300 m radius (1.1e8 m³), that is 0.09 g/m³. At 7.5 m²/g (Bond & Bergstrom 2006), the optical depth across 600 m is about 400. To thin to an optical depth of 1 by spreading alone (column ∝ 1/r²), the cloud must grow about 20 times wider, to roughly 12 km. That takes tens of minutes, not one.
   - **Fix:** a real anchor of at least 5 (several minutes), growing with yield.

2. [blocking] **Dust near the ground vanishes where it stands (mass).** The life fade and `thin_s` = 150 s (plume.rs:425,438, an e-fold loss of about 33% by 60 s) act on every cell, well below the 600 m sky.
   - **What the frames show (my crop, 26-46 s):** the stem's foot is a dark dome about 200 m tall and 180 m wide. It dissolves through dither holes and is gone by 46 s, without falling.
   - **Rock in knots:** knots lose their rock as `load *= exp(-dt/5)` (plume.rs:566). The rock disappears in mid-air and the emptied knot then rises again.
   - **Settling speeds (Stokes):** 50 µm grains fall at about 0.2 m/s and 10 µm at about 0.008 m/s. A 200 m column takes 15 minutes or more to settle.
   - **The ruling:** taste, 9 Dec, says "mass conservation is never negotiable", and only vapour leaving to space may be lost.
   - **Fix:** rock tint settles at a fall speed and is laid on the ground; fines only dilute.

3. [major] **The second bubble and the stem's forced wake have no buoyancy behind them, at every lever.** cine.rs:1204-1222 sets the fluid to 2× the cap's speed over 0.4 of the cap radius, from 8-15 s, with `heat: 0.0`. That is momentum from nowhere. A TNT charge has nothing left to heat after its afterburn, which is over in about 0.1 s.
   - The cited basis is Turner 1962 (a starting plume's head moving at about 0.6 of the flow behind it). That describes a continuously fed plume, not a single-release thermal.
   - The same applies to the stem's 1.6U, decaying over 3 radii (cine.rs:1175). At 2a below the cap's centre, Hill's own flow is U/8, while the code forces about 1.15U.
   - Neither is a named part on the lever. Either put them on it with real = 0, or drive them by heat.
   - I could not pick the bubble out clearly in the 18-21 s strip, so how visible it is remains unconfirmed.

4. [minor] **`THERMAL_SHARE[1]` = 0.3 has no source given, and it ignores afterburn.** TNT is oxygen-poor: its heat of combustion is about 15 MJ/kg against 4.6 MJ/kg on detonation, so burning in the air can add more heat than the yield.
   - Halifax, 2.9 kt: the cloud top was 3,600 m by sextant (https://en.wikipedia.org/wiki/Halifax_Explosion). The model gives 2.8 km. A share of about 1 gives 3.8 km.
   - The rise scales as share^¼, so the change would be about 1.35 times higher and faster.

5. [minor] **The rise and the fade-out assume different air (consistency).** `thermal_rise` uses Earth's N = 0.0115 s⁻¹, which implies a scale height of about 8 km, to find the top. The fade-out band is fixed at 600-1,500 m (SPACE_FADE, cine.rs:187,289). So a 10 kt cloud, whose model top is 3.8 km, spends most of its climb fading and is gone sooner than the 1 kt one. This sits inside Benjamin's ruling; I flag it only so the conflict is seen. **[defers to spectacle]**

### Challenge
Drop both opacity envelopes below the sky and let the fluid budget mass. Conserve `d` with no `thin_s` and no `fa`, give the rock-dust tracer a fall speed (about 0.3 m/s) with deposition onto the ground, and draw opacity from column density.
- A slice of a growing thermal (r ∝ z) already thins as 1/r².
- Life then follows from yield on its own, 100 t shorter and 10 kt longer, as real clouds do.
- `smoke_life` becomes a multiplier on dilution and settling rather than a timer.
- Mass is kept by construction, which closes findings 1 and 2 with one mechanism instead of two hand-tuned fades.

### What I'd need to see
- A 1 kt film at lever 0 out to 5 minutes, to judge findings 1 and 2.
- The plume's total `d` and its knots' load logged each second (a mass budget).
- A 30 fps film from 8 to 20 s with the second bubble's position marked.

### Confidence
Medium-high. The frame measurements agree with the code's own formulas. Finding 1 rests on an order-of-magnitude optical sum, and even a hundredfold error leaves it standing. I found no exact cloud duration on record for a kiloton HE test. Finding 3's visibility is not shown.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\src\spectacle.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\spectacle-lever.md. Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-conv-fluid-5\lump.png, bubble.png and f30.png in the same folder.

Sources: [Halifax Explosion (Wikipedia)](https://www.wikipedia.org/wiki/Halifax_Explosion), [Rare Historical Photos, Halifax](https://rarehistoricalphotos.com/halifax-explosion-photographs/), [Minor Scale (Wikipedia)](https://www.Wikipedia.org/wiki/Minor_Scale), [Operation Snowball (Wikipedia)](https://en.wikipedia.org/wiki/Operation_Snowball_(test))
