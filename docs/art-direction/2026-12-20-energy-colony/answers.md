## Art director: the energy colony, build round (the reworked network, and answers to the critics)

Palette steps are counted from 0, hottest first, as in look.rs and acc_devices.rs: FIRE 0 is white and FIRE 7 is grey smoke. Take a step through `tier_glow(tier, (step+0.5)/len)`. Local frame is colony.rs's `to_w`: +y points away from the planet, and "down" means toward the planet. A block is 1 m. L is a sac's tendon length in blocks.

**The obvious version:** sacs as smooth glowing balloons under a round hub, joined by a cable with dots sliding along it. The build is mostly this:
- the full sacs are polka-dot eggs (fill1-150s.jpg);
- the hub is a spoked cog;
- the beads are sliding patches.

The empty state breaks away from it, but in the wrong direction: two grey cones splayed from the hub, widest at the hanger.

**Defaults spotted:**
- Habit 17, the reticle: the hub is a cog with evenly spaced spokes (empty.png crop of 600s frame 1, x 540-620, y 430-520).
- Habit 9 and the 14 Dec ruling, the even lattice: the 7×5 plate lattice (fill1, x 500-760).
- New, **the fir tree**: a hanging bag drawn widest at its hanger and narrowing away from it. Weight does the opposite (600s frame 1, both sacs).
- New, **the paper lantern**: my own first mock. Equal gores, each a full colour band, read as a festive lantern and as candy stripes (out/critic-tmp/director-colony/sheet-1m.png, earlier pass). The fix is below in choice 4: one light sweep across the whole sac, with tendons as thin lines and no colour per gore.

**Readability at game size.** I mocked the recommended sac in 1 m blocks, with two sacs under a yoke at fills 0, 0.25, 0.6 and 1 (out/critic-tmp/director-colony/: sheet-1m.png, sheet-3mpp.png, sheet-tests.png).
- **Silhouette (solid black):** empty is two plumb spindles with heavy bottoms, about 5:1 tall to wide. Full is two pears, about 1.2:1. They read apart with no colour at all.
- **At 3 m a pixel:** a 110 m sac is 37 × 7 px empty and 29 × 25 px full, so the gauge reads by shape.
- **Three colours:** empty holds as warm grey on dark. Full holds as one orange mass with dark meridians.
- **Saturation:** my mock still measured 52% of pixels at saturation over 0.5 when full. Choice 4 therefore puts ash on the outer 40% of the shadow half.
- **Luminance:** median 59 empty against a sky of about 10, so it doesn't vanish.

### Three directions
1. **Tendon sacs.** Each sac is a load bag strung on fixed tendons between a top fitting and a heavy tip fitting.
   - Because the tendons never change length, capacity is the tendon length and fill is how far the skin bulges between them. A full sac rises and squats; an empty one hangs long and thin.
   - Centres are cable yokes. Nests are combs on stalks.
   - References: NASA's super-pressure "pumpkin" balloons, with tendons running between base and apex end fittings and film bulging into lobes between them (https://ntrs.nasa.gov/api/citations/20180007750/downloads/20180007750.pdf). The tendon termination plate is my top and tip node (https://patents.google.com/patent/US9422048).
