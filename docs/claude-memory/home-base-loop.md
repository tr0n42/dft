---
name: home-base-loop
description: 23 Dec 2026 the full game loop (pulse, 8 s trip, home base city, survey offers) is built; open decisions for Benjamin
metadata:
  type: project
---

Benjamin asked on 23 Dec 2026 for the full game loop. It was built that day: the pulse, the 8 s trip home with a stardate, the master swarm's city with five works (Forge, Hoard, Archive, Wheel, Survey array), three offered bodies, and launch. Design: docs/design/home-base.md.

**Why:** he wants a full cycle of gameplay before tuning the economy and adding units "to work our way up the planetary scales".

**How to apply:**
- The meta tree and the lottery (the Wheel) are placeholders by his word. Don't build them out unasked.
- Open for him:
  - the city as a CPU block picture against the director's H1 world scene;
  - the in-world pulse sequence;
  - whether the grade should multiply the reward.
- Brood seed was my own pick as the fifth upgrade (from the game-flow critic). He asked for warp, pulse and survey upgrades.
- Related: [[upgrade-flow]], [[ui-font-voice]].
- Later on 23 Dec he rejected the first look (a city on a home rock, "a beehive on a planet"). The home base is now a swarm in space drawn from the game's own machine painters (homeworld.rs) with five complexes: Hoard, Stellar Forge, Gateway, Archive, Evolutionary Accelerator. His sketch and words are in docs/art-direction/2026-12-23-home-base/choice.md. New scenes are to be built from existing machines and their colour schemes.
- Third pass, 23 Dec afternoon, on his asks:
  - the complexes now sit inside one swarm that runs from the pointer and opens round a hovered complex;
  - the Hoard page is a periodic table and codex;
  - the Gateway is a Spore-like 3D map (game/src/starmap.rs) zooming from the galaxy to the 100 LY sector.
  - He said later missions should widen the sector, and that trip time is cosmetic even at 10,000 LY.
- Evening, 23 Dec:
  - the Gateway's thumbnails are each body's own surface map on a turning sphere (Planet::surface_material);
  - the galaxy's nebulae and clusters are in the model, shared by the sky and the map;
  - the zoom replays on entry;
  - the Hoard has three tabs, with a full material catalogue.
- Meta tree (23 Dec, evening):
  - Every upgrade talked about is sorted in data/meta-tree.toml: 77 meta, 54 run, 23 lottery, by the game-flow critic. docs/design/meta-tree.md holds the 14 open questions.
  - The Forge page shows them as thought bubbles, view only. Benjamin wants to discuss them one by one before anything is buyable.
  - Galaxies can be seeded per playthrough (campaign.toml `galaxy`, default "shared"; he hasn't decided).
- Next (23 Dec, end of day): Benjamin will answer the 14 open questions in docs/design/meta-tree.md on his next PC. Start the session there, one question at a time, writing each answer into data/meta-tree.toml and the doc.
