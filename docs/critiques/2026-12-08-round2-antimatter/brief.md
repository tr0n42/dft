Subject: Antimatter charges, buried and on the ground (build, as it stands)

How real it is: **Real physics, never built** (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do: docs/destructive-toybox.md:84 (the Antimatter row), and docs/spectacle-lever.md. Read them there.

Code (as it stands): game/src/antimatter.rs (drawing it), game/src/tune.rs (fn spectacle, fn unreal), src/spectacle.rs (the lever), src/charge.rs (the kinds), src/units/sapper.rs (blast timeline and craters, shared with other kinds), game/src/cine.rs and game/src/drones.rs (the shared beats, flash and light).

Evidence:
- The body for every film: dev-planet-earth-g, launched with --radius-km 30, so it is a planet 30 km in radius (this overrides the 5 km in its data file). Its flying rock falls under Earth's pull, 9.81 m/s2; the ground's own settling uses the same pull. The view is centred on a wooded hill.
- Each sheet: 9 frames, read left to right in rows of four, at -0.5 (before it goes off), 0.02, 0.1, 0.3, 0.8, 2, 5, 10 and 20 s after it goes off. Each frame's time is in its top left corner. The panels at the bottom left and top right are the game's interface.
- Scale: each sheet is at TWICE the view's metres a pixel given below (the game renders 1280 wide and the sheet shrinks each frame to 640). The full-size frames, at the view's own scale, are in the folder named like the sheet with -frames instead of .png (e.g. out/review/c2-0/nuc-surface-10kt-frames/).
- out/review/c2-0/ is at spectacle lever 0 (real); out/review/c2-1/ is at lever 1 (a movie's look). Tail sheets (out/review/c2-tail/) are at lever 0.35 (the game's default), 4 frames at 30, 60, 110 and 160 s, no before frame.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.
- anti-buried-10kt.png (lever 0 and 1): 10 kt of annihilation, buried at the depth the game buries a sapper's 10 kt charge (Sim::test_blast_depth in src/). View 0.6 m a pixel.
- anti-surface-100kt.png (lever 0 and 1): 100 kt on the ground. View 2.0 m a pixel.

Scope: the whole blast as shown, at both ends of the lever, and what it leaves.
