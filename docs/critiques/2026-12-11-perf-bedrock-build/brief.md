Subject: performance bedrock for the whole game (build: what was built overnight, 10-11 Dec)

How real it is: not a kind of blast; it applies to every kind. By docs/destructive-toybox.md ("How real each kind is"): "At every grade, art decides how it is drawn: blocks, palettes, painters, light, motion." Each kind's own grade still settles what it shows.

What it is meant to do (quoted, not summarised):
> "take until 9am tomorrow to work on performance. Include the critics on this. the idea is to use online resources, critic feedback, and common sense to try getting this simulation and it's visual experience so a point where we can perform massive changes in short periods of time with the effects thereof happening in order, at 60+fps, with enoug smoke and mirrors to allow us the headroom to do so. consider this a sub-milestone ... I just think we need good bedrock for the critics to build their ideas off of as we implement more elborate things." (Benjamin, 10 Dec 2026)

Proposal (design stage, before building): docs/critiques/2026-12-10-perf-bedrock/proposal.md.

Code: git diff 5e67962..HEAD (5e67962 is the code at the start of the work). Files: game/src/plume.rs, flow.rs, fluid.rs, fx.rs, look.rs, drones.rs, units.rs, live.rs, fog.rs, tiles.rs, sim.rs, rects.rs, log.rs, main.rs, cine.rs; src/units/sapper.rs, src/world.rs; tools/perf/stress.py, table.py, slow_frames.py. `git log --oneline 5e67962..HEAD` lists each change with its own before-and-after numbers in the message.

Evidence:
- perf/stress2.csv: the stress bench's rows (tools/perf/stress.py runs each scene at real speed, DFT_SHOTS_REALTIME=1, display capped at 60 by the monitor, and writes one row per scene: lowest one-second fps, mean fps, worst frame, the game's own work per frame (p95 and max), seconds with any frame of game work over 16.7 ms, the effects' drawing, the longest simulation step, the simulation's share of real time in its worst second, game seconds lost, memory, drones flown one by one). Rows tagged `baseline3` are the starting code (5e67962); "10Mt close" was run on 5e67962's own build in a separate worktree. Rows tagged `snapshot3` are the code at HEAD. `python tools/perf/table.py baseline3 snapshot3 --text` prints them side by side. Each scene's arguments are in tools/perf/stress.py SCENES.
- The game's raw per-second logs for each bench run: logs/game-*.jsonl (fields explained in game/src/log.rs).
- tools/perf/slow_frames.py: runs a scene in a build with Bevy's chrome tracing (game/target-trace) and lists what the frames over a threshold spent their time on.
- docs/perf/frame-map.md (where a frame's time can go), docs/perf/research.md (sourced techniques).
- Films (real speed, DFT_SHOTS_REALTIME=1, so what a player sees at the frame rate the PC holds):
  - out/perf/critics/10mt-close.gif: a 10 Mt blast at the surface (--test-blast 10000,0) on dev-planet at a 20 km radius (--radius-km 20 over the body's own), view centred at (0, 20100) at 2.0 m a pixel; frames every 0.2 s from 3 to 24 s after the detonation (time zero is the detonation; the frames are named by it); the GIF is 640 wide, so 4.0 m a pixel there; full-size frames (1280x720, 2.0 m a pixel) in out/perf/critics/10mt-close-frames/. Fluid smoke on (fluid_smoke=1). This is the bench's "10Mt close" scene.
  - out/perf/critics/3-ion.gif: three ion beams called at once (--test-blast 1,0,ion,20000,20,20,90 three times: 20,000 GW, 20 m wide, 20 s, straight down; see game/src/main.rs:47) on dev-planet-earth-g at a 30 km radius, view centred at (-2300, 30600) at 2.0 m a pixel; frames every 0.125 s from 1 to 7 s after the call (time zero is the call); full-size frames in out/perf/critics/3-ion-frames/. Fluid smoke off. The bench's "3 ion" scene.
  - out/perf/critics/fissure.gif: a fissure charge (--test-blast 10000,0,fissure) on dev-planet, view centred at (0, 5130) at 0.6 m a pixel; frames every 0.2 s from 2 to 14 s after time zero (the dart is shot at 0 and its charge fires at 5 s); full-size frames in out/perf/critics/fissure-frames/. Fluid smoke on. The bench's "fissure" scene.
  - Spectacle lever as in data/tune.toml (`spectacle`).
- (The view is a cross-section: a slice through the planet, so the rock under the surface line is drawn. Sky is at the top.)

Scope: everything in 5e67962..HEAD: whether the savings are real and measured honestly, what each one costs the look and the order of events, what still misses the budget, and what bedrock is missing for the heavier effects to come.
