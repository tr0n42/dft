## Art director: energy storage ships, answers on the Isopod Tanker build

### Answers to the critics

**Art 1: should the windows follow the arches, with the laps running down the flank?** Yes. Drop the straight band. The arched windows answer cinematic finding 1 as well.
- **Laps:** each shell's trailing edge is a lap 3-5 blocks wide. It runs from the crest drop all the way down to the tip of its underside point, leaning back 1 block every 4 rows (stepped). It is drawn over the next shell, with a 1-block lit-livery front column and a 1-block grime shadow on the next shell.
- **Window top:** in each column, the window top is that column's hull top minus a plate band B = max(5, round(0.2 H)), stepped with the arch.
- **Window floor:** one straight row shared by every shell, at keel + 0.12 H, so the strata and the level line up across windows.
- **Result:** a window is about 60-65% of the shell's height under the crest and about 45% at the dip. It sits 2 blocks clear of the laps on both sides. The frame steps follow the arch (BRASS 2, with a BRASS 0 lip on every top step).
- **Wear near the windows:** no chips or big wear within 4 blocks above a frame. Chip centres drop to STEEL 2 and 2-5 per shell, kept to the upper half of the plate band. They are now the loudest thing on the hull and must not be.
- **Keel:** each shell's belly bows down 1-2 blocks mid-shell, so the keel is a row of shallow arcs, not a line.
- **Underside points:** 6-10 blocks long (was 4-8). The tide band's top stops at least 2 blocks above the keel. Paint the points in livery shade with a 1-block grime tip and no tide noise (cinematic finding 5).

**Art 2 and cinematic 1: how do the belly parts hang?** Weld each part to a socket. No visible gap and no stick legs.
- **Socket:** a 3-wide STEEL 2 boss at the lowest block of each shell's belly arc.
- **Strut:** 2 blocks wide and 2-3 long, in livery shade with a 1-block lit front edge. The part's first non-empty row is welded to the strut's bottom row, which fixes the empty top rows of round parts.
- **Size:** parts are 5-8 wide and 4-7 tall. The keel-to-bottom drop is 6-10 blocks, never more than the neighbouring underside point plus 2. Points and parts then make one alternating comb (point, part, point), and that comb is the legs read at 2 m a pixel. Neighbours differ by at least 1 block.
- **Lean:** take the baked lean out. Lean comes only from motion.
- **Sag filament:** a 1-block line in `under(k)` running down the strut's back face and ending in the part's top block. It is decoration only.
- **Fins:** draw the stem on every row.
- **Receiver and Hatch:** fill their insides with livery shade plus a 2x2 dark valve centre, so no hollow squares are left.
- **Glow:** parts use `under(k)` at ION 3 at most, and are lit only as 1-block lines or 2x2 lamps. My E6 stands, and the build broke it.
- **Trail (choice 11):** each ship has one spring on its sideways acceleration and roll rate: critically damped, time constant 0.15 s, settling in 0.3-0.6 s, shear s clamped to ±3 blocks at the part's bottom. Row r below the socket shifts round(s·r/depth). Each row moves at most 1 block from the row above, so the part stays one piece and keeps its colours. It is a paint-time offset on part cells only, with no redesign.
- **Test:** flood-fill every design in the viewer and require one 4-connected piece.

**Art 3 and cinematic 2: what should the Replete's livery be?** Both changes.
1. **New livery:** move Replete off primer to **LIV_REPLETE**, a teal-green chitin: 92,140,124 / 70,112,100 / 52,84,76 / 36,56,52. Its main step is luminance about 102 and its grime about 51, above the floor of 31. Teal is the complement of red-oxide, so a primer shell jumps out at 2 m a pixel. No other kit owns teal.
2. **Primer looks unfinished on every kit:**
   - flat, with no plate top-row highlight, no rivets, chips or streaks;
   - seams at the shade step;
   - 1 block in 7 a PRIMER 3 brush-skip;
   - the frame is bare STEEL 2 until stage 2, when the brass is fitted with the livery.
