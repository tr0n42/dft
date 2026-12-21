---
name: chunky-art-rule
description: All art in The Dark Forest Theory is 1 m blocks — no smooth circles or gradients; light and explosions done in stepped blocks via one lighting engine
metadata:
  node_type: memory
  type: feedback
  originSessionId: 354cc03b-9139-40c2-81c3-7221c8a622c2
  modified: 2026-11-10T21:10:52.785Z
---

Every piece of art (game and mockups) follows the chunky 1 m block look: no smooth circles, no clean gradients, no rotated sub-block shapes, no thin vector lines. Light bloom, explosions, smoke, lasers and liquids are made of blocks (stepped brightness bands, dithered edges, rings of blocks). No visible seams between blocks.

**Why:** Benjamin said smooth circles and clean gradients "conflict with the chunky look of everything else" (10 Nov 2026).

**How to apply:** Lighting goes through one dedicated lighting engine (his suggestion): emitters add light to a grid light map, applied in stepped bands — strong on solid blocks, faint dithered haze in open space. The mockup's engine (mockups/swarm-foundry.html, `emit`/`lightPass`) is the reference for the game's. Seeds may vary even major components (counts, shapes, liquid colours). Every generated ship/facility must be one contiguous piece (blocks joined edge to edge, no floating or diagonal-only bits): run a weld pass after generation and check it with a connectivity count (Benjamin, 10 Nov 2026). See [[production-mockup]].
