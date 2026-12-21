---
name: offscreen-shortcuts
description: "Off-screen may be approximated; since 13 Dec also on-screen cheats the eye cannot discern (SimCity-style statistical visuals), same outcome"
metadata:
  node_type: memory
  type: feedback
  originSessionId: d3fab336-1a76-4a4f-ac8c-9525b95b424f
  modified: 2026-11-13T03:04:53.675Z
---

Benjamin (12 Nov 2026): "offscreen can almost always be approximated or shortcuts applied."

**Why:** CPU cost exploded when sapper blasts (thrown rock, molten cores) and forester fires were simulated in full everywhere; the game already freezes loose sand/rock off screen (the sandbox/bodies "attention" area).

**How to apply:** for any new effect or behaviour, simulate in full only inside the attention area; out of sight, jump to the end state (land, cool, burn out) in bigger steps, keeping mass and end results the same. Measure with `cargo run --release --bin simbench`.

13 Dec 2026, widened to on-screen too: "if you look at SimCity 1-4's statistical modeling of visual objects, I have no problem with simulating things with loose accuracy as long at the visuals are compelling enough to mask the shortcuts ... I'd like to look for shortcuts that the human eye cannot discern." Cheats that keep the same outcome (mass, totals, ground taken) and can't be seen through are wanted even in view: e.g. cutters moved between flocks are moved instantly, with stand-in sprites into the old hauler and couriers flying over, the cutter appearing in its new flock's dense cloud. The critics' common rules (.claude/skills/critic/common.md, "Shortcuts the eye can't see") tell cinematic, art and performance critics to propose such cheats and the accuracy critic to check the outcome.
