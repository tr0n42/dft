# Face-on voxel haulers: response to the design-stage critics (15 Dec 2026)

Built as `hauler.style = 3` (game/src/machines.rs: `hauler_vox`, `vox_turn`,
`hauler_design_vox`, `turn_cells`), the game's default now; the side-on
redesign stays as style 2. The viewer draws it (turns.png; machine-viewer.bat).

The biggest change from the proposal is the art critic's challenge: the
block model is not photographed per degree but turned in whole columns.

## Accuracy

1. [blocking] Seven yaws with ±22.5° can't keep it upright: **accepted.**
   7 turns × 16 upright steps (112 pictures a design); shaded in its own
   frame before the step (its own up). Banking: not built (none asked for
   yet; it would be a one-step offset).
2. [major] Turning shrinks the hold: **accepted.** Columns holding hold
   cells never drop, the flank never shows ore: every picture shows all n
   cells (test `face_on_haulers_are_whole_at_every_turn`, all 112 pictures,
   three seeds, three hold sizes). The drum was not needed.
3. [major] Today's turns lose hold cells: **accepted** for style 3 (organs
   that collide take the nearest free cell out to two away; tested); style
   0-2's `bake_hauler` keeps the one-away search: **open** (not tested).
4. [major] Size against the sim's numbers: **open** (the face-on hauler is
   about the old footprint; dock gap, push gap, cull width and hover
   clearance are still fixed numbers).
5. [minor] Hold depth: **accepted**: only the front face shows ore.
6. [minor] Bank by acceleration: deferred (no banking yet).
7. [minor] Hull mass: noted; only matters for wrecks.

## Art

1. [blocking] Top/bottom faces never seen: **accepted.** Shading from the
   model's smoothed front depth (its slope, lit from above and in front),
   three steps per material (`Metal::lit`, `LIGHT_STEPS`, `SHADOW_FLOOR`),
   dithered in patches of three blocks.
2. [major] Contour rings and stripes: **accepted**: no photographing; whole
   columns. Plate seams on the frame and flanks.
3. [major] Recessed eyes vanish: **accepted**: flush, in a dark ring, and
   their columns never drop (four eye cells in every picture, tested).
4. [major] Each yaw reshuffles: **accepted** through the challenge (column
   drops in a fixed seeded order; flank columns added front-first). Changed
   cells per step not yet counted on tape: **open**.
5. [major] Palette as materials, not a ramp: **accepted** (`Metal::lit`).
6. [minor] One piece at every picture: **accepted** (tested, all 112).
7. [minor] Light after tilt: shaded before the upright step, its own up (the
   accuracy critic's rule for the 16 steps); banking not built.
- Challenge (turn in whole columns): **accepted**, built from the block model
  (its front and the outer skin of its flanks), not a 2D relief, so the model
  stays the source.

## Cinematic

1. [major] No pose for the climb: **deferred** (pitch pictures).
2. [major] The 16 turns aren't banking: **accepted** (accuracy 1).
3. [major] Yaw steps pop: **accepted**: a turn plays a picture every 0.09 s
   toward where it flies (drones.rs `hauler_yaw`); eyes leading the body:
   deferred.
4. [major] 1 m blocks blur the organs: eyes and hold kept whole by the
   column method, not by a finer model; the voxel size stays 1 m (Benjamin's
   exception).
5. [major] Face against hold: **accepted**: the hold is the biggest form in
   the middle of the front, the head smaller above; flanks have ribs, seams
   and a pod with a vent. Ore wrapping round the corners: rejected (the
   accuracy critic: only the front shows ore).
6. [minor] Light baked vs the light pass: shading steps are baked; the light
   pass still lights the hull as before: open for the build round.
7. [minor] art-style.md still asks for tails: **open** (to fold the no-tails
   ruling in).
- Lever parts and the breakable model: deferred.

## Performance

1. [major] Pictures undercounted: **accepted** (112 a design, 1,344 in all).
2. [major] Bake unmeasured, in a frame: **measured**: 6-16 ms a design (the
   test prints it); the 12 designs are made side by side, a thread each; the
   viewer's whole pass 220 → 89 ms. Still on the first frame that draws
   haulers: **open** (a worker thread at load).
3. [major] Voxels only at design time: **accepted**: 7 column pictures a
   design, then the 2D turn of each.
4. [minor] Colour per frame: **accepted** for style 3: each hull cell's linear
   colour is baked; grime per design and block.
5. [minor] Locks and lookups per hauler: open.
6. [minor] Cache never evicted: **accepted**: only the newest numbers' designs
   are kept.
7. [minor] Frame cost neutral: not yet measured in the game: open.
