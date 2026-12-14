# Code review, 14 Dec 2026: heavy physics, specialists, saves, recordings

One of five independent reviewers' reports (Benjamin, 14 Dec: "a full code
review ... antiquated features ... performance and stability through more
clever implementations of cpu/gpu heavy code"). Read-only: nothing was built
or run by the reviewer, so every cost figure is an estimate from reading the
code. What was done about each finding is in `response.md`.

Coverage: read in full `src/save.rs`, `src/replay.rs`, `src/sandbox.rs`,
`src/units/ion.rs`, `src/units/talus.rs`; the hot paths of
`src/units/sapper.rs` (blast_tick, settle, blast_start, blasts_advance,
blast_work, rays, column, cracks, crater_work/blocks/flight, air_work, harm),
`src/bodies.rs` (drops, slabs, break_free, step, save), and the save path in
`src/swarm.rs`. The five specialist files and `src/charge.rs` only skimmed.

## Findings, strongest first

**1. Every recorded game re-hashes the whole stored world every 10 ticks, outside the sim's own timers.**
- Where: `src/replay.rs:280-293` (`record_tick`, `HASH_EVERY = 10` at :31), `src/world.rs:1933-1978` (`World::state_hash`), `src/swarm.rs:4755-4757`.
- Now: `state_hash` collects and sorts every node key, then mixes every dense leaf (512 chained hashes per leaf) and every node's totals. `record_tick` runs after `self.far.busy_s += clock() - t0`, so no prof counter or DFT_SLOW line sees it. Recording is on by default (`game/src/main.rs:528-530`).
- Size (estimate): about 1.5-2 µs per dense leaf. The code's own comment says a 10 Gt blast's ground is about 42,000 leaves, which would be 60-80 ms once per game second, and proportionally more often at higher game speed. It grows with every leaf ever touched and never shrinks.
- Change: cache a hash per node, mark it dirty at the world's mutation points, and combine order-independently (wrapping sum of `hash(key, node_hash)`), so cost is O(leaves changed since last hash) with no sort.
- Risk: hash values change, so old `.dftrec` hashes no longer verify; bump `dft-recording 1`. A missed dirty mark would hide a divergence, so keep the full hash behind a debug check for a while. No effect on saves, mass or looks.
- Measure: A/B with `DFT_NO_RECORD=1` after a big blast; time `record_tick` next to `Sim::sizes()` "world nodes".

**2. The sandbox's heat pass allocates about 376 bytes per awake cell per tick, sorts all awake cells every tick, and steps all warming cells on the same tick.**
- Where: `src/sandbox.rs:80-88` (`HeatOut`), :1128-1148, :1172, :1183-1202, :1354.
- Now: `HeatOut` carries `wake: [Option<Cell>; 4]` (96 B) and `sun_new: [Option<(Cell, f32)>; 8]` (256 B). A fresh `Vec<HeatOut>` is collected every tick, including defaults for vacuum cells. `cells.sort_unstable_by_key(|&((x, y), _)| (x * x + y * y, x, y))` recomputes the key per comparison. On every 10th tick the whole `warm` queue joins at once. `self.by_mat[m as usize].clone()` clones a Vec per stepped cell.
- Size (estimate): 100,000 awake cells is about 38 MB written per tick; a million warming cells on a heat tick is about 376 MB plus a ~100 ms sort. This is the periodic once-a-second spike after big blasts.
- Change, no behaviour change: shrink `HeatOut` to about 32 bytes (both arrays only ever refer to the four N4 neighbours, so a 4-bit wake mask and `[f32; 4]` plus mask suffice); keep the Vec in `Sandbox` and fill it with `collect_into_vec`; precompute the sort key once and use rayon `par_sort_unstable` (keys are unique, so the order is identical on any thread count); index `by_mat` instead of cloning.
- Change, behaviour-affecting (separate decision): spread `warm` over the 10 ticks by 64 x 64 block as `far` already is at :1157-1168 (the code notes the same idea "changed how a lava world's runs went" for `slow`); move `temps`/`latent` from `CellMap<f64>` to 64 x 64 tiles (f32 there would change phase-change timing).
- Risk: the first group has none for replays or looks. The second group changes cooling patterns and must be eyeballed.
- Measure: `sandbox.stats.prof[0..3]` (gather, heat, cell pass), `prof2[4]`, tests/heat.rs, tests/sandbox.rs, `lava_world_same_on_any_thread_count`.

