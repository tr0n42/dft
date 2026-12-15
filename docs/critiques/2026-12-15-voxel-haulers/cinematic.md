## Cinematic critic: face-on voxel haulers (design proposal)

**Verdict:** pass with changes. Baking a 3D model into sprites is the right tool, but the turning it adds is aimed at the move haulers make least. As written, the shots would pop from one angle to the next and blur the hauler's eye and hold.

**Grade:** invented device. That puts me in charge of the device: how it looks, moves and fails. Science keeps the honest hold (one cell per 150 t). Art decides how it is drawn: grain, palette, light.

### Findings
1. [major] **The headline move gets no new pose.** A hauler's job is the climb to the mother swarm (data/economy.toml:69). Facing is set only from movement along the surface (game/src/drones.rs:1748-1756). The proposal ties yaw to that sideways speed, so the lift-off, the payoff of every cycle, shows the same face-on picture as hovering. Add pitch shots: nose up 15-30 degrees on lift-off, so the belly and its lit vents show, and nose down when settling in.
2. [major] **The 16 turns are not banking.** They keep the hauler upright to the planet: `angle = atan2(y,x) - 90 degrees` (drones.rs:1742-1743, 1758), and the camera never rotates (view.rs:23-25). Allow only ±22.5 degrees of tilt, as the proposal says, and haulers on the planet's flanks would lean up to 67 degrees off their ground and look like they are falling. Every yaw needs all 16 tilts, with banking on top.
3. [major] **Yaw steps would pop.** art-style.md:79 says "nothing pops". I built a toy face-on hull (22x12x10 m, 1 m blocks, nearest face wins) and shot it at 0/15/30/45 degrees (out/critic-tmp/cinematic-voxel-haulers/toy.py, toy_sheet.png). Each 15-degree step changed 21, 32 and 35 of about 220 cells (10-16%). At 0.1 m a pixel that is a jump. If the steps follow speed with a hold before each change, they pop at odd moments. Instead, play a turn as animation at a fixed pace (about 80-100 ms per picture) through every picture, the way Donkey Kong Country did. Let the eyes lead: the eye cluster moves in its socket one picture before the body turns. That is the anticipation and the surveying eye of the 9 Dec spotter ruling.
4. [major] **1 m blocks shot onto 1 m cells blur the organs that say what it is.** In the toy the 2x2 eye drops to 2 cells at 30 and 45 degrees, and the hold window falls from 40 cells to 25 at 45 degrees (62%). Model at 0.25 m (the proposal's "one number") and shoot onto 1 m cells by vote, the most important part winning (eye, then ore, then socket, then hull). The toy then holds the eye at 3-6 cells and the ore at 35-45 at every yaw. What is drawn stays 1 m blocks **[defers to art]**. My toy is a smooth egg shape, so these are indications, not measurements.
5. [major] **Face against hold.** Seen from the front, a brow, jaw, horns and an eye socket will take the focus. The hold sits "below or beside" it (proposal.md:36). What a hauler is for is its hold (13 Dec identity ruling; last round's brightness order). Make the hold the biggest, brightest form on the front, at least 35% of it, with the head a smaller mass above. Wrap the hold round the front corners, so turning shows ore on the flank and every trip shows how deep the load is. Give the flanks their own organs (ribs, pods, vents). A flank only "a step darker" won't sell the turn: at 45 degrees it is about 10 m × 0.71 / 1.5 ≈ 5 px wide at 1.5 m a pixel.
6. [minor] **Light baked "from above" fights the one light pass** (art-style.md:42-44). A fireball below would still light the top faces. Bake which way each cell faces (front, side, top, under) and let the light pass use it **[defers to art]**.
7. [minor] **Docs conflict.** art-style.md:58-59 still asks for "ships with a head (eyes) and a segmented tail". Benjamin's no-tails ruling (taste/art.md:107, 15 Dec) is newer.
8. [minor] **The hold's honesty.** At 45 degrees the hold window is shortened while `hauler_hold_cells` is fixed **[defers to science]**.

### The lever (drawing only; at 0 the hauler as designed, at 1:)
- `hauler_pitch`: lift-off nose-up 30 degrees, vents doubled; landing nose-down with arms flung forward.
- `hauler_bank`: rolls up to 22.5 degrees into sideways moves and swings back past level once.
- `hauler_turn_lead`: the eyes lead the body by two pictures and hold a beat on the camera when it passes face-on.
- `hauler_laden` (round two, still open): when full it sags, pitches nose-down and tilts toward the heavy side.
- `hauler_fill` (round two): each new hold cell glows and fades over 0.6 s.

### Challenge
**Keep the model in memory as the thing that breaks.** The 13 Dec ruling says carriers caught in a blast "fall apart, and distribute it's material on the ground below". A sprite can't fall apart convincingly; a block model can. When it is hit, groups of plates shear off as debris blocks, the hold spills its actual ore cells, and the damaged model is re-shot only then (rare, so cheap). That follows art-style.md §7's stages (cracks, then breaking, then falling) and gives the model a payoff no flat drawing has: the hauler's destruction shows what it was carrying. Where it could be seen through: at 0.1 m a pixel in the frame it breaks, if the debris doesn't match the blocks drawn the frame before.

### What I'd need to see
- The block model in machineview at 7 yaws × 16 tilts, at 0.1, 0.4 and 1.5 m a pixel.
- A tape of lift-off and of a sideways flight, at 1x and 0.25x.
- A hauler on the planet's flank (at 90 degrees).

### Confidence
Medium. High on finding 2 (read from the code). Medium on 3 and 4: they rest on a crude toy shot, not the real design. Medium on 5, which is reasoned from last round's measurements and the 13 Dec ruling.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-voxel-haulers\toy.py, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-voxel-haulers\toy_sheet.png
