---
name: heatsink-design
description: "Benjamin's heat-sink bot definition (25 Nov 2026) — two roles (cool small pools fully; freeze a tunneler-wide vertical passage through deep magma), own clearing crew, never fails, dies idle"
metadata:
  node_type: memory
  type: project
  originSessionId: cce45300-e42d-407e-9c4f-6e5ec05da882
  modified: 2026-11-26T02:43:49.415Z
---

Agreed with Benjamin 25 Nov 2026 (refines [[ground-units]]; works with [[tunneler-design]]):
- Role 1, small pockets: settle above a small magma pool and cool it completely. Tentacle reach is upgradable but from the start covers a small pool that would otherwise kill a lot of cutters.
- Role 2, deep: cool a roughly vertical passage through magma (or another hot liquid) into stone, wide enough for a tunneler, so cutters can move through and tunnelers can continue down. Passage only, not the whole layer.
- It has its own dedicated cutter crew that clears the frozen passage so it can keep reaching down. That crew must NOT breach the frozen walls holding the magma back from the tunnel.
- Heat only sets how long a cell takes to freeze. No other heat effects.
- No power beaming for now (economy undecided).
- Cooling never fails, just slows. With no next target it powers down and dies so it can be reclaimed.
- Magma does whatever magma does: high pressure or magma invading from elsewhere can hit the bot's top like any other craft.
- Steam is drawn only when it's cheap to render at that zoom.
- Usually one heat sink per tunneler cap. For a wide pool under a large open cave, extra heat sinks go in if they fit, make their own cap and work it.

**How to apply:** replace the surface-pool-only bot with these two roles; off screen = pure math ([[offscreen-shortcuts]]).
