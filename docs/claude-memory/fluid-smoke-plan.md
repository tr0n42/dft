---
name: fluid-smoke-plan
description: "Fluid smoke is the house style; 11 Dec: rebuild it from the ground up as one dedicated, fully simulated module everything acts on"
metadata:
  node_type: memory
  type: project
  originSessionId: 8c84ccf7-6877-402d-8e71-adfbed0290db
  modified: 2026-12-11T17:28:55.151Z
---

9 Dec 2026: Benjamin chose the fluid plume over painted puffs ("subtle changes in density... way more volumetric and alive") and wants it on all explosions. 10 Dec: pure fluid, no knots ("looks like there's sprites drawn over the fluid sim"); inner roll and churn slowed ("way too fast within the cloud"); retrofit every kind in order, critics each, then switch `fluid_smoke` on by default.

11 Dec 2026 (after the performance sub-milestone): "the fluid smoke definitely looks like it's moving in fast forward and it even slows down or speeds up ... smoke needs to be affected by shocks and blasts. smoke churning next to another explosion is unaffected ... do a full pass again on fluid smoke to work on its look, scale, and interaction with both itself and other plumes and blasts and shock fronts ... even units that fly through it should place some form of force upon it. I'd like it to be fully simulated and interact with everything that can act upon it. If you design it from the ground up to work like that, then things we implement will simply just work with it. Maybe it should be a dedicated code module."

**Why:** the smoke grew as separate fluids (plume.rs, dustplume.rs, flow.rs) on their own clocks and grids, with no way for blasts, shocks or units to push on them.
**How to apply:** one smoke module with one force/source interface that every effect and unit uses; one fixed, steady rate; measure the speed problem first, design, design-stage critics, then build in stages behind a switch. Related: [[critic-engine]], [[visual-not-sim-accuracy]].
