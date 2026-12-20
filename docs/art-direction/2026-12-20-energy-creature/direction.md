## Art director: the energy creature (mother, relays, umbilicals, runners, hatcheries, densities)

**The obvious version:** one big glowing jellyfish blob above the swarm whose brightness is the charge and whose size is the capacity. Smooth glowing cables run from it to small blobs over each Accumulator, with dots sliding along them. Each tier is the same body with a different tint, and on a big planet the whole thing closes into a halo. Nothing is built yet, but the proposal leans this way in three places:
- "Its size is its capacity" plus "engorged when full" puts both numbers on one measure. A big creature could then be big because it holds a lot or because it is full, and the player can't tell which.
- "Pulses of light travel along them" describes dots sliding on a cable.
- "Closes into a ring" runs into the 14 Dec ruling against rings and even spacing, and into habit 17 (the reticle).

My own first mock was this obvious version (below).

**Defaults spotted** (in my mocks, out/critic-tmp/director-energy-creature/):
- **New, 27: the bunting.** A row of bulbs hanging from a line, each one flat and saturated in its own colour, like party bunting or candy (v2-game-6m.png, all four creatures). Do instead: the energy shows through the skin as a core, and bone and skin are at least 55% of the area.
- **New, 28: the candy corn.** Every sac carries the same stack of colour bands (m1-engorged.png). This is habit 9 in rainbow. Do instead: each density takes whole sacs, as regions, with at most one split sac at each boundary.
- **New, 29: one size for two numbers.** Capacity and fill both drawn as size. Do instead: hard parts that never change size measure capacity, and the soft swelling under them measures fill.
- **Habit 6, dark on dark:** the black-hole sacs disappear. In v2-blur.png and v2-3col.png the void sacs leave a hole in the creature.

**Readability at game size.** I mocked the mother at 1 m blocks (8 sacs, about 800 m long), box-filtered it to 6 m a pixel, and pasted it over ships-wide-600s.jpg (out/critic-tmp/director-energy-creature/v2-*.png).
- **Silhouette:** the gauge reads by shape alone. Engorged is a bunch of grapes; anemic is a row of hanging drapes. That holds in solid black, blurred, and cut to three colours.
- **Size:** a first mother of 400 m was only 66 × 11 px against a swarm band about 820 px long, a caterpillar no one would notice. At about 800 m it is 139 × 35 px and holds its own.
- **Light, engorged:** median luminance 154 (sky 9, swarm band 46). At full it is the brightest thing in the sky.
- **Light, anemic:** median 68. It nearly vanishes when blurred. The empty state, which is the common one early (the dev planet sat at 9 of 50,000 E), needs more presence. Choice 4 covers it.
- **Three colours:** every density falls into one class with the swarm band. Hue never survives the cut, so each density needs a shape or a motion of its own (choice 9), not just a tint.
- **Planet seen whole:** about 100 m a pixel. The 800 m mother is 8 × 3 px; relays and umbilicals are under a pixel.

### Three directions
1. **The Colony** (the siphonophore taken literally). Bone cormidia are budded from one growth zone along a stem, each a gastrozooid sac. Relays are cormidia that broke away and stay tethered. Runners are eudoxids: real calycophoran colonies shed whole end-cormidia that live on their own.
   - Refs: https://en.wikipedia.org/wiki/Praya_dubia (budding order, a tapering colony); https://www.biorxiv.org/content/10.1101/2024.07.15.603641.full.pdf (eudoxid release at a muscular detachment ring: the runner's departure); https://en.wikipedia.org/wiki/Portuguese_man_o%27_war (an asymmetric float).
   - What it changes: the parts get a real logic of budding and shedding. Weak on its own: jelly has no yardstick for fullness.
2. **Scute and Lymph** (tick and lymphatics). Each sac is a tick's alloscutum under a hard scute that never grows. A real tick's scutum stays fixed while the soft body swells 10 to 100 times by volume. Umbilicals are lymph vessels: chambers between one-way valves, each squeezing in turn. Relays are bean-shaped nodes.
   - Refs: https://cob.silverchair.com/jeb/article/213/16/2820/9885/Cuticular-plasticization-in-the-tick-Amblyomma and https://www.sciencedirect.com/ (cuticle unfolds and grows while the scutum stays put); https://pmc.ncbi.nlm.nih.gov/articles/PMC5063934 (lymphangions, valves, contraction in sequence: the pulse is a squeeze passed from valve to valve, not a sliding dot).
   - What it changes: fixes default 29 and gives a pulse that is a motion, not a sprite.
