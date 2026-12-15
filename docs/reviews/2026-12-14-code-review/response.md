# Code review of 14 Dec 2026: what was done with each finding

Benjamin, 14 Dec: "take the rest of the night to do a full code review,
paying attention to determine if there are any antiquated features that
need to be updated to newer paradigms. approach this from a technical
standpoint and look to help with performance and stability through more
clever implementations of cpu/gpu heavy code."

Five independent readers went through the code (reports beside this file:
`sim-core.md`, `physics.md`, `game-frame.md`, `gpu.md`, `build.md`). None of
them built or ran anything, so their sizes are estimates; nothing here is
called faster or fixed without a measurement or a test of its own.

How it is measured:
- `tools/perf/blastbench.py`: one 50 kt sapper on the asteroid watched from
  0.3 m a pixel for 45 s at 1x, as played (frame, main thread, parts,
  publish, the painters' wait). Rows in `perf/blastbench.csv`.
- `tools/perf/swarmbench.py "dev planet, 50k"` (slots): the swarm's frame
  and simulation cost. `src/bin/stress.rs` for the simulation alone.
- The tape (`tools/film/tape.sh`) for anything that could change a picture.
- The baseline is the game built from commit ba5fa57 (before any of this),
  kept as its own exe, run on the same scenes the same night.

Status words: **done** (changed, with its check), **measured, left**
(looked at with numbers, not worth it or not real), **open** (real, not done
tonight, with why), **his call** (changes a look or deletes something).

## Done

| Finding | What changed | Check |
|---|---|---|
| build 4, frame 2, frame 13 (part), physics 14 (part): environment switches read per pixel, tick or frame | `dft_sim::flag!` / `flag_text!` read each switch once per place; 31 sites | compiles; blast bench below |
| gpu 2, 6, 8 (part): a grid that dies stays dead; bad values drawn | pressure and its right side made whole each step; grit, age, tint, expand guarded; remap copies nothing bad; the draw's tests reject bad values | the blast taped again: cloud as before |
| gpu 3: smoke input lost between threads | frames queue up (24 at most), taken only when the pipelines are ready, a grid whose buffer is not on the card waits | compiles; taped |
| frame 12, build 5 (part): a dead simulation goes unnoticed | the thread's fault is caught, shown on screen, and autosaves stop | compiles; not yet forced by hand |
| sim-core 1: falling rock walks every trip of every flock | each flock keeps a box round its stops (`Reach`); only flocks the rock is near are gone through | slot tests pass; same results (the box only ever takes stops in) |

| frame 1, gpu 1: the ground's copy on the screen is one lock everything queues on | The copy is a value now (`Mirror` in chunks of 16 x 16 leaves, shared between copies; `MirrorCell::read` hands out the whole of it, lock-free to read); the publish makes the next copy beside it and swaps it in. The reviewers' reading (long reader holds) was half right: timing the publish (`DFT_PUBPROF`) showed 175-318 ms of every second spent waiting to write and 4 ms on everything else; the holds were short, but a reader put off the processor while holding kept the writer out for up to a time slice (15 ms worst, the scheduler's) | blast bench, 2 runs each, before / after: publish 4.05 / 0.05 ms each (worst 15 / 0.4); painters' wait 158-178 / 0.2 ms a second; worst frame 29-32 / 17.6 ms; main thread 7.0 / 5.1 ms (worst 27-31 / 16); live ground 1.4 / 0.63 (worst 16-23 / 6.2); drones 1.76 / 0.87; lights worst 13 / 0.9. The same blast taped on both builds: the pictures match (mean pixel difference 1.2-1.5 of 255, 5.6 at 4 s where the smoke differs) |
| physics 6: a damaged save can abort the game | counts checked against what the file has left (`R::count`), materials against the body's (`R::mat`), a leaf's runs against its size, the books' lengths, the unpacked length (bounded, and checked) | new test `a_damaged_save_is_refused_not_a_crash`: a real save cut short 200 ways and with bytes turned over 600 ways: 0 crashes (the same test on the code before: 13) |
| sim-core 2, physics 7a: the far field's budget follows the wall clock | both questions asked through `Sim::paced`, so a recording keeps the answers | far tests pass; not yet shown on a busy replay |
| physics 7b: a float sum in hash order in the fissure's spread | a `BTreeMap` | fissure tests pass |

| frame 6, frame 7 (part): the cutters' news gone through under the outbox's lock, all at once | taken out under the lock and gone through after it; no longer than 1.5 ms a frame (the rest waits, an eighth of it at least each frame); a slot changing flock no longer searched for through a list about to be replaced. Timing each part (`DFT_DRAWPROF` "newsprof") showed the cost was charting each new flight's places for the fog (up to 60,000 places in one frame at about 200 ns each, 12-24 ms), so the fog's queue keeps each flight whole and works out a place only when the game's clock reaches it | swarm bench (50,000 cutters, `dev planet, 50k`), two runs each, before / after, worst frame: 4 m a pixel 10.9, 12.6 / 11.0, 10.2 ms; 0.3 m 8.7, 8.7 / 8.3, 8.8; the "flowslow" frames over 4 ms in a 10x run: 14 / 1. The same fog-on picture from both builds: 34.4% / 34.3% of it fogged. Blast bench unchanged (worst frame 17.4 ms) |

| sim-core 4, physics 1: the world re-hashed every game second while recording | each stored node hashed on its own and the results added (no sort, all cores, the same sum on any number of threads); materials packed at 16 bits (at 8, numbers past 255 overlapped); the recording format is now `dft-recording 2` and says so to an older one. **Measured, and the reviewers' size was wrong for the asteroid**: the hash took 0.1-0.4 ms there (about 800 stored nodes); the blast bench's longest step is the same with recording on and off (two runs printing every step over 20 ms). Kept for large bodies, where the reviewers' 60-80 ms is plausible but **not yet measured** | determinism tests (same start, thread count), save, far and world tests pass |
| (found while measuring the above) a 50 kt sapper's countdown held one simulation step for 90 ms | the plants' cache it fills ahead of the blast is filled on a helper thread (it changes nothing in the world; the screen fills the same cache): its first batch took 38 ms against a 20 ms allowance | the countdown's steps now 47, 49, 24 ms: its stated allowance (30 ms of work and at least 15 for the ground). Blast, crater, plant and world tests pass |

| sim-core 3: each slot in a wave runs its own full work search | One search per flock per wave, all the flocks due made side by side before any wave is sent (they only read the world); cells handed out from a list sorted once into the order `choose` takes them, each looked at again as it is handed out; the search goes on past the first ring until it has a cell per cutter in the wave (`weigh_n`); a less picky list made the same way when first needed; a list taken by neighbours remade (three times a second at most) rather than searched slot by slot; a list that covered its whole reach and is used up ends the wave's picky search. Timed part by part (`DFT_SLOW`: "slow slot second", "a slot's plan") | swarm bench, 2 runs each, before / after: at 4 m a pixel longest step 335, 311 / 116, 206 ms; simulation 114, 146 / 79, 113 ms a game second; eaten by the end 0.0070, 0.0069 / 0.0072, 0.0068. Slot test (15 min): mined 430,002 / 430,158 t; delivered at that moment 416,044 / 400,367 t; crushed by falling rock over 30 min 112 / 220 (of about 4,800) |
| (found while measuring) the director's survey of new ground for new flocks | each direction's walk down from the sky made side by side, the cells added in order: the same result | the director's round when 14,678 cutters were out of work: 353 ms, of which surveying 258 / 30 ms in all |

| (found by measuring: a 1 Mt sapper under the swarm, 50,000 cutters, `DFT_BLAST_LOG`, `DFT_SLOW`) the detonation step: 654-740 ms | It was `mother_struck`: 300 kt of stockpile and 60 kt of the mother swarm's body fall, about 180,000 pieces, each walking down to the ground below one after another. Past the first 200 (which tumble as bodies and may change the ground), each fall only reads the world: now worked out side by side and added in order (`let_fall`) | detonation 696 / 179 ms. The mother-swarm blast test prints the same matter, harm and books every 5 s for a minute as the old code, line for line |
| (same scene) one second after: the haulers' step, 625-900 ms | 118 haulers lost at once, their cargo (160,000 cells) thrown one by one. Two causes, timed: (1) each throw out of sight landed by `ground_below`, which assumes nothing stands more than 32 m over the original surface, so on a taller pile it started inside the pile and every cell searched up to a thousand places round it; (2) the falling queue sorted whole after each hauler's spill. Now a hauler's cargo past its first 200 cells falls as the mother swarm's spill does (`spill_cargo_as`, `let_fall`, landing over the next seconds); a cell let fall lands from the top of a pile (`ground_below_open`; `ground_below` itself unchanged: changing it moved a fissure's slump, test failed, reverted); the queue is filed by landing tick (`FallingQueue`, the same order) | haulers' step 744-900 / 59 ms. Sapper, blast, bodies, save and swarm tests pass |

| build 6 (part): `run-game-old-cutters.bat` then F9 or `--continue` loaded the save with the statistical cutters | the launcher's choice applied to a loaded game as to a new one (`cutter_model`) | compiles; not run by hand |
| frame 9 (bug): the light pass's ground cache kept across a new body | emptied when the body changes | compiles |
| frame 15: the tiles' "same picture, no upload" check never fired | judged by a hash of the last picture | blast bench: render thread 4.1 / 3.2-3.5 ms a frame (three runs after) |
| frame 14 (part): the old cutters' eight meshes taken and written back empty every frame | left alone while they stay empty | included in the above |
| sim-core 5 (part): the screen's trip records piled up for good with no screen taking them | at most 200,000 kept | swarm, save tests pass |
| physics 2 (part): a reacting cell's option list copied for every cell | read by index | sandbox and heat tests pass |
| (measuring note) the blast bench's window starts at the blast, which can come at a different game time from one build to the next (the sapper arrives 30 s later in later builds: 134 against 105 s), so its frame parts follow the swarm's size then (2,000 against 3,000 cutters): compare like with like, or fix its window in game time | open | the simulation alone on the asteroid, 4 minutes, before / after the wave lists: 1,603 / 1,639 cutters, eaten 0.1100% / 0.1090% |
| gpu 1: the smoke's ground-mask job stalling the frame | gone with the ground's copy made lock-free (it was waiting behind the publish's write) | blast bench worst frame 17.6 ms with a grid alive (was 29-32) |

| build 1: the statistical cutters, the game's own, had almost no test cover | two tests on them: the same start runs the same, on any thread count (8 minutes, waves and the director's rounds and loose rock all in), and a save round trip that keeps digging after loading | both pass (2,436 slots after 8 min) |
| build 2: the suite took 39 minutes, three quarters of it in two files | the fuser test's fleet brings uranium for 3 charges, not 25 (the same proof: it fuses more once the fleet's is spent); each of the two longest heat tests runs its pair of worlds side by side | the fuser test: 37 s (it ran up to 4,800 game seconds); the full suite, with other runs sharing the machine: 182 passed, 0 failed, 20 ignored in 24 minutes (39 before) |
| gpu 7: after a slow frame the smoke took more steps, making the next slower | after a frame over 20 ms, fewer longer steps (each within the longest allowed) | compiles; not filmed |
| build 2 (part): `run-tests.bat` ran 7 test files of 26 and said ALL PASSED | it runs every file in tests/ and the library's own tests | not run by hand |
| frame 12 (rest): a load or new body left the old world's live ground, its recent blasts (the mother swarm flinched at them again), its strikes and beams on screen | all let go on a load or new body, with the drones and tiles | compiles |
| frame 12 (small): the tiles' sort panicked on a view that is not a number | `total_cmp` | compiles |
| frame 13, physics 10: the spectacle lever looked up by a formatted name, four map lookups a time, per hauler in view, per blast, per crater cell | every part's factor worked out once after a tuning change (the simulation's in `Tune`, the screen's against a change counter) | compiles; identical: `blastcmp` (new, src/bin) grows 20,000 cutters, sets off eight blasts among them, and prints deaths and the world's fingerprint every 5 s: the same lines on the build before and after, for both kinds of cutter (656 slots / about 1,680 flown cutters killed); the sapper unit lab, 10 game minutes, the same fingerprint |
| frame 10: the mother swarm's millers, a fifth of its drones and the costliest, in one task | **measured, left:** split into a run a core, in order; on the Earth test (240 million asked, whole body then 4 m a pixel) the mother swarm took 4.3-4.8 ms a frame before and 4.6-5.1 after, two runs each: no gain, so taken out again. (The review's 20-23 ms is not what this build costs there.) | |
| frame 11: the standard library's slow hashing on the screen's hot maps (the live ground, flock flow, the tiles, the screen's copy of the ground) | Bevy's fast-hash maps, as the fog already had | compiles; blast bench after: 60 fps, worst frame 17.5 ms, main thread 5.83 ms, render 3.56 (the same as before this batch: no gain shown in that scene) |
| frame 15 (part): the tiles kept a record of every 64-cell block ever changed | records older than every zoomed-in tile's picture are let go (they can no longer matter) when the store doubles | compiles |
| physics 3: each blast scanned every cutter on the body, one after another, about eight times a blast | the scans (flown cutters and slots) side by side, in order; who is waiting at home looked up in a set | identical: `blastcmp` (new, src/bin) grows 20,000 cutters, sets off eight blasts among them, and prints deaths and the world's fingerprint every 5 s: the same lines on the build before and after, for both kinds of cutter (656 slots / about 1,680 flown cutters killed); the sapper unit lab, 10 game minutes, the same fingerprint. Time: at 20,000 cutters a scan is about 1 ms: 12 scans 12.7 ms on one thread, 6.7 on all (flown); 9.4 / 7.2 (slots). It matters at the review's half-million, not tested |
| physics 4: the ground waiting to be thrown sorted whole after every addition | filed by its tick (`dueq.rs`, shared with the falling cells): the same order out | identical: `blastcmp` (new, src/bin) grows 20,000 cutters, sets off eight blasts among them, and prints deaths and the world's fingerprint every 5 s: the same lines on the build before and after, for both kinds of cutter (656 slots / about 1,680 flown cutters killed); the sapper unit lab, 10 game minutes, the same fingerprint |
| physics 11: every camera move emptied and refilled the out-of-sight heat queue | only the cells now in view taken out (the same order) | identical: `blastcmp` (new, src/bin) grows 20,000 cutters, sets off eight blasts among them, and prints deaths and the world's fingerprint every 5 s: the same lines on the build before and after, for both kinds of cutter (656 slots / about 1,680 flown cutters killed); the sapper unit lab, 10 game minutes, the same fingerprint |
| 6b: the tunnelers' scan, a 30-45 ms step every 30 game seconds | its 96 columns worked out side by side, weighed in the same order | the same fingerprint on one thread and all (unit lab, tunnelers, 5 min). **Measured, no gain shown:** the columns are 6-9 ms; the 30-45 ms is the first scan over new ground building its plants and generated rock (39 ms once on the asteroid, then under 5 ms) |
| frame 3 (part): live ground's sheets copied whole and sent to the card whole, 1 MB a sheet, for every sheet a square changed on, every frame; and never freed | only the square's own rectangle sent (`RenderQueue::write_texture`, taken with its frame); the sheets kept on the card alone; empty sheets at the end of their lists let go | blast bench, 500 kt at 0.2 m a pixel, two runs each: render thread 2.82-2.83 ms a frame before, 2.50-2.56 after; memory 0.67 / 0.65-0.66 GiB; frames the same (60 fps, worst 26-30 ms both). At 50 kt / 0.3 and 500 kt / 0.5 no difference (few sheets there). Filmed on the tape, 500 kt at 0.2 m a pixel, 30 frames before and after: no square out of place (the differences are a flying clump and smoke edges, which differ between any two runs). Painting zoomed in is still on the main thread (live ground 2.5-2.7 ms average, 6.8 max in that scene, inside its 6 ms budget): left |
| frame 7 (part): the simulation copied its stats and worked out far ground's redraw area while holding the hand-off lock the screen waits on | both done before the lock | compiles; publish 0.07 ms average in the blast bench (it was never long here) |
| frame 5: the fog of war shaded on the processor, every pixel, every frame (and its charting untimed) | shaded on the graphics card (`shaders/fog.wgsl`, one quad): the processor sends the grids, the outline and the craters, with everything in the body's own coordinates (millions of metres, past 32-bit numbers) worked out in 64-bit as offsets from the view's middle. The old path stays behind `DFT_FOG_CPU=1`; `DFT_FOG_NOW=<s>` holds the breathing and pulse still to compare them. The charting is now timed with it | blast bench, same build, two runs each: fog 1.65-1.67 ms a frame on the processor, 0.02 on the card (0.08 with the charting now counted); main thread 5.5-5.7 ms a frame, 3.9-4.0; render thread 3.2-3.4, 3.0-3.05; the card's own time 0.69 / 0.66 ms (no cost seen). Filmed on the tape, 50 kt blast, 2 minutes, fog clock held: the two drawings the same but for a few tens of pixels of moving things, a counter and the smoke; with the fog off a third of the picture changes (so it was really drawn). (A first film matched only because a query filter dropped the fog's sprite after one frame: sprites carry a Mesh2d in this Bevy; caught by the bench's fog time reading 0, fixed before the films that count) |
| frame 6, sim-core 5: every flock's whole cloud list sent whenever any changed (every tick) | **measured, left:** tried marks per flock (only changed flocks sent, a rolling re-send of all within 64 hand-offs as a safety net, the screen merging per flock). Swarm bench, old build / new: dev planet 150k asked, hand-off 0.49 / 0.50 ms average (max 4.2 / 4.7); Earth test 240M asked, 1.3 / 1.4 ms (max 6.8 / 5.6), drones part the same. Today's build keeps about 114,000 cutters as slots on the Earth test (the rest fold into far sectors), not the review's 4.8 million, so there is nothing for it to save: taken out again. Worth doing if slot counts in the millions come back | |
| frame 4 (part): the mother swarm drawn as three meshes of six corners a block made anew every frame (about 40,000 blocks, 6.7 MB, copied by Bevy and sent whole) | its blocks go to the card as 16-byte records (`rects.rs`'s new `RectLayer`, corners in half pixels for odd-sized windows, colours turned to sRGB bytes by a table, not a power a channel); the drawing code unchanged | the drawing thread's preparing (newly logged: `render_prep_ms`), dev planet 150k asked, whole body, the swarm grown: 13.5-14.7 ms a frame before, 5.0-5.6 after; main thread 11-12.5 ms, 8.3; frame rate 55.7-59.6, 60.0. Swarm bench whole-body hold: main 10.1-10.4 / 8.4 ms, 95th percentile 13.8-14.2 / 9.2. Filmed at 5 min (band up) on both builds: the band the same in look (the two runs' worlds drift apart, so not pixel for pixel); every block the mother swarm draws is an upright rectangle (`quad`, `machines.rs`'s two) |
| (measuring note) `render_ms` (the drawing thread's frame) runs to the frame's presenting, so it includes waiting for the screen's refresh: not a cost on its own. `render_prep_ms` (to the end of preparing) is; and with `DFT_GPUTIME` the log now lists the costliest passes | | |
| frame 4 (part): the cutters as slots (the default) drawn into two meshes of six corners a block, made anew every frame | their blocks go as 16-byte records too (two `rects.rs` layers at the meshes' depths; inside the mother swarm dimmed as its grey material did), made on the drawing helpers as they draw (made after, on the main thread, the drones part went from about 2.5 to 5.8 ms at 0.3 m a pixel) | swarm bench, dev planet 150k, drawing thread's preparing, before (the mother-swarm build) / after: 0.3 m a pixel 6.8 / 1.5 ms a frame (26,700 / 33,000 blocks), 1.5 m a pixel 4.0 / 1.9, 4 m a pixel 6.2-6.5 / 4.3; drones part 2.2-2.6 / 2.5 ms; 60 fps throughout. Filmed close up on the asteroid (0.5 m a pixel, 8 frames, frame-locked): every cutter-coloured pixel the same on both builds. Blast bench: 60 fps, worst frame 17.5 ms, main 3.98 ms, preparing 1.4 |
| frame 4 (part): the far view and the storage drones' couriers, meshes made anew every frame | 16-byte records too (the couriers, placed to a fraction of a pixel, in sixteenths of a pixel); the conversion side by side when over 8,192 blocks. New profile line `meshprof` (`DFT_DRAWPROF`): the meshes changed each frame, by name and size | dev planet 150k, whole body, the swarm grown: meshes changed 3.0 MB a frame / 0.7 MB (left: the light strips 355 KB, the haulers 317 KB); preparing 5.0 / 2.7 ms; main 8.3 / 8.4-8.6 ms; 60 fps. Filmed on the asteroid at 6 m a pixel (far view fully in): every pixel the same on both builds |
| physics 2 (no-change part): the heat pass's record a cell 376 bytes (its neighbours kept whole), collected anew every tick; the hot cells sorted on one thread | the record 40 bytes (the neighbours to wake and the sunlight looked up as bit masks over the four sides, the sunlight in four floats); its list kept from tick to tick; the sort side by side past 32,768 cells (unique keys: the same order on any number of threads). (`by_mat` was already indexed, not cloned.) Left: spreading the warm queue over the ticks (changes results: his call) | identical: a 1 Mt blast among 20,000 cutters (`BIG=1000 blastcmp`, new), 90 s step by step: the same fingerprint every 5 s on the build before and after; `blastcmp` eight blasts, both cutter models, the same final fingerprints as before tonight's changes; tests/heat.rs (5) and tests/sandbox.rs (7) pass. Time over each 5 s, first 30 s: heat 22-26 / 12-15 ms, cell pass 52-79 / 26-50 ms; the longest step (the detonation, 76-77 ms) unchanged |
| physics 9: the settle queue rebuilt and sorted every tick | **measured, left:** in the 1 Mt test above, settling's longest step is 5 ms (85 ms over the first 5 s); the review's 10-25 ms needs half a million cells settling at once, not seen here | |
| (found while measuring) a 1 Mt blast under the mother swarm sets off in 286 ms, 285 of them the mother swarm struck: burnt whole, its own body let fall as 937,572 cells of scrap (246 ms), its stockpile as more (37 ms); each piece's fall walks down to the ground below, through ground never generated cell by cell | the walk reads through a leaf-keeping reader (`ground_below`, `ground_below_open`) | identical (the 1 Mt test's fingerprints the same throughout); set off in 286 / 274 ms. **Open, his call:** the rest is the count of pieces (a 1.1 µs walk each, already side by side); fewer, bigger pieces for a mother swarm that size would cure it but change how it falls. **Done 15 Dec, his rule** ("you may put higher densities of mass than would normally be allowed to within a single block or piece of debris"): past 4,096 cells the burnt body falls as `packed drone-scrap`, 32 cells' mass in each (3.2 t, a cutter's load; scrap's buoyancy, colour and makeup), hidden in the fireball that burns it; past 16,384 unseen falls a strike works them out in clumps that land side by side (see the 15 Dec row below) |
| build 3: Bevy and bevy_egui built with all their default parts (3D, glTF, audio, gamepads, UI, scenes, picking) | only what the game uses: Bevy's 2D renderer and window, the multi-threaded executor, system info, PNG, gizmos (the finder), the tone-mapping tables, the clipboard; bevy_egui's renderer, fonts and clipboard | the exe 117 MB / 82 MB; a full rebuild of the game 2 min 7 s; blast bench: main thread 3.9-4.0 / 3.6 ms a frame, render thread 2.3 / 2.2, 60 fps. Filmed close up on the asteroid against the build before: the same but for smoke and the fog's pulse (both vary run to run); smoke still drawn (blast bench's 45 s shot); the F1 panel opens and draws (`--dev`, filmed) |

(More rows are added below as the night goes on; see the log at the end.)

## Open, in the order they would be taken

1. (done: see above.)
2. **Live ground painted on the main thread, whole sheets re-uploaded**
   (frame 3).
3. (measured, left: the cutters' cloud lists; see its row.)
4. **`out` taken about 30 times a frame** (frame 7): the heaviest part
   (the cutters' news) is out from under it now.
5. (done: one search a flock a wave. Open: crushes doubled in the slot
   test, 112 to 220 of about 4,800, not looked into; deliveries lag 4% at
   15 minutes with mining the same.)
6. (done: the hash; but see its row: not the cost guessed.)
6b. **The tunnelers' scan through the fog**: a 30 to 45 ms step every 30
    game seconds while a tunneler bay exists (`opener_scan`), seen while
    measuring. Not in any report.
7. **Dynamic geometry by the old mesh route** (frame 4): the mother swarm
   the slot cutters, the far view and the couriers moved (done); haulers,
   units, flown cutters, light strips and effects' shapes still go the
   mesh route.
8. (done: the fog on the card.)
9. **Blasts scan every cutter** (physics 3), **the ejecta queue re-sorted
   on every append** (physics 4), **talus re-surveyed every tick**
   (physics 5), **the settle queue rebuilt every tick** (physics 9), **the
   ion bore re-walked** (physics 8).
10. (done: damaged saves.)
11. (done: the two replay hazards. Still open there: `DFT_NO_TALUS` and
    `DFT_NO_PRIME` change results without being inputs; a recording keeps
    neither the cutter model nor a hash of its data: build 6.)
12. **The tests run the old cutters** (build 1) and take 39 minutes
    (build 2).
13. (done: Bevy's parts trimmed.)
14. The rest: see each report.

## His call (not done without him)

- **4x MSAA on the camera** (gpu 4): off would save card time, and soften
  nothing that is snapped to pixels, but anything that is not (ropes,
  lines) would lose its smoothing.
- **Close-in textured rock in the air dead since 30 Nov** (gpu 11): bring
  it back or delete it; either changes the look.
- **`smoke_vcycles` 1** (gpu 5): about a third less smoke work on the
  card; motion near ground changes.
- **45 GB of build leftovers** (build 7): a `clean-disk.bat` can be made;
  nothing is deleted without him.
- **Retiring the flown cutters' drawing path** (frame 14) and the paired
  rules in the simulation (sim-core 15): when he retires
  `run-game-old-cutters.bat`.
- **Old save versions 8-17** (physics 14).

## Log

- 14 Dec, evening: reports in; the five "done" rows above; committed 39754be.
- 14 Dec, later: the baseline exe built (ba5fa57); `tools/perf/blastbench.py`; the ground's copy lock-free; saves hardened; the replay hazards.
- 14 Dec, night: the cutters' news bounded and the fog's queue made lazy.
- 14 Dec, night: the hash made parallel (and found not to be the cost); the countdown's plant cache moved off the step.
- 14 Dec, night: the swarm's sector-return steps (director survey side by side; one search a flock a wave).
- 14 Dec, night: a 1 Mt blast in a big swarm: the detonation and the haulers' step.
- 14 Dec, night: small fixes (cutter model on load, light cache, tile uploads, empty meshes, records cap).
- 14 Dec, night: test cover and time; blast scans, the thrown-ground queue, the heat queue; the screen's state on loading; the lever cached; fast maps. The mother swarm split measured and taken out.
- 14 Dec, late night: live ground's pictures sent a square at a time; sheets freed; the hand-off lock shortened. The blast bench takes a yield (`--kt`).
- 14 Dec, late night: the fog of war shaded on the graphics card.
- 15 Dec, small hours: the mother swarm's blocks on the 16-byte route; the drawing thread's preparing logged; the cutters' cloud lists measured and left.
- 15 Dec, small hours: the slot cutters' blocks on the 16-byte route too.
- 15 Dec, small hours: the far view and the couriers on the 16-byte route; meshes profiled by name.
- 15 Dec, small hours: the heat pass's records and sort; the settle queue measured and left; `blastcmp` BIG mode.
- 15 Dec, small hours: the 1 Mt detonation's cost found (the mother swarm's scrap falling); the ground walk through a reader.
- 15 Dec, small hours: Bevy's unused parts left out of the build.
- 15 Dec, small hours: the full suite on the final code, 183 passed, 0 failed, 20 ignored, 1,175 s (logs/tests-night2-results.txt). Dev log entry published.
- 15 Dec, morning: his rule (heavier pieces, out of sight): the burnt mother swarm falls as packed scrap, big spills worked out in clumps; the 1 Mt test sets off in 278 / 19.7 ms.
- 15 Dec, late morning: his rule (chaos over later frames): a strike's falls worked out FALLS_A_TICK a tick (saved, v21); ground colliders skip squares above the ground (`Planet::square_above_ground`; identical fingerprints, first step 85 / 31 ms); tile hash and lava on the workers (worst frame 7 / 0.6 ms). In game: set off 158 / 3.9 ms. `blastcmp` `SLOWSTEP=<ms>`.
