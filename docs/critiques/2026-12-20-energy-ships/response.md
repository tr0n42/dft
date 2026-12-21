# Response to the build critics: energy storage ships (20 Dec 2026)

The director's answers to the art and cinematic critics' questions are saved word for word in
docs/art-direction/2026-12-20-energy-ships/answers.md.

The work is in two commits:
- 687898e, the engineering half;
- c5586f8, the rebuild to the director's answers.

## Measured after the rebuild

**Ships' own drawing time** (`shipprof`, this PC, 48 ships, all in view, 9 segments, five layers forced):

| Zoom | Median | p99 | Max |
|---|---|---|---|
| 0.5 m a pixel | 10.85 ms | 15.49 ms | 16.23 ms |
| 2 m a pixel | 3.36 ms | 4.28 ms | 4.39 ms |
| 6 m a pixel | 1.28 ms | 4.57 ms | 5.29 ms |

- At 6 m a pixel the worst frame was 61.54 ms before new designs were spread over frames.
- Two ships close in (0.5 m a pixel) took 0.42 ms before the rebuild. This was not measured again.

**Tests:**
- game eships: 2 pass. `the_fluid_drawn_holds_the_store_densest_lowest` is new. It checks three mixes, each level, on end and at 45°: each kind's share of the glass is within 3% of the store's, or 6% with a lens, and the interfaces never cross.
- look.rs palettes test: 1 pass. It now checks the ships' copies of FIRE, PLASMA and ION.
- The sim library: 32 pass.
- tests/swarm.rs `the_energy_ships_grow...`: passes.

## Accuracy

1. **Slosh and lean backwards on ships heading the other way** — **accepted** (687898e). The tilt's equilibrium is `-acc·facing/g`, and the lean has no `face`.
2. **A full tank opens a gap at its ceiling; the dish loses volume** — **accepted**:
   - 687898e: the surface swings no further than the room above it, and the dish was taken off the free surface.
   - c5586f8: the levels are now found by volume along the fluid's own up. Every interface's shape (slosh, rolls, lozenges, bulge, bloom, jet) is made to average zero over the tank, weighted by each column's glass. The new test checks it.
3. **Two gravities in one tank** — **accepted** (c5586f8). There is one `G_TANK` = 4 m/s².
   - It sets each mode's period, ω² = (πg/L)·tanh(πh/L), giving about 25-35 s for these tanks.
   - It sets the static tilt, a/g.
   - Each interface's period is slower by √2 (its density step), and the idle wave runs at the same ω.
   - The value 4 is spectacle's choice ("slow and heavy", 10 Dec). `store_slosh` scales the tilt.
4. **The density multiplier changes fluid already packed** — **rejected**, kept on purpose and written down in src/cells.rs.
   - Buying it is a refit of the cells' cores, so room appears at once. That is the upgrade's payoff.
   - "Cell density" packs new fluid only, which is the game-flow critic's "Settling" idea (in the ledger).
   - Energy is conserved either way.
5. **The fluid has no mass on the books** — **accepted as written** (687898e). src/cells.rs says the medium is massless (energy suspended, "total sci-fi") and a segment's mass is its hull.
6. **The ironclad hides the level** — **accepted** (c5586f8). A 3-block slit at each segment's middle shows the level as on every ship. The ironclad is also kept off the swarm's first two ships.
- **Challenge** (one gravity, standing-wave modes, amplitude limited rather than clipped) — **taken in part**:
  - one gravity: done;
  - shapes that add no volume: done, by making each one average zero;
  - the surface limited by the room above it: done.
  - The modes are still one tilt and one idle wave per interface, not a full mode sum.

## Cinematic

1. **The candy stripe; the top kind the dullest** — **accepted** (c5586f8), to the director's value plan and the Geoid Dome:
   - one lit line over a dark body, the lit-to-body contrast climbing about 48 → 225 up the kinds;
   - the singularity a black lens with a crest rim, hot spots and falling motes;
   - at 6 m a pixel, three colours.
   - Not yet seen by Benjamin.
2. **The exotic layers never threaten the ship** — **accepted** (c5586f8):
   - fusion: keepers crawl the glass at its band and crowd to the last flare, with push lines; flares dome 3-5 blocks and scorch the back plate for 60 s;
   - antimatter: flashes land on its ribs at 1.5 a second, a fifth leaving a 60 s scorch; a keeper burns out every 40-90 s and falls through the swarm;
   - singularity: its back plate sags over the lens; the jet vents from a dorsal spiracle into space (today 2 blocks, 0.6 L, 1.2 s, every 25-40 s; at the movie end 3 blocks, 1 L, 2 s, every 15 s); dust curves into it;
   - all of these on `store_containment` and `store_jet`.
3. **The turn is a card flip** — **accepted** (c5586f8). The turn is the director's rear, roll and tip:
   - It pulls up 3 s, hangs and rolls 2.5 s, tips over 3 s, then pulls out 1.5 s.
   - It never stops but at the hang.
   - The roll is drawn as a cylinder, so the outline never narrows. The back faces the eye at the middle of the roll, with a dark suture.
   - The fluid follows the pitch 0.6 s behind and settles into slabs across the body at the rear.
   - Seen in the viewer only (DFT_SHIP_TURN). **Not yet filmed frame-locked in motion**, as the director asked (choice 21).
4. **The power state doesn't read; empty looks part full** — **accepted** (c5586f8):
   - Every layer is no longer forced to a drawn cell (choice 5 replaces choice 7), so a near-empty store shows what it holds.
   - The hull swells with the fill on every kit: the window bows out and the plates part.
   - Empty ships ride 0.4 of a lane lower, cruise at half speed, and their vents dim.
   - Full ships' lamps run hot and their spiracles breathe steam.
   - Combustible drips at a belly seam every 5-10 s.
