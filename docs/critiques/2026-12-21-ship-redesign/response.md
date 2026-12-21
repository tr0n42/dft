# Response: the ship redesign (Isopod Tanker), 21 Dec

The reviews are art.md, cinematic.md and performance.md. The director's answers to the critics' questions are in docs/art-direction/2026-12-20-ship-redesign/answers.md. New stills are in out/critic-tmp/r2/ (n05, n02, t425, n2).

## Art

1. **[blocking] Not one welded piece. Accepted.**
   - Belly parts are tucked 3 blocks under the keel on a 2-wide strut. The strut runs on down until it meets the part's first block, and the baked lean is gone.
   - The Fins' stem is drawn whole.
   - A generic weld pass (`weld`, eships.rs) joins any piece still loose to the hull with a 2-wide strut.
   - The new test `every_ship_is_one_piece` flood-fills every kit at 2, 5 and 9 segments and requires one 4-connected piece. It passes.
2. **Parts outshine the energy. Accepted.** `C::Glow` is a step under the fluid: `under(k)` when lit, `body(k)` resting, and ION 3/4 for the singularity (was ION 1).
3. **The turn shows a lattice. Accepted, and the cause was mine, not the new body.** The cylinder used one radius, the larger half's. On the shorter half its samples landed past the column's last block, so the middle showed space. Each half now has its own radius, and the samples are clamped inside the column. Parts are left out of the roll's cylinder. Any gap still in the profile is filled in the hull's dark step. t425.png is solid: a ringed body seen from above.
4. **Ageing pops, all at once. Partly accepted.**
   - Each ship now ages at its own pace (0.7-1.3x), so ships born together no longer change in one frame.
   - The Replete's livery is now the director's teal (92,140,124), off primer.
   - Primer is drawn matte and unfinished: no plate lines, no light steps.
   - **Deferred:** the paint running down from the crest over 8 s (the director's rank wipe), and age out of the cache key. Each ship still changes in one frame at 20, 60 and 900 s, but no longer in step with the others.
5. **Below the arches a box. Partly accepted.**
   - Each window follows its shell's arch: its top is the column's hull top less a plate band of max(5, 0.2 H).
   - Each lap runs down the flank to the keel, and its trailing column carries the lit edge.
   - **Deferred:** the keel bowing 1-2 blocks per shell.
6. **The 6 m three-colour test. Deferred.** The windows are now about twice as tall, which should help. The far band in the lit step (the director's answer) is not built. To check at 6 m a pixel.
7. **Hollow Receiver and Hatch. Deferred** (parts.rs `inside`; the director's fill with a 2x2 valve centre).
8. **Colours outside the palettes. Partly accepted.**
   - The age-2 `mix` is gone.
   - The literals `[0.2,0.2,0.2]` and `[0.86,0.82,0.72]` are now STEEL and STEAM steps.
   - The Hercules turns between two colours, not a mix.
   - **Deferred:** the liveries as named palettes in look.rs. That is part of Benjamin's call on whether the new palettes go game-wide.
9. **Dark liveries sink into space. Accepted.** These are the director's raised main steps: Goliath 58,52,46; Trilobite 54,48,44; Firefly 52,48,56; Bombardier 46,56,88.
10. **The checkerboard haze. Deferred.** It is the light pass round the ship, not the ship. To check round other emitters.

**Challenge (wrap the tergites down the flanks): accepted.** Built as finding 5.

## Cinematic

1. **The fluid no longer the focus. Accepted.** Windows run from the belly band to the plate band under each arch: about 60% of the shell under the crest. Chips sit only in the upper half of the plate band, clear of the frames.
2. **The belly parts read as debris. Accepted.**
   - They are tucked and welded (art 1).
   - **The trail (choice 11) is built.** Each ship has a swing spring 0.45 s behind its acceleration and its pitch. Hung blocks shift by sway × depth at paint time, with no redesign.
3. **The ship becomes a skeleton at the hang. Accepted** (art 3).
   - **Not changed:** the hammerhead pitch for ships over 200 m. The director prefers under 60°. That is a change to the turn's shape, left for the next round with a film of a ship alone.
4. **Growth unreadable on Replete. Accepted** (art 4: teal livery, matte primer).
5. **The sawtooth lost in grime. Accepted.** Points are 2 blocks longer (6-11, Trilobite 9-11), and the tide band no longer runs onto them.
6. **The ships upstage the swarm. Deferred:** the hull a step down beyond 1 km of the camera.

**Spectacle lever (`store_strain`, `store_growth`): deferred.** They are written down here and in HANDOFF.md. The strain's slits are built at spectacle 0 (below).

**Challenge (the overlap is the gauge): accepted, as the director answered.**
- Each lap holds a 2-row slit under its lip.
- At paint time the slit is in the lap's shadow when the store is under half full.
- Row 0 takes the top layer's light past 50%, and both rows past 85%.
- It is lit each frame and never redesigns the ship.
- The crown lift with fill is gone.

## Performance

1. **No whole frames at close zoom. Accepted.** The bench was run at 0.5 and 2 m a pixel (out/shipbench-r2.txt; numbers in HANDOFF.md). It was one run each, not three.
2. **Every block re-uploaded each frame. Deferred.** The challenge (bake the still hull, paint only what changes) is the right next step for the ships' cost. Not built tonight.
3. **Design spikes. Partly accepted.**
   - The fill is out of the design key. Only the Hercules keeps two states, either side of half full. Crossing an eighth no longer redesigns the fleet.
   - Ships age at staggered paces.
   - Designs still build on the main thread, one a frame, before the off-screen check. **Deferred:** building them on the draw pool.
4. **Cache size. Deferred** (the sparse `far`, Raw colours only in `base`, a cap in bytes). With the fill out of the key there are about 8x fewer designs per ship.
5. **Heap churn. Deferred** (reuse the Raster's buffers).
6. **Noise, no before. Accepted as a fault in the evidence.** The new bench is still one run per scene. The before (c5586f8) is not rerun.
