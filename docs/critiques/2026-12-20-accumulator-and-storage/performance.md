## Performance critic: the Accumulator after 20 Dec, and the energy storage ships

**Verdict:** pass with changes. The changes look cheap on paper, but none of them has a millisecond measured. And the power change multiplies a ship-drawing cost that was never budgeted (2 ships became 28 to 48).

**Grade:** invented device. I lead on whether each frame fits 16.7 ms and on whether the numbers mean what they claim, as I do at every grade. On the look of the legs, the flame and the ships I defer to art and cinematic, and on the energy books to accuracy.

### Findings
1. [major] **Not one millisecond in the brief.** The brief gives no frame time, main_ms, p95, low one-second fps or smoke-step time for the new leg drawing, the claws, the flame or the ships. The work done each frame went up:
   - `bend_leg` copies each leg's path.
   - Each claw has 4 talons, and each talon probes the ground three times.
   - Every leg now ends with two extra layers.

   The bench already exists (docs/perf/2026-12-18-accumulator-herd.md: "one Accumulator about 3.2 ms on its thread (legs 1.5…)"), and the testbed now allows 16 Accumulators where that bench ran 8. Benjamin, 13 Nov: "We need performance impacts." Until herd.sh is re-run, "cheap" is a belief, not a measurement.
2. [major] **The ships are drawn whole every frame, even off screen, and the power change multiplied them.**
   - `draw_ships` (game/src/energy_art.rs:2767) builds a full Raster and quads for every ship, up to `n.min(64)`, every frame. The only check is `shape.exists()` (game/src/drones.rs:2024).
   - `Raster::flush` (game/src/machines.rs:582-680) never clips to the screen.
   - So with the camera down on the Accumulator, 28 to 48 ships of about 64 x 26 m are still rasterised and uploaded at full detail. 28 is from tests/swarm.rs; the cap is 48 (data/economy.toml:249).

   **Fix:** skip ships whose box is off screen. Cache each ship's quads per fill picture and per zoom step, and only translate them for the bob.
3. [major] **A new ship's model is built on the main thread, in the frame it first appears.** `ship_for` (energy_art.rs:2750-2752) builds the model lazily under a Mutex. That means 10 `ship_vox_at` and 9 `vox_turn` calls inside the draw. With ships now arriving about every 40 s, this is a recurring spike. `frame_ms.max` around a ship's birth would show it. **Fix:** build it on a worker thread when the sim books the ship, and draw it a frame later (it grows from the keel anyway, so the delay can't be seen). The proposal's procedural ships of varying size, "a couple of hundred metres" like the mass ships, make this worse: a design per capacity and seed, at 9 fill states each.
4. [major] **The 891 to 408 shimmer figure can't be credited to `put_at`.** The comparison changed three things at once:
   - nearest-sample cells;
   - planted legs lost their ripple (`swing_amp` now scales only with `mo.lifted`, energy_art.rs:72 of the diff);
   - `bend_leg` was added.

   Planted legs no longer moving removes shimmer whatever the sampling does. It is also one 3 s take, with no spread given. **Needed:** the same take with DFT_ACC_LEGNEAR=0 against =1 on today's code, at least three runs each, giving median and range.
5. [minor] **The anti-shimmer rank taxes every machine.** `Raster::put` now pushes a second entry `(u32, f32)` onto `rank` for every block, across all 21 Raster users (haulers included). `flush` adds a random read into `rank` for each overlapping cell. That is about a third more memory per block, all to fix one unit's legs, and it is unmeasured. **Fix:** make ranking opt-in per Raster, or measure the hauler crowd before and after.
6. [minor] **The flame's soot went up 7.5x (0.004 to 0.03).** More soot plausibly keeps more of the smoke grid busy for longer, and 16 Furnaces each pour at 8 per second per stack. The smoke step time before and after is not shown.
7. [minor] **Machine-wide lookups in the per-leg draw loop.** There are three `std::env::var` calls per leg per frame (LEGLOD, LEGSTEP, LEGNEAR). On Windows each one takes a lock and allocates a string. With 16 Accumulators that is about 190 calls a frame, plus `tune::screen` going through an RwLock and a string-hashed map. It is probably under 0.2 ms, but it costs nothing to read them once per frame.

Sim side, no finding. The footing work is at most 16 Accumulators x 4 feet x 400 cells a second, and `acc_secure` probes 9 places a stride: both trivial. The drop goes through a recorded `Input` (src/replay.rs), which is right. But the new power booking changes the sim's results, so recordings made before 20 Dec will diverge from now on. The brief doesn't say whether this was re-blessed or replay-checked.

### Challenge
**Treat the ship line as one baked picture, not 48 machines.** The ships fly in a fixed line, change only in fill (9 steps) and a 1.5 m bob, and are a few pixels across at the swarm's usual zoom (ships-wide-600s.jpg, 6 m a pixel):
- Bake each ship's 9 fill pictures to a texture once, off the main thread.
- Draw each ship as one textured quad per frame: 48 quads instead of about 50,000 block quads.
- Rasterise blocks only below about 1 m a pixel, where single blocks can be seen.

This also limits the cost of the procedural variety the proposal wants, since bigger ships cost texture memory, not frame time. The trick could be seen through at zooms between 1 and 2 m a pixel, if the texture's filtering softens the hard block edges (No-clip-art rule). Use nearest sampling at whole-pixel scales.

### What I'd need to see
- herd.sh at 8 and at 16 Accumulators, close and zoomed out, today's code against 29a2603: per-Accumulator thread ms, main_ms, p95, max.
- A 20-minute real-speed run with the camera on the ground: main_ms against ship count, and `frame_ms.max` in the second each ship is born.
- DFT_ACC_LEGNEAR A/B (finding 4).
- Smoke step ms with stack_fire_soot at 0.004 and at 0.03.
- A replay of a recording made after the change.

### Confidence
Medium-high on findings 2, 3 and 5, which rest on the code at the cited lines. Medium on how large they are: nothing in the evidence is timed.
