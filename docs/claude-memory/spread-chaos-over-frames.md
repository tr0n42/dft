---
name: spread-chaos-over-frames
description: "Benjamin's rule - chaotic debris/destruction may be generated and moved over later frames/ticks to keep frame time flat, while masked"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 8c84ccf7-6877-402d-8e71-adfbed0290db
  modified: 2026-12-15T14:10:15.193Z
---

Benjamin, 15 Dec 2026: for destruction, flying pieces and chaos, nothing has to be processed in one frame. If the player can't predict an object's velocity or trajectory within a chaotic system, its generation and movement can be pushed to later frames to keep frame time flat, e.g. generate pieces over a couple of frames while the fireball still masks them. He counts any one-off step well over a frame (he called 29.7 ms "well over one frame") as a dip to remove.

**Why:** smooth frame time beats exact same-frame generation he can't see anyway.

**How to apply:** budget per tick/frame and queue the rest (immolate.rs `FallJob`/`work_falls`, FALLS_A_TICK); keep it deterministic (tick-based, saved with the game: save v21), never time-based in the sim. Note the sim runs on its own thread at 10 ticks/s: report both the sim step and the screen's frame times honestly. Pairs with [[mass-overload-cheat]] and [[visual-not-sim-accuracy]].