3. **Physarum Sky** (the strange one). There is no separate mother body. The creature is a plasmodium of veins across the sky. The mother is its fattest fan, and the relays are the "food" nodes over the Accumulators. Tubes thicken where power flows and wither where it doesn't, and their flow sloshes back and forth. When empty it pulls back to thin veins and leaves dry trails where it was.
   - Refs: https://pubmed.ncbi.nlm.nih.gov/20093467/ (Tero 2010, the Tokyo rail network); https://www.scientificamerican.com/blog/observations/slime-mold-validates-efficiency-of-tokyo-rail-network/ (tube width follows flow).
   - What it changes: distribution becomes the creature itself. The risk is a continuous web that reads as a limb of the swarm (13 Dec) and as a lattice (14 Dec).

### Recommendation
**The Engorged Colony.** This is Direction 1's grammar (budding, shed runners) built from Direction 2's anatomy (fixed scutes over swelling sacs, lymph umbilicals), with one rule taken from Direction 3: an umbilical's thickness follows its flow.
- It keeps the siphonophore Benjamin picked.
- It separates capacity (scute count and length) from fill (sac girth), which the proposal's wording blurs.
- It carries on the approved plate-island fill (16 Dec).
- The cross-section helps: the slice is one-dimensional around the planet, so the network is a chain along the arc and can never become a lattice.

On the cellular ruling: the creature is a machine above the swarm, like the Accumulator, not part of it. It touches the swarm only through couriers, which are separate machines in winding strands.

### Style choices
**Mother**
1. **Scutes:** bone plates, 8 blocks thick, with a lit top row of BONE_L (luminance 140 or more). Each scute is 30-130 m long and never changes size. Capacity = the scute count. New scutes bud at one end only, so sizes taper from old to young. Neighbours differ by at least 15%.
2. **The stem sags under weight.** Engorged, it bows down at least 10% of its length between its ends; anemic, it lies flat or arches up. The heaviest sacs sit at the low point.
3. **Engorged:** sacs as deep as about 1.4 × their scute, round and taut. Neighbouring sacs press flat where they touch. The plates are islands. Energy shows as a core about 25% of the sac, high and offset. The body is in step 3-4, and the dark is against the plates. Saturated pixels are at most 45% of the creature's area (the bunting check).
4. **Anemic:** sacs become slack, wrinkled drapes about 0.95 × scute deep but under 40% as wide. Their lengths differ by 25% or more (no comb, no teeth). The plates overlap. The skin sits at least 50 over the sky's luminance, and the scute rims stay lit. The vertebrae of the stem show through.
5. **Starving motion:** sacs gasp in and out unevenly at 0.1-0.2 Hz. The hatcheries pucker shut.
6. **Fill order:** dense power fills the lowest sacs first. At any fill the creature reads as "these full, one swelling, the rest slack" (carried over from the 16 Dec choice 7).
7. **Altitude and scale:** sac bottoms stay at least 60 m above the top of the swarm band. The mother is at least 300 m long at start and grows to about 2.4 km. Its light (emitter) lights the swarm's top surface in the weighted mix of its densities, with strength proportional to fill.

**Densities** (palettes from 17 Dec choice 2). Each density has a colour, a motion and a far read:
8. **Mixed densities settle by weight.** Each density fills whole sacs in proportion to its share, densest lowest. Each boundary is one split sac with a 1-block meniscus. A creature shows 4 split sacs at most. The share is a picture taken from recent production by source; the sim stays one store.
9. The five densities:

| Density | Palette | Motion and look | Far read |
|---|---|---|---|
| Furnace | FIRE 3-5 with SOOT flecks | Slow convection rolls; a FIRE drop falls from a sac every 5-20 s and dies as a spark | Dull orange |
| Fission | CRIT | Sacs wear a CRIT haze 2-3 blocks outside the skin; a slow aperture-like flicker of the core | Green with a halo 1 px wider than the sac at 6 m a pixel |
| Fusion | HALO | One flare at random every 8-30 s pushes the skin out 2-4 blocks for 0.5 s | Pink, the brightest per area |
| Antimatter | PLASMA | 1-3 white points a second at the skin, now and then leaving a 1-block bite (barely tamed, 18 Dec) | Violet with blinking points |
| Black hole | Contents darker than the sky, hiding the stars behind | A lopsided ION 2 crescent on one side, at least 15% of the sac's width at its thickest (at least 1 px at 6 m a pixel, Luminet); these sacs hang 1.3 × deeper | A dark sag with a blue crescent |

   The black hole's light that darkens is wanted, but it needs negative light in the light pass. Check the pass before building it.

   The swarm's colour (the player's choice, phosphor green by default) appears only on the hatchery lamps. That keeps the creature marked as the swarm's, and keeps CRIT clear of it.