**3. Each blast scans every cutter on the planet at detonation, then again each tick while its ground jumps.**
- Where: `src/units/sapper.rs:8820-8843` (`wreck_cutters`), called at :8789 (`blast_harm`, in `blast_start`) and :8874 (`spall_harm`, from `blast_work` :6354-6356); `src/units/slots.rs:1126-1171` (`wreck_slots`).
- Now: `for (id, d) in self.drones.iter().enumerate()` with `leg_of` each, then `wreck_slots` walks every trip of every flock with `f.waiting.contains(&i)` (a linear Vec search per trip) and `slot_pos`, plus trig cloud samples per flock. The hit test is an opaque closure, so nothing is culled. The air blast already got a flock-level skip (:9067-9078, "every slot on the planet was looked at"); this path did not.
- Size (estimate): O(all cutters) per call, about 8 calls per blast. One blast is ~10-30 ms per scan at 500k cutters / 3,000 flocks. A salvo (`SALVO_MAX` 64, total 256) multiplies that into a multi-hundred-millisecond detonation tick. This is the main unbudgeted work left in the detonation step.
- Change: pass a bounding circle with the closure and skip flocks whose landing point is further than radius + the same `slack` as :9073; make `waiting` a bitset or sorted; when several blasts start in one tick, do one pass testing all of them.
- Risk: none if the bound is conservative; same cutters wrecked in the same order.
- Measure: `DFT_BLAST_LOG` prints "set off in N ms" and the "harm" segment of "slow blast work"; `src/bin/stress.rs` / `tools/perf/stress.py` with a salvo over a large swarm; tests/sapper_blast.rs.

**4. The queue of ground waiting to be thrown is fully re-sorted on every append, including every tick from scouring and from an ion beam.**
- Where: `src/units/sapper.rs:6315-6316`, :8306-8317, :9611-9613; `src/units/ion.rs:441-444`; `src/units/kinetic.rs:507`, :836. The queue is `eject: VecDeque<sapper::Ejecta>` (`src/swarm.rs:1112`).
- Now: `self.eject.extend(pieces); self.eject.make_contiguous().sort_by_key(|e| e.due);`. `Ejecta` is about 150 bytes with two Vecs. Scour and ion pieces are due now, so they land at the front and the merge shifts the whole queue.
- Size (estimate): one blast (up to 4,000 crater + 3,000 spall pieces) is about 1 MB moved per sort, harmless. In a salvo it is (blasts appending this tick) x (whole queue): 64 blasts is roughly 450k entries, about 68 MB moved per sort, several sorts per tick.
- Change: `BTreeMap<u64, Vec<Ejecta>>` keyed by due tick, or a `(due, seq)` heap. A stable sort after append is exactly "by due, then arrival order", so `eject_due` pops the same sequence. `finish_blasts` (:6176-6182) iterates and needs adapting. Same for `plume_out` (:8774).
- Risk: none to results if arrival order within a tick is kept.
- Measure: "thrown" segment of the "slow blast tick" log; tests/sapper_blast.rs and tests/blast.rs must be bit-identical.

**5. For three minutes after every blast, its whole footprint is re-surveyed column by column every tick, on one thread, with no merging of overlapping blasts.**
- Where: `src/units/talus.rs:52-65`, :71-104 (`TALUS_S = 180`, `TALUS_COLS = 12_000`); `src/units/sapper.rs:3812-3825`, :3645-3666, :5871-5874; `src/units/platform.rs:450-480` (`ground_from`).
- Now: `talus_at` calls `ground_from` (cos/sin, `surface_radius` noise, a cell walk) for up to 12,000 columns per spot per tick, and only afterwards turns off-screen columns into NaN (:92), so off-screen blasts pay in full. `heights_near` walks each peak from the top every 0.25-2 s, serially (`strays_near` beside it is already parallel). Spots are never merged. `if self.fresh_spots.len() < 64` silently drops spot 65 onward.
- Size (estimate): a megaton spot (reach about 1.4 km from the fireball term) is ~3,000 columns, about 1.5-3 ms per tick, fine alone. A 64-blast salvo is 64 times that every tick for 180 s, mostly over the same ground.
- Change: merge spots into disjoint angular intervals before scanning (also removes the cap-and-drop); skip an interval wholly outside the attention area before any `ground_from`; compute tops in parallel as `strays_near` does (read-only, in-order collect). Further: keep the column tops and re-survey only columns flagged by landings, pours and settles.
- Risk: merging and culling alone give the same slides, but with spots merged the 30,000-cell `TALUS_MOVES` cap is shared in a different order, which can shift which column slides first on a busy tick. Slides are owner-tuned, so film it. The dirty-column version is riskier.
- Measure: `DFT_SCANT` already prints heights/strays ms; add the same around `talus()`; `DFT_NO_TALUS=1` A/B; "settle+pour" in the blast log.

