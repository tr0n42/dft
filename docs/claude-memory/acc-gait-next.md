---
name: acc-gait-next
description: Next after the exotic devices' round 2: the Accumulator's gait (higher lift, seek foothold, stomp blasting ground, legs extending like a hose)
metadata:
  type: project
---
Benjamin, 18 Dec 2026: "once you're done with this round, work on the gait and foot positioning of the accumulator. Right now the feet work like an elephant trunk and turns at steep angles. I'd prefer the legs rise higher, seek their foothold, and stomp down onto the ground, blasting material away and showing the weight of the bot. Feel free to "extend" the legs by adding segments dynamically (like an extendable hose) to maintain a stance that keeps the reactor off the ground."

**Why:** the walk reads wrong (the lower leg curls like a trunk, steep turns at the foot).
**How to apply:** gait in src/units/accumulator.rs (stride, lift) and game/src/energy_art.rs (draw_one_leg, LegMotion, Pose); a stomp should move ground in the sim (small blast/dust, deterministic), the leg length may grow (more plates) to keep the heart clear. Related: [[acc-perf-next]], [[exotic-tech-theme]].

**Done:** built 18 Dec (gait 9a22cf4, feet on rubble 6a566ae); refined on the other PC 20 Dec (1e67de2: feet on top of rubble, firm rock where they can; 8683a52: legs without shimmer, claw feet).
