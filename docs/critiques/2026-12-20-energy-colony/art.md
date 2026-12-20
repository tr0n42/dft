## Art critic: the energy colony (first build)

**Verdict:** rework. It is built from blocks with the shared machine metals, tier palettes and `fx::emit`. But it breaks "nothing pops" in four places in the code. The state players see most (empty) reads as two rigid grey cones, and when full it is two flat polka-dot eggs.

**Grade:** invented device, so spectacle leads on the device. The colony is picture only, so science has nothing to settle here. Art decides how it is drawn. Direction: choice.md (The Colony, about 75/25 machine to flesh, procgen connective parts, plus Benjamin's note on the prototype). **No direction exists yet for the reworked network** (sacs with nodes, filaments, nests, centres). The numbered choices in direction.md belong to the unpicked mix, so I cite them only where choice.md carries them over (capacity and fill shown apart). style-choices.md (the exotic family) doesn't apply: only tier 0 is shown.

### Findings
1. [blocking] **Pops** (code; nothing filmed shows them):
   - A budding sac is skipped until `g >= 0.5` and then drawn at full size (colony.rs:541).
   - The drape profile changes to the oval at `f > 0.45` (99). Baked fill 3 (0.375) and fill 4 (0.5) therefore have different silhouettes. The ±6% `beat` (532, 545) flips between them whenever the sac's fill is near 0.44, so the cone and the oval swap every few seconds.
   - A relay's second sac appears or vanishes when burn crosses 0.5 (639).
   - Extra relays and umbilicals appear or vanish when `at(a).1` crosses 0 (652, 677).
   - Taste 4 Dec and 20 Dec. To test: `DFT_COLONY_FILL=0.22` with 2 sacs gives the first sac a fill of 0.44.
2. [major] **The umbilical's seed comes from the centres' angles ×1e4** (682). The whole umbilical (waves, knots, split, gap) re-rolls every time the mother's centre or a walking Accumulator moves 1e-4 rad (about 0.15 m at about 1.5 km). In the 12 s film the centre held still, so it isn't shown. Seed it from something that persists (the Accumulator's id, or the index of the relay slot).
3. [major] **Shimmer risk.** Each sac's angle sways continuously (533-534) through `Raster::new` with exact angles and `put`, where the later block wins (396-399). That is the cause of the 20 Dec "flash and shimmer". The filament's grain is indexed by point number (445-449), and the point count `n` (277) changes as the length flexes, so the grain reshuffles. Use `put_at` or angles rounded to turn steps, and grain by distance along the filament.
4. [major] **Empty sacs are rigid cones.** The fill was 37 of 50,000 E for the whole 600 s run, so this is the common picture. In fr0 (the 600 s frames, x 540-760, y 300-500) there are two straight-sided grey triangles splayed in a V from the hub, like fir trees. Their axis follows the filament (547), up to ±1.3 rad off plumb (489). There is no motion when empty: `beat` scales with f. This is what Benjamin rejected on the prototype ("pretty rigid"). They should hang plumb toward the planet under their weight, with the filament taking the angle, as slack, bottom-heavy, uneven drapes.
5. [major] **Full sacs are flat polka-dot eggs** (fill1-150s.jpg, x 500-760, y 360-590):
   - The body is one flat FIRE × 0.72 rust colour, about (147, 50, 14). It has no lit top, no shade and no per-block dither: `C::Sac` ignores the grain `g` (341-356), and the continuous `k` (354) gives colours between palette steps. That breaks art-style.md §1 and the 12 Dec "container" ruling.
   - Two smooth ovals: the 9 Dec "weather balloon" ruling.
   - The plates sit on a fixed, staggered 7×5 lattice (118-122) that reads as an even grid (14 Dec ruling). They **shrink** as the sac fills (123-125) when they should stay fixed and part. The carried-over "capacity and fill apart" (the director's default 29) asks for plates that never change size.
   - Saturated pixels are 62% of the non-sky pixels in that box, against the director's bunting check of 45% or less.
6. [major] **The umbilical reads as a rail.** It is a two-tone stripe with bone rungs about every 15 px (crop of fill1, x 540-700). Its pulse is a lit patch sliding along it (433-440), which is the "dots sliding on a cable" the director flagged as the obvious version. At 3 m a pixel (wide-fill06) it breaks into a dotted 1 px line.
7. [minor] **An invisible box.** In fill1 there is an axis-aligned brown rectangle between the two lit sacs (about x 590-650, y 420-490), mean RGB (28, 22, 20) against the sky's (10, 9, 16). It reads as an invisible wall (18 Dec ruling). I can't tell its cause; probably the two lights overlapping in the light pass.
8. [minor] **The hub and the strands.**
   - The hub is a cog, radially even with 5-7 evenly spaced spokes (185-191): readable geometry.
   - The strands from hub to sacs are 1.6 m of dark sinew, 2 px dark on dark, so the sacs look unattached.
   - Hard-coded colours at 332 and 368.
9. [minor] **Small at play zoom.** At 3 m a pixel the mother is about 30×40 px: two orange specks under the swarm. Art-style.md §7 says the blockout must read first.

### Challenge
Hang the whole cluster as one weighted rope system: a cheap Verlet chain per filament, with each sac as a mass proportional to its fill. Then fill reads as droop: a full colony sags heavily toward the swarm, an empty one hangs light and drifts. The sacs hang plumb and swing a little, and the angles of the filaments come from physics, not from `dir`. This removes finding 4 and the arbitrary splay. It gives slow, heavy motion for free (10 Dec), and draws continuously instead of through 9 baked silhouettes (finding 1). It is a picture-only cheat that no eye can see through.

### What I'd need to see
- A tape at 60 fps of 20 s at 0.6 m a pixel with `DFT_COLONY_FILL` set to 0.22, then 0.5, then a sweep from 0 to 1.
- A sac budding.
- A walking Accumulator's relay and umbilical.
- The mother's centre drifting (minutes, at 30×).
- The colony at fills 0.6 and 1 at 6 m a pixel.

### Confidence
Medium-high on the stills and the code. The pops and the re-rolled seed are read from the code, not seen in film.

### Questions for the director
1. With no direction yet for the reworked network (sacs, nodes, filaments, nests, centres), what silhouette should an **empty** sac take at 0.8 m a pixel (a plumb drape, a crumpled bag, a folded fan of plates), given that it is the common early state?
2. What should replace the round hub with its evenly spaced spokes (the distribution centre), so that it reads as a node in a hanging network and not a wheel?
3. How should power moving along a filament show, now that the beads are sliding lit dots: a squeeze, a flicker in the filament's own blocks, or the filaments thickening?
4. Should a sac's top node and its tip node carry the plates and colour of its density, so that a full sac isn't one flat rust oval?
