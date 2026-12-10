## Cinematic critic: ion cannon smoke, ejecta and beam light (1ee8ae7)

**Verdict:** pass with changes. The 60 m beam is the best this weapon has looked. The 6 m default still settles into a tidy spindle, the "light" in the smoke changes the colour but barely brightens it, and the switch-off leaves a lifeless sausage.

**Grade:** real physics, never built. Science leads on energy and on what glows. I lead on what physics leaves open: the plume's motion and shape, the rhythm, and how the beam's light reads in the smoke. Palette and drawing are art's call.

### Findings
1. [major] **The light is a colour change, not light.** At the brightest moment (20.9 s), sampling row y=200 of out/gif/r10-w6-end-frames/shot-020.90.png: unlit tan smoke has a luminance of 131-149, lit smoke 127-185. At the edge of the lit band, lit cells are *darker* (127) than the unlit tan beside them. Cause: game/src/plume.rs:670-673 blends toward ION.0[2]/[3], "a step darker than the beam". A flashlight in smoke reads by value contrast, and there is almost none. The lit area is also a smooth band about 90 m wide (45 px), even along the whole column (crop at 20.9 s), which is the "fatter beam" Benjamin ruled out. Fix: lit cells should add value (+30-40% luminance at thick faces next to the beam) and keep their dark pockets. Art picks the steps.
2. [major] **The default width tidies into a symmetric spindle** (taste, 9 Dec: "tidy, symmetric plumes are a finding"; the default is what he'll see over and over). At 10 s the 6 m plume is ragged and good. By 18 s it is a vertical oval about 150 px (300 m) wide and 420 px (840 m) tall, centred on the beam (-70/+80 px). Its mouth is pinched to about 20 px (40 m) at 14 s, so the spot where "material blasts out" is the plume's narrowest, quietest part. Cause: ion.rs:279. At width 6, `broad`=0, so every jet leaves within 8-35° of vertical, and the fluid averages them into one column. Fix: even narrow beams keep one or two jets per pulse at 55-80°, and the base should be the widest, dirtiest part.
3. [major] **The 20 m beam lights only a lid.** In out/ionchaos/w20-frames/shot-018.00.png, the blue stops on a hard horizontal line at about y=190. The thick lower two-thirds beside the beam is unlit, contrary to the claim at plume.rs:663-666. Likely cause: the density attenuation at plume.rs:552 starves the light in dense gas. Fix: light reaches at least 1-2 beam widths into any smoke, whatever its density.
4. [major] **The switch-off is 0.4 s of event, then 5 s of nothing** (26 Nov ruling: an end is a sequence). From 20.8 to 21.1 s there is a surge, a white foot flash and a puff, and the lit area drops from 23.5k to 1.8k px in 0.2 s (my count). After that a parallel-sided column, about 100 px wide with a rounded cap, rises intact (shot-026.00). Nothing collapses, shears, or rolls out along the ground. That is the "single rising column" he called tame.
5. [minor] **20 m is 6 m made fatter.** At 18 s both are upright ovals, about 150x420 px and about 190x450 px. 60 m is truly different (10 s: lopsided, lit, dark rubble at the mouth).
6. [minor] **The lightning reads as a second beam.** Bolts at 11.4, 13.8 and 19.3 s last about 0.3 s, stay inside the plume and run within about 15° of vertical. Bolts that fork outward to the plume's edge or the crater lip would play disorder against the beam's order.
7. [minor] **The pulse heartbeat is soft.** The lit area swings only about 15-20% every 0.8 s (12.4 s: 10.8k; 13.1 s: 13.2k; 13.2 s: 11.1k), even though ion.rs:408 swings the glow 5:1.

### Lever (my spectacle goes here)
- `ion_plume` at 1 is only "taller and wider" (1.8x), and size isn't what he asked for. Split it, and add **`ion_chaos`**. Real: today's jets. At 1: jet angles out to 85° at every width, a shove (ion.rs:272) every pulse rather than 28% of them, and 1-2 clumps per pulse torn clean out of the plume that fall back as dust curtains.
- **`ion_scatter`**: how far and how bright the beam lights the smoke. Real: today's reach of 4 widths, a modest value gain. At 1: 8 widths, lit faces up to ION's brightest step plus one near-white step beside the beam.
- **`ion_last_gasp`**: the switch-off sequence. At 0: today's. At 1: a final overload pulse throwing a ring of hero blobs; the foot collapses into a base surge rolling out both ways; the column tears from the ground, and its lower third slumps and shears.
- `ion_arcs` at 1: bolts also leave the plume, striking the ground beside the mouth.

### Challenge
**Make the debris drag the smoke, not just punch holes in it.** Today a blob only pushes gas aside and thins it ahead of itself (plume.rs:240-255). Its trail puffs every 0.8 s (ion.rs:466) are too sparse to read in any frame. Give each hero or slab a wake instead: gas behind it takes on its velocity, and it lays dust along its arc. Benjamin said the chaos comes from "material caught up in the smoke" (9 Dec). The blobs already fly at 20-65° with seeded per-pulse throws (ion.rs:251), so streamers would pull the silhouette sideways along ballistic arcs. That fixes the 6 m spindle without artificial jets, and it differs every pulse and every shot, which is what will hold up on the hundredth dig.

### What I'd need to see
- 1-4 s at 0.1 s steps (the first contact: does the first second land?).
- The power and duration levers filmed at w6.
- Lever 1.0 at w6 and w60.
- A 60 s burn at w6 (does it stay alive?).
- An angled beam.

### Confidence
Medium. It rests on measured frames at 2 m a pixel and pixel sampling. The causes in findings 1-3 are read from code and not tested.
