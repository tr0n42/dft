## Art critic: the Accumulator after 20 Dec (legs, claws, stack flame, testbed) and the energy storage ships, with the proposal

**Verdict:** rework. The stack flame still reads as a fireball, and it now floats free of the stacks. The claws don't read as claws at play zoom. The energy storage ships are flat static-dithered green blobs. The leg bends are a real step forward.

**Grade:** invented device. I decide how all of it is drawn: blocks, palettes, painters, light and motion. Both the device's spectacle and the chemistry and ground belong to others: spectacle leads on the device, science on the chemistry and the ground. The power booking and the footing physics are not mine.

### Findings
1. [blocking] **The flame is cut loose from its vent and still reads as a fireball.** The code moves the fire source 6 m above the mouth (energy_art.rs:1569-1571, `stack_fire_lift` 6.0). In flame-frames/b-t+000006.683 and b-t+000016.017 (out/critic-tmp/art-acc/b-flame5.png and b-top12.png, 3x crops at 0.5 m a pixel), each flame is a rounded blob with a pale-yellow core. There is about 10-13 px of plain smoke (5-6 m) between the blob's foot and the chimney tops. Benjamin's ruling (taste, 20 Dec): "a flame at a vent stays small and tied to its vent". Making it smaller fixed "obscures the stacks". The shape is still a ball, so "looks like a fireball" is not fixed, and lifting it is a new fault. **Fix:** set the lift to 0. Keep the flame off the hull with a narrow fast jet (r about 1 block, not 1.5 m) instead. The shape should go from a FIRE 3 root at the lip, to FIRE 5, to SOOT within about 2 flame lengths. Fluid-fire direction choice 14 points the same way (Kuwait ratio), but it is a direction, not a choice yet.
2. [major] **The flame does not light its smoke, so it sits on the smoke like a decal.** In b-t+000016.017, the RGB 2-3 px from the flame core is already flat grey: (62,61,59) at x=588, y=100, beside (212,68,18) at x=572. So the warm light does not reach the nearby smoke. Extending the 9 Dec ruling (light on a medium is shown by the medium's own blocks): the soot right round the stack should be warmed a FIRE step, reaching about 2-3 flame heights, through `fx::emit` or the fluid's hot cells. Do not add a halo sprite.
3. [major] **The smoke the flame meets is one flat grey sheet.** Over 30 frames of each take, the grey in the upper 450 rows has a median brightness of 62-63 with a spread (std) of about 10, and its edge is hard against the sky. b6.png covers half the screen this way. That is the "invisible box" look (12 Dec: lit top, darker body at every size). It also has short straight vertical edges (b-top12.png, left edge, about 5 m), which the 18 Dec ruling forbids. Smoke is not under review as such, but it is half of "blends poorly with the smoke".
4. [major] **The claws read as a flat pancake.** acc-walk-anim.png at 0.6 m a pixel (art-acc/feet.png): each planted foot is a dark slab about 4 px tall and about 47 px (28 m) wide. The four talons merge into one bar with no gaps showing. The knuckle arch is 0.3 × 9 m = 2.7 m (energy_art.rs:2124), under 5 px. **Fix:** raise the knuckle to at least 0.5 of the talon length, leave at least 1 block of sky between talons, and make the outer talons longer than the inner ones. In the game frames the feet are below the frame's edge (not shown).
5. [major] **Energy storage ships: the full membrane is two greens dithered block by block.** In ship-anim.png, every pixel of the membrane is (43,147,78) or (54,184,98), checkerboarded with no light or shade (art-acc/ship-full.png). The membrane is drawn as `B::Lamp` in ship_vox_at (energy_art.rs:2687). Extending the 12 Dec rulings ("looks like static", and a flat fill reads as a container): the glow needs a lit top, a darker belly and patches several blocks across. Style choice 10 (16 Dec) asks that the lit part show the charge, not one uniform lamp field. The empty ship passes the rim test (median brightness 33 against 11).
6. [minor] **The legs are lighter than the hull.** w2 (t+2 s): leg median brightness 75-80 against the hull's 70. Direction 17 Dec choice 45 asks for one step darker. That folder has no choice.md, so this is a direction, not a held rule. The cross-rung texture still reads as a chain (habit 15).
7. [minor] **The shimmer fix halves the flicker but doesn't end it.** 408 px a frame that change and change back is still a lot for a still planted leg. `put_at` picks the winning sample per cell, but colour is still decided per sample row, so every hip bob can still hand a cell from one plate ring to the next.

What works: the bends (walk-sheet: the lifted leg has 2-3 smooth waves, the planted legs hold their shapes), the layer order, and everything stays in the Metal palette.

**No art direction exists for the energy storage proposal** (2026-12-20-energy-storage has only brief.md). On the proposal: generated ships of varying capacity are right, because 28 identical lozenges in a line is the programmatic row the 14 Dec ruling rejects. Each generated design must keep choice 10 (plates spreading over membrane as the ship fills).

### Challenge
Shade the legs per cell instead of per sample. For each cell under the leg, find its nearest point on the curve, (s, o), and colour it from quantised s (the plate ring) and o (the light across the leg). Then a ring edge slides along the leg as one line, and no single cell is up for grabs between samples. This removes the remaining flicker by construction. It costs about the same as the current dense sampling.

### What I'd need to see
- A 60 fps difference map of the walk, split by leg (planted vs lifted), to show where the 408 px are.
- Game frames with the feet in view, on rubble.
- The stack at 0.25 m a pixel with `stack_fire_lift` set to 0.
- The ships at 2 m a pixel in the game.
- The testbed's drop is not shown.

### Confidence
Medium-high on findings 1, 3, 4 and 5 (pixels measured; the JPEGs soften the edges but not the shapes). Medium on 7 (I have only the brief's number).

### Questions for the director
1. The Furnace's stack flame: from the root at the lip, what shape, how long and which FIRE steps, so it reads as a vent flame and not a ball (b-flame5.png)? Should it be a steady jet with the cough tongue (devices choice 10) on top?
2. The full energy ship's membrane: what value plan (lit top, belly, a fill line?) and which palette, so that full does not read as a green pill of static (ship-full.png)?
3. The generated energy storage ships: what families of shapes by capacity, and how do they gather at the mother swarm without forming a line?
4. The claws at 0.35-0.6 m a pixel: how many talons, how long and how high, so they read as gripping (feet.png)?