5. **The ironclad hides the show early** — **accepted**: not on the first two ships.
6. **A delivery is not a beat** — **accepted** (c5586f8):
   - Each up-courier's arrival opens the belly valve for 0.6 s and blooms the kind it brought along the floor. The bloom spreads 4 to 8 blocks and lifts every interface near the dock by a block for 2 s (`store_bloom`).
   - The Accumulators' own cells still flicker the valve at random (15%), because their arrivals are timed in energy_art.rs, not here. **Deferred.**
7. **The kits are recolours at play zoom** — **partly answered**: tergite scallops, the tortoise's shield and the stag's split mandibles help, but at 2 m a pixel most kits are still one capsule. **Deferred** to Benjamin's eye on ship-looks.bat.
8. **A dark dithered disk round each ship** — **accepted**. The light now leaves from the window's lower side, at 0.35 L, two lights on ships over 6 segments, in the densest kind's lit step. A faint disk is still there in the game frames (the light engine's own dither). **Deferred** to the light engine.
- **Spectacle lever** — **accepted**: `store_jet`, `store_slosh`, `store_containment` and `store_bloom` are on the lever (src/spectacle.rs), read through `unreal`.
- **Challenge** (the densest kind owns the creature) — **taken**: each kind present now marks the outside (choices 12-16).

## Art

1. **[blocking] The tortoise flange is a hollow ring** — **accepted** (c5586f8). It is now a dome:
   - joined along the whole top line, and down to the belly line at both ends;
   - its front lobe over the head;
   - veins radiating every 6-9 blocks, crossed now and then, thickening to 2 blocks at the edge, with no rim;
   - its cells stepped by the fill.
   - "Half opacity": over the body, its colour is half the armour's. Over space it is drawn solid, because the ships' mesh doesn't blend. **Disagreement noted for Benjamin's eye.**
2. **The pastel rainbow** — **accepted**: the director's value plan (see cinematic 1).
3. **The energy ramp doesn't climb** — **accepted**: the singularity is the lens, the only shape in the window.
4. **The flattened flip** — **accepted**: rear, roll and tip (see cinematic 3). The squash is gone.
5. **Flat panels, not biomechanical** — **accepted** (c5586f8):
   - grain on the accents (three steps by the block's own roll);
   - striae on the wing cases;
   - tergites overlapping 2 blocks with a lit lip and a shadow, each domed;
   - ribs of sinew bowing 1-2 blocks, swelling to 3 at the plates;
   - the membrane in dark grain with stretch marks;
   - three-part legs with a spur and swollen joints;
   - oval eyes with a sheen row;
   - a spiracle per segment.
6. **The exotic layers leave no mark** — **accepted**: see cinematic 2.
7. **The checkerboard disc** — **accepted in part**: see cinematic 8.
8. **Three kits don't read** — **accepted**:
   - stag: the far mandible 4 blocks back, a 3-block tine;
   - firefly: a lantern of 3 bone rows with the window above;
   - bombardier: blue-black wing cases with an ION 4 sheen, its orange on the head and pronotum.
9. **Colours copied as literals; smooth fades** — **accepted**:
   - FIRE, PLASMA and ION are copies checked by look.rs's test; CRIT, HALO and SOOT come from acc_devices.
   - `mixc` is gone: the mote and flash fades step through the palette, and carried cells are lit or not.
- **Challenge** (one window per segment) — **adapted** as the director answered: the overlapping plates and the swelling, but the window kept continuous.

## Performance

1. **Threads from the simulation's pool** — **accepted** (687898e): `crate::sim::on_draw_pool`. **Not yet measured during a 1 Mt blast.**
2. **168-byte six-corner meshes; buffers not kept** — **buffers accepted** (687898e: kept from frame to frame). Sending the ship blocks through rects is **deferred** to a performance pass.
3. **Not a frame measurement** — **accepted as a gap**:
   - The numbers above are still `shipprof` only, now with max as well as p99.
   - `frame_ms`/`main_ms` at 2 m a pixel, quiet and in a blast, is **deferred**.
4. **The design cache cleared all at once** — **accepted**:
   - 687898e: the least recently used half goes, not all.
   - c5586f8: at most two new designs a frame. A ship without one shows the nearest fill it has, or its design from before it grew, or waits a frame or two (a loaded fleet comes in over about half a second).
   - Worst frame at 6 m a pixel: 61.54 → 5.29 ms.
5. **Flight falls behind game time** — **accepted** (687898e): stepped in quarter seconds through any jump.
6. **Every block laid again every frame** — **deferred** with finding 2. The sprite-per-ship challenge is deferred there too, and it would need the roll and the world-height fill to run in a shader.
- **A replay after the SIM_VERSION 31 hash change** — **not run yet**. Older recordings will part, as intended.

## Game flow

Its ideas are in docs/design/upgrade-ideas.md.

**Hooks:**
1. **The cell kind is not tied to the Accumulator's devices** — **accepted in part**. Upgrades have `after`, so the density multiplier is not for sale before "cell density". Tying the kinds to the devices waits for the meta tree; it is in the ledger.
2. **Charge per ship** — **deferred**. In the ledger.
3. **The growth trigger** — already on record ("Storage from need"). **Deferred.**
4. **Designs repeat every run; the kit is a screen slider** — **deferred**. In the ledger.
5. **The cap counted in ships** — on record. **Deferred.**
