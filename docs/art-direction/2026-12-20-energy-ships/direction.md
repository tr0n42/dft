## Art director: energy storage ships above the swarm, five layered cell fluids, insect cosmetics

**The obvious version:** a capsule of tanks (today's `ship_vox_at` pill) with a beetle's head stuck on the front, and a glass flank showing five saturated bands: a test tube full of rainbow. I built that version as a 1 m block mock to test it (C:\users\tron\Downloads\DFT\out\art-refs\energy-ships\mock2\all.png; the first try is in ...\mock\). It fails in the ways below. Nothing has been built yet, so this is the trap to avoid, not a finding against the work.

**Defaults spotted:**
- **New, the specimen jar.** In the mock, glass runs along the whole flank and the head is small. It reads as a jar with a bug's head glued on, not as an animal.
- **New, the pride flag.** Five equal, saturated layers in one window (mock big-air-1m) read as a flag or a candy stick. This is habit 9 (stripes) in five colours.
- **Habit 6, dark on dark.** At 6 m a pixel, black singularity fluid at the bottom of the tank merges with the hull and reads as empty (bh-space-6m).
- **New, the cat-ear horn.** In the mock, a horn 2-6 blocks thick vanished from the silhouette at 6 m a pixel. A thin horn is the cupola Benjamin removed on 10 Nov ("cat ears").
- **Standing rules a bug collides with:**
  - Storage ship hulls are mirrored end to end (memory: no-crew-features). A beetle has a head and a rear end. **[needs Benjamin]**, though asking for "large mechanical bugs" suggests he accepts this.
  - The face ban (18 Dec): a head turned toward the camera must never show two lit eyes over a centred opening. Eyes are dark, compound and unlit.

**Readability at game size** (Python mock: a 230 m ship with 7 segments, a 70 m ship with 2, and a singularity-heavy ship, on air sky (96,128,170) and on space (4,5,9)):
- **Silhouette:** a plain ellipse with legs reads as a grub or a blimp. A beetle reads only through the pronotum step and the head or horn mass, so those must be at least 8 blocks thick at the root.
- **At 6 m a pixel** the ship is 38x10 px. Four layers read as bands and the level reads. The head is a blob.
- **At 20 m a pixel** (11x3 px), only the level and one dominant hue survive.
- **Three colours:** all the fluid collapses into one colour against the hull. The fill level reads; which kind of fluid it is does not. Layer identity has to come from hue plus a lit edge, not from value.

### Three directions
1. **Replete Gaster.** The tank segments are the beetle's abdomen, left exposed behind short wing cases. A hard plate along the back, a thin plate along the belly, and a long flank sight-glass of membrane between them, crossed only by the segment joints. The ship grows the way a replete swells, segment by segment. References:
   - https://mdc.mo.gov/discover-nature/field-guide/oil-beetles: oil beetles have very short wing cases and a fat bare abdomen, and ooze oil from their joints. Take the short covers, the exposed store and the oozing joints.
   - https://antwiki.org/wiki/Repletes and https://en.wikipedia.org/wiki/Honeypot_ant: the plates part over stretched membrane. Take the plates over a window.
2. **Sight-Glass Shell.** The carapace stays closed and the wing cases themselves are translucent panes; you see the strata through the shell, and the shell's tint is the gauge. References:
   - https://sciencenews.org/?p=2099: the tortoise beetle turns from gold to red as liquid leaves the layers of its shell. Take colour driven by fluid.
   - https://en.wikipedia.org/wiki/Mormolyce_phyllodes: translucent, flared wing-case lobes.
   - https://en.wikipedia.org/wiki/Hercules_beetle: wing cases that change colour with humidity.
   This is more jewel-like and hides more of the fluid's motion.
3. **Khepri** (the strange one). Each ship is a beetle rolling its store: a ball of stave tanks held in its hind legs, one stave per segment, so the ball grows as the ship does. The ball turns slowly while the layers inside stay level. A sky of beetles pushing glowing suns. References (not fetched this session): https://en.wikipedia.org/wiki/Dung_beetle, which rolls its ball backwards with its hind legs, head down; and https://en.wikipedia.org/wiki/Khepri, the scarab pushing the sun. It breaks the hull-carries-tanks plan, and a ball risks habit 8, the symmetric glyph.

### Recommendation
**Replete Gaster as the base body. Sight-Glass Shell is a window style that some cosmetics choose.** Why:
- The tank segment is an abdominal segment, so growth is anatomy, not bolt-ons.
- The fluid stays visible at every size.
- It is honest: the store is the belly.
- Khepri is worth one picture for Benjamin. He picked the strange one on 20 Dec.

### Style choices
1. **Skeleton slots, in order from the front:** head, antennae, pronotum (with an optional horn), wing cases (cover fraction 0-1 of the abdomen's top, opacity 1 or 1/2), three visible legs, abdomen of N tank segments (N from 2 to 9), and an end plate (pygidium, not a tail). A segment is 18-32 m long (seeded). Body height is 0.22-0.30 of length up to 4 segments and 0.14-0.20 past 6, where the ship turns elongate.
2. **Proportions:** head plus pronotum are at least 30% of the length on ships up to 4 segments and 20% on longer ones. The pronotum's top sits at least 4 blocks above or below the abdomen's top line (a step in the silhouette). Every horn, mandible or neck is at least 8 blocks at the root and 3 at the tip, with a joint or swelling at least every 25 m.
3. **Window:** the back plates cover the top 22-30% of each segment and the belly plates the bottom 10%. The rest is sight-glass, reaching the floor so the densest layer always shows. Joints between segments are 2 blocks of sinew and are not equal across segments: neighbours differ by 1 block or more.
4. **Value plan:** hull 40-80 luminance. Each fluid's body uses its palette's darkest two steps. Light only on each layer's top surface (meniscus: 1 block at step 1, then 2 blocks at step 3) and in its motion. No layer at rest carries more than 3 lit rows. That kills the flag.
5. **One level for all ships:** every ship shows the same fill fraction and the same layer proportions, like connected vessels. When a segment grows, every ship's level dips together.
6. **Order:** combustible on top, then fission, fusion, antimatter, singularity at the bottom. New power enters at the floor through a belly valve on the segment. Spending leaves from a valve on the back.
7. **Far reads:**
   - At 6 m a pixel, every layer present is at least 1 px thick (the extra is taken from the thickest layer).
   - At 20 m a pixel, show the level, the most energetic kind present as the fill colour, and the hull. An empty ship is at least 30 under the sky's luminance on air.
   - Singularity always keeps a lit ION rim pixel.
8. **Slosh, from internal-wave physics** (https://en.wikipedia.org/wiki/Internal_wave: interfaces move slower and larger than a free surface; https://arxiv.org/pdf/0810.1702, the "dead water" big interface waves with a calm top):
   - The top surface tilts with the ship's lean and acceleration, up to 4% of the tank's length on turns, decaying with a half-life of 6 s, with 1% idle. Its standing mode has a period of 8 s x sqrt(L/200 m).
   - Each interface below has 1.4x the amplitude and 1.3x the period of the one above, lagging it by a quarter cycle.
   - A full tank still sloshes at its interfaces.
   - Heights are whole blocks per column, smooth in time. A block's colour follows the fluid, never a re-rolled hash (20 Dec ruling).
9. **Exotic layers follow E1-E9:** the hull plates beside the fusion, antimatter and singularity bands carry scorch and stretched plates (E7). Small keeper emitters (E2 size) cling to the flank at those heights only while those layers are present.

**The five fluids** (sRGB, from the game's palettes; light is the light-pass strength):
- **Combustible (FIRE):** body (115,38,20)/(209,69,20); meniscus (255,143,41).
  - Viscous. Rafts of soot skin (97,92,89), 3-8 blocks long, drift on its surface.
  - A 2x2 bubble (255,204,82) rises every 4-8 s.
  - Light 0.15.
- **Fission (CRIT):** body (41,77,31)/(64,128,36); meniscus (153,255,66).
  - Glassy and still.
  - Single-block motes (235,255,204) rise 3-6 blocks and fade over 0.5 s.
  - Light 0.3.
- **Fusion (HALO):** body (163,61,138)/(235,107,184); meniscus (255,224,242).
  - Convection rolls about twice the layer's thickness wide; rising plumes one step brighter, at 0.5 blocks/s.
  - Rare flare: a plume domes 3-5 blocks into the layer above and falls back.
  - Light 0.5.
- **Antimatter (PLASMA):** body (97,61,168)/(133,97,235); meniscus (230,219,255).
  - Held off the walls by a 1-block gap (14,15,18).
  - Where it touches a wall: a 1-block white (255,255,255) flash fading over 0.4 s, leaving a soot scorch that stays 60 s; 0.2-0.5 a second.
  - Light 0.7.
- **Singularity jet (dark with ION):** body (8,8,13) with no structure.
  - Its top surface dishes down 1-3 blocks toward the middle, and the layers above bow with it.
  - Rim: (153,209,255) with (217,237,255) hot spots.
  - Motes fall into it, never rise.
  - Rare jet: a straight 1-block line (217,237,255) shoots up through every layer for 0.6 s, kicking each interface 2 blocks.
  - Hull blocks next to it are drawn one step darker.
  - Rim light 0.6.

### Ten insect cosmetics
Each changes the skeleton slots. All parts are 1 m blocks in the machine palette, with an accent tint. Every horn, mandible or neck follows choice 2.

1. **Hercules beetle** (*Dynastes hercules*, https://en.wikipedia.org/wiki/Hercules_beetle).
   - Pronotal horn: from the pronotum's top, forward over the head, min(0.3L, 90 m) long. 10 blocks thick at the root, 3 at the hooked tip, which bends 15° down. A 1-block tooth row underneath with uneven spacing (not a comb).
   - Head horn: rises 0.12L to meet it, like pliers, with 2 knobs.
   - Wing cases: cover 60% of the abdomen's top, olive armour (110,105,60) with irregular dark spots 2-4 blocks wide.
2. **Goliath beetle** (*Goliathus goliatus*, https://en.wikipedia.org/wiki/Goliathus_goliatus). Best on 2-4 segments.
   - Domed pronotum with uneven bone stripes 3-5 blocks wide running front to back on dark.
   - Short Y horn, 8-14 m.
   - Full wing cases with a flower-chafer side notch behind the shoulder (https://en.wikipedia.org/wiki/Flower_chafer); the sight-glass shows through the notch.
   - Toothed shins.
3. **Stag beetle** (*Lucanus cervus*, https://wikipedia.com/wiki/Lucanus_cervus).
   - Broad head. Mandibles 0.25-0.35L curving up, with one tine at 0.6 of their length. The far mandible is drawn 2 blocks back and one step darker.
   - Short pronotum, chestnut-black wing cases, 5-block back plates for its thick cuticle.
4. **Oil beetle** (*Meloe*, https://mdc.mo.gov/discover-nature/field-guide/oil-beetles).
   - Wing cases over the first segment only; the abdomen is bare and fat.
   - Beaded antennae, short dangling legs.
   - While the store is full and power is waiting, 1-block drops of the top fluid bead at the leg joints and fall away: the growth trigger made visible.
5. **Honeypot ant** (*Myrmecocystus*, https://en.wikipedia.org/wiki/Honeypot_ant).
   - A waist node half the body's height.
   - Round abdomen: empty, its plates overlap and it is 0.8 of full height; full, the plates are islands. This is the only cosmetic that swells.
   - Elbowed antennae, small mandibles.
6. **Golden tortoise beetle** (*Charidotella sexpunctata*, https://sciencenews.org/?p=2099).
   - A shield flange reaching 4-8 blocks past the body all round, at half opacity, with the head hidden under it (no face possible).
   - The flange is tinted by the dominant fluid's step 2 when full, fading to (115,60,40) as the store drains.
7. **Bombardier beetle** (*Brachinus*, https://news.mit.edu/2015/how-bombardier-beetles-produce-defensive-spray-0430).
   - Orange-red head and pronotum (200,90,40), blue-black wing cases.
   - The end plate holds two reservoir bulbs and a turret nozzle. Outgoing couriers launch from it in pulses of 2-4 Hz, each with a puff of STEAM: the beetle's 500 Hz pulsing, slowed.
8. **Trilobite beetle** (*Platerodrilus*, https://en.wikipedia.org/wiki/Platerodrilus). For 6-9 segments.
   - No wing cases.
   - Each segment carries a side plate flaring down 3-6 blocks, the points alternating in length.
   - Broad, spiky head shield.
9. **Diabolical ironclad beetle** (*Phloeodes diabolicus*, https://www.purdue.edu/newsroom/releases/2020/Q4/this-beetle-can-survive-getting-run-over-by-a-car.-engineers-are-figuring-out-how..html).
   - Low, hornless, matte, with 1-block bumps along the top.
   - Full wing cases joined by a jigsaw seam of 3x4-block dovetails along the whole body.
   - The fluid glows only through the seam's gaps (window style: seams).
10. **Firefly** (*Photinus*, https://pmc.ncbi.nlm.nih.gov/articles/PMC3973271).
    - Soft, flat wing cases; a pronotum hood over the head.
    - The belly of the last two tank segments is a lantern: a big belly window over a bone reflector layer.
    - It brightens one step for 1 s each time a courier departs.

In reserve: giraffe weevil (a long two-part neck), atlas beetle (three horns), violin beetle (a sight-glass shell). Bocydium's helmet of globes is out: it is raised top features.

### Ideas for the cinematic critic
- **Growth:** the new segment buds empty behind the end plate. Then every ship in the sky drops its level by the same few blocks at once, as one gulp.
- **Delivery:** a courier docks under the belly and a bloom of the newest, densest fluid spreads along the floor, lifting every layer above it.
- **Rare beat:** the singularity's jet cuts straight up through four coloured layers. Each interface kicks and rings slower than the one above.
- **Turns:** a big ship turning is the slosh showcase. The top surface tips first, and the deep interfaces follow late and large.

### Confidence
Medium. It rests on:
- web sources on the anatomy (the URLs above);
- internal-wave physics for the slosh;
- a Python mock tested at 1, 6 and 20 m a pixel, solid black and cut to three colours (C:\users\tron\Downloads\DFT\out\art-refs\energy-ships\mock2\).

Not tested:
- the machine viewer, which has no energy ship;
- the motion, which no film shows yet.

Reference photos are in C:\users\tron\Downloads\DFT\out\art-refs\energy-ships\sheet.png.
