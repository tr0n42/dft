## Accuracy critic: the smoke module, second build round

**Verdict:** pass with changes. The one air, the age and fade, and the remap hold together. But the shove part breaks the energy budget at its movie end, the sea grows a spray band that no blast makes, and three new optical constants contradict each other or the dust's own fall speed.

**Grade:** Real (nuclear and conventional smoke), so science rules at spectacle 0 and conservation holds at every lever. The 60 s life is a game rule (taste, 12 Dec), so I don't fault clouds for ending early. How the clouds are drawn is art's call.

### Findings
1. [major] **The shove buys displacement with energy the blast doesn't have.** `k = sqrt(shove)` scales both the wind's speed and its length (game/src/smoke/mod.rs:932-934), so the air's kinetic energy grows as k³. I used the game's own Kinney-Graham and Rankine-Hugoniot functions (mod.rs:267-289), b = 2.5, the 400 m/s cap (smoke.wgsl:800), and a hemispherical shell. The share of the blast's energy (half the yield) held as wind in one front's shell, at scaled distances of 2 to 10 m/kg^⅓:
   - Lever 0.35: 0.01 to 0.03.
   - Shipped 0.8: 0.47 to 0.83.
   - Movie end, with the new anchor of 30 (src/spectacle.rs:165): 1.1 to **3.2 times the whole blast energy**.

   A front whose wind alone holds most of its energy has nothing left for the pressure and heat that drive it. Fix: get the displacement mostly from duration at near-real speed (energy grows as k², not k³; a long, slow push also reads "slow and heavy", as in the 10 Dec taste ruling), and cap each front's shell energy at about 0.3 of the blast energy. The anchor isn't in docs/spectacle-lever.md at all. Also, the comment's "10 kt front moving smoke 1 km off some 20 m" comes out at 8.5 m net (12 m at most) from the same functions.
2. [major] **A spray band along the sea that no blast front makes.** At 7 to 20 kPa the wind behind a front is 16 to 45 m/s for 0.3 to 0.4 s. Spray needs sustained gale winds. In sea-1kt-frames/shot-025.00.png the white band runs from 40 px to 1280 px (1.2 km either side of ground zero), 20 to 60 m tall, and still stands at 45 s. In 1mt-frames/shot-045.00.png it runs 5 to 11 km out and is 250 to 375 m tall. Real fronts over water leave a dark slick and a condensation (Wilson) cloud that lasts seconds (Glasstone & Dolan 1977, ch. 2, the water bursts). Meanwhile `smoke_water_k` 0.25 also cuts the fireball's own cloud over water to a quarter (mod.rs:645), which is the wrong place for the cut: that cloud is condensed water and should be at least as dense as a cloud over land. Fix: no spray from fronts over water, and the full mass for the fireball's cloud.
3. [major] **The dust's opacity and its fall speed describe different grains.**
   - 800 m²/kg (data/tune.toml, `smoke_dust_k`) means grains of about 1.4 µm (3Q/(2ρd), Q = 2, ρ = 2600).
   - `smoke_settle` 0.6 m/s at Earth's pull means about 90 µm (Stokes), and grains that size stop about 13 m²/kg.
   - The ×1.5 for "powder (regolith, sand)" is backwards for sand: sand grains are 60 to 2000 µm, coarser than the blast fines.

   Fix: two bins, coarse grains that fall and fines that stay up and stop the light, or one consistent size.
4. [major] **Soot from plants is about 30 times too much.** `smoke_plant_soot` turns up to half the lifted dust into soot when the column passes through a tree (mod.rs:263-265). Fire smoke is about 1 to 2% of the fuel burned. A 1 kt fireball's footprint holds of order 10⁵ kg of forest, so about 1% of the cloud would be soot, not a third. Mass fires come minutes later. At 8700 against 800 m²/kg, a third soot would stop 84% of the light, yet the cloud would still be drawn in dust's colour (the dust share is over 0.5, smoke_draw.wgsl:216). The wooded-hill cloud in two-1kt is pale, so I can't confirm this on screen.
5. [major] **The drawn depth doesn't match the dilution.** The drawing looks through a cloud 2(r0 + 0.25z) deep (smoke_draw.wgsl diff:67-68), but the step dilutes out of the slice at α = 0.1 (mod.rs:846, smoke.wgsl:317-320). A cloud that wide would thin at 0.25w/r. The visible column mass (concentration × depth) grows as the cloud rises, roughly as (r/r0)^0.6, which is about 1.5 to 1.8 times for these clouds. That is opacity with no mass behind it. Use the same α for both (0.25 is the real thermal value) and find the missing rise somewhere else.
6. [major] **The pressure solve barely converges.** Going from 1 to 2 V-cycles moves the maximum relative residual only from 0.60-0.82 to 0.56-0.78 (the brief). A working V-cycle cuts it about tenfold. The air is not being kept incompressible, so smoke piles up or thins where it shouldn't. The new bottom uses piecewise-constant prolongation (smoke.wgsl bottom, `f[off+i] += mg_damp * …`). Compare it with bilinear, and check against the old bottom (DFT_SMOKEBOTTOM=0).
7. [minor] **Steam picked by substring** (mod.rs:271). "pumice", "lattice" and "Lattice core" go up as white steam. Methane, nitrogen, CO, ethane, noble ices and dry ice give clear gas, not white steam. Iodine ice gives violet vapour.
8. [minor] **Clouds still rise to 40 to 47% of Glasstone's Table 2.12** (1 Mt: 3.2 km at 20 s, 6.4 at 42, 9.7 at 66, scaled as W^¼):
   - 1 kt at 25 s: about 320 m, against 690.
   - 100 kt at 40 s: 1.6 km, against 3.4; at 58 s: 2.0 km, against 4.8.
   - 1 Mt at 45 s: 2.6 km, against 6.8.

   This was carried over, not caused by this round.

### Challenge
Get the "reaction" Benjamin asked for from physics at spectacle 0, not from a front ten times too strong. A second fireball 400 m away draws a strong inflow at its base: its afterwinds and its stem's updraft. That inflow should pull the first cloud's lower half into the new stem, so the two clouds merge in a way the one air can show. Keep the shove near real and let buoyancy do the visible work.

### What I'd need to see
- In two-1kt the first cloud seems to move about 160 m in 1.2 s after the second front (shot-005.30 to shot-006.50; I can't be sure which cloud is which). The model predicts about 49 m at 0.8. A film of a single tracer cloud would settle it.
- The pressure residual (L2 and max) after each of cycles 1 to 6, with the one-dispatch bottom and without it.
- The total smoke mass in the grid over time across a remap.
- A 1 kt burst over a forest at full soot share.

### Confidence
Medium-high on 1, 3, 5 and 7 (sums from the code's own functions). Medium on 2, 4 and 6 (order-of-magnitude real-world figures and the author's residual numbers). I measured heights by eye on the full-size frames, to about ±10%.
