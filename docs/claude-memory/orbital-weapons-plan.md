---
name: orbital-weapons-plan
description: "Spotter drones will call in kinetic strikes from orbit; weapons are levers (mass, shape, speed...) in a \"destructive toybox\" list"
metadata:
  node_type: memory
  type: project
  originSessionId: 2251cd09-3493-49d3-b872-d0be57dd7735
  modified: 2026-12-03T18:50:46.834Z
---

Benjamin (3 Dec 2026): "spotter" drones will call in kinetic artillery from space; the strike's projectile mass, shape and speed must be adjustable freely. He also wants orbital weapons (ion cannon, solar lance, plasma bolt, annihilation beam, etc.) ordered with the existing charges into a "destructive toybox" with efficacy levers (per shot) and upgrade levers (research).

**Why:** the swarm's destructive tools are meant to be a toybox: each weapon a distinct physical effect, tuned by levers, unlocked in tiers.

**How to apply:** the list lives in docs/destructive-toybox.md and the `Charge` enum (src/charge.rs, unbuilt kinds greyed out "coming" in the test panel). Kinetic strikes are called with `Sim::kinetic_call` (a lead time, the screen told via `Sim::strikes`), which is the hook spotters should use. Build new kinds on the shared physics ([[chunky-art-rule]] for the look).
