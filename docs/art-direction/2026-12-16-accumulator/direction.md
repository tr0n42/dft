## Art director: the Accumulator and the energy storage ships (next graphics pass)

**The obvious version:** a long armoured box held up by four straight legs, a row of pipe chimneys in the middle of the deck, a ball with glowing stripes hung underneath, a green grid of battery cells, and ships shaped like capsules that light up as they fill. The current work is almost exactly this. viewer/acc-tier0 frame-00 shows a plank-shaped hull (170 × 26 m, energy_art.rs:77-78) on straight struts. The stacks are thin pipes grouped at mid-deck, the reactor is a striped sphere, and the export bay is a green cell grid (the battery icon). The ships are dark ribbed lozenges with green specks. In the silhouette test (below) the whole thing reads as a table with chimneys and a fish hanging under it. It doesn't read as a building that walks.

**Defaults spotted** (all new, for habits.md):
1. **A box on legs.** The hull is a flat slab with chamfered ends (energy_art.rs:127-136) and its top line is flat (tiers.png, all five). A building has height and steps; this has neither.
2. **Legs as straight struts.** Each shin is one 100 m bar (SHIN_M, :82). The knee sits at the hull's belly, and the thigh is drawn as a band across the hull's side face, which clutters it (gait.png, every frame). This breaks the "no long rigid bars" rule from 10 Nov.
3. **The tech is shown in thin pipes.** At 0.25 m a pixel the stacks for tiers 2 and 3 are 3-4 m wide (tiers.png). At 2 m a pixel they are 1-2 px and every tier looks the same. The only other difference between tiers is the colour of the reactor's stripes, and the reactor's shape never changes.
4. **One mid-grey everywhere.** Inside the silhouette, median luminance is 64 and the 95th percentile is 112, on a background of 11. Seams, grilles and cables are spread evenly over the whole face, so there is nowhere for the eye to rest.
5. **A level shown as random speckle.** The ships' charge appears as scattered green blotches (ship.png). They read as mould or damage, not as "how full".
6. **Dark on dark in space.** In film-0145 the ships' median luminance is 23 against space at 18, so an empty ship can't be seen. They read as feathers. The mooring line is a 1 px straight line, thinner than a block, which art-style.md §1 rules out.

**Readability at game size** (Python on viewer tier0 frame-00 and the game frames):
- **Silhouette:** a table, with four chimneys and a fish-shaped blob (the reactor and its side pod) under it. The black shape fills 31% of its box, mostly legs and air. No silhouette difference between tiers 0, 2 and 3.
- **Shrunk to 2 m and 6 m a pixel:** the hull becomes a grey bar. The brightest things are the green export grid and the courier dots, so the heart is not the focus. At 6 m a pixel the furnace orange turns to a brown smear. In film-0125 (2 m a pixel) the smoke plume is larger and brighter than the machine itself.
- **Three colours:** the body collapses into one grey and the reactor's stripes vanish. The design has no value structure at all.

### Three directions

1. **Cathedral Foundry.** Make the body architecture: tall, stepped, heavy, with stacks standing at its corners like towers and the legs shaped as flying buttresses (arched, ribbed, thick at the hip, tapering to a pier-like foot). It walks like a walking dragline: a long pause, a lift, a swing, a heavy settle. References:
   - https://en.wikipedia.org/wiki/Battersea_Power_Station: a dark mass with pale chimneys at the four corners, each rising from a stepped tower. The stacks belong to the outline, not to the deck.
   - https://en.wikipedia.org/wiki/Flying_buttress (the Lübeck Marienkirche photo): arched supports standing clear of the wall, repeated in a rhythm. These are legs that read as structure.
   - https://en.wikipedia.org/wiki/Big_Muskie and https://dibind.com/bobs-desk/walking-dragline-mechanism-athabasca-oil-sands: a 13,500 t machine that walks on shoes in lift, shift and set-down cycles. Weight shown by pausing.
   - https://en.wikipedia.org/wiki/V%C3%B6lklingen_Ironworks: a blast-furnace complex where detail gathers in knots (charging bridges, downcomers) with plain masses between them.

   What it changes: the hull's massing, the stacks' placement, the legs' form and the gait.

2. **Berried Crab.** The Accumulator becomes a broad, low crustacean carrying its industry like a hermit crab's shell: stacks grown on it like barnacles and tube worms, knees well above the carapace, and the heart cradled under the abdomen the way a female crab carries her eggs. This keeps his first wording, "sits low to the ground ... turtle walkers". References:
   - https://en.wikipedia.org/wiki/Japanese_spider_crab: knees high above a small body that hangs low between them, and every leg segment tapered.
   - https://en.wikipedia.org/wiki/Hermit_crab: a borrowed housing. A tier upgrade could be a change of shell.
   - https://en.wikipedia.org/wiki/Riftia_pachyptila: tube-worm clusters as the model for the stacks of the later tiers.

   What it changes: everything. It leans more biological than his "more mechanical than biological" (15 Dec).