3. **Palettes move:** every livery becomes a named palette in look.rs, as choice 7 already said (art finding 8). Replace the `mix(cc, sc, 0.5)` and literal colours with steps from those palettes.

**Art 4: how does a shell's age arrive?** The paint runs down from the crest. This matches my new-ship beat ("livery painted down from the crests").
- **Rank:** bake one rank byte per block, once: rank = (rows below the shell top) × 4 + hash(block) % 6. That gives a ragged front, with drips leading by up to 1.5 rows.
- **Stages 1 and 2:** progress p = (now - t_stage) / 8 s. A block shows the new stage once rank < p × max_rank. Optionally, 3-5 couriers ride the front during the 8 s (they are free and visual only).
- **Stage 3 (weathering):** no wipe. Each chip, streak and tide patch gets its own time, t3 + hash in [0, 600] s. Streaks grow down 1 block every 3 s from their source.
- **Stagger:**
  - stage thresholds get a per-shell offset of hash(seed, shell) in [0, 6] s;
  - each shell keeps its own build time (fix eships.rs:1557-1558);
  - a new ship's shells are built at birth + i × 1.5 s, not all at birth.
- **Cost (performance finding 3):** take age out of the design cache key. The design holds the final-stage colours. A shell in transition keeps a sparse side table of its previous-stage colours, and the paint loop picks per block by rank. Weathering features are a mask with appear times. No fleet-wide redesigns.

### Where findings fight the direction

- **Cinematic challenge, "the overlap is the gauge": adopt it, and drop my crown lift.**
  - The lift's 3 blocks can't be seen at 2 m a pixel. Keyed to fill, it forces a redesign of the whole fleet every eighth crossed (performance finding 3).
  - Instead, reserve a 2-block column of always-solid "lap" cells inside each lap. At paint time they show grime shadow when empty. As fill rises, 1 and then 2 columns take the top layer's lit step, with the open threshold at 50% fill and both columns open at 85%.
  - This is solid and keyed per frame, like the tank glass. It survives at 6 m a pixel and keeps the turn's rings solid.
  - Take it onto the lever as `store_strain`: at 1, the slits open at 30%, and near antimatter or singularity layers a rivet pops loose as a 1-block fleck every 4-8 s.
- **Art finding 3 (the turn as a lattice): agree.**
  - In the roll, fill each column solid between its lowest and highest block, using livery shade.
  - The full-height laps paint as the solid rings.
  - The hammerhead pitch is the cinematic critic's call. My preference is to keep ships over 200 m under 60° of pitch and let the roll carry the turn.
- **Art finding 9 (dark liveries sink into space): my liveries were too dark.**
  - Raise the main steps: Goliath 58,52,46, Trilobite 54,48,44, Firefly 52,48,56.
  - Floor the grime step at luminance 34.
- **Art finding 6 (the window's light band lost at 6 m a pixel): the arched windows help. Also:**
  - draw the far read as a band at least 2 px tall;
  - draw it in the densest present layer's lit step.
- **Cinematic finding 6 (ships upstage the swarm): agree.** Drop the hull one step beyond 1 km. The fluid's band keeps its step.
- **The spectacle lever's `store_growth`: agree as proposed.** At 0 the segment buds over 14 s. At 1 the full beat plays: the fan unlatches over 3 s, then the steel-to-primer wipe, then every ship's level dips together.

No answer here breaks a rule in docs/art-style.md, so nothing needs Benjamin before tonight's build. He still has not picked the Isopod direction itself (there is no choice.md).

### Confidence
Medium-high. It rests on n02a, n05 and turn-4.25 (read directly), both critics' measurements, and the age code (eships.rs:533). Two numbers are untested guesses and need a viewer check: the slit thresholds, and the teal's contrast against primer at 2 m a pixel.
