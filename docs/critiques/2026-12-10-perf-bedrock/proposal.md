# Proposal: performance bedrock (design stage, 10 Dec 2026)

## The ask
Benjamin, 10 Dec 2026: "take until 9am tomorrow to work on performance.
Include the critics on this. the idea is to use online resources, critic
feedback, and common sense to try getting this simulation and it's visual
experience so a point where we can perform massive changes in short periods
of time with the effects thereof happening in order, at 60+fps, with enoug
smoke and mirrors to allow us the headroom to do so. ... I just think we
need good bedrock for the critics to build their ideas off of as we
implement more elborate things."

## Where the time goes now (measured)
The stress bench (tools/perf/stress.py; perf/stress.csv, tag "baseline",
commit 5e67962): each scene run at real speed in the corner window, 1280x720,
fluid smoke on unless noted; numbers over the window after the first blast.
The window is held at 60 fps by the display on this PC even with vsync off,
so headroom is read from the game's own work a frame (main), budget 16.7 ms.

| scene | fps mean / lowest second | frame p95 / max ms | main mean / worst second ms | effects drawing ms | sim longest step ms |
|---|---|---|---|---|---|
| idle (no blast) | 60 / 60 | 17.7 / 24.8 | 2.5 / 2.7 | 0.2 | 23 |
| 1 kt surface | 60 / 59.4 | 29.8 / 35.9 | 7.6 / 8.8 | 4.8 | 42 |
| 10 kt surface | 60 / 59.2 | 33.5 / 40.7 | 6.9 / 8.1 | 4.5 | 41 |
| salvo 8 x 1 kt in 3 s over 1.6 km | 60 / 59.1 | 27.9 / 35.5 | 7.0 / 8.0 | 4.5 | 44 |
| salvo 6 x 10 kt buried 25 m | 60 / 59.7 | 24.8 / 29.5 | 4.8 / 5.5 | 2.3 | 45 |
| 1 Mt surface | 59.8 / 53.2 | 32.4 / 37.1 | 9.8 / 16.1 | 6.6 | 341 |
| 3 ion beams (fluid always) | 47.4 / 18.5 | 61.4 / 72.6 | 20.4 / 52.4 | 16.1 | 72 |
| fissure | 60 / 59.6 | 28.5 / 35.6 | 6.6 / 7.3 | 4.8 | 55 |

The three ion beams, by the plume's own stage timer (DFT_PLUMEPROF), per
frame: fluid step 3.2 ms, knots 3.7, CPU shading of blocks ("paint") 3.8,
sending the blocks' rects each frame ("put") 2.4, sky light 0.8; the ion's
own feeding 3.9. Where the slow frames (p95 near 30 ms while main is 7-9 ms)
spend their time is not yet known: being traced (Bevy trace_chrome).

The frame's structure: docs/perf/frame-map.md. Sourced techniques:
docs/perf/research.md.

## What I propose to do tonight, in order
1. **Find and remove the slow frames.** Trace a 1 kt and a 3-ion run; fix
   what holds the frame outside the game's systems (suspects from the code:
   whole vertex buffers and meshes re-uploaded every frame, rects.rs
   replacing its whole buffer, drones' meshes taken out and put back).
2. **Fluid smoke shaded on the graphics card.** Each plume writes its cells'
   fields (shown density, tint, carried texture coordinates, light) to a
   small texture once per fluid step (20 a second); a shader does the
   per-block work the CPU does now, by the same rules (1 m world blocks,
   the same palettes and steps, the same dither keyed to world cells).
   Removes "paint" and "put" (about 6 ms for three ion plumes, about 4.5 for
   one blast cloud). Meant to change nothing visible.
3. **The fluid step cheaper:** velocity and pressure on a grid half as fine
   as the density (the smoke itself keeps its full grid), and only the tiles
   of the grid that hold smoke or are next to it stepped. Small swirls may
   soften; vorticity confinement restores some.
4. **A frame budget for effects, in order.** One queue for presentation
   work (settling drawn far from the camera, shading of plumes off screen,
   debris visuals): first in, first out by simulation tick, a time budget a
   frame, things on screen before things off it; a later blast's work never
   passes an earlier one's. Plumes far from the camera step at half rate and
   on the coarse grid; overlapping plumes share one fluid (the dust fluid
   already does). The simulation itself stays whole and in order.
5. **The 1 Mt hitch:** one simulation step of 341 ms holds everything after
   it. Find the work not yet spread over ticks (`Sim::paced` budgets exist
   for some blast work) and spread it, in order, recorded for replay.
6. **Threads:** three rayon pools plus Bevy's on 20 cores; the plume's own
   parallel loops run on the simulation's pool. Size the pools and move
   drawing work to the drawing pool.

## What each trick may cost
- 2: nothing, if exact; any difference in pixels is a bug.
- 3: finer swirls inside a cloud may soften.
- 4: effects off screen or far away may appear a few frames late; plumes
  far away coarser.
- 5: none if the order of events is kept; a blast's later stages may start
  a tick or two later than now.
- 6: none.
