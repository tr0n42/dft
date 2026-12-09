Subject: Kinetic strike, a long tungsten rod from orbit (build)

What it is meant to do (quoted, not summarised):
- docs/destructive-toybox.md:49 (the "Kinetic strike" row: read it there).
- docs/explosion-rules.md:154 onward (rule 13, "A kinetic strike is all its motion").
- Benjamin, 3 Dec: "an actual projectile that buries itself and displaces material before melting and breaking up"; and on the crater: "more of a pushing out and down kind of thing emanating from the impact point and along the shaft".

Code (as it stands): src/units/kinetic.rs (the strike and its crater), game/src/kinetic.rs (drawing it), game/src/cine.rs (the blast's gas and clouds), src/units/sapper.rs (fn settle: loose ground settling), src/pour.rs (grains pouring). The latest changes: git diff 960d575..2f79295 -- src game/src

Evidence (each sheet has a time label at each frame's top left; the panels at the bottom left and top right are the game's interface):
- out/review/cal-0/kin-rod-shallow.png: 8 frames, two rows of four, read left to right, top row first: 0.02, 0.1, 0.3, 0.8, 2, 5, 10 and 20 s after it hits. 1.5 m a pixel. Body: dev-planet-earth-g (a 30 km radius test planet whose flying rock falls under Earth's pull, 9.81 m/s2). Spectacle lever 0 (real). The rod: 2,000,000 t (2e9 kg) of tungsten (19,300 kg/m3), 15 km/s, 20 times as long as it is wide, coming down 25 degrees above level. Its energy, half m v squared: 2.25e17 J, about 54 Mt.
- out/review/w8/rod-earth.png: 4 frames, 10, 20, 40 and 80 s after it hits. 4 m a pixel, a wider view of the same place (the hit is left of the middle). Same body and rod. Spectacle lever 0.35 (the game's default).
- out/review/w8/rod-noair.png: 4 frames, 20, 40, 80 and 120 s after it hits. 4 m a pixel, the same view. Body: dev-planet (the same planet with its own weak gravity: data/bodies/dev-planet.toml). Spectacle lever 0.35. Rock flying through the air is not drawn in this film (hidden for testing), so the ground shows clearly; clouds and dust still are.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.

Scope: the whole strike as shown: its way in, the impact, the crater, what it throws, the gas and clouds, and how the ground settles afterwards.
