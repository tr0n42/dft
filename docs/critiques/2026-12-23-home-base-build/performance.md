## Performance critic: the home base and the game loop (build)

**Verdict:** pass with changes. The trip's sky fix works (logs below), but two pages read files from disk every frame, the world is still drawn under the opaque screens, and one-off costs land inside the cinematic.

**Grade:** fiction, so spectacle and art lead on the look. I lead on whether each frame fits 16.7 ms and whether the numbers mean what the brief says, as I do at every grade.

### Findings
1. [major] **The Survey and Forge pages re-read and re-parse 84 KB of TOML every frame.** homepages.rs:264 and :488 call `starter_kg()` (campaign.rs:281), which goes through targets.rs:358 to economy.rs:1529-1551: three file reads (economy.toml 58 KB, tutorial-0.toml 15 KB, levers.toml 10 KB), three parses, a full deserialise and `recipe.check()`, all on the main thread. Logs of the page runs: 10:32 has main_ms avg 4.8 / 2.7 / 2.5 / 4.7; 10:34 has 4.8 / 2.7 / 4.7. The city sits at 1.3-1.6. So two pages cost about 3 ms a frame more than the others. The logs don't say which run was which page; Survey and Forge are the two pages that make this call, so that attribution is my inference (medium confidence). Fix: compute it once per change of upgrade levels and keep it in `Campaign`.
2. [major] **One-off main-thread spikes inside the cinematic** (taste, 15 Dec: "a one-off cost well over a frame is a dip").
   - (a) The city's first draw lands on the first frame of the reveal (travel.rs:172 to home.rs:589). Log 15-44-21, after the fix, t=8: main max 15.4 ms, frame max 16.3 ms. That is 0.4 ms inside the budget on a 265K with an RTX 3080, so a slower PC drops a frame at the reveal. The rock depends only on the seed (home.rs:176-191): build it on the sky's thread (campaign.rs:241). The book is final when `finish_run` returns, so render the city on a thread during the trip.
   - (b) The body switch happens about 0.1 s into the trip out. Log 15-41-16, in the second that holds "new body": `drones` 14.6 ms, `swarm view` 6.1 ms, frame max 23.0 ms. That run used the old build, but saves.rs:427-490 is unchanged.
   - (c) Unexplained: a 331 ms frame (main 22.6 ms) 3.6 s into a trip out (15-37-38, t=33.66). It could be noise from the test suite. It needs re-running.
3. [major] **The world is still drawn under the opaque cover.** `COVER` is read only by incoming.rs:50 and treepage.rs:219. In the autoplay run at home (t=28-29), `swarm view` parts_max is 2.2-2.5 ms every second, and 2.2-2.6 ms on the trip home (t=20-26). Main is 3.8 ms at home against 1.3-1.6 for a bare body. Switch the world camera and the world's draw systems off while covered. The exception is the trip out's last 0.6 s (`land`, travel.rs:143), where the new world comes in. That is where the shortcut could be seen through, so keep tile builds warming before it.
4. [minor] **The sky is remapped every frame even when nothing changed.** `beta_at` is flat from 1.2 s to dur-1.2 s, `come_in` is 1 after 0.6 s, and `go_out`/`land` stay 0 until the end (travel.rs:108-115, 140-152). So for about 5.6 of the 8 s, every frame recomputes and re-uploads the same 384x216 picture. Cache it on (beta, come_in, go_out). Use lookup tables for `lin` and `stepped`, which currently cost about 10 `powf` a pixel. It runs on the global "sim-N" pool, not draw_pool (docs/perf/frame-map.md:10). That is harmless while the sim is paused, but it breaks the house rule.
5. [minor, scaling] **The trip is a fixed 8 s, but build time grows with the body.** After `dur`, `land` = 1 hides every block (travel.rs:150), and the draw returns at :207. So while `saves.busy()` (campaign.rs:377), whatever world is current shows through. Today's builds are 0.064 s and 0.090 s (logs, bodies of 0.555 and 0.751 km), so this never happens. At planet scale it will. Hold the last frame until the body is ready.
6. [minor] **The city's cache key can collide.** In home.rs:154-161, `city_kg/1e7` is XORed in unshifted. Past about 1e13 kg it reaches bit 20, where the survey level sits, so the key can collide and leave the city's picture stale. Hash a tuple instead.
7. [minor] **Things that grow with the run count.**
   - `thumbs` is never pruned (homepages.rs:182-188).
   - Every survey or breadth purchase rebuilds the whole offer: up to 3x40 `Planet::new` (targets.rs:327-342), on a new thread, with earlier threads left running (campaign.rs:251-267).
   - The Hoard page clones the whole book every frame (homepages.rs:350) and draws each disc one block at a time.

**Measurement honesty.** The brief's 1.49 ms has no file behind it and gives no whole-frame numbers. The logs do give a before and after on the same DFT_TRIP scene:
- Before (15-43-24): main avg 16-18 ms, 54-57 fps.
- After (15-44-21): main 3.3-3.8 ms, 120 fps.

That is one run each, so treat it as indicative. The trip out has not been measured since the fix.

**Replay.** `meta` is written into the recording when the body starts (main.rs:572-575, :623) and applied on replay (replay.rs:96-97). SystemTime is used only for the book's metadata (master.rs:341, :454). The sim is paused during the trips and at home, so `game_s` doesn't lag behind the clock. No expedition recorded by the game has been replayed; tests/campaign.rs:127 checks only the build.

### Challenge
Treat the trips as honest loading cover. When a trip starts, start every one-off on threads: the rock, the city, the next offer, the new body and its tiles. Make each leg change wait for readiness, as the trip out already does. Keep the main thread's per-frame work in the trip to cached textures and overlays. Today the bodies are 0.5 km and every cost is small. When the game climbs to planets, building a body will take seconds and the 8 s trip is the only cover there is. If the work isn't kept off the trip's frames, every expedition will open and close with a stutter.

### What I'd need to see
- Logs at real speed of the trip out and of each page, with the page named in the log, after the fix.
- Three runs each, with the test suite not running.
- `DFT_TRIPDBG` output covering a whole trip.
- A replay of a recording made on an expedition body (REPLAY=...).
- The time `targets::offer` takes at survey level 5.
