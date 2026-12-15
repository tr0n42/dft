## Cinematic critic: haulers, round two (design proposal)

**Verdict:** pass with changes. Option A is the right direction. But none of the four options touches what actually makes the first storage ships read: the brightness order of the parts. The cargo is the brightest thing on a storage ship. On the hauler, the hull is.

**Grade:** invented device. I lead on the device itself: what it looks like, how it reads, its show. Science keeps only the honest hold (one cell per 150 t). Art decides the palette and the cell size; I mark where I step on that.

### Findings
1. [major] **The brightness order is upside down, and A to D all keep it.** I sampled block centres in haulers-0.1mpp-now.png. Hauler hull blocks are 72 to 118 (0 to 255 scale) and the empty hold is 26, so the busiest, brightest thing is the plating. In storage-ships-small-0.1mpp.png the hull is 27 to 44 and the ore 75 to 119: the cargo is the focus, framed by dark struts (§7 "one focus"). Ore is also 25% of a storage ship's drawn area, but only 15% of a full hauler's (30 of 201 blocks). I ran machineview with storage-like values: `--set metal.armour=0.15,metal.armour_spread=0.03,metal.strut=0.11,metal.strut_spread=0.02,metal.light=0.2,metal.light_spread=0.03,metal.bone=0.22,metal.bone_spread=0.04,metal.sinew=0.07,metal.sinew_spread=0.02,metal.dark=0.045,metal.dark_spread=0.01`. Output: out/critic-tmp/cinematic-haulers/dark/sheet.png, crop hp-dark.png next to hp-now.png. The cargo pops at once and the hull reads as one mass. **[defers to art]** on the exact values: these metal numbers also darken the cutters, and at 1.5 m a pixel (far-dark.png) the dark hull sinks into the sky, so it needs the light pass or a lit top edge. Fix the order (cargo, then eyes and lamps, then hull) whichever option is chosen.
2. [major] **Every feature is one block, so it reads as speckle.** In machines.rs, `hauler_design` gives eyes 1 block each (:815-820), spine stubs 1 to 2 blocks (:799-803), a 3-block horn and 1-block vents and lamps. The tentacles are 1 block wide with a bone band every 4th block (:1025): at 0.1 m a pixel the six arms are dark lines, barely above the background, dotted with grey bone dashes, a pile of sticks (h01.png). The hold is the only form bigger than 2 blocks. This is why "chunky" reads as "unrecognizable", and why A works where B and C only add detail: give each organ three or more blocks. Arms should taper from 2 blocks to 1, with bone only at the root joints.
3. [major] **Fine cells shrink it (against B and C).** Grain is a size cue. The cutters' 0.25 m cells say "tiny"; the ground's and the storage ships' 1 m blocks say "big". A hauler in 0.25 m cells (C) reads as a big cutter, a toy, and blurs the classes the 13 Dec ruling says must stay apart. B does the same at half strength. A at 45 to 60 m in 1 m blocks makes the hauler about 50 times a cutter, a mother ship over a locust cloud. That is the scale contrast to sell. **[defers to art]** on the second exception to the 1 m rule.
4. [major] **D changes the look on a camera move.** A finer layer that switches in at 4 px a block makes the hauler visibly change when the player zooms past that point. That goes against the 14 Dec and 15 Dec rulings (nothing restarts or changes on zoom or scroll), and a plate layer over the silhouette risks the 10 Dec lesson ("sprites drawn over" the body).
5. [minor] **The tail reads as a drill bit and the empty hold as a screen.** The stepped light cone is about 10 of 27 blocks of hauler 0's length (h01.png). The head is 3 to 4 blocks. At 0.4 m a pixel (far-now.png) front and back are ambiguous, and in a digging swarm a cone reads as a digger. The empty hold is one undivided black rectangle in a light frame: a CRT on legs. Fix: a heavy head (jaw line, 2x2 eye cluster); a shorter, darker, sagging tail; inner bay struts every 3 to 4 cells as storage.rs draws them (storage-first-iteration.rs:139-145), so an empty hold reads as an empty bay.
6. [minor] **The variants look alike.** At 0.4 m a pixel all 12 have the same silhouette. Under A, use the room for free organs: forked tail, a dorsal tower with a mast (an echo of the storage ships), side pods.

### The lever (my spectacle, as named parts)
These are drawing only. At 0 the hauler is as designed; at 1:
- `hauler_fill`: each newly filled hold cell glows in the swarm's light and fades over about 0.6 s (the storage ships' build glow). At 1 a pulse also runs up the telltales when the hold is full. This is the beat that stays good on the hundredth fill, because it shows progress and isn't noise (extending the 9 Dec "we'll be seeing it a lot" ruling).
- `hauler_laden`: a full hauler sits lower and its arms trail. At 1 its vent flames double and it lists toward the heavy end as it climbs. The departure is the payoff of the cycle.
- `hauler_vents`: flame length and light reach (today 2 to 3 blocks), up to 2.5 times at 1.
- `hauler_wake`: how hard it shoves smoke (the 14 Dec "every machine moves smoke"), above real at today's setting, like smoke_shove.

### Challenge
Pick A, and before regrowing anything, ship the brightness order and the hold bays on today's hauler as a quick test (one machineview run). If Benjamin's "almost unrecognizable" eases with no size change, A can be smaller (about 35 m) and the 24 m dock gap grows less. A cheap way to carry A's 4x blocks: bake hull and hold per turn and per fill row, keep only the arms live, and fold to whole-metre pixels zoomed out as cutters do. The fold could be seen through while zooming slowly past 1 px a block, so test it there.

### What I'd need to see
- Option A as real numbers: `hauler.scale` or a size knob, which machineview lacks today (`--params` has none).
- The light pass on a dark-hulled hauler over sky and over ground, at 0.4 and 1.5 m a pixel.
- A tape of the fill and departure cycle at 1x.

### Confidence
Medium-high on the brightness order and the one-block features: both are measured from the given pictures and my machineview run. Medium on the scale-cue argument against B and C: it is reasoned, not filmed.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-haulers\hp-dark.png, hp-now.png, far-dark.png, far-now.png, h01.png, dark\sheet.png
