Subject: The Accumulator's three exotic devices (fusion, antimatter, black hole): their look and behaviour, redesign
(design stage)

How real it is: "Invented device" (docs/destructive-toybox.md, "How real each kind is": the swarm's machines:
"Science for the chemistry and the ground. Spectacle for the device"). At every grade art decides how it is drawn.

What it is meant to do (Benjamin's words, quoted):
> "We are looking pretty good. I think the black hole and antimatter mechanisms needs to be more futuristic and
> dramatic. Come up with some ideas you think wouldn't hurt performance but add flair. I love the idea of the black
> hole sucking up mass as a side effect." (18 Dec)
> "Also my vision for fusion was more of a star in containment with flares popping up randomly and tiny drone using
> magnetic containment emitters to keep it in check. Kind of like the swarm didn't take the time to master these
> exotic technologies but can use them to the detriment of surroundings and cutters around the reactors. Queue these
> three modes up and take note of their art because we will be using these themes again" (18 Dec)

The author's proposal (ideas offered to Benjamin before his second message, for review, not decided):
docs/art-direction/2026-12-18-exotic-devices/proposal.md.

What exists today (facts):
- The Accumulator: a four-legged walker, two lobes over a collar, a V of sky between the lobes, a reactor ("heart")
  hanging under the collar on a stalk; a parts engine on its hull (game/src/acc_parts.rs) with a token, a receiver at
  the maw and a payoff every 4-6 strides. Earlier direction: docs/art-direction/2026-12-17-accumulator-devices/,
  docs/art-direction/2026-12-17-acc-variety/ (answers-r1.md, answers-r2.md).
- The devices are drawn in game/src/acc_devices.rs (module comment at its top lists each), block by block on named
  palettes (FIRE, CRIT, HALO, PLASMA, ION, STEAM, SOOT, YELLOWCAKE):
  - fusion (fn fusion): a polished torus with a knot circling it, arches of plasma held at their tops by drones, a
    magnetic bottle down the core; an iris window and a beamline in the parts engine.
  - antimatter (fn antimatter): a binary of mini-stars in a gimbal of bone ribs, a stream between them, eclipsing;
    annihilations round it; ground strikes (data/economy.toml flare_*: a 0.01 kt blast within 12 m of the heart's
    plumb line every ~90 s walking) and zaps (a cutter within 24 m annihilated, at most every 90-120 s); a bubble
    chamber window, a horseshoe crown, trap bottles.
  - black hole (fn black_hole): a naked hole and a lopsided disk gripped by four bone talons; it swallows cutters
    within 32 m (one per 60 s at most), loose ground cells within 30 m (at most 6 a second) and rubble (2 a second),
    each giving energy; specks of what it eats stream up into it; jets when it eats hard; smoke drawn in. A dark-glass
    window with chevron ribs, a sling and catcher in the parts engine.
- The simulation's rules for these: src/units/accumulator.rs (zaps, swallows, eating ground), data/economy.toml
  [[accumulator.device]].
- Rendering facts: everything on the machine is CPU-built blocks sent to the GPU (`Raster`); the smoke and fire are a
  GPU fluid (game/src/smoke/, shaders/smoke.wgsl); lights go through one light pass; ground deformation is one shared
  system (memory: terrain deformation is general). The Accumulator's draw today costs about 2.6 ms a frame.
- Films of today's devices: out/mobile-viewer/t2, t3, t4 (sprite sheets of 100 frames, 360x360 each, 0.1 game s
  apart; s0_* the landing and wake 12-40 s, s1_* walking 95-215 s), and out/critic-r2/ (designs sheets).
- The spectacle lever (docs/spectacle-lever.md): 0 a real effect, 1 a movie's; new effects name their parts on it.

Scope: the three devices' look and behaviour, as a family that later units will reuse (Benjamin: "we will be using
these themes again"); what they do to the cutters and ground around them. Not in scope: the furnace and fission, the
chassis, the legs.
