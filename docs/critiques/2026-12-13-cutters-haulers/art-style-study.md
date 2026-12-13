## Art critic: the swarm's machine style (study), and cutters, haulers and the proposal against it

**Verdict:** rework, for cutters and haulers as built and for the proposal as written. The style is consistent and can be measured. The game breaks two of its core rules: blocks at the world's grain, and blocks on the grid. The proposal doesn't mention either.

**Grade:** invented device (docs/destructive-toybox.md:44). How it is drawn is mine at every grade. What each machine does belongs to science and design.

I did not read HANDOFF.md:347-379, which brief.md cites, because common.md forbids HANDOFF.md. Crops are in C:\users\tron\Downloads\DFT\out\critic-tmp\art-machinestyle\.

### The style as rules (with evidence)
- **R1 Grain.** One machine cell is 1 m, the same size as a ground cell at that zoom. Mockup: hauler, cutter and ground runs are all 5 px in units-close-2, and 4 px in ground-units-v2 (cutter cells = hauler cells = ground cells, crop v2_units.png). Cutters are 3 x 3 m.
- **R2 On the grid, hard edges.** Every block is axis-aligned and each edge is rounded to whole pixels (`block`, swarm-foundry.html:384-392). A turned machine is drawn by checking each world cell against the design in the unit's frame, so its blocks stay on the world grid (`drawTun`, ground-units-v2.html:902-907). No in-between edge colours.
- **R3 Cold metal value ladder.** darkg 0.10-0.14, sinew 0.11-0.16 (blue x1.14), C.dark 31/255, armour 0.27-0.34 (G x1.06, B x1.04), strut 0.34-0.39, bone 0.37-0.44, light 0.40-0.46 (swarm-foundry.html:367-372, 962-963).
  - Rare warm accents: `rust`, `hullR`.
  - Measured on fabricators-close-4: body brightness p10/50/90 = 54/81/108. Only 11% of body pixels have saturation above 0.25.
- **R4 Grime is per-block noise.** Each block's shade varies by a hash: 0.04-0.07 on metals, 0.14 on the drill cone (ground-units-v2.html:915-916). No smooth shading.
- **R5 No outlines.** The hull meets space directly. Shape reads by value steps and dark seams.
- **R6 Lights.**
  - One block in the swarm's colour, pulsing 0.62 + 0.38 sin over 4 s, phased by position.
  - Every lamp emits through the light pass (`lamps`: r5, 0.55p; `drawCutter`: r3, 0.3).
  - Machine blocks count as solid, so light lands on hulls (`put` → `markSolid`).
- **R7 One piece.** Blocks are joined edge to edge. Runs are stepped, never diagonal (`stairs`), and `weld` runs after generation.
- **R8 Biomechanical.** Carapace, ribs, sinew loops, eyes, tendrils, horns. Ships have a head and a tail (art-style.md §3).
- **R9 Motion.** Slow pulse. Tendrils sway (sin t·0.7, curl growing with u²) in whole-block steps. New blocks glow as they go on and fade over 0.7 s. Nothing random from frame to frame.

### Findings
1. **[blocking] Turned machines are rotated quads, off the grid, with soft edges.**
   - Code: `rot_square` (drones.rs, used by every hauler block, tentacle and unit, units.rs:118). No MSAA setting anywhere in game/src, so Bevy's default anti-aliasing is presumably on.
   - Pixels: devplanet/snap-13 row 640 goes from background (33,36,42) through (63,67,68), (77,82,81), (104,84,72) into armour (82,87,86). The forester (shot-090) and every hauler show the same.
   - In motion this is "sprites that rotate by small amounts" (taste, 4 Dec). It breaks R2 and art-style.md:15-16.
