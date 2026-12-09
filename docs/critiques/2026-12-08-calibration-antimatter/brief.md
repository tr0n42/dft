Subject: Antimatter charge, buried (build)

What it is meant to do (quoted, not summarised):
> **Antimatter** | buried; on or over the ground | Annihilation: a white-violet gamma flash and air glowing hundreds of metres round. A tight hot core, a crater twice a nuclear one's, a weak air blast, wide radiation | grams (yield); depth or height | containment (more grams), trap stability | built |
(docs/destructive-toybox.md:65; the spectacle lever: docs/spectacle-lever.md)

Code (as it stands): game/src/antimatter.rs (drawing it), game/src/tune.rs (fn spectacle, fn unreal), src/spectacle.rs (the lever), src/charge.rs (the kinds of charge), the crater and blast code it shares with other kinds (src/units/). The latest changes: git diff 07af255..874dbf2 -- src game/src

Evidence (each sheet has a time label at each frame's top left; the panels at the bottom left and top right are the game's interface):
- out/review/cal-0/anti-buried-10kt.png: 8 frames, two rows of four, read left to right, top row first: 0.02, 0.1, 0.3, 0.8, 2, 5, 10 and 20 s after it goes off. 0.6 m a pixel. Body: dev-planet-earth-g (a 30 km radius test planet whose flying rock falls under Earth's pull, 9.81 m/s2). Spectacle lever 0 (real). The charge: 10 kt of antimatter annihilation (about 0.23 g of antimatter), buried at the depth the game buries a sapper's 10 kt charge (Sim::test_blast_depth in src/).
- out/review/cal-1/anti-buried-10kt.png: the same, at spectacle lever 1 (a movie's look).
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.

Scope: the whole blast as shown, at both ends of the lever.
