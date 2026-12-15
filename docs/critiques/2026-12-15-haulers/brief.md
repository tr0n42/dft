Subject: haulers, round two (design proposal)

How real it is: "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device | fissure, acid; the swarm's machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec)" (docs/destructive-toybox.md:44)

What it is meant to do (quoted, not summarised):
> "okay, haulers next. THey're so chunky they're almost unrecognizable when viewed up close. if we review the first iteration of the storage ships (not the procedurally generated ones) looked good for a "grimy pixelized" look at scale. Do a full run on the haulers next with the critics and let's get some options going. remember that we built the procgen viewer for rapid review."
(Benjamin, 15 Dec 2026)

> "[hauler] big drones over each flock: fill up from the cutters, carry it up to the mother swarm" (data/economy.toml:69)

Proposal: docs/critiques/2026-12-15-haulers/proposal.md (four options, A to D)

Code: none yet. The hauler today: game/src/machines.rs (`hauler_design`, `haulers`, `draw_hauler` and the hauler drawing after it), numbers in data/machines.toml under `hauler.`. The game's storage ships (the storage drones in the mother swarm): game/src/storage.rs (`design`, `paint`), unchanged since the first import (a copy of that first version: out/critic-haulers/storage-first-iteration.rs). The machine viewer: game/src/bin/machineview.rs, built at game/target/release/machineview.exe (`--out DIR`, `--set k=v,...`, `--params`).

Evidence (all in out/critic-haulers/):
- haulers-0.1mpp-now.png: the 12 hauler designs on the Dev planet's seed (77001), 0.1 m a pixel (a 1 m block is 10 pixels), hovering, hold empty / half / full in turn, facing right. The grey band between rows is a strip of ground at that zoom.
- haulers-0.4-1.5mpp-now.png: every hauler (half full) then 16 cutters, at 0.4 m a pixel (upper strip) and 1.5 m a pixel (lower strip), over ground at that zoom.
- viewer-sheet-now.png, viewer-anim-now.png, viewer-legend-now.txt: the machine viewer's whole output today (the legend says what each panel is, at what zoom, and every number used). The anim sheet: a hauler hovering and flying (16 frames over 4 s each), turning through its 16 steps, cutters' eyes pulsing.
- storage-ships-0.25mpp.png: storage ships from `storage.rs`, one of each size (holding 20,000 t, 80,000 t, 320,000 t and 1,280,000 t; 29, 60, 91 and 186 blocks long), at 0.25 m a pixel (4 pixels a block). The holds' ore here is one placeholder brown with per-cell noise (in the game it is the colours of what was mined, game/src/cargo.rs); lamps are drawn as flat green blocks (in the game they pulse in the swarm's light colour).
- storage-ships-small-0.1mpp.png: three of the smallest storage ships (20,000 t) at 0.1 m a pixel, the same zoom as the hauler panel.
- The light pass (lamps lighting hulls and ground) is not drawn in any of these pictures.

Scope: the hauler's design and drawing (shape, size, grain, palette, organs, how it reads close up and far out). Its behaviour, flight paths and the economy are not under review.
