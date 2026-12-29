## Performance critic: a small start (50 m pebble ladder) and remote sites (RETURN TO SWARM)

**Verdict:** pass with changes. Running sites in closed form costs no frame time and stays cheap however many sites there are. The pebble is not the free scene it looks like, though: the zoom limit forces it into the costliest drawing mode, its tiny gravity keeps thrown rock in the air for the whole run, and the cutters-only start rests on a delivery path the simulation does not have.

**Grade:** economy and game design, with no toybox row. I lead on the frame budget, the simulation keeping events in order, measurement and replay safety. I defer on look and pacing: whether the mother swarm should be on screen is for the art and cinematic critics; run lengths and unlock order are for game flow.

### Findings
1. [major] **On a pebble, every frame is drawn at the closest zoom, and nobody has measured it.** The player can zoom out to at most twice the body's fit (game/src/camera.rs:221-236, view.rs:34-39). For a 50 m body in the 1280x720 window the logs record, that is about 0.15 m a pixel, a 190 x 108 m view. Below 0.25 m a pixel the mother swarm's band draws its members as generated cutter designs, up to 3,000 of them (swarmview.rs:45-48, 602). Two outcomes, both untested:
   - With tutorial 0's `mother_alt_m = 150` (data/scenarios/tutorial-0.toml:94), the band sits about 175 m from the centre, off screen. The cutters' "fly loads up to the mother swarm" then always happens out of view (a matter for art and cinematic).
   - If the swarm is brought down into view, its minimum 60 m thickness (swarmview.rs:40) is wider than the whole 50 m body. It then fills the screen at full member detail for the entire run.

   Needed: `DFT_DRAWPROF` motherprof and `parts_max_ms[10]` at 0.15 m a pixel with the band in view, run several times at real speed. docs/perf has no close-zoom figure for the swarm view.
2. [major] **Cutters cannot deliver without haulers in either cutter model.** Slot cutters hand their loads to a hauler and wait while none is there (src/units/slots.rs:14-18). Flown cutters do the same (src/units/cutter.rs:666-692, ending in `Phase::Waiting`). The proposal's start needs a new delivery path.
   - Build it in the slot model: make the mother swarm the flock's drop-off, so the cost stays one event per trip.
   - Do not fall back to flown cutters (`DFT_SLOT_CUTTERS=0`). The game would switch models between run 1 and run 2, and both paths would need upkeep and testing.
   - This changes the simulation's results. Say so, and re-bless the reference and replay tests on purpose.
3. [major, from the first rung with blasting units] **Thrown rock stays up for the whole run.** Drops use real gravity (src/bodies.rs:154-157). On a 50 m body that is about 1.5e-5 m/s², with an escape speed of about 2.7 cm/s.
   - A piece thrown at 1-2.6 cm/s stays aloft for 2v/g, about 20-60 minutes, which is longer than the run.
   - Escaping pieces are only removed once they are 32 m above the highest ground (bodies.rs:1501), which takes them tens of minutes to climb.
   - The usual shortcut, landing pieces at once when they are out of sight (`shows`, bodies.rs:842, 1417), never fires, because the whole pebble is always in view.

   So the drop list fills to `MAX_DROPS` = 50,000 (bodies.rs:233) and stays full. Every tick then steps all of them, with an `Arc` clone per drop (bodies.rs:1508). Anything thrown after that lands instantly (`land_flown`, bodies.rs:1421), which the art critic should judge. Needed: a stress bench scene with a sapper or tiller blast on a 100 m and a 400 m pebble, reporting `sim.step_max_ms`, how far `game_s` lags the real clock, and the drop count over five minutes.
4. [minor] **Remote sites: keep them deterministic and free of hitches.**
   - Take the "measured intake" from the simulation's books in game seconds, not real seconds. Otherwise a slower PC whose simulation lags gets a smaller site.
   - Parking the remnant takes machines off the swarm's books, so record it as an input.
   - Get the remaining composition from `totals::estimate` minus what the run has booked (src/totals.rs:163). `exact` counts every leaf in parallel on the rayon pool, which would stall a frame on the big bodies this layer is meant for.
   - Book offline income as one lump at load and draw at most one cargo ship arriving. Eight hours of shipments queued up would be a spike at load.
5. [minor] **Three to four times as many transitions an hour, none measured.** Each run means body generation, three generated planets for the offer (src/targets.rs:108, on a thread) and a start-up spike; `render_ms.max` was 177 ms in the first sample of logs/game-2026-12-29_00-15-33.jsonl. Measure the time from launch to the first steady frame, and the worst frame per transition. Also, the time estimate was fitted on bodies of 380-760 m radius (data/campaign.toml:122-123), and the pebble is 25 m. Only the tutorial tool's timings count there, as the proposal already says.

### Challenge
Simulate the site once, headless, rather than estimating it. When a body is parked, play the remnant to the end of the body in the simulation alone, on one low-priority thread, during the trip home and the home base. Record the shipment schedule, then play it back on the real clock.

By the project's own claim, the tutorial tool plays a scenario in about a second (CLAUDE.md), so small and mid-sized bodies would take seconds. This gives the real intake curve, which slows as trips get longer and the ground gets harder, and the last-minutes rate cannot. Mass is conserved cell by cell, the result is deterministic from a recorded seed, and it costs no frame time if it never touches the rayon pools. Keep closed form only for bodies too big to play through headless in, say, 30 s.

### What I'd need to see
- motherprof and `frame_ms.max`/p95 on a 50 m pebble at 0.15 m a pixel, with and without the band in view.
- The low-gravity drop bench from finding 3.
- The worst frame per run transition across one session of six runs.

### Confidence
Medium. It rests on reading the camera, swarm view, slot, cutter and drop code. Nothing was measured: there are no pebble runs, and no tutorial or campaign frame logs survive in logs/.
