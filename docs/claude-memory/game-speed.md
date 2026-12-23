---
name: game-speed
description: 23 Dec: game speed is a meta unlock in steps of 2x, 4x, 6x, 10x; the game eases back on its own when a big blast would cost frames
metadata:
  type: project
---

Benjamin, 23 Dec 2026 (meta-tree open question 7): "agreed. meta unlocks. 2x, 4x, 6x, 10x". He was agreeing to my proposal that game speed be a meta unlock, with the game easing the speed back on its own when a big blast would cost frames.

**Why:** it's an idle game, and rounds on big bodies run long.

**How to apply:** node game-speed in data/meta-tree.toml. Building it must hold [[physics-target]] (60 fps): drop the speed automatically under heavy frames rather than letting frames fall. Recordings and replays must stay exact at every speed (Sim::paced).
