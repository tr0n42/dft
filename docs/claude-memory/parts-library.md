---
name: parts-library
description: "Ship/facility design direction — one shared parts library classed by matter, picked per planet; grafts as switchable layers; life works only on living bodies"
metadata:
  node_type: memory
  type: project
  originSessionId: 354cc03b-9139-40c2-81c3-7221c8a622c2
  modified: 2026-11-10T21:43:38.538Z
---

Agreed with Benjamin 10 Nov 2026 (mockup stage, not in the game yet):
- **One big parts library** that any ship (refinery, storage ship, later fabricator/factory) draws from as it is built. Each part has a matter class (metal, ore, fluid, gas, life; eyes = any) and a mount (underneath, top, face, hold, bow/stern).
- **The planet shapes its machines:** each body has class weights from what it's made of; jobs, works, holds and grafts are picked by those weights (living worlds sprout life features, metallic worlds stay metallurgical).
- **Grafts** (eyes, bones, ribcage, heart, jaws, muscles, veins, hands, lungs, skull) are separate switchable layers on top of the base design, so any can be removed if it goes too biological.
- **Life works** (log chipper, digester, rendering press, blood still, bone mill; soil sifter is ore) are built only on bodies whose life allows it.
- **Storage ships: a cargo hold you can see into**, a blend of UFO and cargo ship. Boxy hulls (box, hex, decked, lens-topped), no nose, no tail, no processing works, not too busy or curvy. The main feature is one big window split by bone ribs into bays (bar rack, ore bay, canister rack, liquid tank, organics rack), each showing its contents plainly, picked by planet. UFO touches kept small: rim lights, tractor beam, optional cupola. (Barge look rejected, full-UFO curviness rejected, 10 Nov 2026.)
- Reference implementation: mockups/swarm-foundry.html (FEATURE_CLASS, PLANETS, wpick, GRAFTS, LIFE_WORKS). Style rules: [[chunky-art-rule]], [[biomechanical-mandate]].
