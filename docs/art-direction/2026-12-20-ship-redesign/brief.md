# Brief for the art director: energy storage ships, redesign (20 Dec 2026, night)

**Stage:** design (a redesign of a built machine). **Grade:** invented device (fiction): spectacle and art lead;
how it is drawn is art's at every grade.

## The subject and what it is for

Benjamin, 20 Dec 2026 (the original ask): "let's go back to energy storage ships but instead of being in the swarm
they cruise above it. couriers come from and drop off at these ships. go ahead and implement a procedural system for
growing these ships and a five part energy density system ... There are standard combustible cells, fission scells,
fusion cells, antimatter cells, and singularity jet cells. make them look increasingly energetic up the density
scale. the energy storage ships take cells and suspend the energy in a fluid (total sci-fi) ... it can just casually
slosh back and forth as necessary to be pretty. density layers stack on one another logically like oil and water.
Once you're done with energy storage ship funcitons and procgen, create a series of cosmetics we can apply to them.
I'm thinking they're something like large mechanical bugs. do some web research to find example of beetles and other
insects that we can base our builds off of."

Benjamin, 20 Dec 2026, night, on the ships as built (below), word for word: "Also the ships don't need a head and
thorax.  They should be almost entirely mechanical with a silhouette of an insect-like shape.  If you attach
appendages they should be mostly like the ones for other ships, drawing from that common library of parts we were
supposed to be building, along with a series of procedural attachments for this specific machine type.  Also,
they're just kind of gray and that flat art style betrays that Noita look we have been pursuing.  The art director
needs more bias towards that"

The power rule (Benjamin, 20 Dec): "power is a delta and storage": the ships, cells, fluid and couriers are a picture
of one store; the store grows a ship by one tank segment at a time while it is full (src/cells.rs).

## What exists

- **The ships as built:** game/src/eships.rs (commits 2182b16..c5586f8, then 9 later). Eleven kits (`Kit`,
  `ALL_KITS`, `kit_for`) after real insects, each with a head, pronotum/thorax, legs, antennae and eyes, then 2-9
  tank segments behind with a continuous window onto the layered fluid; carapace plates, ribs, spiracles; the hull
  swells with the fill; marks per energy kind on the outside; a rear-roll-tip turn. Drawn as 1 m blocks into the
  shared Raster (machines.rs), designs cached, painted in parallel.
- **The fluid** (also eships.rs, `Geom`, `fluid_at`): five layers densest lowest, each a lit line over a dark body
  in its palette's steps (FIRE, CRIT, HALO, PLASMA, ION/VOID), levels by volume, the singularity a black dome on the
  floor with a jet. Answers that shaped it: docs/art-direction/2026-12-20-energy-ships/answers.md.
- **The shared parts library:** game/src/acc_parts.rs (Benjamin, 17 Dec: "the external parts need to have both a
  shared library and pieces that are unique to each reactor type ... a good procedural generation engine that we can
  then take to other units"). Today it serves only the Accumulator: anatomy (named mounts), library (`K`: shared
  PumpBulb, Vat, Globe, Valve, Gauges, Fins, Hatch, Ladder, Receiver; then each device's own), recipe, router
  (conduits with sight glass), media. Its direction: docs/art-direction/2026-12-17-acc-variety/direction.md.
- **The other ships:** the mass storage ships (haulers' stockpile), game/src/storage.rs: "armour, struts, holds of
  compressed ore (in the colours of what was brought up), vents, clamps, masts, and telltales".
- **The style:** docs/art-style.md; the 13 Dec machine-style study:
  docs/critiques/2026-12-13-cutters-haulers/art-style-study.md; the mockup's machines: mockups/swarm-foundry.html.
  Benjamin's taste: docs/critiques/taste/ (newest entries 20 Dec, night).

## Evidence (out/critic-tmp/2026-12-20-ship-redesign/)

- k05.png: the viewer, all eleven kits, 0.5 m a pixel, every kind of cell in each, t = 2 s.
- k2.png, k6.png: the same at 2 and 6 m a pixel (the play zooms).
- g1.png: the game, 1280x720, 0.6 m a pixel, two ships over the swarm's arc (the swarm is the speckle at the top).
- turnsheet.png: the turn in the game at 0.5 m a pixel, a frame every 0.75 s from 1.5 s (crops 600x400 shrunk to
  300x200).
- acc-designs-1mpp.png: the Accumulator's designs from the parts library, 1 m a pixel.
- The viewer: `game/target/release/machineview.exe --ships <png> --mpp <x> [--t secs]` (env DFT_SHIP_SEGS,
  DFT_SHIP_LAYERS=a,b,c,d,e, DFT_SHIP_TURN=secs).

## Scope

The ships' body, silhouette, appendages, materials and colour; how they draw on the shared parts library and what
procedural attachments are their own; at 0.5, 2 and 6 m a pixel. The fluid window and the five kinds' looks may
stay or change as the direction needs. Ships grow by a tank segment at a time and must stay recognisable as they do.
