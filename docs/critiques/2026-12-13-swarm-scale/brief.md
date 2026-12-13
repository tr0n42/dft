Subject: The day's changes to cutters, haulers and cutter pathing, held to the swarm's scale target (build)

How real it is: "Invented device ... the swarm's machines (cutters, haulers and
every other bot: made-up machines mining real ground; 13 Dec)"
(docs/destructive-toybox.md:44).

What it is meant to do (quoted, not summarised):
> "remember our cutter count mandate. the performance ctiric shoul ensure
> that all this stays in line."
(Benjamin, 13 Dec 2026)

> "Benjamin's goal, restated: not fixed drone counts but a planet covered in
> working drones at 15x (he will cap the game at 10x; the 5x is headroom for
> the units and features still to come), on every body up to 4x Earth, which
> comes late in the meta progression. Accuracy only where the player looks
> ("quantum"); far off, anything that looks right when he zooms in. Memory is
> the only real limit he accepts."
(HANDOFF.md:729-734, 15 Nov). Also HANDOFF.md:616-623 ("the simulation never
under 15x (10x is the real floor, 5x headroom for the other units)").

> The day's other asks: "evaluate the cutters and haulers ... visual parity
> ... EVERY bot type can be procedurally generated"; "draw them [cutters] on
> a different scale than the blocks"; "your particle effects are firing on
> terrain without a cutter present ... review the entirety of cutter pathing
> ... if you need to overhaul it for performance and flock mechanics, feel
> free to"; "the cutting fx should be a little more randomized".
(Benjamin, 13 Dec 2026)

Code: `git diff 8954bec..f8ad912` (commits c43498a, 85dcac1, 17296b2,
7900d31, 6d7c977, f8ad912; their messages say what each changes). Files:
src/swarm.rs (spill_cargo; leg_ends and leg_over caches; drop_to and
relocate callers in move_cutters, allocate, the refinery reassignment),
src/units/cutter.rs (relocate, drop_to, share-the-work), src/units/hauler.rs,
src/flow.rs (field ids), game/src/machines.rs (designs, Raster),
game/src/drones.rs (cutter and hauler drawing, cut chips, catch-up, DFT_CUTDBG
and DFT_DRAWPROF), game/src/units.rs (Pen through Raster), game/src/look.rs,
game/src/sim.rs, game/src/bench.rs.

Evidence (all on this PC: Ryzen 7 9800X3D, RTX 5080, Windows 11; the game's
corner window 1280 x 720, background):
- The coverage stress, the same run on two builds: the living world (35 km),
  `--bench-drones 1500000 --speed 4` (10x asked), camera plan
  grow:300, far:20, mid (1.5 m a pixel):20, near (0.15):20, pan (mid zoom,
  half a screen a second):30, far:10, with 1 s snaps between (the current
  build also zoom0.5:20 after mid). Summaries by tools/logsum.py:
  - baseline 8954bec: out/units/cover-base.txt (log
    ../dft-base/logs/game-2026-12-13_17-46-50.jsonl);
  - 7900d31+chips (before the last speed fixes): out/units/cover-now.txt (log
    logs/game-2026-12-13_17-38-59.jsonl);
  - f8ad912: out/units/cover-now2.txt (log logs/game-2026-12-13_18-23-03.jsonl).
  One run each.
- Route cache on and off (between the two above, Raster already a list):
  out/units/ab-cache.sum and ab-nocache.sum (DFT_NOLEGCACHE=1), plan
  grow:300, mid:20, pan:30.
- Per-part draw timings (DFT_DRAWPROF, ms a frame averaged over 300 frames,
  same plan): out/units/drawprof-before-route-cache.txt (before leg_over's
  cache). After it, during mid and pan: cutters 0.91-1.57, haulers 0.01-0.46,
  legs 0.13-0.46, units 0.01 (printed to the console, not saved).
- Cut positions (DFT_CUTDBG, Dev planet, 0.3 m a pixel, 2x, about 5 game
  minutes in view): before the pathing fixes, 15% of cuts with the drawn
  cutter more than 10 m from its cell; after, 4 of about 64,000. Game logs at
  9 game minutes, same plan: before 19,561-22,273 cutters, eaten 0.0021-0.0026
  of the body; after 15,411, eaten 0.0014 (logs/game-2026-12-13_17-06-21,
  17-11-20 and 17-19-41.jsonl).
- Swarm tests (`cargo test --release --test swarm`): 9 pass, 2 ignored.
- Close-in films of cutters and haulers on the Dev planet:
  out/units/devplanet-v3 (game log with frame times named in
  docs/critiques/2026-12-13-cutters-haulers/response.md, Performance 4).

Scope: whether the day's changes keep the swarm within the scale target
(simulation speed and frame rate with a planet covered, at every zoom), what
they cost against the baseline, and whether the measurements support the
claims in the commit messages.
