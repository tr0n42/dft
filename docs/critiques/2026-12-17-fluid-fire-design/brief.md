Subject: fire as a fluid: flame made a state of the fluid smoke's own gas, used by every explosion kind, the Accumulator, the cutters and the rest (design proposal)

How real it is: fire is real chemistry, in every kind that uses it. "**Real** | It exists, and its effects are measured (tests, footage, craters on record) | **Science**, at spectacle 0. Spectacle goes only on the lever, above 0 | conventional, nuclear, kinetic strike ..." and for the machines, "**Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device" (docs/destructive-toybox.md:40-45). "At every grade, **art decides how it is drawn**" (:47).

What it is meant to do (quoted, not summarised):
> "now would be a good time to design fire as a fluid system in the game in general, allowing it to be used in explosion types, etc. we have placeholder fire as particles but I blieve it can be integrated with the fluid system like smoke to be unified from an FX standpoint. then we can apply it to the accumulator as well as the harvesters and other explosions"
(Benjamin, 17 Dec 2026)

Proposal: docs/critiques/2026-12-17-fluid-fire-design/proposal.md (the same as docs/design/fluid-fire.md).

Code: none yet. The parts it would change: game/src/smoke/ (mod.rs, pour.rs, gpu.rs), game/src/shaders/smoke.wgsl and smoke_draw.wgsl; the painters it would replace: game/src/drones.rs (fireballs, flung fire, embers, vents), game/src/cine.rs (bursts, jets, cavity), game/src/fissure.rs, game/src/kinetic.rs, game/src/ion.rs, game/src/antimatter.rs, game/src/acc_devices.rs (the furnace), game/src/energy_art.rs (the Accumulator's entry), game/src/units.rs (thrusters), game/src/fx.rs; and the sandbox's burning cells (src/sandbox.rs:1265-1319, game/src/sim.rs `HeatGrid`). The smoke module's design: docs/design/smoke-module.md, docs/design/lessons-from-smoke.md.

Evidence of today's fire (what is painted now), all at the spectacle lever's 0.35:
- The Accumulator's entry with its painted sheath, streaks and impact: out/critic-tmp/2026-12-17-accumulator-entry/ (sheet-fall-impact.png, entry-wide.gif; its build review in docs/critiques/2026-12-17-accumulator-entry/).
- Earlier blasts and their painted fireballs over the fluid smoke, in the dev log's pictures: devlog/img/m7-conv.jpg, m7-nuc-surface.jpg, m7-nuc-air.jpg, m7-mushroom.jpg, m7-buried-fluid.jpg, m7-fissure-fluid.jpg, m7-ion-fluid-widths.jpg (each described in devlog/07-skeptical-pass.html where it is used).
- The furnace's painted flames: out/critic-tmp/2026-12-17-accumulator-devices/furnace-close-t13.png (0.2 m a pixel).
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.)

Scope: the design: the two new quantities (fuel, burn), heat made additive, the reaction (fuel, ignition, oxidizer, mixing-limited rate, its heat, soot and steam, expansion), radiative cooling, the drawing of flame (emission from temperature onto FIRE's steps, its alpha, a carried glow palette per kind), the world's lights from the fluid's hot cells, the sources and helpers, fine room for small flames, the retrofit order, and its cost.
