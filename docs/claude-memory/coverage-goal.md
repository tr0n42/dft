---
name: coverage-goal
description: "Speed targets are \"a planet covered in working drones at 15x\", not fixed drone counts"
metadata:
  node_type: memory
  type: feedback
  originSessionId: d3fab336-1a76-4a4f-ac8c-9525b95b424f
  modified: 2026-11-15T14:38:37.139Z
---

Benjamin's drone counts (100k, 1M) were arbitrary. The real speed goal: as many drones as can
work around a planet's whole surface (its coverage) should still run at 15x (10x is the hard
floor, 5x headroom for other drone types). Measure coverage per body and test against that.

**Why:** he wants the swarm to cover planets, Earth-size included; counts follow from the body.
**How to apply:** for perf work, derive the drone count from the body (cutters per metre of
surface at saturation x circumference), test across sizes, report against coverage.
Related: [[offscreen-shortcuts]].
