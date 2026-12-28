## Art director: the whole unit set, and the look of Normal, Elite and Overclocked

**The obvious version:** Each new unit would come out as a grey armoured box doing its job literally: a tracked rototiller pulling neat furrows, a sapper reskin trailing straight drill lines, a mob of today's courier specks, a radar truck sending out ring pulses, a hospital ship with green healing beams, a tank with a straw, blue solar panels, a giant yellow bulldozer, a T4-phage lander, a UFO tractor beam, a Dune worm with a purple swirl for a mouth. Tiers would be the same sprite tinted gold (Elite) and red (Overclocked). Nothing is built yet, but the built specialists already lean this way. They are all one grey: units.rs:91-104 paints armour 0.27, sinew 0.11 and bone 0.37 on every unit, with only the swarm-colour lamps for hue. That is the grey flat look Benjamin rejected on 20 Dec.

**Defaults spotted:**
- Habit 4 (one mid-grey everywhere): the built sapper, tunneler, heat sink, forester and abductor (units.rs armour/sinew/bone). They need a material pass (game/src/parts.rs palettes) before any tier mark will read.
- Habit 16 (the tinted swap): the default tier idea. This direction replaces it.
- New, for habits.md:
  - **27. The healing glyph.** Crosses, plus signs, green sparkles for repair. Instead: real welding (white-yellow arc, falling FIRE sparks, scrap knocked off).
  - **28. The portal swirl.** A spiral disc for a wormhole. Instead: a lopsided lensing hole held from one side (E1, habit 17).
  - **29. The blue solar panel.** Instead: polished mirror steel that shows the sky and ground around it, glinting in turns.
  - **30. The sonar ring.** Concentric outline circles for a wave. Instead: the ground's own blocks jolting and dust leaping off the surface along the front.

**Readability at game size:** I mocked a Tiller in blocks at 30x14 in all three tiers and shrank it to 1, 2, 4 and 8 m a pixel, with a black-fill silhouette and a three-colour cut. The pictures are out/critic-tmp/director-unit-set/tiers.png and tiers2.png.
- A brass trim on the Elite fell into the rust band. It vanished in the three-colour cut and was barely visible in the black fill.
- A 3x2-block Overclocked core averaged into grey at 4 m a pixel.
- What fixed both:
  - an Elite armour that raises the crown by 2-3 blocks with a STEEL 0 top row;
  - an Overclocked core of at least 4x4 blocks, which still holds a pale off-centre pixel at 4 m a pixel.
- At 8 m a pixel every hull is mush. Far reads must come from what the unit does to the world (spoil arcs, dust lines, columns of traffic) and from its emitted light, never from hull detail.

### The tier language (every unit, built ones included)

**Normal:** the unit's own livery, weathered to age 3 (ship redesign choice 10: chips, rust streaks, oil under fittings, a dust tide band), with one swarm-colour lamp group.

**Elite, "the Forge refit":** reworked, not cleaned.
1. **New armour.** It raises the crown line (or the leading edge on flat units) by at least 2 blocks over at least 40% of the length; 1 block on units under 6 m. It must show in the black-fill test.
2. **A lit lip.** The new armour's top row is STEEL 0, at least 40 brighter than the body under it.
3. **Patchwork.** 30-50% of plates are fresh PRIMER refit plates among the weathered livery. BRASS collars at joints and a rivet every 4 blocks along the refit seams.
4. **Lamps doubled.** A second lamp group in the swarm's colour, at least 4 blocks from the first.
5. **The fix shows.** Each unit's weakness fix is a visible part (per unit, below).
6. **Steadier motion.** Same moves, less idle wobble, cleaner recoveries.