2. **[blocking] A cutter is 1 m with 1/3 m cells.**
   - Code: `real_half = 0.5/mpp`, `cell = 2h/3` (drones.rs:568, 384). Detail is drawn only at 0.167 m/px or closer, so no film shows it.
   - Zoomed out, the marks never go under 3 px (MIN_PX, drones.rs:214, 570). At 1.5 m/px that is 4.5 m, three times the ground's grain: asteroid/snap-2 has 3 x 3 px squares beside 1 px ground.
   - The mockup's cutter is 3 x 3 m. Breaks R1.
3. **[major] Cutters and haulers emit no light.** drones.rs calls `fx::emit` only for blasts. The mockup's cutter and hauler both emit. Separately, the game's light pass counts only ground as solid (fx.rs:749-800), so even units that do emit light don't light their own hulls (medium confidence).
4. **[major] The hauler's distant mark is an outline.** It is a lit square half a pixel larger behind a dark one (drones.rs:909-913). Also, cells shrink to 0.25 px (`cell_px.max(0.25)`), so an 8 px hauler is an anti-aliased smear (snap-2). Breaks R5 and R1.
5. **[major] The hauler is not biomechanical.** The hull is a symmetric ring: no plates, ribs, eyes, head or tail. Its tentacles are sinew 0.11-0.16 against space at 12-22 and read as a dark clump (snap-13).
6. **[minor] Two of the ten cutter shapes have loose blocks.** In `[" A ","ALA","A A"]`... no: in `["A A"," L ","ACA"]` the top corners touch nothing edge to edge. In `["ALA"," C ","A A"]` the bottom corners touch nothing. Copied from the mockup. Breaks R7.
7. **[minor] The machine palettes are copied in four places and none is named in look.rs.** Copies: drones.rs:935, 993-996; units.rs:91-103, 695-718. storage.rs:236-247 uses darker armour (34-44/255) and a straight mast.
8. **[minor] The reference breaks its own rules in places.**
   - The mockup hauler's vents flicker by `Math.random` every frame.
   - The drill's heat is a formula, not `FIRE`.
   - The replicator's gantry is a 33-block straight truss.
   - Don't copy these.

What matches: hauler armour, dark and hold values are the mockup's (measured armour 82,87,86). The hold shows the ground's own colours. Tentacles are joined in steps. The lamp pulse is the same as the mockup's (lights.rs:57-60). The tunneler's grimy cone is copied faithfully.

### The proposal, trait by trait
- **Matches:** shared parts library, the mockup palettes, weld plus a connectivity check, lights through `fx::emit`, parts weighted by the planet, cached variants, rigs on sockets. A cutter of 3-5 m in 1 m blocks would fix finding 2.
- **Misses R2 (finding 1):** it says nothing about orientation, pixel snapping or MSAA.
- **Misses R1:** "Proportions vary 15%" and tech-level growth must regenerate the design with more blocks, never scale it. The under-8-px mark must not be an outline.
- **Too small for the cutter's organs:** mandibles, an eye, a cargo cell and two vanes don't fit in 3 x 3. They need at least about 5 x 4. Give it a reduced design below that size.
- **Code checks are missing palette tests:**
  - every colour belongs to the named machine palette, with noise inside its range;
  - at most about 12% saturated pixels outside lamps and cargo.
  - The planned 4 px silhouette test checks shape only.
- **Missing a home for the palettes:** they should live once in look.rs, one named palette with steps for armour, strut, light, bone, sinew, dark and vent.

### Challenge
Bake each variant onto the world grid at 16 fixed angles (22.5° apart), using the mockup's `drawTun` method of checking each cell. Give the angle hysteresis so it changes rarely and never by small amounts, and snap position to whole pixels. That gives a staircased machine on staircased ground, hard edges, and no shimmer. It also costs less than rotated quads, because each frame is one lookup of baked blocks. 32 cutter variants x 16 angles is still small.

### What I'd need to see
- Cutters at 0.1 m/px (detail drawn).
- A hauler turning through 10° over 1 s, frame by frame.
- A lamp lighting a hull next to a blast.

### Confidence
High on findings 1, 2 and 4, which rest on code and pixel measurements. Medium on how the light pass treats machines, which is read from fx.rs and not seen in a film.
