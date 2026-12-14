## Performance critic: cutters as slots (stages 2-5) and the mother swarm's second pass

**Verdict:** rework. With slots on, a recording stops replaying as soon as a blast or a slide kills a slot. Nobody has measured a single frame of this build at real speed. And the claimed simulation saving (about 20%, from one noisy run) doesn't change how the cost grows.

**Grade:** invented device. Spectacle leads on the device and art on how it is drawn. I lead on the frame budget, on the order of events and on whether the numbers mean what is claimed, and I leave the look to the art and cinematic critics.

### Findings
1. [blocking] **Slot deaths happen in a different order on every run.** `SlotFlock::trips` is a std `HashMap` with the default RandomState hasher (slots.rs:76; swarm.rs:22), so the order in which you walk it changes from process to process. `wreck_slots` (slots.rs:821-834) and `crush_slots` (:855-873) collect the dead in that order, then call `slot_lose`. That runs `spill_cargo`, whose share depends on what earlier spills already took from `transit_mats` (swarm.rs:3177-3189), and `bodies.wreck`, which puts scrap in the first free cell by a ring search (bodies.rs:1198-1206). So the game and its replay build different worlds. Fix: sort `dead` by (flock, slot) before losing them, or use `BTreeMap`/`Fast`. `write_slots` already sorts its keys (:701), so the hazard was known. Then re-test a replay with slots and a blast.
2. [major] **No frame measurement of this build.** The only logs from these films (logs/game-2026-12-14_04-0*.jsonl) were taken with the window asleep: 3.8 fps, every frame about 265 ms. In them, `parts_max_ms` reaches 255-273 ms in whichever part is running: the swarm view (part 10) in 19 of 45 seconds of the immolate run, and drones in the slot runs. That is most likely the throttle landing inside a part's timer, but it is not evidence either way. perf/stress*.csv has no rows after d6c682b (12 Dec).
3. [major] **The simulation number doesn't show what it claims.**
   - The denominators differ: `harvesters_alive()` for flown cutters (it counts far and packet cutters) against `slot_count()` for slots (tests/swarm.rs, `slot_cutters_dig_deliver…`).
   - Both are the count at the end of the window, not the average over it.
   - The time measured is the whole simulation, including sand, heat and rock that differ between the two runs.
   - The run-to-run spread (59→72 and 82→91 µs) is about as big as the gap.
   - Slots still do one work search per cell (slots.rs:413, :451), just as flown cutters do, so only the leg updates were saved. At 72 µs a cutter-minute, 100k near slots at 30x come to about 3.6 s of simulation per real second. That is out of reach either way.
4. [major] **Each wave does all its searches in one tick.** `slot_second` plans every idle slot of a flock when the wave lifts (slots.rs:355-369) and only staggers when they leave. A search costs about 7 µs (immolate log at game 201 s: 70 searches a second, 0.49 ms of "work search"), so a wave of 2,500 is about 17 ms. It lands on the per-second tick, whose single step is already 14-42 ms (`step_max_split[3]` in the same log). Plan each slot at its own lift tick through `slot_events`. That also picks from fresher ground.
5. [major] **Every slot on the planet is checked for every blast, at once, outside the budget.** The air blast's "few hundred at most" units pass (sapper.rs:9034, 9065-9087) walks every trip of every flock, with no check of distance from the flock. It also does a `Vec::contains` on the waiting list for each trip, which grows as trips times waiting, and waiting peaks exactly when a blast has just killed a flock's hauler. The budget is charged only afterwards. Flown cutters are walked under the budget, so this is a step backwards. `wreck_slots` and `crush_slots` are the same, and `crush_slots` runs on every tick with crushing rock, where flown cutters use the `working` index (swarm.rs:2430). Fixes: skip flocks by site distance, keep a waiting flag on the trip, index the cells being cut.
6. [major] **Immolation happens all at once, at detonation.** `mother_struck` runs when the charge goes off (sapper.rs:5942). It wrecks a share of `parked` with no cap, sorting all of it first (immolate.rs:86-95), and flings up to 20,000 cells in one tick (:22, :145-163). Past `MAX_LOOSE` = 400 bodies (bodies.rs:117), cells are put straight on the ground, even on screen (bodies.rs:1222-1232). So the stockpile is on the ground before it could have fallen 300 m. At the flung speeds that fall takes at least 10 s, while the screen times the flinch by the blast front. The speckled layer on the ground at +1 s (immolate-frames/shot-001.00.png, around 400-600,100-300) is consistent with this, but I am not sure of it. Fix: put the strike in a queue timed by `air_front.secs`, let cells land at their fall time, budget the work per tick, and cap the kills.
7. [minor] **Per frame, the game walks every slot trip about five times, one thread, mostly without checking the view.** Chips (drones.rs:951), retain (:964), far-zoom marks (:1132), near positions computed before the view check (:1212), and the `slot_heat` map and `arriving` list (:1313, :1595). Chips for cells off screen use up the shared cap of 4,000.
8. [minor] **The swarm view's density costs blocks times feeds** (swarmview.rs:352): every block weighs every feed column. Look up only the feeds within ±270 m.
9. [minor, defers to art] **The spill uses up all 400 rock bodies**, so the blast's own debris may get none.
10. [minor, defers to accuracy] **One roll per flock.** A slot's chance of dying rolls `hash(blast, 4, flock)` (sapper.rs:9151), so every slot in a flock shares one roll.

### Challenge
Go back to design-v2's flock cut list: "Cells come from the flock's scheduled cut list (assigned to slots in order when a sortie lifts)". Today a search per cell is the main cost, exactly as it is for flown cutters. One search per wave that hands out N cells, chained by nearness (that answers the half-full trips), turns the cost into per wave and per flock. Only that changes the ceiling for 15x coverage. Worth measuring through `prof[4]`.

### What I'd need to see
- A replay of a run-game-slots recording with a sapper blast among working flocks (`DFT_RECORD_PARTS=1`).
- run-game against run-game-slots on the same scene, window awake, `DFT_SHOTS_REALTIME=1`, 3 runs each: `main_ms` p95/max, `parts_max_ms[4]` and `[10]`, `step_max_ms`, and how far `game_s` lags the real clock.
- The stress.py scenes "10x100kt in 1s" and "salvo 6x10kt buried" with the mother swarm in view, against the d6c682b rows.
- `unit_prof[U_CUTTER]` mean and worst tick, 5 runs each, at 1x and 10x cutters.
- A timer around `mother_struck` with 100k cutters resting.

### Confidence
Medium-high on findings 1, 3, 4, 5 and 6 (from the code). Low on the picture in 6 and on what the asleep-window spikes mean.
