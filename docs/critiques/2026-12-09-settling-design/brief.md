Subject: settling of loose rubble after blasts, and pouring grains (design proposal)

How real it is: shared by every kind. Rubble slumping and granular flow are real, measurable things. docs/destructive-toybox.md "How real each kind is" grades the kinds: real (conventional, nuclear, kinetic), real physics never built (antimatter...), invented device (fissure).

What it is meant to do (quoted, not summarised):
> "We only need VISUAL accuracy, not sim accuracy. so we are less interested in per pixel perfection and more interested in a visual presentation because the user would never really know what was supposed to happen in the chaos. this is about destruction and mass conservation and not necessarily about pinpoint accuracy. research the web and look at what we can do to build a more entertaining sim and visual."
(Benjamin, 9 Dec 2026)
> "When in doubt, think about how real of a thing you are planning. If it is science fiction then you can defer to spectacle and art. If it is real and has measurable effects then science takes precedence. Art is always the arbiter of the visual representation to ensure continuity."
(Benjamin, 8 Dec 2026)

Proposal: docs/critiques/2026-12-09-settling-design/proposal.md

Code: none yet. The settling it would change: src/units/sapper.rs `Sim::settle` (about lines 4030-4470) and `slump_shown`; src/pour.rs (grains). Commit 7c870a4.

Evidence (today's code, before the change):
- out/settle/before/tail-kin-rod-shallow.png: 4 frames left to right at 30, 60, 110, 160 s after impact (time zero: the rod hits the ground). Kinetic strike: a 2,000,000 t tungsten rod (density 19,300 kg/m3), 15 km/s, 20 times as long as wide, 25 degrees over the level. On the sheet 3.0 m a pixel; full-size frames at 1.5 m a pixel in out/settle/before/tail-kin-rod-shallow-frames/.
- out/settle/before/kin-rod-shallow.png: the same strike at -0.5, 6, 10, 20, 40 s; sheet 3.0 m a pixel; full-size frames at 1.5 m a pixel in out/settle/before/kin-rod-shallow-frames/ (the -0.5 s frame is before the strike).
- out/settle/before/tail-conv-buried-10kt.png: 10 kt conventional charge buried at the game's depth for 10 kt (about 79 m), frames at 30, 60, 110, 160 s after it goes off (time zero: detonation); sheet 1.0 m a pixel; full-size at 0.5 m a pixel in out/settle/before/tail-conv-buried-10kt-frames/.
- out/settle/before/tail-nuc-surface-1mt.png: 1 Mt nuclear on the ground, 30, 60, 110, 160 s after detonation; sheet 6.0 m a pixel; full-size at 3.0 m a pixel in out/settle/before/tail-nuc-surface-1mt-frames/.
- out/settle/before/fissure-100kt.png: 100 kt fissure charge; its dart is shot at 0 and the charge fires at 5 s. Frames at -0.5, 6, 10, 20, 40 s after the dart is shot; sheet 2.0 m a pixel; full-size at 1.0 m a pixel in out/settle/before/fissure-100kt-frames/.
- All: body dev-planet-earth-g, launched with --radius-km 30 (a 30 km planet; this overrides its data file's 5 km), flying rock and settling under Earth's pull, 9.81 m/s2; spectacle lever 0.35. The view is centred on a wooded hill.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top. The panel at the bottom left and any small text box are the game's interface, not part of the blast.
- Measured in the simulation for the rod at 60 s (tests/sapper_blast.rs rod_probe, ground height change against before, every 40 m along the ground, + downrange): a trough from 0 to 1,700 m, -50 to -380 m, with loose rubble ridges standing in it at about 800 m (-51), 1,120 m (-3) and 1,240 m (-22). In the settling log at 40 s: about 66,000 cells looked at a tick, about 1,000 moved; about 120,000 grains pouring.

Scope: the proposal's three parts: bulk failure of over-steep loose rubble (talus relaxation), grains set back in the grid when slow, and readability rules for the cinematic critic.
