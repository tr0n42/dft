---
name: visual-not-sim-accuracy
description: "Benjamin wants visual accuracy, not simulation accuracy; destruction + mass conservation, not per-pixel physics"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 274ea85e-dba3-4887-843d-070e730f3069
  modified: 2026-12-09T18:59:01.771Z
---

Benjamin, 9 Dec 2026: "We only need VISUAL accuracy, not sim accuracy. so we are less interested in per pixel perfection and more interested in a visual presentation because the user would never really know what was supposed to happen in the chaos. this is about destruction and mass conservation and not necessarily about pinpoint accuracy."

**Why:** in the chaos of a blast no player can check the physics; what they see is what counts. Mass conservation (the ledger) stays a hard rule.

**How to apply:** prefer cheap, robust tricks that look right (bulk slope relaxation, height-field avalanching, staged animation) over exact cell-by-cell simulation. Still conserve every cell. Real figures (crater size, timings) still anchor lever 0 where they show on screen ([[critic-engine]] grades), but don't chase invisible precision. Related: [[weapon-pass-cadence]], [[chunky-art-rule]].
