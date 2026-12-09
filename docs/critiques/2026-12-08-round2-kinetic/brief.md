Subject: Kinetic strikes from orbit, a long rod coming in shallow and a shorter rod coming in steeper (build, as it stands)

How real it is: **Real** (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do: docs/destructive-toybox.md:68 (the Kinetic strike row), docs/explosion-rules.md:154 onward (rule 13, "A kinetic strike is all its motion"), and Benjamin, 3 Dec: "an actual projectile that buries itself and displaces material before melting and breaking up"; on the crater: "more of a pushing out and down kind of thing emanating from the impact point and along the shaft".

Code (as it stands): src/units/kinetic.rs (the strike and its crater), game/src/kinetic.rs (drawing it), game/src/cine.rs (the blast's gas and clouds), src/units/sapper.rs (fn settle: loose ground settling), src/pour.rs (grains pouring).

Evidence:
- The body for every film: dev-planet-earth-g, launched with --radius-km 30, so it is a planet 30 km in radius (this overrides the 5 km in its data file). Its flying rock falls under Earth's pull, 9.81 m/s2; the ground's own settling uses the same pull. The view is centred on a wooded hill.
- Each sheet: 9 frames, read left to right in rows of four, at -0.5 (before it goes off), 0.02, 0.1, 0.3, 0.8, 2, 5, 10 and 20 s after it goes off. Each frame's time is in its top left corner. The panels at the bottom left and top right are the game's interface.
- Scale: each sheet is at TWICE the view's metres a pixel given below (the game renders 1280 wide and the sheet shrinks each frame to 640). The full-size frames, at the view's own scale, are in the folder named like the sheet with -frames instead of .png (e.g. out/review/c2-0/nuc-surface-10kt-frames/).
- out/review/c2-0/ is at spectacle lever 0 (real); out/review/c2-1/ is at lever 1 (a movie's look). Tail sheets (out/review/c2-tail/) are at lever 0.35 (the game's default), 4 frames at 30, 60, 110 and 160 s, no before frame.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.
- kin-rod-shallow.png (lever 0 and 1): a rod of 2,000,000 t (2e9 kg) of tungsten (19,300 kg/m3), 20 times as long as it is wide, at 15 km/s, coming down 25 degrees above level. Its energy, half m v squared: 2.25e17 J, about 54 Mt. View 1.5 m a pixel.
- kin-slug-steep.png (lever 0 and 1): a tungsten rod 10 times as long as it is wide, at 10 km/s, coming down 45 degrees above level, heavy enough for 100 kt (8.4e6 kg). View 1.0 m a pixel.
- out/review/c2-tail/tail-kin-rod-shallow.png: the long rod, 30 to 160 s. View 1.5 m a pixel.

Scope: the whole strike as shown: its way in, the impact, the crater, what it throws, the gas and clouds, and how the ground settles afterwards.