2. **Rosary.** Sacs hang in strings, tip node to top node, 2-6 to a string. The mother is a curtain of uneven strings.
   - Reference: Macrocystis, a float at every blade (https://en.wikipedia.org/wiki/Macrocystis_pyrifera).
   - Risk: a curtain of strings reads as a comb (habit 22).
3. **Bagworm** (the strange one). Each sac is clad in chips of the rock the swarm ate, in the body's own glamour palette, bound by tendons. Every planet's colony wears that planet.
   - Reference: Psychidae cases of silk and debris from their habitat (https://en.wikipedia.org/wiki/Bagworm_moth).
   - It puts ground colours on a machine. **[needs Benjamin]**

### Recommendation
**Tendon sacs, with bridles.**
- It is the only one of the three that separates capacity from fill on the sac itself.
- It hangs by physics: sacs plumb, spread out only by two-filament bridles. That answers accuracy finding 4 and the critic's Verlet idea without keeping any state.
- It is mostly machine at rest, as Benjamin's 75/25 loose guide asks.

Bagworm is worth showing Benjamin as a later look, perhaps tied to a planet.

### Style choices (the network)
**The sac**
1. **Geometry, continuous in f with no profile switch:**
   - Height from top node to tip node: H = L·(1 − 0.2f).
   - Half-width at the belly: W = L·(0.09 + 0.25f).
   - The belly sits at 0.80 − 0.18f of H from the top.
   - Above the belly: r = W·sin(½π·t/belly)^(1.6 − 0.9f). Below it: r = W·cos(½π·(t − belly)/(1 − belly))^0.6.
   - Slack folds: × (1 + 0.12(1 − f)·sin(0.37y + seed)·sin(0.11y)).
   - Each row's half-width is rounded to whole blocks.
   - So the tip rises 0.2L as the sac fills (22 blocks on a 110 m sac).
2. **Neck:** the top 0.2L blocks are a fixed armour collar.
   - Rings 5 blocks tall, each with its lower lip a row of Light.
   - Armour on the lit side, Armour −1 on the shadow side.
   - The collar never changes size.
3. **Tendons:** 4-6 per sac, each 1 block of Bone (Bone +1 on the lit half).
   - Uneven spacing: ±35% of even.
   - Armour scutes 3 × 4 blocks ride on each tendon, a fixed size. They are spaced 5 blocks empty (touching, so the tendon reads as a solid strap) and 5 + 4f blocks full, so skin shows between them. They never shrink.
4. **Skin:** one light sweep across the whole sac, not one colour per gore. u runs from −1 at the lit edge to +1 at the shadow edge.

   | Band | FIRE (tier 0) | CRIT / HALO / PLASMA |
   |---|---|---|
   | u < −0.45 | dithered 3/4 per block | 2/3 |
   | −0.45 to 0.15 | 4 | 3 |
   | 0.15 to 0.55 | 5 | 4 |
   | over 0.55, and a 1-block valley on each tendon's shadow side | 6 (ash) | 5 |

   - **Core pool:** at the belly, set 0.25W toward the lit side, an ellipse 0.28W × 0.13H with block noise on its edge, at FIRE 2. It shows only when f > 0.2 and grows from 0.4× to 1× with f.
   - **Check:** at most 45% of a full sac's pixels have saturation over 0.5.
5. **Empty (f < 0.05):** the ribs show.
   - Skin FIRE 6 on the lit half and SOOT 5 on the shadow half, with the tendons standing proud in Bone.
   - Dregs: 3-5 blocks of FIRE 5 in the bottom 12% of H, just above the tip node.
   - For any tier, the empty skin is that tier's ash step.
6. **Top node:** 9 × 5 blocks (7 × 5 when L < 80), two rows of Bone collar over an Armour cap.
   - A 2 × 2 inlet in the density's core step while this sac fills or drains; otherwise its shade step.
7. **Tip node:** the sac's heaviest part, a plumb bob 9 blocks wide for 4 rows, then 5 wide for 2 rows. Armour, with a Bone top row where the tendons end.
   - A 3 × 2 port: core step when f > 0.1, shade step guttering when f is 0.02-0.1, Dark at 0.
   - A 1-block Bone eye underneath, for anything hung below.
   - The Furnace drip comes from this port (5-20 s).
8. **Hanging:**
   - The sac's axis is always on the local plumb. Never rotate the picture; place cells with `put_at`.
   - A sac hangs straight below one anchor, or below the apex of a two-filament bridle whose anchors are keel eyes or other sacs' tip nodes. Sideways spread comes only from bridles.
   - Neighbouring tip nodes are cross-linked (40% of pairs) by sagging strands with 8-15% sag.
   - The load is visible: a full sac pulls its filaments straight; an empty sac's filaments go slack with a 2-4 m wave.
9. **Sway:** a shear of whole rows, never a rotation.
   - Row offset = round(A·depth/H·sin(2πt/T + φ)).
   - A is 2 blocks empty and 1 full. T is 16-24 s, seeded per sac.

**Centres, nests, filaments**

10. **Distribution centre, the yoke:** 34 × 12 blocks at the mother, 20 × 9 at a relay, 12 × 6 at a junction.
    - **Shoulders:** two of unequal height (3 blocks apart; the seed picks which side is higher), with a recess 6 wide and 4 deep between them.
    - **Core window:** at the back of the recess, 3 × 4 blocks, 1-2 blocks off centre. Core step when fill_all > 0.5, body step down to 0.2, shade step below that, guttering under 0.05.
    - **Armour:** overlapping plates 6-9 × 3 blocks with Light upper lips.
    - **Arms:** each tapers over 6 blocks to a fairlead, a 5 × 5 Bone ring round a 3 × 3 Dark throat. The two fairleads sit 2-4 blocks apart in height.
    - **Keel:** bowed 2 blocks toward the planet, carrying 3-7 Bone hang-eyes (3 × 3, Dark centre). Neighbouring gaps differ by at least 25%. Sinew loops 1 block deep hang between the eyes.
    - **What holds it up:** two 2 × 3 Dark lift vents on the outboard shoulders, pointing toward the planet. When fill_all > 0.5 each shows a 1-block lip of VENT_FLAME 0: heavier, working harder.
    - **No face:** one window only, never a pair.
11. **Nest, a Polistes comb** (single layer, cells open downward, hung on a petiole: https://en.wikipedia.org/wiki/Polistes):
    - **Petiole:** a filament 8-20 m long that leaves sideways, then elbows to plumb.
    - **Comb:** 12-18 blocks wide with 5-9 cells, each 3 wide. Cell depths are 4-8 blocks and uneven, longest in the middle.
    - Cell walls are Armour with Bone lips, and an Armour dome on top with a Light top row.
    - Each mouth has a Lamp, set back 1 block.
    - **Closing by fill:** open cells = ceil(cells × min(1, fill_all/0.3)). At 0, one cell stays open with a lamp guttering every 1-3 s. A lid slides across in 0.5 s, at most one cell every 1.5 s.
12. **The mother at 2 sacs** is at least 260 m wide along the arc and 160 m deep.
    - Nests at ±70-110 m; sacs on bridles at ±40-90 m.
    - First sacs L = 110 and 96, tapering with age toward 45 m (sac 24 onward).
13. **Hanging filaments:** 2 blocks of Sinew with an Armour lit edge. Grain is indexed by distance along the filament in metres, never by point index.
14. **Umbilicals:** fairlead to fairlead, sagging toward the planet only.
    - Slack is 0.03-0.06 of the span plus 0.02 × flow.
    - Raise the centres until the sagged midspan clears the band's top by 30 m. Where that can't be done, put a junction there.
    - Seed from persistent ids: mother 0, a relay its Accumulator's id, a junction its slot j.
    - Width is 3 blocks idle and 5 at full flow, easing over 3 s.
    - Valve collars every 40-80 m (uneven): Bone, 2 blocks wider than the line and 2 long, with a Light edge.
15. **Relays hold nothing:** a yoke with a pump hung 6-10 m below it.
    - **Pump:** a bellows of 4-6 Bone rings, 10-14 blocks wide and narrowing 1-2 per ring downward, Sinew between them, and a 3 × 3 port.
    - Between the rings, the tier's body step while it burns and its ash step otherwise.
    - It contracts 4-6 blocks in 0.3 s and refills in 0.7 s once per bolus sent. At burn 0 it hangs open and still.
    - Its light scales with burn, never with fill. All drawn sac fills together = reserve / seg_e.
16. **Light:** one emitter per sac at its belly, radius 1.0L, strength 0.3f. Open sky round the colony stays within 3 luminance of the sky, with no box edge.

### Ideas for the cinematic critic
- **The feeding after starvation:** a bolus crosses the slack umbilical and runs down the lowest sac's filament, which snaps straight. The sac kicks: its tip lifts 3 blocks, the core pool lights, and nest cells open one by one.
- **The brownout:** sacs lengthen and drop in turn. Their filaments go slack, cells shut, the yoke's window gutters, and the swarm below loses the light.
- **A heavy colony:** at full, the lift vents flare and every filament is taut. It looks laden.

### Answers to the critics
**Art 1, the empty silhouette at 0.8 m a pixel.** A plumb drape, not a crumple or a fan: choices 1, 5 and 7.
- A 110 m sac at 0.8 m a pixel is about 137 × 25 px. A tendon-ribbed spindle, narrowest under the armour neck, its belly pooled low at 0.8H, the heavy tip node at the bottom.
- The folds die as it fills, so drape and pear are one continuous family. No profile switch at 0.45 means no pop.

**Art 2, what replaces the hub.** The yoke of choice 10.
- It is asymmetric, wider than tall, and fed from its two fairlead arms.
- Its sacs hang from an uneven keel of eyes, and only one window is lit.
- It reads as a cable saddle, a load-bearing node in a hanging network, not a wheel.

**Art 3, how power moves along a filament.** A squeeze, after the lymphangion (https://pmc.ncbi.nlm.nih.gov/articles/PMC5063934).
- **The bolus:** a stretch 10-16 m long where the sheath swells +1/+2/+1 blocks. Its 1-block lumen line lights at the core step and the swollen sheath at the body step.
- **At the valves:** the collar ahead pinches 1 block narrower until the bolus passes. The bolus slows from 160 m/s to 60 m/s over the 4 m through each valve.
- **Position** is integrated (phase += v·dt). A new spacing, 600/(0.25 + flow) m, applies only to boluses launched after it changes.
- **Direction:** relay to mother while its Accumulator burns. Inside the mother, boluses run down the filling sac's filament, and up the draining sac's filament to the nests. That shows the sign of the delta.

**Art 4, density on the nodes.** Yes for colour, no for plates.
- Plates stay Armour and Light everywhere.
- The density shows in the skin's sweep (choice 4), the top node's inlet (2 × 2), the tip port (3 × 2) and the yoke's window.
- That is never more than 6 lit blocks per node, so the sac is one shaded mass crossed by meridians, not a flat rust oval.

**Cinematic 1, "starved" at 3 m a pixel.** By shape:
- A 37 × 7 px spindle against a full sac's 29 × 25 px pear.
- The filaments to empty sacs hang slack and curled; the umbilicals are 1 px with no beads.

By motion:
- **Gasp:** every 6-10 s (seeded and random), the tip lifts 0.06L (2 px) in 0.6 s and the belly narrows 2 blocks. It sags back over 2.5 s with a 1-block overshoot.
- **Port:** during the gasp the port brightens one step, then gutters two.
- **Nests:** one cell stays open.
- The lift on `spectacle_colony_gasp` runs from 0.03L to 0.1L.

**Cinematic 2, budding** (14 s, all of it continuous):
- **0-2 s:** the parent tip node or keel eye swells 2 blocks and its port goes to the core step. A 1-block Dark seam opens down its middle.
- **2-3 s:** its two halves part by 2 blocks.
- **3-7 s:** the new top node drops on a filament paid out at 8 m/s. The furled sac (tendons bundled, 3-5 blocks wide) unrolls row by row behind it. It overshoots 12% and settles in two bounces over 2 s.
- **7-12 s:** it unfurls. Row widths step out one block at a time from top to bottom, a ripple down to the empty drape.
- **12-14 s:** the parent closes. If the store is filling, the first bolus runs down and the new sac gasps.
- It is always the youngest sac, so it fills last and holds 0 while budding (accuracy 6).

**Where findings fight the direction:**
- The art critic's Verlet idea: take its effect, not its machinery. Weight-driven plumb, bridles and taut-when-full come from closed-form functions of (seed, f, t), which keep the performance critic's draw-by-screen and replay safety.
- **Baking:** bake lazily per (seed, L, f in 1/32 steps, tier), and only for sacs on screen. The heartbeat, ±1 block in the belly band at 0.25-0.33 Hz from two uneven sines, never changes a row by more than 1 block in 0.25 s.

### Confidence
Medium. It rests on a Python block mock tested for silhouette, blur, three colours and saturation at 1 and 3 m a pixel (out/critic-tmp/director-colony/; script at C:\Users\tron\AppData\Local\Temp\claude\s\728335364066\scratchpad\mock.py). The mock still came out 7 points over the saturation bound, and the yoke, nests, bolus and budding are drawn only in words, not in the game's code. The machine viewer can't draw the colony.