3. **The Censer** (the strange one). Make the heart the subject. The body above is a dark, narrow reliquary, almost a silhouette. The heart hangs low on long sinew tendons, swings like a church censer with every stride, and lights the machine from below, the way a forge lights faces in a painting. From orbit it is a swinging spark under a black mass. References:
   - https://en.wikipedia.org/wiki/Botafumeiro: a giant censer swinging through a 65 m arc at about 68 km/h. Pendulum menace, with smoke trailing.
   - https://en.wikipedia.org/wiki/An_Iron_Forge (Wright of Derby, 1772): one hot source, low, and everything above it lit from underneath. Underlighting reads as awe and threat.

   What it changes: the value plan, the heart's size and how it hangs, and the lighting.

### Recommendation

Build on Direction 1 and give it Direction 3's heart and light. Benjamin's newer ruling (15 Dec: between the walking mausoleum and the factory strider, more mechanical, the heart slung beneath) outranks his first "sits low" wording. Both touchstones are tall buildings on legs, and only Direction 1 gives a building's massing. The fault every test found, though, is value: there is no focus and no darks. The censer heart lighting the belly fixes that and makes the heart the thing seen from orbit (15 Dec: "visible from orbit ... even if it's a few pixels"). Keep Direction 2 as the alternative if Benjamin wants the low turtle back.

For the ships, take the honeypot ant's living storage (https://en.wikipedia.org/wiki/Honeypot_ant, https://antwiki.org/wiki/Repletes). Hard back plates overlap when the ant is empty and spread into separate islands on stretched membrane as it fills. That gives a fill level that reads at any zoom, made entirely of blocks.

### Style choices

1. **Massing.** The hull, without stacks, is at least 40 m tall over its 170 m. Its top line steps through at least three heights. The front is taller (cab and receiving maw), and the rear slopes down to the export bay. Front and back are not mirrored.
2. **View.** Seen three-quarter, turned about 25°, so the front face shows (in the spirit of the 15 Dec face-on ruling). Depth sells the mass.
3. **Stacks.** They stand at the hull's corners or rear and rise from tower bases. Each stack is at least 6 m wide at its base, and together they reach at least 60% of the hull's height. Filled solid black at 2 m a pixel, the tier must be named by its shape alone:
   - tier 0: tapered, sooted chimneys;
   - tier 1: two wide waisted cooling towers;
   - tier 2: a squat ring of bone around a vent;
   - tier 3: paired horns;
   - tier 4: no stack, only a dark crown.
4. **Legs.** Two visible bends, with the knee above the deck line. No run longer than about 25 m without a joint, a swelling or a step in the plates. Each leg is thickest at the hip and tapers to a splayed pier foot. Legs are never drawn across the hull's face.
5. **Gait.** On each footfall the hull drops at least 1.5 m and rolls, then holds for about 0.5 s before the next lift. The foot raises dust and leaves a darkened mark in the ground's own blocks. Today the hull's belly row doesn't move at all over a cycle (row 459 in every frame).
6. **Value plan.** The upper carapace is the darkest value, the hull is middle, and the belly and legs' inner faces are lit warm by the heart through fx::emit. In the three-colour test the heart must be the lightest value and the roof the darkest.
7. **Heart.** At least 25 m across, the largest lit mass on the machine. At least 8 m of open sky between it and the belly. It hangs on three or more sagging sinew tendons from a bone cradle and swings at least 3 m a stride, lagging the body. Each tier changes its shape, not just its tint:
   - tier 0: a barred firebox in FIRE;
   - tier 1: a ribbed vessel in ION;
   - tier 2: a bone-ring cage round a PLASMA core;
   - tier 3: nested shells;
   - tier 4: a black core with a bright rim.
8. **Where the detail goes.** Detail gathers at the maw, the stacks and the heart's cradle. At least 40% of the hull face is quiet plate with only per-block grain.
9. **Export.** No battery grid. Charge leaves in pods that bud from the rear, glowing.
10. **Ships.** Six to nine dark plate bands. Empty, the plates overlap and the ship is about 60% of its full girth. Filling, the membrane between the plates glows in one palette, and the lit fraction equals the charge. A light rim keeps an empty ship at least 20 luminance levels above space. Moorings are at least one block wide, or left out.
11. **Smoke by tier.**
    - tier 0: SOOT;
    - tier 1: STEAM;
    - tiers 2-4: progressively less, until tier 4 is silent.

    The plume never outshines the heart at 2 m a pixel.

### Ideas for the cinematic critic

- **The footfall beat:** pause, lift, swing, settle and dust. The heart swings forward like a censer and flares at the bottom of its arc. Slow is the spectacle here.
- **Feeding as cause and effect:** couriers dive into the maw, a pulse of light travels block by block down a sinew line on the hull to the heart, and the heart flares.
- **Export:** a pod swells at the rear, splits off, and is carried up by couriers. In orbit a ship's plates spread apart as it takes the charge.
- **Tier upgrade as a moult:** couriers envelop the stacks (the 15 Dec in-situ ruling). The old stacks come down, the heart's shell cracks, the bright new core shows for one held beat, and the new towers grow.
- **At night:** a moving pool of heart-light on the ground beneath it, the ground itself lit (the 9 Dec ruling).
- **Tier 4:** the heart dims the light round it. **[needs Benjamin]**: a light that takes light away is new to the one lighting engine.

### Confidence

Medium-high on the faults: they come from measured silhouette, shrink, three-colour and motion tests on the viewer and game frames. Medium on the direction: it rests on his rulings of 15 Dec and the references, and he still has to choose. I couldn't show a variation in the machine viewer, because the Accumulator's numbers are constants in energy_art.rs, not data in machines.toml.
