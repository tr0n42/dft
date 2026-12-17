## Art critic: the Accumulator's parts engine, first build (round 1)

**Verdict:** rework. The cell windows and the per-device hues are a real step. But the parts are a flat overlay on a 3D model, four of the five devices miss the director's colour coverage, and the cleft is boxed in by one generic rigid frame on every panel.

**Grade:** invented device. Spectacle leads on the device itself, and art decides how all of it is drawn. I hold the build to docs/art-style.md and to direction.md choices 1-13, which Benjamin picked in choice.md. docs/art-direction/style-choices.md is still empty ("None yet").

### Findings
1. [blocking] **Floating bits on the crown.** The Horseshoe (acc_parts.rs:1080-1091) and the Carousel (1003-1014) are separate 2×2 blocks spaced round a circle, joined to nothing. My crop crowns.png shows them as dotted rings threaded on the mast. This breaks art-style §1: "one contiguous piece ... no floating bits". Join the magnets on a bone yoke. No crown part has a conduit either, which breaks choice 4 ("every part has at least one visible connection").
2. [major] **The parts are a decal, not part of the model.** `acc_parts::draw` puts flat, fixed-lit blocks over the 3D chassis.
   - They don't turn. In accumulator.png (the viewer, ±45°; my crop turns_zoom.png), the chassis narrows but the stoves, the bridge and the conduits keep their width and position, so they hang past the lobe's edge.
   - They don't take the hull finish. It is applied only to `B::M` cells (energy_art.rs, `finish`), so grey stoves sit on a rust hull (z_r0c0.png).
   - No shading follows the lobe's curve. Lessons of 15 Dec: "every machine is a 3D block model"; machines turn up to 45°.
3. [major] **Colour coverage misses choice 7.** I measured saturated, lit pixels (S>0.4, V>0.45) in the chassis box on designs-2mpp.png, over all six designs per device:
   - Furnace 9-11% (within 8-14%), but 93% of it is FIRE and the lamp colour is 5% (the floor is 10%).
   - Fission 6-7%, and 99% of it is green: CRIT and the swarm's green lamp are one family.
   - Fusion 5-6%, antimatter 2.6-5.8%, black hole 4-6%, all below 8%.
4. [major] **One goalpost bridge on all 30 panels.** acc_parts.rs:369-371 draws the same rectangle (up, across, down) in each device's medium. Every panel in all four sheets shows it, though it is meant to appear with probability 0.6.
   - Its long rigid bars break §3 ("no long straight rigid bars").
   - It boxes the cleft's V into a square. Benjamin (17 Dec) asked that the base shape stay identifiable.
   - It is not the device's own bridge: choice 9 wants a gas bridge to a dust-catcher, choice 11 a beamline. Fusion's beamline is three grey blocks (fus_bridge.png), and the 1-block pink arch it was meant to replace is still drawn on all six fusion designs.
5. [major] **Rigid runs and widths.**
   - The trunks run about 70 m straight with clamps only: 420 px on z_r0c0.png at 6 px per metre. Knuckles are drawn only at interior turns (acc_parts.rs:429-437). Choice 4 allows at most 25 m without a knuckle or a part.
   - The trunk is 5 wide, the same as a branch (338-341). Murray's law in choice 4 asks 7/5/3.
   - Pylons, the Sling and the Gyrotron are straight bars 26-40 m long.
   - No part carries sinew, tendrils or eyes: the library is rectangles with bone bands.
6. [major] **Speckle at 4 m a pixel** (designs-4mpp.png, lit pixels connected edge to edge):
   - Antimatter has 17-31 lit specks per chassis, 9-25 of them 1-2 px; its largest lit mass is 10-13 px.
   - Black hole has 27-30 specks, 21-25 of them 1-2 px; largest 6-17 px.
   - The sight glass becomes dots: this is habit 26 and art-style §7, "one body".
7. [major] **Bubble tracks read as outline circles.** At line 930 a radius of 6 m with 0.4 m of drift a step draws near-closed 1-block rings, which §1 forbids. Choice 12 asks for spirals, so the rule and the choice conflict here. The tracks also sit in the same places on all six designs (hash without the design's salt, line 926).
8. [minor] **Colours off the palettes.**
   - Hard-coded: the tuyeres' copper (line 866) and `fuel_c` (energy_art.rs), a fixed tan where choices 9 and 13 ask for the ground's own colours.
   - Palette colours scaled off their steps: Steam ×0.55 (478), Frost ×0.7 (486), OutSlug ION ×0.6 (508), Globe ×0.7 (785), Pressurizer STEAM ×0.5 (999), and the Bubble's per-block ×(0.55+0.2g) (915).
9. [minor] **Motion faults in the code** (the frames, 0.8 s apart, can't show motion).
   - The skip car jumps from the top of its rail back to the foot every 20 s and tips in one frame (966-972).
   - Bubble tracks vanish whole at 0.5 s.
   - Frost re-rolls each block twice a second (485), which will read as static.
   - The firebox's flame edge is a regular travelling sine wave (852).
10. [minor] **No light.** The firebox, about 40 × 17 m of FIRE 1-3, and the stove windows add nothing through the light pass. The tuyeres are full-height vertical bars and read as jail bars, not elbows.

### Challenge
Build the parts into the chassis's voxel model (`acc_vox_geo`), not into a raster laid over it. Conduits would then wrap the lobes and take their shading, everything would turn with the yaw and take the finish, and it would fold to the grain with the hull. That is the engine Benjamin wants to carry to other units, all of which are 3D block models. A flat overlay has to be rewritten for each of them.

### What I'd need to see
- A tape of each device for 10 s at 0.25× and 0.5 m a pixel, covering a stamp, a skip cycle and a stove swap.
- A legend of the six seeds' sheets (B, F, D, G, bridge), to run choice 3's seed test.

### Confidence
Medium-high on the stills and the code. Low on motion, which I didn't see.

### Questions for the director
1. What replaces the goalpost? A sagging sinew arch per device, or no bridge on some seeds so the cleft's V stays open? What does each device's bridge look like at 2 m a pixel?
2. Fission's medium and the swarm's lamp are the same green. What is fission's second hue, and where does it show?
3. The bubble tracks: open 2-block hooks, or spirals with stronger drift, to stay clear of "no outline circles"?
4. At 4 m a pixel, should the sight glass fold into one lit trunk per side, so each device reads as one or two masses?

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-acc-parts-r1\ (z_r0c0.png, turns_zoom.png, crowns.png, fus_bridge.png, firebox3.png, d4.png, and the viewer run in mv\).
