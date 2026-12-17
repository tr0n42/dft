## Performance critic: the Accumulator's variety and its generation engine

**Verdict:** pass with changes. The look can go ahead. The engine must not be built on today's draw path: one Accumulator already takes about a third of the frame, and every new chassis or device change stalls the game for about 50 ms.

**Grade:** invented device. Spectacle leads on the device and art on how it is drawn. I lead on the frame budget and on whether the numbers mean what they claim, at every grade.

### Findings
1. [major] **Building a new model stalls the main thread for 45-55 ms, at the moments the player is watching.** `model_for` (game/src/energy_art.rs:766-777) builds the model on the spot, inside the draw. That happens the first time an Accumulator comes into view (during its fall from orbit) and again on every device change, because the tier is part of the cache key. I measured it with the machine viewer's `/model` timer (machineview.rs:1394): first request 55-67 ms, repeat request 10-13 ms (the cached model plus making the JSON), over 15 design/device pairs. So building costs about 45-55 ms, three dropped frames. Two causes:
   - It turns all seven yaws (`acc_model`, energy_art.rs:741-756), but the game passes `None` and draws only `chassis[3]` (accumulator.rs:32, `yaw = 0`).
   - It clones the heart's picture seven times (line 755).

   The haulers already build their designs in the background (drones.rs:1738-1745, machines.rs:1835). Do the same here: build only the turns that get drawn, start building the next device's model when its upgrade is bought, and keep drawing the old one until the new one is ready. Where the player could see through it: the device swap lands a frame or two late. Hide it inside the bay doors' opening (energy_art.rs:1313-1344).
2. [major] **4-6 ms for one Accumulator, because every cell is recoloured every frame.** That figure is the lead's (accprof, 0.9 m a pixel), and I take it as given. It is 24-36% of 16.7 ms, so three in view use the whole budget. The brief calls for "many of them" later and for this engine to be reused on other units. Every `put` calls `lin()`, which is Bevy's sRGB-to-linear conversion, three `powf` each (machines.rs:648-651). On the chassis it also calls `skin()` and `Metal::lit` (energy_art.rs:1204-1248), and on the legs a hash (line 1774). Most of these colours never change.
   - What the engine must output: baked linear colours per cell, plus a small "live" set (lamps, eyes, vents, hold, and only the `skin` seams that change with time) that is the only part recoloured each frame.
   - The legs need a colour lookup table (metal × grain level × light step × near/far).
   - Budget: at most 1.5 ms per Accumulator at its worst frame, shown with accprof before and after.
3. [major] **The legs write each cell about three times, and the cost does not fall when zoomed out.** Each leg is sampled every 0.35 m across its full width on a 1 m grid (energy_art.rs:1754-1791). From machines.toml lengths (309 m and 230 m) and widths (15 m tapering to 9 m), I estimate about 37,000 puts for about 12,000 cells. This is arithmetic, not a measurement. `Raster::put` does all of that work even when `g` is 2 or 4 (machines.rs:532-537), so zooming out cuts the quads but not the CPU work. Use a step of about 0.5·`g`. Where it could be seen through: gaps on the inside of the knee bend. Test at 0.25 m a pixel with a stride under way.
4. [minor] **Unchanging work is redone every frame:**
   - The lamp list is collected and sorted (energy_art.rs:1198-1201).
   - `bay()` filters the whole chassis twice (1415-1424).
   - The fission heart's seeded cracks are rebuilt into a new HashMap (acc_devices.rs:776-796).

   Store all of these in `AccModel` or `Mem`.
5. [minor] **Generated parts would become smoke and fire sources without anyone choosing them.** Stack mouths are taken to be any Vent cells above the deck (energy_art.rs:1368-1379). Each becomes smoke at up to 6 a second and fire at 8 a second (accumulator.rs:38-47). Any device-unique part that has a Vent block above the deck would become a new source. Smoke sources were the cause of the last DeviceLost fix. Parts should name their sources explicitly through sockets, with a cap per machine.
6. [minor] **Vertex volume.** Each cell is 6 unindexed vertices of 28 bytes. At an estimated 20,000 cells that is about 3 MB a frame, re-inserted into the hubs mesh (drones.rs:2113). Indexed quads would cut that by a third.

Replay safety: the simulation never reads machines.toml (grep of src/), so the engine is safe for replay as long as it stays in the game crate.

### Challenge
Cache the chassis after it has been turned onto the grid. `put` rounds every cell down to the grid after rotating it, so if the angle changes by less than about 0.5 m at the body's farthest cell (about 0.004 rad over 130 m), the pixels barely change. Key the cache on (model, angle quantum, `g`) and move it by whole pixels. Each frame, draw only the live layer from finding 2 over it.
- An Accumulator standing still would cost almost nothing for its chassis.
- One walking would rebuild only while its stride sways it.
- The look stays the same, because the cells are already cut to the grid. If anything shows, it would be a one-cell jump in the tilt at landing, where the tilt already moves in one-cell steps today.
- It also scales: an engine that adds parts only makes the build longer, not every frame.

How often the cache is hit while walking needs measuring.

### What I'd need to see
- accprof split into legs, chassis, device and flush, for each of the five devices, at 0.5, 0.9, 2 and 4 m a pixel, standing and walking, with 1 and 3 Accumulators in view.
- `frame_ms.max` from the game's log at first appearance and at a device change, before and after building in the background.
- How many Accumulators can be on screen at once in play. Not shown.

### Confidence
Medium. The build stall is measured, in the viewer's release build, with the JSON's cost taken out. The 4-6 ms is the lead's single measurement. The puts and quad counts are my estimates from code and data, not measurements.