**Overclocked, "the Accelerator's graft":** barely tamed, as the exotic family.
1. **One graft.** It sits off the axis of symmetry: a wet organ of plates and sacs of at least 4x4 blocks (3x3 under 15 m). It breaks the silhouette by at least 2 blocks.
   - Its core carries the unit's top value (E6) in a new **VAT** palette: 220,255,235 / 150,235,190 / VERDI 0. That is the Evolutionary Accelerator's vat fluid (homeworld.rs:1195), so home and field share one colour. A new palette is game-wide, so it is **[needs Benjamin]**.
   - VAT's hue must stay at least 45° from the sapper's CRIT green.
2. **Its light works.** The graft's light goes through the light pass and lights the hull and ground within 6-10 m.
3. **TEMPER bloom.** Hull blocks within 4-12 blocks of the graft take TEMPER steps (straw nearest, blue outermost), with a ragged stepped edge.
4. **Joined up.** 1-2 sag filaments run from the graft to the working part (claws, blade, proboscis): a connected system (17 Dec).
5. **Erratic motion.**
   - Surges of 1.5-2.5x speed for 0.5-2 s, at seeded random gaps of 4-15 s (E8: never periodic).
   - Then a stall with a 1-block shudder at 2-4 Hz. It must be motion, never a shimmer (4 Dec ruling).
   - The work effect overshoots: more throw, more heave.
6. **The takeover.** The first time it appears in a run, a rope of couriers carries a VAT pod down from the mother swarm (nothing from nowhere). The pod clamps on and sinks in, TEMPER spreads over 2-3 s, the unit convulses, then makes its first surge.
7. **Far read at 8 m a pixel:** a VAT pixel off the unit's centre, flickering irregularly.

**The built units:**
- **Normal:** a livery each from parts.rs.
  - Sapper: OIL-black, CRIT stains.
  - Tunneler: RUST with a bare STEEL drill.
  - Heat sink: blued steel (TEMPER 4) with frost-white fins. TEMPER here is a material, not the Overclocked bloom.
  - Forester: PRIMER with bone.
  - Abductor: black with bone stripes.
  - Hauler: Goliath-style black with bone stripes on the crown.
- **Elite** follows rules 1-6. The fixes:
  - tunneler: a second drill ring;
  - heat sink: twice the fins;
  - abductor: a carapace over the legs.
- **Overclocked graft placements:**
  - Cutter (GORGER): the belly grows +1 cell and glows VAT; a gorged flock reads as glowing specks.
  - Accumulator (GLUTTON): on a hip, with a glass trail behind its feet.
  - Tunneler (HYDRA): behind the drill cone, which splits.
  - Heat sink (LEECH): on the radiator.
  - Forester (WILDFIRE): on the torch arm.
  - Abductor (THRALL): under the body, where catches are rebuilt.
- The Accumulator's power devices stay its own ladder. Tiers sit on top of them.

### The unbuilt units (one recommendation each, a strange alternative only where it earns its place)

