---
name: mass-overload-cheat
description: "Benjamin's mass-conservation cheat - pack extra mass into fewer debris pieces when a strike would make huge piece counts, hidden behind a fireball"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 8c84ccf7-6877-402d-8e71-adfbed0290db
  modified: 2026-12-15T13:38:33.502Z
---

Benjamin, 15 Dec 2026: whenever it helps, a block or piece of debris may hold more mass than its material normally allows. If a strike would make ~a million pieces: hide the destruction behind a fireball or other opaque graphic, cut the fallout to a manageable number of pieces, and drop those overloaded with mass so they can be picked back up (mined at full mass).

**Why:** a 1 Mt blast under the mother swarm let fall 937,572 scrap cells and froze a step for ~0.28 s; he prefers fewer, heavier pieces over exact distribution of displaced matter.

**How to apply:** first used as `packed drone-scrap` (materials.rs `generate_packed`, PACK = 32x scrap's mass, scrap's buoyancy), plus clumped falls in immolate.rs `let_fall`. Reach for the same trick wherever piece counts explode (thrown clumps, big spills); keep the books exact (mass conserved, just concentrated) and the swap out of sight. Fits [[visual-not-sim-accuracy]].
