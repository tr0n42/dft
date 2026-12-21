---
name: terrain-deformation-general
description: Ground deformation must animate smoothly at frame rate through one general system used by every explosion and terrain change
metadata:
  node_type: memory
  type: feedback
  originSessionId: 2251cd09-3493-49d3-b872-d0be57dd7735
  modified: 2026-12-04T15:32:17.839Z
---

Benjamin (3 Dec 2026): ground moving underground stepped at 2-3 fps (simulation ticks at 10 Hz, tiles rebuilt behind that). He chose the bigger fix: the screen animates ground deformation every frame between simulation ticks. He expects it to be "one size fits all", used retroactively by all explosions and for terrain deformation in general, not a per-effect special case.

**Why:** he judges explosions by watching them frame by frame; anything that moves in steps reads as wrong.

Built 3-4 Dec as game/src/live.rs, fed by the world's move journal (swap_cells/shift_cells/move_cell/note_move).

4 Dec: same principle for effects. He rejected crater art drawn to a set shape ("an animated GIF pasted on top"), plumes not following terrain, and light shining through rock. Effects must read the world's real cells (paint::Ground::open) and take the ground's real shape that frame; gas/plasma fills every open gap.

**How to apply:** any new code that moves ground (craters, settling, slumps, heaves, domes) should feed the shared deformation path rather than moving cells silently; check new effects frame by frame, not only at tick times. See [[orbital-weapons-plan]].
