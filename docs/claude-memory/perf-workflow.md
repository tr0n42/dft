---
name: perf-workflow
description: "Benjamin's staged \"500k cutters with X\" perf workflow; measure impacts, no nonessential optimization, one file per unit"
metadata:
  node_type: memory
  type: feedback
  originSessionId: ebfac6cb-75a0-4091-986e-490ec8b078be
  modified: 2026-11-13T16:59:49.759Z
---

Benjamin (13 Nov 2026): "We need performance impacts more than we need actual performance now." Profile every iteration and record the deltas; find the loose bolts from that data, then work on them. Don't do nonessential optimization.

Units are designed one at a time and each joins the benchmark when done: stage 1 cutters + haulers, 2 + sappers, 3 + tunnelers, 4 + heat-sink bots, 5 + abductors and foresters (bench-units.bat, perf/stage.txt, perf/history.csv).

Each unit's code lives in its own file under src/units/ (a platform/API for units, separated from the main loop); new unit code goes there, shared code in units/platform.rs.

**Why:** he wants to see what each unit costs as it is built, before tuning anything.
**How to apply:** after any sim change, run the unit bench (and samecheck for refactors) and report the per-unit deltas; keep unit code out of swarm.rs. Related: [[fauna-plan]].
