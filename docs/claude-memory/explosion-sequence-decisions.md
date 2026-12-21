---
name: explosion-sequence-decisions
description: "Benjamin's 27 Nov 2026 decisions for the realistic blast routine (shock speed, radiation, swarm harm, placement)"
metadata:
  node_type: memory
  type: project
  originSessionId: cce45300-e42d-407e-9c4f-6e5ec05da882
  modified: 2026-11-27T19:27:02.344Z
---

Benjamin asked (27 Nov 2026) for blasts that follow real events: the shock reaches the surface first, then spall, dome, vent, ejecta, base surge; effects above ground (plants, animals, air blast); conventional and nuclear charges. Design: docs/explosion-sequence.md. His decisions:
- Shock runs at the rock's real speed (1-6 km/s); the dome and burst carry the show.
- Radiation is instant only (prompt, flash, EMP); no lasting hot ground or fallout for now.
- Swarm machines: wrecked by ground thrown under them (spall zone); the pressure wave blasts them away with minor damage scaling with intensity. Heat, EMP and radiation do NOT harm the swarm.
- Sappers stay buried at cratering depth; the routine supports any depth, surface and air bursts for tests and later upgrades.

Built and committed 27 Nov evening (bce447a, not pushed); seen on screen at 10/1000/10,000 kt, holds 60 fps. Notes on what was fixed after filming are in the doc's last section.

**Why:** realism now that performance allows it; gameplay-friendly harm to his own swarm.
**How to apply:** don't add lasting radiation or heat/EMP damage to drones without asking. Related: [[sapper-design]], [[offscreen-shortcuts]].