**6. A damaged save can abort the game or panic instead of returning an error.**
- `src/save.rs:249-250`: `with_capacity_and_hasher(count as usize, ..)` from an untrusted u64. A bad count is a capacity panic or an out-of-memory abort.
- `src/units/far.rs:1331-1333`: `let n = r.u64()? as usize;` then seven `vec![..; n]`.
- `src/units/platform.rs:1216-1217`: `Vec::with_capacity(n as usize)` from a u32, up to 64 GB.
- `src/save.rs:253-257`: `totals[m] = r.f64()?` with `m` unchecked (index panic). `State::Uniform(r.u16()?)` and the dense run materials (:262-270) are never checked against the material count, so the panic comes later in play. Ledger vector lengths (:232-240) are taken from the file, not checked against `nm`.
- `src/save.rs:96-103`: `if self.1 + n > self.0.len()` overflows for a huge `n` from `bytes()` and then panics in the slice.
- `src/save.rs:148-157`: `decompress_to_vec` is unbounded and the stored raw length is never read; the stream is raw deflate with no checksum, so a flipped bit can inflate to plausible garbage.
- Change: one `R::count(min_bytes_each)` helper that rejects counts larger than the bytes remaining, used at the three sites; an `R::mat(nm)` reader; `n > self.0.len() - self.1` in `take`; `decompress_to_vec_with_limit` using the stored length and verifying it; a CRC of the raw bytes in the header.
- Risk: the checksum needs a pack-version bump; the rest is reader-only. Most other loops in `Sim::read_save` are already safe because they read without pre-allocating.
- Measure: a test in tests/saves.rs that truncates and bit-flips a real save at many offsets and asserts `Err` every time.

**7. Two replay-determinism hazards.**
- (a) Far-field budget follows the wall clock, not through `Sim::paced`. Where: `src/units/far.rs:288-305`, fed by `src/swarm.rs:4755`. Now: `self.far.cost_ms` is a running mean of real step time; every 5 s `self.far.budget` is scaled 0.85 or 1.05 from it, and the budget decides which sectors fold to counts. `far.fixed` is set only in benches and tests/far.rs, not by the game or `Replay::start`. Effect: any recording from a busy game (cost over 60 ms per game second) can part from its replay. Quiet test films never trigger it. Change: record each budget change as an `Input` (as `Tune` is), set `far.fixed = true` in `Replay::start`. Risk: recording format gains a line; game behaviour unchanged.
- (b) Float sum in random hash-map order in the fissure spread. Where: `src/units/fissure.rs:1180-1204`. Now: `by_sd` is a std `HashMap` (random seed per process); `for (sd, mut h) in by_sd { ... d[i] += h[i]; }` adds blurred fractional values in that order, then `want.round()` and `max_by` turn them into whole cells of room. Effect: a last-bit difference can rarely flip a rounding or a tie. Change: `BTreeMap`, or sort the keys. No visible change.
- Measure: record a session with a large swarm and replay it (`cargo test --release --test replay -- --ignored --nocapture replay`) with `DFT_RECORD_PARTS=1`.

**8. The ion cannon re-walks its whole bore from the mouth every tick.**
- Where: `src/units/ion.rs:283-374` (`MARCH_MAX_M = 6000` at :63, `ION_CELLS_TICK = 6000` at :65), :333, :422.
- Now: `let mut s = -2.0; 'march: while s < MARCH_MAX_M ...` in 0.5 m steps over two passes of `-k_max..=k_max` samples, each doing `seen.insert(c)` into a fresh hash set and a world lookup, although everything above `j.front` is already open. `mat.name.contains("ice") || mat.name == "water"` is a string test per core cell. `self.spectacle(Part::IonSpray)` is called per taken cell.
- Size (estimate): about 130 inner iterations per metre of depth for a 10 m beam; a 1 km bore is ~130k per tick (3-5 ms), a 6 km bore ~800k (15-30 ms), per beam, growing through the shot.
- Change: keep an "open down to s0" watermark per job, start there, and re-check the open stretch only about once a second; replace `seen` with a small local bitmap or last-row compare; hoist `spectacle`; precompute a per-material `wet` flag.
- Risk: the watermark delays re-vaporising rubble that fell into the shaft by up to its re-check period, a small visible change to an owner-tuned weapon. The other three have none.
- Measure: tests/ion.rs; time `ion_work` inside `blasts_advance` (it is in `prof2[7]` only when blast jobs exist).

