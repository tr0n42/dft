## Art critic: the Accumulator's look across its five devices, and a generator for it

**Verdict:** rework. The five devices are now five different hearts. The chassis above them is still one machine, and that is the variety Benjamin asked for. Its colour sits in 1-block outlines, and three standing rules are broken.

**Grade:** invented device. Spectacle leads on the device and science on the ground, and art decides how all of it is drawn. Every finding below is about how it is drawn, so I lead on all of them. There is no direction.md yet for this subject (docs/art-direction/2026-12-17-acc-variety/ holds only brief.md), so I checked the work against 2026-12-17-accumulator-devices/direction.md and answers.md. style-choices.md says "(None yet.)".

### Findings
1. [blocking] **The chassis is the same for every device and almost every seed.**
   - In all-tiers.png (x 180-420 of each panel), the lobes, crown and mast, cleft, maw, collar, holding cell, eye cluster and pods are the same blocks in all five panels. Only the stacks and the colour of the plate lips change.
   - In the code, `acc_vox_geo` uses the tier only in the stack `match` (energy_art.rs:453-581) and in fusion's band spacing (:259).
   - A design seed changes seven ranges (data/machines.toml [accumulator]): lobe_w 32-36, lobe_h 88-96, band 7-12, maw 12-16 × 10-12, mast 14-22, chimneys 2-3, pods 4-6. There are no optional organs and no choice of parts. Two seeds differ by at most 4 m of lobe width, under 2 px at 2 m a pixel.
   - The foundry mockup, by contrast, picks modules, works and grafts per seed, weighted by planet (swarm-foundry.html:1392-1446, GRAFTS :1477).
   - This is habit 16, "the tinted swap", moved from the heart up to the body.
2. [major] **Too little colour, and in the wrong form.**
   - I counted pixels with saturation over 0.35 and value over 0.3 in x 190-420, y 90-330 of each panel: furnace 1.6%, fission 0.7%, fusion 3.0%, antimatter 3.4%, black hole 0.6%, one hue each. On mockup-foundry-zoom.png the machines' pixels are 16.5% saturated and fill all 12 hue bins.
   - Both counts are rough. The Accumulator crops include sky, so its share of the chassis alone is higher. The mockup count includes its grey labels, which pulls its share down.
   - Most of that colour is evenly spaced 1-block lip lines (acc_devices.rs:320-433). At 2 m a pixel (out/critic-tmp/art-acc-variety/far2m.png), fusion and antimatter read as barrels with hoops: the stripes of habit 9. The furnace and the black hole read as bare grey.
   - The mockup's colour comes from windows onto working matter and from lit hardware, not from outlines.
3. [major] **The holding cell is a box.**
   - It is a 42 × 42 m near-black square with bone louvres every 5 m (energy_art.rs:1252-1263), the same at every device.
   - It is the darkest, largest and most rectangular shape on the machine, in the middle of its face. The eye comes to rest on a radiator grille (habits 1 and 4).
   - It is the obvious place for the device's window.
4. [major] **Long rigid bars** (art-style.md §3).
   - The exhaust riser and manifold are straight right-angled pipes 5 blocks wide, about 50 m across and 60 m up (energy_art.rs:1294; t0chassis.png).
   - Fission's five rods run about 70 m down the core without a break (t1chassis.png).
   - Do instead: sinew conduits sagging between bone clamps every 8-12 m and swelling at each clamp, and rods wrapped in vertebral collars every 6-8 m.
5. [minor] **The black hole's photon ring breaks two rules.**
   - It is a closed 1-block ring in FIRE 0 (255,255,240) that is there all the time: about 156 px of it in a 50 × 50 crop (heart4.png).
   - That breaks "pure white only for the hottest instant" (art-style.md §1) and the director's own check in 31r, "no closed curve anywhere round the hole".
   - The ring comes from direction choice 30, so the rule and the direction disagree here. I would draw it as a broken FIRE 1 arc on the approaching side, with FIRE 0 only for a swallow's flash.
6. [minor] **The fusion arch is too thin and not held.**
   - The arch over the V of sky is mostly 1 block thick (arch2.png: 2-3 px at 0.5 m a pixel). Choices 23 and 52 ask for 2 blocks.
   - Its drones float 2-5 m above the apex instead of holding it (habit 18).
7. [minor] **The hold's fuel has a fixed colour.** It is hard-coded as [0.5,0.39,0.27] (energy_art.rs:1210) instead of taking the colour of the ground it carries.

### Challenge
**Base the generator on one network of veins, plus slots.** Benjamin's "internal piping ... same between seeds" and "technology coursing through" describe one structure.

1. **The network, fixed per seed.** Each seed lays out its routes once: heart → stalk → holding cell → cleft → branches along the lobes' seams → stacks, crown and pods. The veins are 2-3 blocks wide, set into the seams, and visible through slot windows.
2. **The medium, set per device.** Each device has a palette, a width and a way of moving, and these drive every vein:
   - furnace: slow orange slugs choked by soot plugs;
   - fission: green beads ticking at irregular intervals;
   - fusion: a smooth, fast pink stream;
   - antimatter: violet motes hopping cage to cage;
   - black hole: light running down, inward, toward the hole.

   The same pipes on every seed then look five different ways, and the colour sits on top of working matter, as in the mockup. That also gives 10-15% coverage without painting the plates.
3. **The slots.** Collar ring, flanks, crown, shoulder deck, belly window. Each is filled by a `wpick` from one parts library where every part is tagged "shared" or with a device, and with a matter class, as in FEATURE_CLASS. Hauler and refinery generators can then reuse the same library.

### What I'd need to see
- Two or three design seeds of one device side by side. The evidence has one seed. I judged seed variety from the code, not from pictures.
- The far read at 4-8 m a pixel from the game.
- A real-speed film of the veins once they exist, to check that nothing pops or turns into stripes.

### Confidence
High on findings 1, 3 and 4 (code and pixels agree). Medium on 2: the saturation counts are approximate because of the sky and the mockup's labels.

### Questions for the director
1. For each device, what moves through the veins: its width, speed, rhythm and palette steps? And where on the face should the veins show (seams, cleft, collar, slot windows)?
2. Which slots should the shared library fill, which parts are unique to each device, how many parts per seed, and should picks be weighted by the planet, as in the foundry?
3. What replaces the holding cell's louvred black square: a window onto the device, and what is seen through it for each device?
4. How much of the chassis face should carry the device's hue at 2 m a pixel, so it reads as colourful but not as candy?
5. The black hole's photon ring: keep choice 30's closed FIRE 0 ring, or break it as in 31r?
