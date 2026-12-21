# Brief: energy storage ships, the redesign (build stage, 21 Dec 2026)

**Grade:** invented device (fiction; docs/destructive-toybox.md "How real each kind is"): what happens is the
cinematic critic's; how it is drawn is the art critic's at every grade.

## What it is meant to do

Benjamin, 20 Dec 2026 (the ask): "let's go back to energy storage ships but instead of being in the swarm they cruise
above it. couriers come from and drop off at these ships. go ahead and implement a procedural system for growing
these ships and a five part energy density system ... standard combustible cells, fission scells, fusion cells,
antimatter cells, and singularity jet cells. make them look increasingly energetic up the density scale. the energy
storage ships take cells and suspend the energy in a fluid (total sci-fi) ... it can just casually slosh back and
forth as necessary to be pretty. density layers stack on one another logically like oil and water ... create a
series of cosmetics we can apply to them. I'm thinking they're something like large mechanical bugs."

Benjamin, 20 Dec 2026, night, on the first build: "Also the ships don't need a head and thorax.  They should be almost
entirely mechanical with a silhouette of an insect-like shape.  If you attach appendages they should be mostly like
the ones for other ships, drawing from that common library of parts we were supposed to be building, along with a
series of procedural attachments for this specific machine type.  Also, they're just kind of gray and that flat art
style betrays that Noita look we have been pursuing.  The art director needs more bias towards that"

The direction built: docs/art-direction/2026-12-20-ship-redesign/direction.md (the art director's "Isopod Tanker",
recommended; built without Benjamin's pick, he was away). Its brief: brief.md in the same folder. The fluid's rules:
docs/art-direction/2026-12-20-energy-ships/answers.md.

## The code

- Commit 6825480 (and the commits after it in `git log`): game/src/eships.rs (`design`, `livery`, `age_level`, the
  painter's `C::Raw`, `C::Glow`, `C::Sight`, `F_FINE`), game/src/parts.rs (new: the shared parts' door and the
  materials), game/src/acc_parts.rs (`still_blocks`).
- The fluid, flight, turn and couriers are unchanged since commit c5586f8.

## Evidence (out/critic-tmp/2026-12-21-ship-redesign/)

All viewer sheets: game/target/release/machineview.exe --ships, the eleven kits in a 4 x 3 grid (the twelfth cell
empty), each ship 6 segments of 9, every one of the five kinds present (layers 0.2 each), fill 0.5, t = 2 s,
shells weathered (age level 3); the view is the ship alone against space, not the ground.

- n02.png: 0.2 m a pixel. n05.png: 0.5 m a pixel. n2.png: 2 m a pixel. n6.png: 6 m a pixel.
- n02a.png: a crop of n02.png, the first kit (Replete) in full.
- turn-*.png: the viewer with DFT_SHIP_TURN=1.5, 4.25, 7 and 9 (seconds into a 10 s turn), 1 m a pixel.
- age-*.png: the first kit at age levels 0 (bare steel), 1 (primer), 2 (fresh livery), 3 (weathered), 0.5 m a pixel.
- game.png: the game, 1280x720, 0.6 m a pixel, two ships over the swarm's arc (the swarm the speckle at the top), game
  time 2:03.
- before-*.png: the first build (kits with heads and legs), same settings, for comparison: before-05.png, before-2.png.
- Measured, this PC (DFT_DRAWPROF shipprof, the ships' own drawing time a frame, 48 ships in view, 9 segments, all
  five kinds): 0.5 m a pixel median 14.0 ms, p99 18.1, max 24.3; 2 m a pixel 4.0 / 6.5 / 7.4; 6 m a pixel 1.4 /
  3.2 / 3.6. A design (made once, cached, at most one new design a frame) takes 2.0 ms at 9 segments (10,900
  blocks). Whole-frame numbers: shipbench.txt in the evidence folder, when present.
- The hull's colour measured on n05.png (the plate band above the windows, per kit, sRGB 0-255): mean luminance
  74-104, its spread (std) 22-48, mean chroma (max - min) 25-72, top 10% chroma 93-135.

## Scope

The ships' body, silhouette, parts, materials, colour and ageing at 0.2-6 m a pixel; how they read in the game; the
draw cost. Not in scope: the fluid's rules (built to answers.md), the store's economy.
