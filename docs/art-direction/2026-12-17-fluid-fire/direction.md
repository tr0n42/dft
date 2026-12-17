## Art director: fire as a fluid (flame as a state of the smoke's gas)

**The obvious version:** a fireball is a temperature map. The centre is white, then yellow, orange and red step outward to a dark rim, with value noise laid over it. A steady flame is a row of teardrop tongues of the same height. Its light is a disc round it. The proposal as written would give exactly this everywhere: "emission from temperature ... white over about 3000 K, yellow, orange, red" maps the hottest gas (the middle, where the energy went in) to white and steps outward. Most of today's painted fire is already this:
- devlog/img/m7-nuc-surface.jpg, 1 Mt at 2 s: in a crop of the fireball, 54% of its fire pixels are FIRE 1 and 35% FIRE 2, plus a white core (12% of the crop near-white). It is a sun with no value plan.
- The furnace's grate (out/critic-tmp/2026-12-17-accumulator-devices/furnace-close-t13.png): a comb of 1-block tongues of nearly equal height.

**Defaults spotted** (added to habits.md as 19-23):
- **19. The bullseye fireball:** concentric steps round one hot centre (m7-nuc-surface, left and right). See the mock in out/art-refs/fluid-fire/mock-bullseye-vs-seam.png, top row.
- **20. Fire at the sky's value.** Value here is luminance, measured with Rec.601 weights. On the air sky (median value 98 in m7-conv.jpg and m7-nuc-air.jpg), three steps sit within 7 of it: FIRE 4 (105), FIRE 7 and SOOT's light end (93). In m7-conv (1 kt, spectacle 1), 34% of the fireball is FIRE 4 and 45% FIRE 3. Cut to three colours, the fireball merges into the sky: its body and the sky fall into one colour, only the hot middle survives, and its edge is lost (out/art-refs/fluid-fire/combo.png, bottom panel). PLASMA 3 (123, with the sky's own violet hue) and ION 5 (91) have the same problem.
- **21. Leopard mottle:** evenly spread dark holes in a lit body, so there is texture but no focus. m7-nuc-air at 5 s is 33% FIRE 3 and 40% FIRE 4, with FIRE 5 spots everywhere. The mushroom cap at 20 s (m7-mushroom) is "red pepper": red flecks scattered over grey.
- **22. The comb:** flame tongues at even spacing and height (the furnace's grate; the entry sheath's columns).
- **23. Fire as a frame-rate flicker:** lengths and shells re-rolled at 8-30 Hz (the entry sheath and streaks, energy_art.rs:1704-1720). Real flame changes only as its gas moves.

**Readability at game size.** I ran three tests (Python, scratch files in out/art-refs/fluid-fire/): the fire filled solid black, the picture shrunk 8x, and the picture cut to three colours.
- **The real fireballs.** The conv and nuc-air fireballs hold their silhouette when shrunk. Cut to three colours they lose either the whole body (conv, on the lavender sky) or the focus (nuc-air: one flat orange blob, its mottle gone).
- **My mock, 96 blocks across, on the air sky.**
  - A pure "lit seam" fireball (1-block bright folds on a soot body) holds its silhouette, but shrunk 8x it turns into brown mud: the seams average away.
  - The bullseye survives every test but reads as a target.
  - The blend survives all three tests and reads as fire with a roof of smoke. The blend has seams 2+ blocks wide, merging into one hot pocket low in the body, a soot roof and a 1-block FIRE 5 frame. Its shares: FIRE 1-2 21% of the body, FIRE 3 10%, FIRE 4 7%. 7% of its body is within 15 of the sky's value; the bullseye has 23%.
- **Lessons:**
  - Fine seams need a pocket to carry them at far zoom.
  - Every flame edge against air needs a step darker than the sky.

### Three directions
1. **The Lit Seam.** Flame lives where fuel meets air. That is the chemistry the proposal already writes down: the burning is limited by mixing, so a diffusion flame burns on the surface between fuel and oxygen, not in the middle. Draw that literally:
   - the body of a chemical fire is its dark, fuel-rich soot;
   - its light is in the folds where the churn pulls air in, plus one pocket at the inflow (low, where air is drawn in), under a soot roof.

   References:
   - The *Night Attack on the Sanjō Palace* scroll, 13th century (https://mfaboston6.emuseum.com/objects/24523/night-attack-on-the-sanjo-palace-from-the-illustrated-scrol; detail at https://commons.wikimedia.org/wiki/File:Heiji_Monogatari_Emaki_-_Sanjo_scroll_part_5.jpg). Take every billow of smoke rimmed by its own flame, with the dark inside the billow: fire drawn in cuts.
   - The Kuwait oil fires, 1991 (https://commons.wikimedia.org/wiki/File:Operation_Desert_Storm_22.jpg). Take the ratio: flame only at the foot, the black column 10-20 times taller, and a hard change from flame to black.

   What it changes: the drawing's emission comes from **burn** (the reaction), not from temperature alone.
2. **Ember Plates.** Hot gas that isn't burning glows the way a cooling crust does: large bright plates parted by dark cracks that widen as it cools, until only a few plates still glow. It is the Lit Seam's negative: bright plates and dark seams.

   References:
   - Edgerton's Rapatronic photographs (https://en.wikipedia.org/wiki/Rope_trick_effect, Tumbler-Snapper 1952). Take the early fireball's skin: 5-9 big mottled cells across the ball, not fine noise.
   - Lava lakes (https://en.wikipedia.org/wiki/Lava_lake). Take crust plates separated by glowing cracks, and the cracks dimming as the crust thickens.

   What it changes: the glow comes from temperature, with its texture in plates several blocks across carried by the gas's grain, and dark cracks that grow as T⁴ cooling takes it down.
3. **Fire Told by Its Light** (the strange one). The flame itself is almost not drawn: a white-hot thread of FIRE 0-1 a block or two wide, nothing more. The fire's light carries the scene: smoke lit orange from inside, the ground lit in bands, machines in silhouette against it. A forest fire would read as a burning world with a few white threads in it. Real flame does this (hydrogen burns nearly invisibly; a night fire is mostly what it lights).

   Reference: Turner, *The Burning of the Houses of Lords and Commons*, 1834 (https://en.wikipedia.org/wiki/The_Burning_of_the_Houses_of_Lords_and_Commons). Take the fire's glory being in the lit smoke and the river, not in the flames.

   What it changes: the light readback becomes the main effect. The risks:
   - it fails "blockout first" at 8 m a pixel (light is weak on sky);
   - it leans on the light pass, which is the softest thing in the game.

### Recommendation
Take **1 and 2 together, as the medium's two states, with 3's light as their reach.**
- **Burning gas** (burn > 0) draws as the Lit Seam: dark laced with bright, plus a pocket.
- **Hot gas that isn't burning** (nuclear products, rock vapour, antimatter and ion plasma, the shield, the crater's lining) draws as Ember Plates: bright, cracking into dark.

Why this split:
- The two map one to one onto the proposal's two new quantities. It costs a branch in the drawing, not a new system.
- It makes the kinds legible at a glance: chemical fire looks dirty and alive; nuclear and kinetic heat look like cooling matter.
- It kills the bullseye, which is the one shape every fire in every game has.

From 3, keep this: at far zoom the fire's light on the ground and on the underside of its own smoke is what tells a player "fire". So the light is part of the fire's design, not a decoration.

### Style choices
**Value**
1. **Two states.** Cells with burn ≥ 0.1 draw as seams: FIRE 1 where burn ≥ 0.75, FIRE 2 from 0.5, FIRE 3 from 0.3, FIRE 4 only as a seam's 1-block lip. Hot gas without burn draws as plates by temperature: FIRE 5 from 800 K (the Draper point), 4 from 1000 K, 3 from 1300 K, 2 from 1700 K, 1 from 2300 K. FIRE 0 is for the first 0.2 s of a charge, a stagnation point and a crack opening, nothing else. Check: in any frame after 0.2 s, FIRE 0 covers ≤ 2% of a fire's area.
2. **Area budget.** Among a fire's lit blocks: FIRE 0-1 ≤ 12%, FIRE 2-3 the body, FIRE 4 ≤ 10%. There is always a darker frame round it.
3. **No sky-value areas.** Work out the sky's value where the fire is. A step within ±15 of it (on today's air: FIRE 4, FIRE 7, SOOT 0, PLASMA 3, ION 5) appears only as a seam ≤ 2 blocks wide, never as a patch wider than 3 blocks. Every flame edge against air passes through a frame block darker than the sky by 30 or more (FIRE 5 or SOOT's dark end), at least 1 block thick. In space this frame is optional.
4. **No bullseye.** Plot a fire's step against distance from its centre. It must not show two or more closed nested rings. The hottest region of a chemical fireball sits in its lower third (the inflow), not at its centre.
5. **No leopard.** The darks inside a lit body come as cracks or a roof: connected shapes at least 3 blocks long. Never isolated 1-2 block holes spread evenly.

**Shape, by zoom** (all in screen pixels, so it holds from 0.5 to 8 m a pixel)
6. A flame narrower than 2 px at the zoom is not drawn as flame. It is one lit block plus its light. No 1-px flame, seam or tongue anywhere (art-style §1, "thin lines").
7. Seams are 2-4 px wide. Plates are ≥ 4 px across. On cooling, cracks start 1 px and widen to 3 or more.
8. **Far-zoom check.** Shrink a frame 8x. The fire's brightest coarse cell must be FIRE 3 or brighter, and its frame must still be darker than the sky. If seams average away, the pocket or plates carry it.
9. **Tongues.** Neighbouring tongues differ in height by ≥ 25%, and the tallest is at least 1.5 times the median. No comb. A tongue's tip breaks off as a flamelet that goes dark within 1-2 of its own lengths, never fading through transparency.
10. **Step edges.** Hard palette steps (art-style §1), broken by the carried grain in patches 3-6 blocks across that move with the gas. Never block-by-block static (12 Dec). Soot round and over flame follows the smoke's rules: smooth inside, no bands (12 Dec).

**Motion**
11. Nothing re-rolls. Shape and brightness change only by the gas moving and cooling. Any flicker comes from puffing at f ≈ 1.5/√D Hz (D the flame's base width in metres; pool-fire fits: https://arxiv.org/pdf/1803.10400, Malalasekera et al. 1996 give 1.68). That gives 0.6 Hz for the furnace's 6 m grate and 0.5 Hz for an 8 m burning patch. The cap is 3 Hz for anything over 2 px.
12. **Fast in, slow out, in a fixed order.** A fireball reaches 80% of its size within 0.3 s (on the lever: `fire_size`, `fire_life`). The roof goes dark first, the seams thin next, and the pocket goes last. Plates crack from the edge in.
13. Inside a big fire, roll and churn follow the smoke's 10 Dec pace (slow and heavy). Flame licks faster than its smoke only at its foot.

**Meeting smoke, ground and light**
14. **Flame under its soot** (Kuwait). Flame is at most a fifth of a steady fire's visible height; its smoke is the rest. Tips go straight from FIRE 3 to FIRE 5 to SOOT.
15. **Soot lit from inside.** Within 1-3 blocks of burn, soot shifts one or two SOOT steps warmer (toward FIRE 6). The soot roof's underside is lit warm; its top keeps the sky light. Never a halo shape (9 Dec).
16. **Rooted in the ground.** A ground fire sits on the top cells with no gap. Burnt top cells turn SOOT-dark and stay at least 120 s. Embers are FIRE 4-5 on 1-2 top cells, cooling over 20-60 s. Flame is never drawn over rock below the surface line.
17. **Lights.** Each coarse cell's burn lights the world in the fire's own palette step 2 (FIRE, PLASMA or ION). The light's reach is 2-3 times the flame's height. Its brightness is smoothed over ≥ 0.15 s. It lands on blocks, never on sky (devices answers choice 54, extended).
18. **Vacuum.** Nothing burns, so there are no seams. Glow plates cool to dark within 0.5 s times the lever factor. No FIRE-coloured smoke shapes linger (14 Dec).

**Per kind and use**
19. **Conventional:** Lit Seam with the pocket and a soot roof. On the lever, a second breath: 0.3-0.6 s after the first, the seams flare once as air is drawn in.
20. **Nuclear:** plates, 5-9 across the ball, then cracks. The glow retreats into the vortex ring's two lobes (in the cross-section a ring is two lobes either side of the stem). It is held longest on the lobes' inner undersides, then fades into smoke with a FIRE 5 tint of at most an eighth (12 Dec desaturation). No scattered red flecks.
21. **Kinetic:** white plates for 0.1-0.3 s (rock vapour), then DUST. The melt flies as solid sparks with trails ≥ 2 px. The crater's lining glows (choice 26).
22. **Antimatter:** PLASMA plates at half the nuclear life, with no soot. Against air they jump from PLASMA 2 to PLASMA 5 (choice 3).
23. **Ion:** ION plates at the beam's foot only, broken and many-directional against the beam's straight edges (9 Dec).
24. **Fissure:** the cracks are literal seams in the ground: their lining glows, with tongues licking out only where gas vents.
25. **Burning ground and forests:** a front of uneven tongues (choice 9), and smoke 5-20 times the flame's height.
26. **Furnace:** a pocket in the grate with one dominant tongue and uneven others. The chimney's spit is a fluid tongue that ends in soot.
27. **Cutters:** a flash 1-2 blocks of FIRE 1 for ≤ 0.3 s, on at most one cut in eight. At ≥ 2 m a pixel it is light only (choice 6).
28. **Thrusters:** an ordered core of 2-4 shock diamonds (FIRE 1-2, each ≥ 2 px) inside a ragged fluid sheath. The number of diamonds shows thrust: order against chaos, as the beam.
29. **Flung fire:** solid pieces, each shedding a fluid trail ≥ 2 px wide that is gone within 3-6 piece lengths.

### Ideas for the cinematic critic
- **The second breath** (choice 19): a conventional blast flares twice, and the second flare lights its own soot roof from below.
- **The nuclear stare.** Long after the flash, two embers glow in the cap's lobes like eyes, the last heat in the sky. It is the cross-section's own image.
- **The forest front at night.** A line of uneven tongues under a black wall. The swarm working above it is lit from below in FIRE 2 and silhouetted against the smoke.
- **The furnace's first flame as the last beat of waking.** The Accumulator's own fire lights the crater's smoke from inside. The machine stands against its own glow: the dark it lit up in (cinematic finding 5).

### Answers to the critics (the Accumulator's entry)
**Cinematic 1, art 3: how a fresh pit reads.** Neither the lens nor a rim alone. Four things together:
- **Open cells are air.** They hold the impact's smoke as a bowl of gas lit from below.
- **The lining glows.** The cut surface's top 1-2 cells are Ember Plates: FIRE 3 at 0 s, 4 by 10 s, 5 by 30 s, then a scorch one SOOT step darker than the old ground that stays.
- **The rim is raised.** Ejecta above the old line, in rubble grain.
- **Rock beyond the lining stays dark.** The lens is light reaching deep into the slice's rock and reads as an X-ray. Rock more than 2 cells from open air takes at most a quarter of any light (art-style §2, "light never shines through rock", read strictly).

The machine then climbs out of a glowing, smoking bowl, which is legible from 0.4 to 4 m a pixel.

**Cinematic 2, art 1: how the shell fails, and its plates.** A seed pod splits along its seams (dehiscence, https://en.wikipedia.org/wiki/Dehiscence_(botany)).
1. **Seams.** Over 2-4 frames, 4-6 seams run up the shell from its foot, glowing FIRE 0, and the strike's fluid fire jets out of each seam first.
2. **Petals.** The shell peels outward as petals.
3. **Slabs.** The petals break into the 12-20 slabs of 4-8 m. Tie their flight to the shell's: each slab trails a fluid fire trail as on the ATV-1 break-up (https://commons.wikimedia.org/wiki/File:Jules_Verne_Automated_Transfer_Vehicle_re-enters_Earth%27s_atmosphere.jpg).
4. **Cooling.** The slabs cool edge-first: the rims go FIRE 4, then 5, while their middles hold FIRE 3 longest, over 3-6 s, then SOOT.
5. **At rest.** They lie on the real crater floor and rim, smoking while they are FIRE 3 or hotter, and stay at least 120 s.

The strike's fireball covers the swap from package to machine.

**Art 2: trail and sheath.** Both.
- **The sheath is the shock layer.** A cap 3-6 blocks thick, continuous with the shield (no gap). FIRE 0-1 only at the stagnation point at its lowest 2-4 blocks, FIRE 2 across, FIRE 3 at the shoulders, steady (choice 11).
- **The wake, in air.** A world-space fluid flame source along the path covered since the last frame, shed from the shoulders: 3-6 px wide at 0.9 m a pixel at its start, FIRE 2 to 5 within 2-3 package lengths, then smoke.
  - Two ropes are allowed (Chelyabinsk's trail split into two vortices: https://planetary.org/space-images/the-chelyabinsk-bolides-trail), but continuous and uneven, never beads.
- **In vacuum.** No wake fire. A sparse spray of glowing chips, each a 1-2 block head with a ≤ 3 block streak.

**Art 4: leg widths** (outside fire). Benjamin's later 17 Dec rulings (snakes, harvestman: "long thin legs") outrank choice 40r. Keep them thin, but the waist is at least 3.5 m, so ≥ 4 px at 0.9 m a pixel and never a 2-px hose.

### Confidence
Medium. It rests on:
- the devlog stills (JPEG, measured with Rec.601 luminance against sampled sky);
- my own block mock, not the game: no fluid fire exists yet to film;
- the critics' frames.

The value table (choice 3) is high-confidence. The seam and plate thresholds want tuning on stage 1's test bench. Film the bench at 0.5, 2 and 8 m a pixel, in air and in vacuum, and run the three tests on it.
