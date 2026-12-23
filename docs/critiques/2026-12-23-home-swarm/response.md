# Response: the home base as a swarm, and the font pass (23 Dec 2026)

The art critic and the cinematic critic both called for rework. What I did with each finding.
"Built" means it is in the commit with this file (picture: home-after.png).

## Art

1. **[blocking] New vocabulary, not the game's machines.** Mostly built.
   - The Hoard: storage barges hull to hull in rows of three, lashed with sinew. The girders are
     gone.
   - The Archive: spires made of barges stood on end and stacked, their holds the records. The
     cones are gone.
   - The Gateway: the starter kit, the furnace ship (furnace_ship.rs) and a cargo hull, engulfed by
     a ragged sleeve of drones. The gantry is gone.
   - The labs: the vats stand on a barge hull, with no slab.
   - Not built: the acc_parts sheet (Vat, Globe, PumpBulb) for the labs. Its layout engine is
     bound to the Accumulator's geometry. The vats, the globes and the scope are still drawn here.
2. **[blocking] Outline circles and thin lines.** Built.
   - The globes are solid glass with a lit rim, and the ring is a thick band of plates.
   - The plasma streams are continuous, and the masts and scope wider.
   - The receiver is a solid bowl.
3. **[blocking] No light.** Deferred. The scene's colours are baked into its meshes and don't
   sample the light field. Lighting the home scene through `fx::emit` is a renderer job. Benjamin's
   H1 question (world renderer, light pass) stands.
4. **[blocking] The star breaks the exotic family.** Partly built.
   - The cage is tight and uneven, with plates missing.
   - Keepers circle inside it (the swarm's lantern drones).
   - Flares come on random timers, 8-25 s apart, whip out to the cage, and the plate they hit glows
     and cools.
   - Not built: the fusion device's own art (acc_devices.rs) grown large, and the five stages
     drawn as different forms rather than by size and heat alone.
5. **Seven grains.** Built. Every block of the scene is a whole number of cells on one grid (a
   cell is 2 m, 2.6 px at 1080) and tiles without gaps; the seams in the swarm's body and the star
   are gone. Left: the beetles are drawn by eships.rs at its own grain (1.25x).
6. **Colours off the palettes.** Partly built. Each vat's fluid is now two steps of its palette
   (VERDI, PLASMA, ION), with no per-block random. The hover still multiplies colours.
7. **The swarm reads as a membrane.** Built.
   - Drones mill densest along the middle line and thin out at the edges.
   - Rope drones run in 40 shared loops, each strung along its own path, so ropes form.
8. **No focus.** Partly built. The flares, strikes and vat failures give the eye beats; the star
   stays at stage 0 until upgrades are bought.
9. **The homecoming contradicts the trip.** Built. It now comes in at the right tip, where the
   trip's arc leaves off, as a rope whose followers corkscrew round its line, and goes into the
   body. A bulge runs out along the top, and the newest barge carries the haul round to its berth
   in the Hoard.
10. **Seams in the soft font.** Built: each glyph is one merged outline (fontTools removeOverlaps
    with skia-pathops). fonts.png before; seamless after.
11. **Archive tickers as overlay text.** Deferred (the director's question 1).
12. **The Gateway's seed swarm an even ellipse.** Built: a ragged sleeve whose thickness varies
    round it and over time.
13. **Tree page labels collide at the new size.** Open. The page's label placement was tuned for
    the old size.
14. **Sky too bright.** Built: the home sky is darkened to 0.2 of the panorama.

## Cinematic

1. **[blocking] The homecoming.** Built: see Art 9. Left: the HUD's mass still shows the full total
   before the barge docks.
2. **The complexes are buildings, not swarm.** Built.
   - The cables are gone. The swarm reaches each complex with streams of its own drones, coming
     and going.
   - Each complex sits in a local thickening of drones.
3. **Three complexes share one silhouette.** Built.
   - The Gateway holds the furnace ship and a smaller cargo hull, engulfed.
   - The foundry's hull assembles row by row with sparks at its line.
   - The spires are barges on end.
4. **The swarm's lanes pinch its ends; drones jump end to end.** Built. The ropes run on closed
   loops of their own length and middle, so nothing wraps and nothing meets at the tips.
5. **No focus, no beats.** Partly built.
   - Events on random timers: the Forge's flares, the Archive's strikes from the swarm and failed
     experiments venting from the vats.
   - Not built: Hoard docking events beyond the shuttles, and the spectacle lever's parts.
6. **The Forge is tame.** Partly built: flares, keepers and a hull being forged. Scorch marks that
   stay are not built.
7. **The Archive.** The arcs and strikes are built. The holograms are still overlay text.
8. **The lab's closed rings.** Built: solid globes and a thick ring.
9. **Font.** Built: seamless and window-sized. The tree page's label collisions are open (Art 13).
- **Challenge: the real starter kit in the Gateway.** Built with what this campaign's starter
  swarm actually brings, the furnace ship and the first cargo hull; the folded Accumulator belongs
  to a later starter swarm.
