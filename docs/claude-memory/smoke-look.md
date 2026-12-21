---
name: smoke-look
description: "12 Dec: smoke module interactions approved; clouds must read solid and take colour/opacity from the ground the blast went off in; life by activity (fades once quiet), even fade; new smoke module replaces all old smoke; near-grey, a hint of hue; pass closed 13 Dec"
metadata:
  node_type: memory
  type: feedback
  originSessionId: e32d1c36-beb0-43a2-962c-173ca8f0e222
  modified: 2026-12-12T15:10:42.887Z
---

Benjamin, 12 Dec 2026, on the smoke module (game/src/smoke): the interactions (one air for all blasts, fronts shoving standing clouds, clouds merging) are "pretty much exactly what I'd envisioned". He wants clouds that read solid, not see-through, coloured and made more or less opaque by what the detonation dug into. Smoke is fully visible, then fades evenly and quickly over the whole cloud. Later the same day: the 60 s cap was "kind of arbitrary"; smoke should "begin fading when it's been relatively inactive for a while, dynamically", and the new module should replace all old smoke entirely.

Later still (12 Dec night): "make the smoke desaturated ... looks like candy ... grayscale with maybe the smallest hint of color": hue kept at about an eighth (`smoke_colour` 0.12), brightness and density variation kept.

Then: "work on blending the layers. the striation within the cloud look very artificial": opacity in sixteenths, shades blended, texture from the carried grain, smooth.

13 Dec 2026, after the frame-to-frame round (no pulsing, lights shining through the smoke, lightning back): "okay, we're looking good.  I'd say this pass for smoke is done." Leftovers (fireball hand-over over a grey ball, ion cloud flat inside, 3 Mt terraces, multi-grid stress) are listed in HANDOFF.md, not urgent.

**Why:** see-through, uniform lavender clouds looked fake; erratic, patchy fades looked "zoomed in".

**How to apply:** keep the cloud's look tied to the ground material under the blast (colour, light stopped per kg, water or ice going up as steam). Never let a cloud thin out at its edges first. Keep smoke out from under the tiles' atmosphere haze. Related: [[no-clip-art]], [[explosion-sequence-decisions]].
