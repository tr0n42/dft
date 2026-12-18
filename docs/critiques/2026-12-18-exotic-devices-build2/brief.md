Subject: The Accumulator's three exotic devices (fusion, antimatter, black hole), their startups, and the token relay, as
rebuilt (build review, round 2)

How real it is: "Invented device" (docs/destructive-toybox.md, "How real each kind is": the swarm's machines: "Science
for the chemistry and the ground. Spectacle for the device"). At every grade art decides how it is drawn.

What it is meant to do (Benjamin's words, quoted):
> "I think the black hole and antimatter mechanisms needs to be more futuristic and dramatic ... I love the idea of the
> black hole sucking up mass as a side effect." (18 Dec)
> "my vision for fusion was more of a star in containment with flares popping up randomly and tiny drone using magnetic
> containment emitters to keep it in check. Kind of like the swarm didn't take the time to master these exotic
> technologies but can use them to the detriment of surroundings and cutters around the reactors ... we will be using
> these themes again" (18 Dec)
> "the bellies that get dropped down need a startup sequence for each type ... The fission reactor should have a
> startup complete with chernokov radiation. The artificial star should be made with lasers and plasma. The antimatter
> motes should be split apart from one seed mote. And the black hole should be a mini neutron star taken over the edge
> by a pure energy beam from orbit." (18 Dec)
> "I like the idea of the jets being the source of power for the black hole. let the bay catch the upper jet and be the
> stream of particles that runs the generators. Then the bottom jet should scorch the ground beneath, sometime
> dislodging and sometimes drilling holes. vary the intensity of the jets as a function of how much matter was pulled
> into it recently." (18 Dec)
> "the jet on the bottom needs to always hit the ground and I think the jets need to be more than just a graphic"; "it
> needs some fx much like fluid smoke"; "the jets need to be a straight line at the poles of the black hole ... we
> can't just anchor the jet to the ground directly beneath." (18 Dec)
> "in the bay, the blue chevrons are kind of meaningless. the particle stream is great but the blue art inside needs to
> map to us harvesting the angular momentum of the spinning black hole." (18 Dec)
> "the containment vessel for the black hole is strange. it looks like a claw game. make it look a little less like a
> simple machine." (18 Dec)
> "fix the furnace. it looks like a face and it's terrifying." (18 Dec)
The direction and the answers it was built from: docs/art-direction/2026-12-18-exotic-devices/ (direction.md,
choice.md, startups.md, answers-build1.md); the family's rules in docs/art-direction/style-choices.md.

Code: commits ae7f213 to 94eb315; game/src/acc_devices.rs (keepers, bristles, rope, ex_cloud, jet_body, fusion,
antimatter, black_hole, fission's startup, the furnace's pod), game/src/acc_parts.rs (the black hole's bay rotor, the
relay, the furnace's window), game/src/energy_art.rs (the furnace's ignition, the dark flash on the body, ground
colours), game/src/fx.rs (`dim`), src/units/accumulator.rs (the lash, the dose, the jets' intake, loosening and
drilling, the buffer, eaten mass), data/economy.toml.

Evidence:
- out/mobile-viewer/t<N>/ (N 0 furnace .. 4 black hole): every frame of the game for each device as sheets of 100
  frames, 360 x 360 each (10 across), 0.1 game s apart; s0_* the landing and wake from 12 s, s1_* walking from 95 s
  (manifest.json). About 1.1 m a pixel. These films were made with commit c157a99 (before the relay, the rope painter
  for flares and the ground colours).
- out/critic-exotic2/: designs sheets at 0.5, 1 and 4 m a pixel (rows furnace .. black hole, six designs each), a
  slow film of the black hole's birth (birth/, 0.05 game s a frame, 31-36 s), and the black hole feeding at 0.45 m a
  pixel (bh/, 95-125 s): made with the latest build.
- (The view is a cross-section: a slice through the planet. Sky at the top.)

Scope: the three exotic devices and the five startups; fusion's lash and dose and the black hole's jets as the
simulation runs them; the furnace's pod and window (the face); the token relay. Not under review: the hull, the legs.
