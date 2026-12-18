Subject: The Accumulator's three exotic devices (fusion, antimatter, black hole) and the five devices' startups, as
built (build review, round 1)

How real it is: "Invented device" (docs/destructive-toybox.md, "How real each kind is": the swarm's machines: "Science
for the chemistry and the ground. Spectacle for the device"). At every grade art decides how it is drawn.

What it is meant to do (Benjamin's words, quoted):
> "I think the black hole and antimatter mechanisms needs to be more futuristic and dramatic. Come up with some ideas
> you think wouldn't hurt performance but add flair. I love the idea of the black hole sucking up mass as a side
> effect." (18 Dec)
> "my vision for fusion was more of a star in containment with flares popping up randomly and tiny drone using magnetic
> containment emitters to keep it in check. Kind of like the swarm didn't take the time to master these exotic
> technologies but can use them to the detriment of surroundings and cutters around the reactors. Queue these three
> modes up and take note of their art because we will be using these themes again" (18 Dec)
> "the bellies that get dropped down need a startup sequence for each type. It's kind of strange seeing a prebuilt black
> hole lowering from the machine. The furnace is easy and just ignites and begins working. The fission reactor should
> have a startup complete with chernokov radiation. The artificial star should be made with lasers and plasma. The
> antimatter motes should be split apart from one seed mote. And the black hole should be a mini neutron star taken over
> the edge by a pure energy beam from orbit." (18 Dec)
The direction it was built from, picked by Benjamin (direction 1, "Kept on a leash", with direction 2's trails), and
the family's style choices E1-E9 he approved: docs/art-direction/2026-12-18-exotic-devices/ (direction.md, choice.md,
startups.md) and docs/art-direction/style-choices.md.

Code: commits 9276b98 to 5dea99e; game/src/acc_devices.rs (fn keeper, keeper_at, bristles, line, fusion, ram_horns,
antimatter, black_hole, fission's startup), game/src/energy_art.rs (the furnace's ignition, eased_heat),
src/units/accumulator.rs (fusion's Lash event: data/economy.toml [[accumulator.device]] fusion lash_*),
game/src/bin/machineview.rs.

Evidence (all in out/critic-exotic/ unless named):
- designs-1mpp.png, designs-4mpp.png: five devices (rows: furnace, fission, fusion, antimatter, black hole) by six
  designs (columns), standing, drawn by the game's own code in the machine viewer at 1 and 4 m a pixel; a still.
- startup-fusion.png, startup-antimatter.png, startup-blackhole.png: the game, 12 frames each from 27 to 39.4 game s
  (it landed at about 14 s; the reactor is let down and woken in this span), cropped to the machine's lower half.
- walk-t2.gif (fusion), walk-t3.gif (antimatter), walk-t4.gif (black hole): the game walking, 120-135 game s, 10 frames
  a second of game time, cropped (x 360-920, y 10-570 of a 1280x720 frame) and shown at 400 wide.
- out/mobile-viewer/t<N>/: every frame of the same films for each device N (0 furnace .. 4 black hole) as sheets of
  100 frames, 360 x 360 each (10 across), 0.1 game s apart; s0_* the landing and wake from 12 s, s1_* walking from 95 s;
  manifest.json gives the start times.
- Scale: the films' frames were 1280x720 at 0.7 m a pixel; the crops above are shown at about 1.1 m a pixel.
- The films were made before fusion's lash was moved into the simulation (commit 5ac09bb); the lash then came on the
  drawing's own clock (every 60-120 s on a stamp) and harmed nothing; it now comes from the simulation (every ~90 s
  walking, burning up to 3 cutters within 4 m of its line).
- (The view is a cross-section: a slice through the planet. Sky at the top.)

Scope: the three exotic devices (their energy, keepers, bristles, flares, lash, tracks, strikes, the black hole's
growth, jets, ground spikes, smoke arms, horizon smears, Einstein arc), the five startups, and fusion's lash rule in the
simulation. Not under review: the hull, the parts engine, the legs.
