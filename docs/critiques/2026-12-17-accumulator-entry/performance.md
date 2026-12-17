## Performance critic: the Accumulator's entry (package, impact, unfurl, rise, walk)

**Verdict:** pass with changes. Most of the entry fits its frame, but one bug costs up to about 11 ms a frame for 2.5 s right after the impact. The 96 kt strike also leaves the sim doing far more work for over a minute, and nothing here was measured at real speed.

**Grade:** invented device. That changes nothing for me: I lead on the frame budget and on whether the numbers mean what is claimed, at every grade. How the plates look is for the art and cinematic critics to judge.

### Findings
1. [blocking] **The shield plates cost the square of how far they spread, then vanish all at once.** All 60 plates go into one `Raster` (game/src/energy_art.rs:1752-1773). `Raster::flush` (game/src/machines.rs:555-570) allocates a dense grid the size of the box around everything drawn (`vec![None; w*h]`, 20 bytes a cell), then scans every cell for holes. The plates fly out at 40-130 m/s plus 20 m/s up, so with 1 m cells (both films: `grid_m(0.9)` = 1) the box grows like t². Using the code's own numbers it covers about 0.24M cells at 2 s after the hit and 1M at about 4.7 s. Past `1 << 20` cells, flush returns 0 and nothing is drawn.
   - **Evidence:** the game's log has the same rise and cliff in both runs. In logs/game-2026-12-17_17-32-29.jsonl the "drones" part averages 5.5, 7.6, 10.0, 12.1 and 16.2 ms (worst frame 21.0) at game 16.4-18.9, then 5.2 at 19.7. The close run (logs/game-2026-12-17_17-29-37.jsonl) peaks at 13.9 ms, then drops to 6.5 and 4.5.
   - **What it costs:** about 11 ms of main-thread time a frame for about 2.5 s, much of it for plates off screen. The plates also disappear at about 4.7 s instead of fading out by 8 s, and only at close zooms. At 4 m a pixel the box has 16x fewer cells, so the look depends on zoom (the art critic's call).
   - **Fix:** one small raster per plate, or push the plates as fx particles, and skip plates off screen. That is roughly 60 × 6 cells, microseconds a frame.
2. [major] **The tape's frame times aren't real-speed numbers.** In index.csv, `frame_ms` is `pace.raw` (game/src/tape.rs:356). It includes the previous frame's spin-wait for the simulation (:325-334) and the screenshot cost.
   - **Evidence:** every spike from 13.8 to 15.3 s falls on a 0.1 s mark (14.1167: 67.9 ms; 15.0167: 69.3 ms), which is the sim's 10 Hz step showing up one frame late. Kept frames at those marks run about 33 ms against about 21-24 ms on the others (game 15-21 s).
   - **So:** the "36 of 90 frames over 33 ms" at game 16-20 can't be read as fps in play. Real play runs the sim alongside drawing (docs/perf/frame-map.md:9). gpu_ms is 0 throughout (not measured).
3. [major] **The 96 kt landing keeps the sim busy for over a minute.** Sim cost goes from 10-13 ms per second before the impact to 195-225 ms per second at game 14.9-15.6 ("sand and heat" 120-141, "rock bodies" 49-75), with steps of up to 41 ms. At game 70, 56 s later, it is still 45 ms per second (sand 14.4, rock 15.1, against 0.3-1 and 0.2 before).
   - On the screen side, "live ground" still averages 1.3-1.6 ms a frame (worst 6.3) at game 60-70, against 0.0 before.
   - At 1x with one Accumulator this is safe: about 22% of one core, and steps well under the 100 ms tick. But run-game-test-planet.bat has five launchers. Five landings close together, or 5x speed, means about 1 s of sim work per real second: the sim falls behind. Nobody has measured that.
4. [minor] **The close run has one unexplained 54.6 ms frame** in "drones" (game about 14.0, logs/game-2026-12-17_17-29-37.jsonl). It happened once and doesn't appear in the wide run, so it could be a one-off lazy build or noise. A repeat would settle it.
5. [minor] **Small per-frame waste.** `draw_one_leg` allocates two Vecs (361 points) per leg per frame (energy_art.rs:1554-1561). `pose` runs three times per Accumulator per frame (drones.rs cull, `draw`, `p_prev`), and `params()` is looked up by string dozens of times a frame. Each is under 0.1 ms now, but it adds up at 10 Accumulators.

Replay: the sim changes are all in ticks (accumulator.rs `impacted`, `pit_r`, `climb`, all in the hash and saves 27). I found nothing that depends on the machine. The legacy tests' `pod_kg = 0` changes their results on purpose, and the code says so.

### Challenge
Stage the strike's sim work during the fall. Where and when the package lands is fixed in ticks at the drop (`dropped`, `landed`), 14 s ahead. The worst sim spike (195-225 ms per second, 41 ms steps) lands on the headline frame. The game already allows chaos to be spread over ticks under cover (taste 15 Dec; `Sim::paced`, frame-map.md:11). The strike's crater profile and ejecta list could be built across the fall's ticks and applied whole at the landing tick, so the outcome is unchanged and the replay holds. The lingering sand could be packed into fewer, heavier pieces under the dust (15 Dec ruling). How to catch it out: compare `game_s` and crater hashes against the current build at the landing tick.

### What I'd need to see
- Real-speed runs (no DFT_TAPE), 3 each, of run-game-test-planet at 0.9 and 4 m a pixel: logs with frame_ms p95/max, main_ms, parts_max, render_ms and the gap between game_s and the real clock. Before and after the plate fix.
- The same with `pod_kg` at the old 4,000 t / 2 km/s, to price the 96 kt in ms.
- All five launchers landing together, at 1x and 5x: step_max_ms, achieved, and the gap between game_s and the real clock.
- A log past game 150 s, to see when sand and live ground settle back.

### Confidence
High on finding 1: the code arithmetic and both runs' logs agree on the rise and the cliff. High on how the tape measures (finding 2). Medium on finding 3's scaling, which is projected rather than measured.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\energy_art.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\machines.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\tape.rs, C:\Users\bkonen\Downloads\DarkForestTheory-source\logs\game-2026-12-17_17-32-29.jsonl (wide), C:\Users\bkonen\Downloads\DarkForestTheory-source\logs\game-2026-12-17_17-29-37.jsonl (close).
