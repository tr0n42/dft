Subject: the whole unit set, in its three tiers (build stage: built and filmed)

How real it is: invented device (docs/destructive-toybox.md, "How real each kind is": "A made-up machine doing real
things (real chemistry, real ground) ... the swarm's machines (cutters, haulers and every other bot: made-up machines
mining real ground; 13 Dec)").

What it is meant to do (quoted, not summarised):
> "SPend some time building a mockup page of the entire unit set. run them through critics and ensure their demo
> animations are recorded from actual gameplay. you can take as much time as you need to get a good baseline. make sure
> to list avilable upgrades to every unit, build the elite and OC variants."
(Benjamin, 28 Dec 2026.) The tiers, Benjamin 28 Dec: "the verbage for higher tier units will be Normal, Elite, and
Overclocked. OC Units behave erratically as you outlined." Each unit's spec, Benjamin's words quoted per unit:
docs/design/unit-roster.md (the new units and the lottery's), docs/claude-memory/ground-units.md and the design notes it
links (the built units). The tier rules: docs/design/unit-roster.md, "Three tiers for every drone". The look:
docs/art-direction/2026-12-28-unit-set/direction.md (the art director's direction, Elite 1-6, Overclocked 1-7, a
section per unit) and choice.md (what was built from it).

Code (git log on main, 28 Dec, from e26ecaa to the merge of the last builder):
- The platform: src/units/rigs.rs (sim), game/src/rigs.rs (screen); one file each a unit under src/units/rig_<kind>.rs
  and game/src/rigs/<kind>.rs: tiller, fracker, express, dowser, tender, siphon, helios, maw, necromancer, phage,
  shepherd, eater.
- The built units' tiers: src/units/tiers.rs (sim), game/src/rigs.rs unit_marks, hauler_marks, cutter_marks, steam.
- Hooks: src/units/fissure.rs (Fissures::sideways, fissure_lay), game/src/fog.rs (the dowser's charting),
  src/master.rs (the shepherd's mass towed home), src/units/platform.rs (fields).

Evidence (all filmed from the game, frame-locked: game/src/tape.rs; tools/film/rigfilm.sh, tools/film/unitfilm.sh):
- out/units/<unit>-<tier>.webp: each a clip, 10 frames a game second at 1x (one at 5x: maw-normal-passes), 640x400 or
  as noted, cropped round the unit, the view following it. Tiers: normal, elite, oc. Lottery units: normal only.
  Extra: siphon-normal-air (drinking air on a body with no sea in reach), eater-exit (the wormhole's exit and its
  mound), maw-normal-passes.
- out/critic/unit-set/<unit>-<tier>.png: each clip's frames laid out, 8 frames left to right, top to bottom, evenly
  through the clip, the frame index in the corner (python tools/film/strip.py). Read these to see a clip.
- out/units/<unit>-<tier>.png: each clip's middle frame, full size.
- Scale: the m a pixel of each take is the fifth number in its command (docs/critiques/2026-12-28-unit-set/evidence/
  commands.txt); the clip is the screen at that scale, uncropped in size.
- docs/critiques/2026-12-28-unit-set/evidence/frame-times.txt: the game's frame time through each take (1280x720,
  this PC, other work running at the same time; 16.7 ms is the display's 60 Hz).
- Bodies: the dev planet at 30 km (dev-planet) unless the command says otherwise: barren-world 20 km (maw),
  tutorial-0-1km at 0.5 km (express), dev-planet at 3 km with seed 77025 (siphon). The swarm lands at the top of the
  map (DFT_TOP_START=1) so the ground is level on screen. Spectacle lever: the game's default.
- The view is a cross-section: a slice through the planet, the rock under the surface line drawn. Sky at the top.
- The page these clips go on: tools/unitpage.html (built by tools/unitpage.py into out/unitpage/).

Scope: the twelve new units, each in its tiers (31 clips: out/critic/unit-set/ lists them), their behaviour in the
sim, their look, and the tier language as built on them. The built units' tiers (src/units/tiers.rs) are filmed
after this and reviewed apart.