**TILLER, "the Mole-cricket plough"** (references: https://en.wikipedia.org/wiki/Mole_cricket, the toothed shovel forelegs and a dust-caked shield; out/art-refs/unit-set/Mole_cricket.png).
1. **Size:** 28x11 blocks. A domed shield 12 wide by 9 tall at the front, over two toothed shovel claws (6x5, 4 teeth each). Behind it, 4 stepped back plates, each 1 block lower than the one in front.
2. **Materials:**
   - shield PRIMER, back RUST;
   - claws bare STEEL with TEMPER straw at the tips;
   - the top 1-2 rows caked in the dug ground's own dust colours, with OIL between the teeth.
   - The shield must stay a step lighter than the back (three-colour test).
3. **Lamp:** one 2x1 swarm-colour slit under the shield's lip. No head.
4. **Motion:**
   - It works with the shield at ground level and the back raised.
   - The claws scoop unevenly, left and right, every 0.6-0.9 s.
   - It worries one spot for 3-8 s, then lurches 4-10 m along the deposit's outline. Never a straight pass. The back plates trail by 1 block each.
5. **Spoil:** thrown over its shoulder in clumps of 3-8 blocks of the rock's own colours, landing 15-25 m behind (`spectacle_tiller`). It leaves real ruts and hummocks.
6. **Far read at 8 m a pixel:** a dark lump of 3-4 px with an arc of rubble pixels and a near-grey dust plume (habit 24 rules apply).
7. **Elite fix:** a seam-follower snout under the claws.
8. **RAMPAGE:** the claws throw boulders 2-3x as far, into craft.

**FRACKER, "the Lichtenberg squid"** (references: https://en.wikipedia.org/wiki/Lichtenberg_figure, branching discharge seen inside a clear block, which fits our cross-section; game/src/fissure.rs, the sulphur-yellow explosive and its fuse run).
1. **Body:** a 12x20 burrower with a 6-block drill nose and 6-10 tentacles coiled round a spool belly.
2. **Materials:** OIL blue-black hull. Yellow explosive stains streak down from the tentacle ports, in FIRE's pale steps used as a stain.
3. **Underground:**
   - Tentacles creep out sideways, 2 blocks thick, each forking 1-2 times; neighbours differ in length by at least 25% (habit 22).
   - They are lit only along their open cracks, as fissures are.
4. **The climb out:** it backs up its bore and stands on the surface with emptied hose stubs hanging 3-6 blocks.
5. **The detonation:** 1 s with every tentacle pulsing full, then the fuse runs outward. The ground heaves in ridges along each tentacle and slumps.
6. **Far read:** a branching tree of dust curtains written across the surface.
7. **Reload:** a hauler or courier rope brings the new tentacles.
8. **Elite fix:** a heavier nose cone of hardened STEEL.
9. **CREEP:** slow slump waves keep rolling outward, still lit along the old tentacle lines.

**EXPRESS COURIERS, "the swift stream"** (references: chimney swifts funnelling into a roost, https://www.allaboutbirds.org/guide/Chimney_Swift and https://www.audubon.org/magazine/10-fun-facts-about-chimney-swift).
1. **Each courier:** a 4x2 dart with 2-block swept wings, bare STEEL with one lamp. Loaded, it carries a 2x2 block of the ground's own material under it (4x3).
2. **The stream:** it comes down as a narrowing corkscrew funnel over the hot spot, peels off in ropes to the waiting batches, and goes up as a packed straight column, loaded and slower.
3. **The read:** two-way traffic. A dark spiral going down, a fat column the colour of ore going up.
4. **Far read:** a funnel-and-column of specks standing over the hot flock. The spike is visible from orbit.
5. **Elite fix:** the column bends to drop straight into a cargo ship.
6. **THROAT:** the funnel fuses into a dark mouth 20-40 m across, edged in VAT. It inhales strays.

**DOWSER, "the Anvil-head"** (references: vibroseis plate and reaction mass, https://www.usgs.gov/index.php/media/images/vibroseis-truck-yellowstone-national-park).
1. **Body:** a 22x16 walker carrying a 9x7 anvil head on a 3-segment neck. BRASS head with VERDI in its recesses, RUST legs.
2. **The strike:** it rears 15-18 m and slams its whole forebody down. The ground under the head sinks 1-2 blocks.
3. **The wave:** never outline rings (habit 30). A half-shell of ground blocks jolts 1 block and settles. Dust leaps from the surface along the front.
4. **The fog:** it peels back with a lobed front, further in hard rock than in soft, as seismic speed follows the rock. Each strike reaches further.
5. **Elite fix:** a listening ear plate behind the head (hears Hearts). A Heart found answers with a pulse of its own light.
6. **ECHO:** one slam lifts the whole fog, and every defence's lamps swing to it.
7. **The strange one, "the Bell":** a hung bronze bell 12 wide, VERDI-streaked. It is lowered onto the ground and struck; it shivers 1 block for 2 s, flashing brass. It would be unforgettable in materials, but a bell is a closed curve, so there is a risk it reads as a glyph.

**TENDER, "the cleaning station"** (references: https://en.wikipedia.org/wiki/Cleaner_wrasse; real welding).
1. **Hull:** 36x14, hanging low. 8-16 belly hatches in an uneven comb, each holding a 2x1 bone mite with a lamp.
2. **The mites:** they hop to cutters and weld with lasers 1 block wide and 2-4 long. White-yellow arc, FIRE sparks falling, a scrap block knocked off. No glyphs (habit 27).
3. **The gauge:** belly sacs in the swarm's current cell colour deflate as it hands out energy.
4. **Wear and heat:** its radiator fins climb the TEMPER steps as it drains heat; it vents near-grey exhaust and its scrap hopper fills.
5. **Elite fix:** a heavy-hull cradle arm (a library Clamp, 3x scale).
6. **SURGEON:** mites bolt wreck parts onto cutters. The grafts fail in showers of sparks and falling cutters.

**SIPHON, "the proboscis"** (references: https://en.wikipedia.org/wiki/Mosquito, the sheathed feeding fascicle).
1. **Body:** 40x18 abdomen of tank shells, swelling as it fills (habit 9).
2. **Proboscis:** 3-4 wide, in overlapping sheath plates of 8-12 blocks, bending at every joint. No rigid bar.
3. **Peristalsis:** bulges of the fluid's colour travel up it every 1-2 s.
4. **Over gas:** the tip opens into a 3-lobed grille, and fluid smoke and haze stream visibly into it.
5. **Materials:** blue-black with an OIL_SHEEN lip.
6. **Elite:** two proboscises.
7. **LUNG:** gill-slits along the abdomen; wind drawn in hard enough to fling cutters.
8. **The strange one, "the Waterspout"** (https://en.wikipedia.org/wiki/Waterspout): no straw. A rotor body spins a spout of sea up to itself. It is spectacular, but needs a liquid painter we don't have.

**HELIOS FLOCK, "mirror kites"** (references: https://en.wikipedia.org/wiki/Heliostat; dragonfly wing venation).
1. **Each kite:** a stepped 5x3 lozenge. The face is polished STEEL showing the sky colour; the back is a dark membrane with bone veins 1 block wide and OIL_SHEEN roots. Not blue (habit 29).
2. **The flock:** flies as a murmuration. Faces flash STEEL 0 in a ripple for 0.2-0.4 s each as they catch the star.
3. **Delivery:** kites dive in turn to dock on energy ships and discharge. Energy is carried, never beamed.
4. **Darkness:** in shadow or at night they fold and roost on the ships' backs.
5. **Elite:** a glowing underside cell, so it works in shadow.
6. **BURNING GLASS:** the flock tilts into one ragged mirror. The focus is a contiguous block beam, wandering, scorching ground and couriers. Reference: Ivanpah's "streamers", https://spectrum.ieee.org/ivanpah-solar-plant-turns-birds-into-smoke-streamers.

**MAW, "the Terrace-eater"** (references: https://en.wikipedia.org/wiki/Bagger_288 and out/art-refs/unit-set/Bagger_288.png, stepped benches left behind; https://en.wikipedia.org/wiki/Spreader_(mining); bulldozer millipedes pushing head-first, https://en.wikipedia.org/wiki/Millipede).
1. **Size:** 200x70 blocks.
2. **The blade:** a front jaw-blade of overlapping tooth plates, worn to STEEL on the edge.
3. **The spine:** a visible conveyor of rubble blocks running back along it to a rear spreader boom, which spills spoil heaps.
4. **The legs:** dozens of short legs in metachronal waves.
5. **The scar:** it leaves a flat stepped bench, the planet's skin coming off a layer at a time.
6. **Materials:** PRIMER and RUST, the heaviest grime band of the set.
7. **Far read:** the bench line and a spoil plume.
8. **GORGE:** a second blade under the first. The overhang it leaves falls.
9. **The strange one, "the Rorqual"** (https://en.wikipedia.org/wiki/Rorqual): it lunges with its mouth open, and the throat pleats balloon full of a layer, then it spits spoil. The pleats act as a gauge, and it is the most memorable option. I still recommend the Terrace-eater, because the bench scar is the better long read.

**Lottery units (no tiers):**
- **NECROMANCER, "the burying beetle"** (https://en.wikipedia.org/wiki/Burying_beetle, black with orange bands):
  - an 18x5 OIL-black ship with PRIMER-orange bands;
  - it dives and clamps onto a wreck, then 1-2 s of welding sparks;
  - a spine strip of lit cells dims with its energy;
  - raised wrecks fly stiffly and spark for 2 s.
- **PHAGE, "the brood-back"** (https://www.pbs.org/wgbh/nova/nature/surinam-toads.html; avoid the T4 lander, the obvious version):
  - a 54x28 hive whose back is 20-40 pores;
  - its cutters are 1.5 m (6x5 cells), black with BRASS jaws, so they read apart from the swarm's own;
  - they fountain out of the pores and pour back in;
  - it leaves a round pit, then walks on.
- **SHEPHERD, "the halter":**
  - a 16x10 yoke with 3 curved laser arms;
  - they draw a stepped circular kerf (1 block, ION) round the sphere in the cross-section;
  - the sphere lifts out with its strata intact;
  - the tow beam is contiguous (9 Dec ruling);
  - the hole is lined with glass and its slopes fail.
- **THE EATER OF WORLDS:**
  - **Body:** segments 24 blocks across and 30 long, joined by thrust rams. It moves by ram extensions, as a TBM pushes off its segment ring (https://herrenknecht.com/en/products/productdetail/single-shield-tbm).
  - **Mouth:** a cutterhead ring of lamprey-like tooth plates (https://www.fws.gov/media/mouth-sea-lamprey-sharp-horn-shaped-teeth). Inside it, a lopsided lensing hole showing the exit's sky.
  - **Exit:** held by 3-5 claws from one side, never a ring (E1). A waterfall of rubble pours from it into a mound.

### Recommendation
- Take the tier language as written. It is one grammar for all 21 units: silhouette plus lit lip for Elite, an off-centre VAT graft plus TEMPER bloom plus erratic motion for Overclocked. It reads at 2 m a pixel by shape and at 8 m by light.
- Take the recommended direction for each unit.
- Spread the colours across the set by job so the roster reads at a glance:
  - diggers earthy (PRIMER/RUST);
  - explosives OIL-black with the charge colour;
  - logistics bare STEEL;
  - sensing bronze;
  - fluids blue-black with sheen;
  - energy mirror.
- Do the material pass on the built specialists first. Tier marks on grey do not read.

### Style choices
Checkable as listed above: Elite 1-6, Overclocked 1-7, and the numbered items under each unit. Every unit also gets:
- **(a) A value plan:** the darkest, middle and lightest areas each have a job; it holds in a three-colour cut at 2 m a pixel.
- **(b) The 8 m a pixel far read named above,** shown by a world effect.
- **(c) Targets at 0.5 m a pixel** (ship choice 9): luminance spread at least 25, at least 4 material families.

### Ideas for the cinematic critic
- **The takeover:** the VAT pod rope coming down and the first surge.
- **Tiller:** spoil arcs catching the low light.
- **Fracker:** a held beat with every tentacle glowing in the cross-section before the fuse runs out.
- **Express couriers:** the funnel forming over a jammed flock and the queue melting.
- **Dowser:** the rear-and-slam, the fog peeling back in lobes.
- **Maw:** a whole bench coming off in one pass.
- **Shepherd:** the strata-banded ball rising past the swarm.
- **Eater:** the first mound pouring out of thin air.

### Confidence
Medium. It rests on the standing rulings (20 Dec Noita bias, E1-E9, ship choices 7-12) and the block mock above. There is no evidence for the new units yet, so all sizes need checking on the first films. The Waterspout, Rorqual and Bell are untested. VAT is **[needs Benjamin]**.

Reference images are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\art-refs\unit-set\.
