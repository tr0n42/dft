Subject: the ion cannon (build)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is").

What it is meant to do (quoted, not summarised):
> "work on the ion cannon. I want to see it as something that strikes the earth, burrows into it, and melts the sidewalls while also vaporizing a lot of material. I don't mind if we lose mass here, but I think it would be best to try to conserve as much as possible. I like the idea of melting and turning into glass, obsidian, and other stuff, changing the material itself on the sidewalls as it burrows into a planet. I also think that we should allow it to come in at different angles other than straight up and down. Why don't you implement that and run it through the Critic engine and see if you can get something serviceable for me to test out."
(Benjamin, 9 Dec 2026)
> "We only need VISUAL accuracy, not sim accuracy... this is about destruction and mass conservation and not necessarily about pinpoint accuracy." (Benjamin, 9 Dec 2026)

The design it was built to: docs/critiques/2026-12-09-ion-design/response.md ("The design as built").

Code (working tree, uncommitted at the time of this brief): src/units/ion.rs (new: the beam in the simulation), src/materials.rs (`generate_glasses`: each rock's glass twin), src/spectacle.rs (lever parts ion_beam, ion_contact, ion_lining, ion_spray, ion_plume), src/replay.rs (the recorded input), game/src/ion.rs (new: the beam on screen), game/src/look.rs (the ION palette), game/src/blast.rs (the test panel's settings), tests/ion.rs.

The beam's settings in all films: 20,000 GW (of which 90% reaches the ground), 6 m wide, 20 s on target, pulses every 0.8 s, on half of each; lever 0.35.

Evidence (time zero: the beam reaches the ground; its precharge starts 1 s before; it switches off at 20 s):
- out/ion/v90.png: straight down (90°). Frames at -0.5, 0.05, 0.3, 1, 3, 6, 12, 19, 21, 25, 35, 50 s. Sheet 2.0 m a pixel; full-size frames at 1.0 m a pixel in out/ion/v90-frames/.
- out/ion/v40.png: at 40° over the level, leaning to the right of the frame. Frames at 0.3, 2, 5, 10, 15, 19.2, 25, 40 s. Sheet 2.0 m a pixel; full-size at 1.0 m a pixel in out/ion/v40-frames/.
- out/ion/sweep.png: at 20°, sweeping along the ground at 15 m/s. Frames at 0.3, 3, 6, 10, 15, 19.2, 25, 40 s. Sheet 3.0 m a pixel; full-size at 1.5 m a pixel in out/ion/sweep-frames/.
- All on body dev-planet-earth-g launched with --radius-km 30 (a 30 km planet, overriding its file's 5 km), Earth's pull for flying rock (9.81 m/s2); the view centred on a wooded hill. Before-frames: v90 at -0.5 s.
- Measured in the simulation (tests/ion.rs, the same beam for 6 s): straight down its face 287 m along its way; at 40°, 282 m (the open axis there 28 m: the mouth takes beads coming back down); glass cells within 400 m of the spot 388 and 169; the books balance to 1.5e-5 kg of 1.1e13 kg.
- The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top. The panel at the bottom left and any small text box are the game's interface.

Scope: all of it.