**Relays**
10. One relay over each Accumulator, at the mother's altitude: 1-2 scutes, 40-140 m by that Accumulator's output, its sacs in its source's density. Its fill is its own Accumulator's state: burning means swollen; starved or asleep means slack.
11. Extra relays bud over the swarm wherever a node is more than about 3-5 km away along the arc. Their spacing varies at least 30%.

**Umbilicals**
12. Tangential arcs at altitude, never dipping into the swarm band. Radial lines stay the haulers' (matter goes radially, power goes around).
13. **Thickness by flow:** 6 m when idle, up to 12 m when flowing (at least 1 px at 6 m a pixel). Built of chambers 40-80 m long, uneven, with a bone valve knot 2 blocks wider at each joint. Between relays they sag toward the planet.
14. **Pulses are squeezes:** a lit bolus in its source's colour is passed from valve to valve. The bolus is 1.6 × the umbilical's width and travels about 250 m/s on average. The number of pulses follows the flow; a mixed line carries beads of several colours in proportion.
15. **The closed ring** only forms when the swarm covers the whole planet. It varies ±150 m in altitude and sags between nodes, so that seen whole it reads as a beaded necklace, never a circle.

**Runners**
16. A eudoxid: one scute, one sac, and a jet bell. 10-20 m long, flying 200-400 m/s, with a 4-8 block wake in its colour. It slackens as it delivers and folds back into the nearest relay.

**Hatcheries**
17. Puckered bone pores at the stem joints, never on sacs: 1 for every 3 scutes, spaced unevenly. Each has a lamp in the swarm's colour. Couriers drop from them in winding strands (14 Dec). The pores close as the reserve empties.

**By zoom**
18. **At 0.5 m a pixel:** plates, valves, every density's own motion, couriers leaving.
19. **At 2 m a pixel:** sacs 20-65 px, plate islands, valves 3-6 px, runners 5-10 px.
20. **At 6 m a pixel:** grapes against drapes, colour regions, the umbilical 1-2 px with beads 2-3 px, runners as sparks.
21. **Planet seen whole:** farview draws the mother as its light, sized by fill, with at least a 3 × 3 px core. Relays are 1-2 px lights in their density. An umbilical is a quarter-opacity 1 px thread only where it flows, with its pulses as moving 1 px lights.

### Ideas for the cinematic critic
- **The heavy drop:** when a new density first arrives, one bolus crosses the umbilicals and enters the mother. It then sinks down through the lighter sacs into the lowest. Density, shown literally.
- **A relay is laid:** when an Accumulator finishes its startup, a runner leaves the mother and spins the umbilical behind it like a dragline. The relay swells when the first courier strand rises into it.
- **Brownout:** sacs collapse from the high end down, and the hatcheries shut one by one. The last light is a pool in the lowest sac, then it goes out. The swarm below loses its glow.
- **A big spend:** a wave of squeezes runs outward toward the demand, and the mother visibly shrinks.
- **The ring closes:** the last umbilical joins, and one pulse runs the whole way round the planet.
- **Budding:** at overflow, a bone knot at the young end splits and a new scute unfolds over a sac that is still shut.

### Confidence
**Medium.**
- It rests on two Python mocks tested at 6 m a pixel over the real frame, with silhouette, blur and three-colour cuts (out/critic-tmp/director-energy-creature/v2-game-6m.png, v2-sil.png, v2-blur.png, v2-3col.png, v2-1m-late.png).
- The machine viewer can't draw this creature, so nothing here is drawn with the game's own code.
- The 100 m a pixel planet view is worked out by calculation, not filmed.
- The black hole's light that darkens depends on whether the light pass can take negative light, which I haven't checked.

Sources:
- [Praya dubia](https://en.wikipedia.org/wiki/Praya_dubia)
- [Eudoxid release (bioRxiv 2024)](https://www.biorxiv.org/content/10.1101/2024.07.15.603641.full.pdf)
- [Portuguese man o' war](https://en.wikipedia.org/wiki/Portuguese_man_o%27_war)
- [Tick cuticle plasticization, JEB](https://cob.silverchair.com/jeb/article/213/16/2820/9885/Cuticular-plasticization-in-the-tick-Amblyomma)
- [Lymphangion pumping, PMC5063934](https://pmc.ncbi.nlm.nih.gov/articles/PMC5063934)
- [Tero et al. 2010](https://pubmed.ncbi.nlm.nih.gov/20093467/)
- [Scientific American on Physarum](https://www.scientificamerican.com/blog/observations/slime-mold-validates-efficiency-of-tokyo-rail-network/)