**9. Taking the next 200,000 settling cells rebuilds and sorts the queue every tick.**
- Where: `src/units/sapper.rs:4199` (`SETTLE_LOOK = 200_000` at :324); `src/swarm.rs:389-417` (`MinCells::take_first`).
- Now: when `n * 8 >= heap.len()` it drains the whole heap through two bit-set checks per entry, `select_nth_unstable`, sorts the 200k, and rebuilds a heap from the rest. Cells that cannot move yet are pushed straight back.
- Size (estimate): 10-25 ms per tick with half a million cells settling (the code's own note measured 20 ms the old way).
- Change: bucket by whole-metre radius (ring index → Vec of cells), take rings from the lowest, sort only inside the rings taken. The key is `x*x + y*y`, so order is identical.
- Risk: none if order is preserved; any difference changes how heaps settle.
- Measure: `settle_prof[0]`/`[1]`, "settle+pour" in the blast log, tests/sapper_blast.rs collapse tests.

**10. The spectacle lever is looked up by formatted string per cell.**
- Where: `src/spectacle.rs:185-186`, :189-197, :217-221; callers `src/units/sapper.rs:8101` (`crater_flight`, per crater cell or block), :7502, `src/units/ion.rs:422`, `src/bodies.rs:354` (two `tune.get` per landing clump).
- Now: `factor` does `get("spectacle", ..)`, `get(&format!("spectacle_{}", ..), ..)` (a heap allocation and two `BTreeMap<String, f64>` lookups, non-empty in the game), two linear searches of `PARTS`, and a `powf`.
- Size (estimate): 150-300 ns per call; a cell-by-cell crater of ~36k cells adds 5-10 ms of unbudgeted time to its plan.
- Change: cache `[f64; parts]` in `Tune`, rebuilt in `Tune::set`; or read once per crater into the `Crater` (`pw` is already there).
- Risk: none (a slider moved mid-crater applies from the next crater).

**11. Every camera move empties and refills the sandbox's whole out-of-sight heat queue; its three caches can hold several hundred MB.**
- Where: `src/sandbox.rs:561-568`, :459-487 (`SHARDS = 64`, `SHARD_MAX = 4_000_000 / 64`).
- Now: `for c in self.far.drain() { if in_attention(a, c) { self.warm.insert(c) } else { self.far.insert(c) } }` on every attention change. `ambient`, `shallow` and `generated` each cache up to 4 million per-cell entries behind per-shard mutexes; `clear()` keeps capacity.
- Size (estimate): 5-10 ms per pan tick with 500k cells cooling out of sight; roughly 100-200 MB per cache when full.
- Change: `self.far.drain_where(|c| in_attention(a, *c))` (already exists, same order). For memory: `shallow` depends only on direction and radius, so key it per column; shrink the maps on clear.
- Risk: none for `drain_where`.

**12. Planning a big crater tests every cell of each strip's bounding box with `atan2`.**
- Where: `src/units/sapper.rs:8006-8032`.
- Now: `for cy in by0..=by1 { for cx in bx0..=bx1 { ... let da = (p.1.atan2(p.0) - cr.a0 + pi).rem_euclid(tau) - pi;`. A strip is `side` m wide and as deep as the bowl; off the axes its box is many times its area.
- Size (estimate): up to ~10x wasted cells with a 20-40 ns `atan2` each; it is charged to the budget, so it slows crater readiness (late domes) rather than causing a hitch.
- Change: clip each row to the strip's wedge with two half-plane tests, as `shell_cells` (:1419-1476) and `band_cells` (:1483-1513) already do; take `atan2` only for cells inside.
- Risk: cells exactly on a strip edge could change strip. Use the same edge vectors for neighbouring strips so none is missed or doubled. Invisible, but replays of old recordings differ.
- Measure: "crater_plan" in the slow-blast-work log; the crater tests in tests/sapper_blast.rs.

**13. Thrown clumps are stepped one by one on one thread; the state hash does not see them.**
- Where: `src/bodies.rs:1403-1500`, :760-778, :2571-2581.
- Now: `let d = self.drops[i].clone();` (an `Arc` count bump per drop per tick), `pull()`, two `atan2` in `ceiling`, and a metre-by-metre walk, for up to `MAX_DROPS = 50_000`. `Bodies::hash` mixes slabs and rigid bodies only, so a replay whose clumps fly differently is not flagged until they land.
- Size (estimate): 5-15 ms per tick at the cap.
- Change: compute each drop's move and outcome in parallel (read-only on the world), apply in index order; borrow instead of clone; add drop positions to `hash`.
- Risk: out-of-sight landings mutate the world mid-loop today, so they need a serial pre-pass to keep order. The hash change invalidates old recordings' hashes.
- Measure: `bodies.prof[1]`, `prof2[2]`, the existing DFT_SLOW "slow bodies step" line, tests/bodies.rs.

**14. Superseded code and always-one-value flags still carried.**
- Saves: `Sim::read_save` still reads versions 8-20 (`src/swarm.rs:5889`, branches to :6165) and `write_save_as` writes the three before current (:5657-5659), with paired `write_units`/`_12`/`_16` and `put_cell_list`/`put_bits`. The world section accepts exactly one version (`src/save.rs:152-155`). If no version 8-17 save is worth keeping, that is removable. A full move to serde is not worth the save break; the hardening in finding 6 is.
- Drops are saved in pieces of `CLUMP_SAVED = 24` and re-joined on load (`src/bodies.rs:236`, :881-935): a version bump could write whole clumps.
- Constant flags with live else-branches: `POUR_ON = true` (`src/units/sapper.rs:263`, used :4323, :4405, :4546, `src/swarm.rs:4605`), `Sandbox::far_settle` ("for comparison"), `LEGACY_UNITS = false`, `bury_m` in data/economy.toml:287 ("old rule, unused").
- Environment variables read every tick or spot instead of once like `blast_log()`: `DFT_NO_TALUS` (`src/units/talus.rs:53`), `DFT_SCANT` (`src/units/sapper.rs:3747`, :3787, :3821), `DFT_SLOW` (`src/bodies.rs:1881`).
- "Which of 8 ways is down" exists twice with different thresholds: the closure `if u > 0.38 { 1 } else if u < -0.38 { -1 }` copied at `src/units/sapper.rs:3757`, :3938, :4243, :5051 and `src/swarm.rs:2276`, versus `down_index` (`src/sandbox.rs:510-521`, ratio 2.414, i.e. 0.3827). Rubble and sand disagree in a thin sliver of directions. One shared table-driven function would remove the copies and a square root per cell; picking either threshold moves a few cells.
- `blast_work` builds a `Vec` of ~17 clock stamps per call even with logging off (`src/units/sapper.rs:6228-6229`).
- std SipHash maps on per-cell paths: `col_top`, `far_seen`, `held_ix`, `tops` (:1689, :2771, :2799, :2175). None is iterated, so they are deterministic, only slower than the crate's `Fast` hasher or a dense Vec.
- On splitting the 10,841-line sapper.rs: no duplicated physics found that a split would remove. Crater, spall, air, flash and far cracks already share one `BlastJob`, and kinetic and fissure reuse `crater_for`/`Spall`. A split would be tidiness only.

## Checked and found fine
- Parallel sections (`blast_column_many` :7165-7200, `blast_cracks_many` :8413-8448, `strays_near` tops, the sandbox heat pass) all decide read-only in parallel and apply serially in input order, with sensible minimum chunk sizes. No thread-order-dependent sums seen.
- Blast work is counted in work units with the clock only through `Sim::paced` (`ground_prep`, `primes_advance`, the front loop). The one clock leak found is finding 7a.
- Priming covers the crater plan, spall plan, shock field and ground generation. What is left in `blast_start` is small apart from finding 3.
- `unwrap`/`expect`: few and guarded in sapper (9), sandbox (7), bodies (10); none in ion or the five specialists.
- `CellBits`, `CellQueue`, `MinCells` iterate in sorted order; saves write sorted keys.
- Growth caps exist where it matters: `MAX_LOOSE` 400, `MAX_DROPS` 50,000, `LAND_CELLS_MAX`, `POUR_MAX` 3,000,000, `hang_queue` 100,000, `big_dirty` cleared past 20,000, `PUSHES_MAX`, surges/lifts/slides. Not capped but small: the sandbox's `vents` map; the recorder's hash list (about 6 entries a second).
- `src/pour.rs` already orders grains with a counting sort by metre.
- The specialists do small bounded local scans once a second.
- Not audited: mass conservation beyond the lift/land/lose pairs in the paths read; `src/units/kinetic.rs` and `src/units/fissure.rs` beyond the items cited.
