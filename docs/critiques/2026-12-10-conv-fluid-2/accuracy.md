## Accuracy critic: conventional charge's rising cloud as a fluid (a24e254, trial)

**Verdict:** rework. The cloud's rise speed is right, but the "fluid" has no pressure solve. Its shape comes from hand-placed pushes, which make a horseshoe that splits in two. Its dust and soot are deleted on a timer instead of falling or spreading.

**Grade:** Real. Science leads at spectacle 0, and anything exaggerated has to sit on the lever. The fade into space past the drawn sky is Benjamin's ruling (cine.rs:183-186), so I take it as given. How the cloud is drawn is art's call.

**What works:** the measured rise follows `thermal_rise` (cine.rs:254). The cap's centroid is at 391 m at 8 s and 572 m at 14 s, rising 30 m/s over 8-14 s (the model says 33). It runs about 90 m high, because the lobes are placed above c. THERMAL_C 2.5 agrees with Morton-Taylor-Turner: (3/(2π·0.25³))^¼ = 2.35.

### Findings
1. [major] **The fluid core isn't incompressible.** game/src/fluid.rs has no pressure projection, and neither does plume.rs `step` (381-440): it only advects, diffuses, applies vorticity confinement and stops flow at walls. So nothing pushes air aside or draws it in. The inflow under the cap, the rolling ring and the drop down the rim are all imposed by sources (cine.rs:1159-1183). Semi-Lagrangian advection through a divergent field also doesn't conserve the smoke. Fix: add a projection (pressure solve) so the inflow and the roll come from the flow itself.

2. [major] **The cap is a horseshoe and splits in two.** Measured on conv1kt-fluid2-30fps-frames/shot-022.10.png at 2 m/px: the cloud is 520 m tall and 450 m wide. A notch reaches about 120 m up into its base, and the notch is sky colour (86,79,114). The column profiles of conv1kt-fluid2-frames go to zero between two lobes by 50 s, with the peaks about 380 m apart. In conv100t-i at 32 s there are two separate balls. A real thermal stays one body, about as wide as or wider than it is tall, with its base drawn in but not hollow (Scorer 1957, J. Fluid Mech. 2:583; Turner, *Buoyancy Effects in Fluids*, 1973, ch. 7). A pair of lobes that holds together and drifts apart is how a vortex pair behaves in a flat 2D slab, not how a 3D ring behaves.

3. [major] **The cloud leans to one side in still air.** cine.rs:1171-1174 drives one side at 1.0 and the other at 0.3-0.65. cine.rs:1208 also throws the rim knots to one side. The result is a single leg hanging about 250 m (14-22 s). In calm air a thermal has no preferred side. Real lopsidedness comes from wind shear, which tilts the whole cap and stem. It isn't on the lever, so at 0 it should be gone. Either put it on the lever or derive it from a wind.

4. [major] **The stem comes apart from the cap.** The top of the pale dust against the bottom of the cap (conv1kt-fluid2-frames): a 26 m gap at 14 s, 176 m at 22 s, 312 m at 30 s (274 m against 586 m). The cap is carried as a block (`carry`, cine.rs:1238), so it leaves no wake. The stem stops being fed after about 26 s (`stem_life`, cine.rs:1190). A rising thermal leaves a trail, and the inflow under it keeps a column joining it to the ground. Kiloton-class HE surface shots (Snowball 1964, Minor Scale 1985) photograph as mushrooms with stems. I hold that last point at medium confidence, from memory of the photos; I didn't find a source to cite.

5. [major] **Dust near the ground vanishes instead of settling.**
   - The plume thins its smoke each step: `*d *= thin` and `show *= thin` (plume.rs:389, 402, 434). The time constant is 30 s for the dust and 40 s for the cap.
   - The ground dust's fade also multiplies by the cap's `space` (cine.rs:1236-1239). So dust 0-300 m up fades because the cap is a kilometre up.
   - Measured: the dome is 290-300 m tall and steady from 14 to 30 s. It is faint by 50 s and gone by 55 s (late frames).
   - Stokes settling: a 50 µm grain falls about 0.2 m/s, so about 25 minutes from 300 m; a 100 µm grain about 0.6 m/s, so about 8 minutes.
   - Soot, as a rough sum: about 2% of 10⁶ kg of TNT, at about 8 m²/g (Bond & Bergstrom 2006), in a 450 m cap gives an optical depth around 10³. It stays opaque until it has spread about 10 times wider.
   - Instead: no timed deletion. Dust falls at its settling speed and lands, or spreads. The space fade applies to the cap alone.

6. [minor] **The doc's real anchor for smoke_life is wrong.** docs/spectacle-lever.md:44 sets smoke_life real = 1.0, which calls today's 53 s life (plus the 15 s cut-off, cine.rs:1018) "real". Minor Scale's dust cloud levelled off at about 4.6 km and stayed (an LANL report, as summarised in a search result; I couldn't read the report itself). Real anchor: minutes.

7. [minor] **The cap is all soot.** It uses SOOT alone (cine.rs:1223), but a surface burst's fireball takes up ground dust, so the cap should be a grey-brown mix of soot and dust. [defers to art on the palette]

### Challenge
Solve the cloud in axisymmetric (r, z) form on half the grid, mirrored for drawing. The view already cuts through the blast's axis.
- Use Boussinesq buoyancy from THERMAL_SHARE's heat, a pressure projection, and conservative advection.
- That gives a true 3D ring, rise as z ∝ t½, a stem from real inflow, no splitting, and smoke kept.
- The cost is about today's, since it is half the cells plus a Poisson solve.
- Findings 1-4 then come out of the physics, not tuning. Lopsidedness would come only from wind or slope.

### What I'd need to see
- Footage of Snowball, Sailor Hat or Minor Scale at matched times (scaled by W^¼), beside 1 kt frames at 10, 20 and 40 s.
- Sum(d) per step with `thin` off, to measure the advection's loss.
- A film to 3 minutes framed to 2 km, to watch the dust settle.
- The 1 kt run at spectacle 0.

### Confidence
Medium-high on findings 1, 2, 3 and 5 (code read; measured 2 m/px frames; Stokes and soot sums). Medium on 4 and 6 (photo memory; Minor Scale height from a search summary).

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\fluid.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\plume.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\cine.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\spectacle-lever.md. Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\accuracy-convfluid2\ (early.png, late.png, fps30.png).

Sources: [Church 1969, Sandia SC-RR-68-903 (UNT)](https://digital.library.unt.edu/ark:/67531/metadc1055670/m2/1/high_res_d/4798257.pdf); [LANL Minor Scale dust paper](https://sgp.fas.org/othergov/doe/lanl/lib-www/la-pubs/00411797.pdf); [Minor Scale](https://en.wikipedia.org/wiki/Minor_Scale)
