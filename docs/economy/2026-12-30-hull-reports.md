# The hull sheets: the unit agents' reports, 30 Dec 2026

Word for word, as the seven unit-group agents and the sheet checker returned them (workflow hull-sheets, run wf_994aa3de-760). Benjamin's request, 30 Dec: "workflow and configure all units as you see fit. make them all usable in your sims and allow a full set of upgrades to be applied to each."

What was done with the shared fixes they asked for is in [hull-sheets-response.md](hull-sheets-response.md).

## crunchers (tiller, maw)

Files: `src\units\rig_tiller.rs`, `src\units\rig_maw.rs`, `data\hulls\tiller.toml`, `data\hulls\maw.toml (new)`

### tiller

**sheet**

TILLER, enabled/elite/research false. Costs 20 t and 2 GJ, built in 30 s. keep 6, plus one per 150 cutters up to keep. Run-tree branch of 5 lines, 12 levels (8-60 t, 4-36 GJ each):
- Claws: tiller_rate x1.3, x1.3, x1.4.
- Tines: tiller_reach_m x1.5, x1.33.
- Gait: tiller_step_m x1.5, then x1.5 with tiller_rate x1.15.
- Teeth (after Claws:1): tiller_hardest x1.17 (hardness 7, iron-nickel), then x1.15 (hardness 8; Elite 10, diamond).
- Gizzard (after Claws:2): tiller_thrift x0.8, x0.75.
Meta entries:
- tiller: order 20, 20 cores, 2e8 kg, sets enabled and research.
- tiller-elite 'Seam-follower': order 320, 50 cores, 6e8 kg, after tiller.
- tiller-pack: +1 keep, order 21, 15 cores, 1e8 kg, growth 1.8, max 3.
- tiller-moulds: -4 t and -8 s a tiller, order 22, 10 cores, 1e8 kg, growth 1.6, max 3.

**useful rule**

tiller_useful: some working flock has at least tiller_useful_cells (30) cells it would take. The sample is 13 columns, one every 10 m across 120 m of the flock's ground, down to its reach. A cell counts if it is solid, not loosened, not the core, hardness 1 up to its hardest, and worth it: a cutter as it is now would spend at least tiller_worth_s (4 s) cutting it (dig_s_for(h) / cargo_kg * density). On tutorial 0's chondrite (about 3 s a cell with the scenario's doubled cutters) it is mostly never built. On basalt and harder it is.

**knobs**

Converted to self.knob (same keys and defaults): tiller_reach_m, tiller_rate (already).
New knobs, at defaults that keep the old behaviour:
- tiller_hardest (6; Elite +2, so 6/8 as before)
- tiller_step_m (6)
- tiller_throw (0.5; uses the hash bit exactly as before at 0.5)
- tiller_worth_s (4)
Plain tune values: tiller_useful_cells (30), tiller_roam_m (140).
Changed default: tiller_thrift = 0.5. Its claws crush rock to rubble, so it pays half what a cutter would. At 1.0 it could not gain anything on an energy-bound swarm.

**tests**

Mean of seeds 0 and 1. t50/t90 = minutes to 50%/90% eaten; core = minutes to the core.

Noise: across seeds, core times on the same config swing 1-2 min. Gains under about 5% are within noise.

Tutorial 0 (1.9-2.7 Mt). Baseline: core 18:36 and 20:50, t90 15.6 and 17.8, crushed 1026 and 1868.
- Tiller, seed 0: never built; identical to baseline.
- Tiller, seed 1 (heavier body, basalt): built 6 (120 t, 12 GJ), worked 273 kt. t90 17.41 (-2%), eaten at launch 98.7% vs 93.2%, core 22:09 (+1:19, core timing is chaotic).
- Before the worth rule (3 tillers, 4 seeds), tutorial 0 was neutral: core 18.98 vs 18.94, t90 15.98 vs 15.74, crushed 1394 vs 1458.

Stony shard 500 m (generated, has a core). Baseline mean: t50 14.47, core 25.52, t90 23.46 (seed 0), crushed 1208, eaten 89.4%.
- Tiller: 6 built, 120 t, 12 GJ, worked 212-515 kt. t50 14.58, core 26.02, t90 20.54 on seed 0 (-12%), crushed 956, eaten 95.3%.
- Tiller with research (paths=0): 475-785 kt worked, about 6 levels done. Core 24.53 (-4%), but t50 15.35 (+6%), because research is shared away from cutters.
- Elite: 423-674 kt. Core 25.50, t90 21.28 on seed 0 (-9%), crushed 752 (-38%), eaten 98.8%.

Metal-rich 500 m, baseline core 28.65, t50 16.71.
- 3 tillers: core 28.54, t50 16.31.
- keep 8: core 26.77 (-6.5%), t50 mixed.

What bounds it on tutorial 0's economy:
- Doubling every cutter's dig speed body-wide gives only t50 -4%, t90 -7.5%, core -10%.
- 1.5x furnace fuel gives t50 -11%, t90 -11%.
So a unit that loosens 5-20% of the body can show at most a few percent.

**gaps closed**

- Build path: an honest useful rule replaces the 'true' stub.
- Hardness limit: 6 (Elite 8) can now be researched (Teeth: 7, then 8; Elite up to 10, diamond).
- It no longer crunches the body's core.
- It keeps the reserve's energy floor, as the Maw does, so it can't brown out the cutters.
- It stays within tiller_roam_m of a working flock. Before, it wandered off and left rubble where no cutters were.
- It skips soft rock not worth crunching. The old comment said 'hard enough to be worth it', but the code never checked.

**gaps open**

- Its loosened ground is not credited to far-field sectors (far.rs counts only far.loose_kg, the sappers' hook). Past 100k cutters a tiller off screen does nothing for the far cutters.
- tiller_throw has no research line yet (research multiplies, and default throwing is 0.5).
- No new film or visual check: only headless runs.

### maw

**sheet**

MAW, enabled/elite/research false. Costs 150 t and 10 GJ (at 20 GJ it waited 16-23 min for energy on a metal-rich body), built in 90 s. keep 1, per_cutters 0. Run-tree branch of 6 lines, 11 levels (15-100 t, 8-50 GJ each):
- Blade: maw_layer_m x1.33, x1.5.
- Drive: maw_push_m_s x1.33, x1.5.
- Gullet (after Blade:1): maw_power_cells x1.5, x2.
- Stride: maw_walk x2 with maw_reverse x1.5, then maw_walk x2.
- Windrows (open from the start): maw_convey x0.4, then x0.375 (15% conveyed).
- Thrift (after Drive:1): maw_thrift x0.75, x0.75.
Meta entries:
- maw: order 150, 150 cores, 3e9 kg, sets enabled and research.
- maw-elite 'Deep maw': order 450, 350 cores, 8e9 kg, after maw.
- maw-herd: +1 keep, order 151, 120 cores, 2e9 kg, growth 2, max 2.
- maw-moulds: -30 t and -20 s a maw, order 152, 60 cores, 1e9 kg, growth 1.8, max 3.

**useful rule**

maw_useful: all of these must hold.
- The body is big enough: a quarter of the way round (pi/2 x radius) is at least the strip plus 200 m, so it can't scrape its own tail on a pebble.
- The busiest flock (as rig_site picks it) has, one way or the other, a dry strip of at least maw_useful_m (100 m).
- The strip's median ground is more than a layer above the core.
- Its top layer's mean cutter seconds a cell (maw_worth: solid, non-core cells every 10 m; loose cells count 0) is at least maw_worth_s (4 s).
On tutorial 0, seed 0 never builds one. Seed 1 builds one late.

**knobs**

Converted to self.knob (same keys and defaults): maw_layer_m, maw_push_m_s, maw_strip_m (both reads), maw_passes, maw_power_cells, maw_thrift.
New knobs, at defaults that keep the old behaviour:
- maw_reverse (2.0, the old 2x reverse)
- maw_walk (1.0: ground with nothing over its floor costs 1/walk of the push budget)
- maw_convey (1.0: the share carried up the belt; the rest is loosened in place as windrows, by a cell-seeded choice)
- maw_worth_s (4)
- maw_useful_m (100)
maw_bench_m and maw_elite_layer stay plain tune values.

**tests**

Same metrics and noise as the tiller (mean of seeds 0 and 1).

It does measurable work: 70-480 kt a run on a 500 m stony shard. Before this pass it did 5.5 kt on tutorial 0 with the stub rule.

Tutorial 0:
- Seed 0: not built, identical to baseline.
- Seed 1: built 1 (150 t, 10 GJ), worked 84 kt. t90 17.41 vs 17.80, core 20:41 vs 20:50.

Stony shard 500 m. Baseline: core 25.52, t90 23.46 (seed 0), crushed 1208.
- Maw: 161-322 kt worked. Core 24.52 (-4%), t90 22.14 on seed 0 (-6%), but crushed 3179 (2.6x).
- Maw with research: 174-342 kt. Core 26.51, t50 15.50 (+7%): research diverted, and too slow to pay back.
- Elite: 206-304 kt. Core 24.72 (-3%), t90 20.32 on seed 0 (-13%), crushed 2434.
- Fully researched numbers forced (layer 6, push 12, power 180, convey 0.4): 290-480 kt, core 23.96 (-6%), t90 20.82 on seed 0 (-11%), crushed 2380.
- Windrows tested alone (convey 0): crushing back to baseline (1316), times neutral (core 25.33).

Metal-rich 500 m (baseline core 28.65):
- At 20 GJ: built after 16-23 min waiting for energy. Neutral to worse (core 27.87; fully researched 29.82).

Crushing: on the shard, spoil poured from the boom onto the heaps the cutters work killed about 1,400 extra cutters a run (140 t, 70 GJ), as much as the Maw is worth. The face slumps never fired on hard rock.

**gaps closed**

- Build path: an honest useful rule replaces the 'true' stub.
- 'Its bench doesn't read' was a look, not a function. In a run it now does measurable work (above).
- Windrows (maw_convey) can now be researched, against the crushing its spoil causes.
- It can walk faster over ground already below its floor (maw_walk) and reverse faster.
- Off screen, its pour now lands where its fall from the 56 m boom ends, not straight under the tip. rigs.rs reckons a thrown clump's arc from the ground. Inert in headless runs, where everything counts as in view.

**gaps open**

- It is not a clear help in the current economy: modest t90 gains, core within noise, and many extra cutters crushed unless Windrows is researched.
- At the end of a strip it keeps marching on round the body even when that leaves the flocks. A turn-back without a 200 m jump needs the strip restarted from its back end; not done.
- Its loosened ground is not credited to far-field sectors (same as the tiller).
- The visual 'fresh-rock bench' question still waits on Benjamin.

**roadblocks**

- 1. The tutorial-0 economy is held back by energy (and growth), not by digging. Doubling every cutter's dig speed body-wide moved t50 only 4% and t90 7.5%; 1.5x furnace fuel moved both 11%. The scenario's cutters already cut and carry at 2x: a chondrite cell takes about 3 s, against 0.5 s loose. So hulls that soften or loosen ground (tiller, Maw, likely the fracker and sapper too) can only shave a few percent. Hulls that make energy, or cheaper cutters, move the clock. Energy is also what delays hull builds: 'short of energy' 100-1,400 s on the hull book in nearly every run.
- 2. Research spends on hull branches before any hull exists. research.rs level_applies returns true for any key whose prefix is not cutter/hauler/cargo/furnace/energy, so 'tiller_*' and 'maw_*' levels draw budget while no tiller or Maw is out. Tutorial 0 seed 0 with both branches open and neither hull built: core 20:35 against 18:36, t50 11.22 against 10.75. Every hull branch tested also made t50 5-7% worse while it researched.
- 3. Cutters crushed by rig spoil. Rock thrown by rigs (rig_throw) lands as settling rubble beside the cutters eating that heap. The Maw raised crushed cutters from about 1,200 to 2,400-4,250 a run on the shard. Leaving its spoil loose in place (windrows) put crushing back at baseline.
- 4. Only tutorial-0-1km among the data/bodies files has a core, so hullrun on any other named body never takes a core or launches. tutorial-1-2km sat at 99.9% eaten from 35 min to the 60 min limit, with 10.5k cutters idle. Use --gen bodies for core times.
- 5. Run-to-run noise is large. Core time on the same configuration swings 1-2 minutes between seeds (seed-off also changes body mass by up to 40%), so gains under about 5% need 4 or more seeds. t50/t90 from the minute lines are steadier than core time.

**shared changes needed**

- research.rs level_applies: treat a mult key '<hull>_*' (any kind with a sheet in eco.hulls) as applying only while hull_count(<hull>) > 0, the way 'cutter.*' needs cutters. Otherwise hull branches drain research before their hull exists (2 min lost on tutorial 0 seed 0).
- rigs.rs rig_throw, out-of-sight branch: the landing time t = 2*vu/g ignores the height above ground. A clump poured down from high up (the Maw's 56 m boom) lands straight under its start instead of where its fall ends. Use the fall time from the release height (solve the arc against the ground). I worked around it for the Maw only, in rig_maw.rs.
- rigs.rs or slots.rs: consider not crushing the swarm's own cutters with spoil a rig sets down, or soften it (the health lever, or landing without settling slides). This is the Maw's main cost today.
- far.rs: credit ground a rig loosens inside a far sector to far.loose_kg, as sappers do. Otherwise tillers and Maws off screen do nothing once past 100k cutters.
- rigs.rs rig_pay: consider checking energy_floor() itself, so every rig keeps the reserve's floor. I did it inside the tiller; the Maw already did.

**questions for benjamin**

- The tiller pays half what a cutter would to break the same rock, because its claws crush rather than cut. At full price it can never gain on an energy-short swarm. Is half fair, or should it be cheaper or dearer?
- The tiller and Maw are now built only where the rock is hard enough to be worth it: a cutter would spend 4 s or more on a cell. On tutorial 0's soft chondrite neither is built. Is a hull that sits out soft bodies all right, or should it always come out once unlocked?
- The Maw's spoil, poured from its boom onto the heaps the cutters are eating, kills many of them (on a 500 m stony shard about 1,400 extra a run, as much as the Maw is worth). The Windrows upgrade leaves most of it loose where it lay instead: fewer deaths, but less of the conveyor-and-boom spectacle. Keep the pour as the base look with Windrows as an upgrade, or make windrows the default?
- Today the swarm is held back by energy more than by digging, so ground-softening hulls show only a few percent. Do you want early digging hulls to feel strong anyway (cheaper, or stronger numbers), or is it right that the energy hulls come first?

## openers: fracker and dowser

Files: `src\units\rig_fracker.rs`, `src\units\rig_dowser.rs`, `data\hulls\fracker.toml (new)`, `data\hulls\dowser.toml (new)`

### fracker

**sheet**

FRACKER. kg 30000, e 6000 (6 GJ), build_s 40, keep 2, per_cutters 2500. Branch (5 lines, each level multiplies its own knobs): Tentacles (Twin spools 10t/6GJ +2 tentacles x1.34; Braided spools 30t/18GJ x1.25; Hydra spools 80t/50GJ x1.3). Reach (Long hoses 12t/8GJ reach x1.25; Creeper hoses 36t/24GJ x1.2). Nose cone (Auger nose 10t/6GJ burrow x1.5; Deep bore 30t/20GJ depth x1.3; Hardened nose 70t/45GJ hardest x1.25, i.e. 4 to 5). Charge, after Tentacles:1 (Lean slurry 15t/10GJ powder x0.75; Wide churn 45t/30GJ band x1.3). Fuse (Quick fuse 12t/8GJ spread_s and rest_s x0.6; Racing gait 30t/20GJ walk x1.5). Meta: 'fracker' 30 cores + 3e8 kg sets enabled+research, HULLS order 40 (master.rs adds after=haulers itself); 'fracker-elite' 90 cores + 9e8 kg, after fracker, order 340; 'fracker-pack' +1 keep a level, 20 cores + 2e8 kg, growth 2, max 3, order 41; 'fracker-lean' kg -6000 and e -1200 a level, 15 cores + 1.5e8 kg, growth 1.8, max 3, order 42. No 'strength' set: I didn't measure a reliable speed-up.

**useful rule**

fracker_useful() requires all of: (1) a field fits under the busiest flock, where rigs land (its ground stands more than core radius + bore + reach + 10 m from the middle); (2) at least half the sampled solid cells under up to 12 live flocks (depths 2/5/8/12 m, loose cells skipped) are no harder than its hardest; (3) the cutters are not hauler-bound: no more than 12% of slot-seconds so far spent waiting at haulers, and no more than 18% waiting now (cutters_wait_on_haulers, knob fracker_wait_max). Churned ground only fills holds faster, and the director builds no cutters while loads wait; (4) a 1 t charge could be cast from refined stock now, by a sapper recipe or fissure gel from any refined solid.

**knobs**

Moved from world.tune.get to self.knob (same keys and defaults): fracker_reach_m, fracker_tentacles, fracker_depth_m, fracker_burrow_mps, fracker_hardest, fracker_band_m, fracker_spread_s, fracker_powder_kg_m3, fracker_cast_e_per_kg, fracker_gel_e_per_kg, fracker_heave_m. New knobs (defaults equal the old constants, so nothing changes): fracker_walk_mps 5, fracker_rest_s 8 (was AFTER_S), fracker_wait_max 0.12. Left on tune: fracker_creep_s (Overclocked only) and the spectacle hold.

**tests**

All runs use hullrun on the tutorial-0 economy, mins:secs, RAYON 2.

TUTORIAL-0-1KM, default economy (1 drop-off point a flock):
- Before the hauler gate, fracker against baseline. Seed 0: core 19:50 vs 18:36, 3 to 5 built (90-150 t, 18-30 GJ), ~200 blast kills, 9780 cutters built vs 14619. Seeds 1/2/3: 22:19 vs 20:50, 19:31 vs 17:36, 18:00 vs 18:43. Worse in 3 seeds of 4, with fewer cutters, because the director stops building cutters while loads wait.
- With the final rule: none built. Seed 0 18:36 and seed 2 17:36, identical to baseline.

TUTORIAL-0, 4 drop-off points: 17:06 vs 17:01. 5 built (150 t). Neutral.

TUTORIAL-0, 2 drop-off points: seed 0 17:39 vs 17:11; seed 2 16:07 vs 16:35. Neutral.

STONY SHARD 500 m (2.9 Mt), default economy: none built (hauler-bound); identical to baseline at 27:57.

STONY SHARD 500 m, 4 drop-off points. Baseline: core 26:00, launch 27:25, 92.6% eaten, 2665 kt hauled (97.2 kt a minute), 6499 cutters built, 1132 crushed.
- Fracker: core 26:20, 97.8% eaten, 2830 kt hauled (102.3 kt a minute, +5%), 2 built (60 t, 12 GJ), 244 blast kills.
- Researched (research.paths=0): core 27:16, 96.2% eaten, 96.7 kt a minute. The branch researched Twin spools at 2:21, before any fracker existed, and pushed the cutter/hauler levels from 2:28 to 2:56 and 9:38 to 11:55.
- Elite: core 25:44, 98.6% eaten, 104.6 kt a minute (+7.7%), 650 blast kills.
- keep 4: core 25:57, 102.6 kt a minute, 4 built (120 t), 673 kills.
- Seed 4243: core 23:23 vs 21:43, eaten 93.6% vs 80.0%, haul 139.7 vs 121.4 kt a minute (+15%), crushed 3606 vs 1915.

TUTORIAL-1-2KM (8.2 Mt): baseline and fracker both reach 99.6% by 33 min and never take the core in 70 min. Only 1 fracker built (gate).

Verdict: once hauling is relieved, the fracker moves 5-15% more mass a minute, but the core comes the same or later (0 to +1:40), with more crushed and blast-killed cutters. Not a clear help on core time. The useful rule keeps it out of every hauler-bound run.

Its charge does work in a tutorial-0 run: cast from refined stock as aluminium-oxygen slurry, about 0.6-1.05 t a field, 6-22 tentacle paths with branches.

**gaps closed**

Charge: confirmed it casts from refined stock in a tutorial-0 run (no waiting seen); the useful rule also checks a charge can be cast before building one. Fixed a crash: once the body was eaten to the middle, a field laid through it made fissure.rs FissureJob::cell_at divide by zero (its up vector is (0,0)). Guarded in my file: a swarm-built fracker retires (r.done) once no field fits under it, and one summoned in the sandbox retires only when its bore's foot would reach the core or middle. That also stopped the retire-then-rebuild loop late in runs (the useful rule now checks the busiest flock). Swarm-built frackers look up to 6 reaches ahead for a field with no cutters on trips over it, and walk there first instead of firing over the flock they landed on. Everything new is gated on hull_on("fracker") or a knob default, so it stays off until the hull is enabled.

**gaps open**

Blast kills (250-670 a run) come from the fissure job through blast_harm/spall_harm, scaled by rmult("sapper_harm"), the sapper's key. The fracker has no harm key of its own (shared change). On a 500 m body the flocks cover nearly everything, so the empty-ground search seldom finds anything; at firing, 50-200 cutters are within a field's reach. Its bore pays no energy for the 5 x 20 cells it throws out: left as is to keep summoned behaviour unchanged, and it is about 70 MJ a field. Loosened surface fields draw the flocks across the surface rather than down, which is why the core comes later.

### dowser

**sheet**

DOWSER. kg 25000, e 5000, build_s 40, keep 2, per_cutters 3000. Branch (5 lines): Range (Deep geophones 12t/8GJ reach x1.2, range x1.25; Geophone array 36t/24GJ range x1.25, gain x1.2). Hammer (Heavy anvil 10t/6GJ rate x1.3; Ram anvil 30t/20GJ rate x1.3, listen x0.7). Crack (Shatter plate 14t/9GJ crack x1.3; Resonant plate 42t/28GJ crack x1.3, crack_max x1.25; Rock splitter 96t/64GJ crack_hard x1.15, i.e. 7 to 8). Teeth (Jolt teeth 8t/5GJ loosen x1.5; Shock teeth 24t/16GJ x1.5). Tuning, after Crack:1 (Tuned wave 16t/10GJ crack_e x0.75; Phased wave 48t/32GJ x0.75). Meta: 'dowser' 60 cores + 1.2e9 kg sets enabled+research, HULLS order 80; 'dowser-elite' (Listening ear) 180 cores + 3.6e9 kg, after dowser, order 380; 'dowser-pack' +1 keep a level, 40 cores + 4e8 kg, growth 2, max 3, order 81; 'dowser-lean' kg -5000 and e -1000 a level, 30 cores + 3e8 kg, growth 1.8, max 3, order 82.

**useful rule**

dowser_useful() requires: (1) the mean hardness of solid cells under up to 12 live flocks (depths 1.5/4/8/14/22 m; loose, cracked, liquid and core cells skipped) is between dowser_min_hard 4.5 and dowser_crack_hard 7 (+0.5). Rock where cracking pays and that it can crack. It is never built on rubble or chondrite bodies such as tutorial 0 (hardness ~3). (2) The same hauler gate as the fracker (dowser_wait_max 0.12), because cracked rock also only fills holds faster.

**knobs**

Moved to self.knob (same keys and defaults): dowser_reach_m, dowser_gain_m, dowser_range_m, dowser_loosen, dowser_rate, dowser_hear_m. New knobs, defaults keep old behaviour: dowser_listen_s 3 (was the constant 3.0), dowser_walk_mps 6 (was 6.0). New crack knobs: dowser_crack (share of the sounding's reach; 0.15 for swarm-built dowsers, 0 otherwise, so summoned dowsers don't crack), dowser_crack_max_m 48, dowser_crack_deep 0.35 (lens depth as a share of its reach), dowser_crack_hard 7, dowser_crack_e 0.5 (share of the cutters' break cost paid). Useful-rule knobs: dowser_min_hard 4.5, dowser_wait_max 0.12. dowser_echo_m (Overclocked only) left on tune.

**tests**

TUTORIAL-0-1KM: not built (soft rock) with 1 or 4 drop-off points. Identical to baseline (18:36; 4 drop-off points 17:01).

STONY SHARD 500 m, default economy (1 drop-off point):
- First version (deep half-disc crack): core 28:16 vs 27:57, crushed 1786 vs 910 (cutters sank pits that caved in).
- Final flat-lens crack: core 27:57, same as baseline. Eaten 95.0% vs 94.6%, haul 93.8 vs 92.3 kt a minute (+1.6%), crushed 1051 vs 910, 2 built (50 t, 10 GJ), 8362 cells cracked.

STONY SHARD 500 m, 4 drop-off points. Baseline: core 26:00, launch 27:25, 97.2 kt a minute, 1132 crushed.
- Dowser, first version: core 23:29 (-2:31), 109.7 kt a minute, crushed 2129.
- Dowser, final: core 23:38 (-2:22, -9%), haul 105.7 kt a minute (+8.7%), crushed 1302, 2 built (50 t, 10 GJ), 48009 cells cracked, 147.6 kt worked.
- Seed 4243: core 21:50 vs 21:43, eaten 84.7% vs 80.0%, haul 3040 vs 2855 kt in the same time (+6.5%).
- Seed 4244: core 20:45 vs 20:38, haul 2043 vs 2037 kt (the body is eaten whole either way).
- Researched (research.paths=0): core 25:43, 103.1 kt a minute. Its branch researched Jolt teeth at 2:03, before the hull was out, delaying the cutter levels.
- Elite: core 24:29, 107.1 kt a minute, crushed 2331.
- Elite and researched: core 24:12, 109.3 kt a minute, crushed 1090.

STONY SHARD 1000 m (9.5 Mt), 4 drop-off points: core 37:09 vs 37:29 (-0:20), launch 38:46 vs 39:05, cutters built 19247 vs 21470, crushed 2217 vs 2619. 2 built around 18-20 min, 64966 cells cracked.

Verdict: a help on hard-rock bodies once hauling is relieved (up to -2:22 on the core, +6-9% haul a minute). Never worse in the final form. Kept out of soft-rock bodies by its rule. Elite and research sit within run noise of plain (about ±1 min).

**gaps closed**

A modest, honest sim benefit, since the sim has no fog and we are not adding one. Each slam of a swarm-built dowser cracks the rock under its plate: a flat lens out to 15% of the sounding's reach along the ground (up to 48 m) and 35% of that deep, hardness 7 or less, nearest cells first. It marks them in the sim's existing fractured set (Look::CRACKED), the same one tunneler shafts and sapper rays use. Cutters cut cracked cells in half the time (tunneler.fracture_dig 0.5) and score them with no depth penalty, so in effect its soundings draw the flocks to the ground it has opened. It pays rig_pay of 0.5 x rig_break_cost (the half it saves the cutters) from the store above energy_floor, cracking as far as that covers. When a spot is sounded out, a swarm-built dowser walks on to the nearest flock if no flock works within a range of its next spot. The lens shape replaced a deep half-disc that doubled crushed cutters. All gated on hull_on("dowser"), so summoned dowsers keep their old slam.

**gaps open**

Sight behind the fog stays screen-only. It doesn't open survey zones on bodies over 25 km round (the director already opens zones as it spreads). It doesn't steer the opener or tunneler (opener.rs isn't mine). Real thumper trucks crack nothing past their plate, so the crack is a game liberty: question for Benjamin.

**roadblocks**

- HAULING is the main roadblock in the tutorial-0 economy. Its scenario sets fleet.max_docks = 1. Across a baseline tutorial-0 run, 20-60% of the cutters stand at haulers with full holds (25-34% of slot-seconds over the run), and the director builds no cutters while loads wait. A second drop-off point alone brings the core 1:00-1:25 sooner (seed 0 17:11 vs 18:36; seed 2 16:35 vs 17:36). Four points give 17:01. Until hauling is relieved, every unit that speeds cutting (fracker, dowser, likely the tiller) gains nothing or loses, so mine stay unbuilt there by their rules.
- Hull research branches draw research from minute 2, before the hull exists. research.rs level_applies treats any key without a known prefix as applying ('fracker_tentacles' has no dot and falls to `_ => true`). Twin spools was researched at 2:21 and Jolt teeth at 2:03, before either hull was built, and the cutter and hauler levels moved later (2:28 to 2:56, 9:38 to 11:55). Researched runs came out slower than unresearched ones (fracker 27:16 vs 26:20; dowser 25:43 vs 23:38).
- TUTORIAL-1-2KM (8.2 Mt, 1 km radius): the baseline eats 99.6% by 33 min and then never takes the core within 70 min. The run can't finish: a ladder-blocking roadblock, not caused by my units.
- Cutters built depend on 'room' and waiting loads, not energy. Late in tutorial-0 runs the store sits full (100-200 GJ) while no cutters are built. Energy stops binding after about 12 min.
- The fracker's fissure blasts kill 250-670 cutters a run through the sapper's harm rule (rmult("sapper_harm")), with no key of the fracker's own to reduce it.
- On 500 m bodies the flocks cover almost the whole surface, so 'ahead of the flocks' placement (fracker fields, dowser walks) seldom finds free ground.

**shared changes needed**

- research.rs level_applies: treat a key '<kind>_...' whose prefix is a hull kind as applying only while hull_count(kind) > 0 or one is on order, so a hull's branch costs nothing before the hull exists.
- fissure.rs FissureJob: guard uu == 0 in cell_at (and/or Fissures::sideways when the tip is at the middle). A field laid through the body's middle panicked with divide by zero at fissure.rs:669. Guarded on my side for frackers, but the root is shared.
- sapper.rs blast_harm / spall_harm: allow a per-source harm key (e.g. 'fracker_harm') when the blast came from a fracker's fissure field, so a fracker line can spare the swarm without changing sappers.
- hullrun.rs: print the share of slot-seconds spent waiting at haulers (slot_busy) and haul per minute. Hauling is what binds, and core time alone hides that the fracker moves 5-15% more mass a minute.
- data/scenarios/tutorial-0.toml / meta tree: consider a second drop-off point (fleet.max_docks) as an early run-tree level or meta upgrade. It is the single biggest lever measured (-1:00 to -1:25 on tutorial 0).

**questions for benjamin**

- The dowser's sight can't count in the sim (there's no fog there). I've given the swarm's dowsers a job the sim can measure: each slam cracks the rock under its plate in a wide, shallow lens. Cutters cut cracked rock in half the time and go for it first, so the dowser draws the flocks to ground it has opened. On hard-rock bodies this brought the core up to 2:22 sooner. Real survey thumpers don't crack rock, so is this the dowser you want, or should it stay a sight-only unit with the small loosening it had?
- The fracker in the sim moves 5-15% more of a body a minute, but because the swarm then works the loosened surface rather than digging down, the core comes the same or up to 1:40 later. Should a run be judged by mass taken home or by time to the core?
- Tutorial 0 is held back by hauling: one drop-off point a flock leaves a fifth to a half of the cutters waiting with full holds, and a second point alone saves over a minute. Should more drop-off points come early (run tree or meta), before cutting units like the fracker and dowser are worth building?

## express couriers + tender

Files: `src\units\rig_express.rs`, `src\units\rig_tender.rs`, `data\hulls\express.toml`, `data\hulls\tender.toml`

### express

**sheet**

Cost: 15 t, 1,000 E, build_s 20. At 2,500 E it could not find a spare 2,500 E in the store until minute 8. At 1,000 E the first one is out at 1:37. keep 2, per_cutters 2000. Research lines (all cheap, about 120 t and 80 GJ for the whole tree): Throughput (express_loads_s x1.4 / x1.4 / x1.5; 5 t+4 GJ, 15 t+10 GJ, 35 t+22 GJ). Ropes, after Throughput:1 (reach x1.4, then spots x1.5 for a third flock; 6 t+4 GJ, 15 t+10 GJ). Column, after Ropes:1 (climb and glide x1.5, then climb x1.5; 5 t+4 GJ, 12 t+8 GJ). Lean lift, after Throughput:2 (express_e_per_t x0.7 and lift_eff x1.15, then x0.7 and x1.08; 8 t+6 GJ, 18 t+12 GJ). Meta entries: express (unlock, after haulers, cores 15, kg 1.5e8, order 50); express-elite (cores 45, kg 6e8, order 350); express-more (keep +1, cores 12, kg 1e8, growth 2, max 3, order 51); express-early (per_cutters -1000 and kg -5000, cores 10, kg 8e7, max 1, order 52). I used `cores` (core value) as the task said; the haulers/cargo sheets use `core_n` (whole cores), so the lead may want these converted.

**useful rule**

Built only while cutters stand at slot flocks with loads waiting for a hauler: slots_waiting() >= express_wait_min (knob, default 40) and >= 2% of all cutters out. Never built when seed_swarm.cutters_home is on (the pebble start), because there no cutter ever waits.

**knobs**

All through self.knob() with the same keys and defaults as before: express_loads_s, express_spots, express_shift_m_s, express_reach_m, express_climb_m_s, express_e_per_t, express_lift_eff. New: express_wait_min (used only by the useful rule). Nothing changes until it is researched.

**tests**

tutorial-0-1km, 6 bodies (seed-off 0-5), means. Baseline: core 1160 s (19:20), eaten 24.1% at 8 min, 56.2% at 12, 81.8% at 15, about 13,160 cutters built. Express (e=1000): core 1116 s (-44 s), 27.8 / 62.6 / 85.7%. Seed by seed at 12 min it is ahead on all 6 bodies. 2 built (30 t, 2 GJ); short of energy 80-190 s before each was paid for. Express at e=2500: core 1118 s, 27.0 / 61.6 / 86.0%. keep 4 with per_cutters 1000: core 1122, 62.8% at 12 min (small extra gain). Elite: core 1147 s, 27.9 / 62.1 / 86.5% (about the same as Normal). Researched branch (research.paths=0): core 1136 s, 27.4 / 58.1 / 84.0%. That is worse than unresearched (1116) but still better than baseline. The branch takes a fifth of the run tree's share for most of the run (levels from 1:45 to 18:20), and the cutter and energy branches lose more than express gains. One-off check of the knob alone through a 1 kg level: express_loads_s x2 gave 1106 s and 63.9% at 12 min against 1120 s and 61.0% for a do-nothing level. Spots and reach x1.5: no clear gain. tutorial-1-2km (8.2 Mt, seed 0): baseline 29.0 / 51.6 / 76.5% at 15 / 20 / 25 min; express 30.1 / 55.0 / 80.7%, 456 kt lifted by 26 min. test-planetoid-3km (23 Mt, 40 min): baseline 17.7 / 35.7 / 52.3% at 20 / 30 / 40 min; express 18.5 / 37.3 / 54.3%, 668 kt lifted. Cutters lost: no change beyond noise (crushed counts vary 1,000-1,900 a run on tutorial-0 with or without it).

**gaps closed**

The useful rule now reflects real work (waiting cutters, none on the cutters_home start). Measured to help in the tutorial-0 economy: on tutorial-0-1km it lifts 240-360 kt a run.

**gaps open**

On the small start (cutters_home) express couriers still have nothing to do. Serving cutters on their way home would mean changing slot trips and events in units/slots.rs, which I don't own. Elite is barely better than Normal in this economy (pace 1.25, one more spot, drops into cargo ships): its extra loads per second are not what binds.

### tender

**sheet**

Cost: 12 t, 2,000 E, build_s 20. keep 3, per_cutters 1500. Research lines (about 94 t and 67 GJ for the whole tree): Mites (tender_mend_s x1.4 / x1.4 / x1.5; 5 t+4 GJ, 12 t+9 GJ, 25 t+18 GJ). Belly sacs, after Mites:1 (ration x1.6 and reach x1.3, then ration x1.6 and drift x1.5; 4 t+3 GJ, 10 t+7 GJ). Salvage, after Mites:1 (kg_per_s x0.65, then kg_per_s and e_per_s x0.65; 5 t+4 GJ, 12 t+8 GJ). Coolant, after Mites:2 (cool x1.6, then cool and hull_s x1.6; 3 t+2 GJ, 10 t+6 GJ). Long care, after Mites:2 (tender_old x0.81, so mending starts at 65% of a life; 8 t+6 GJ). Meta entries: tender (unlock, cores 30, kg 4e8, order 100); tender-elite (cores 80, kg 1.4e9, order 400); tender-more (keep +1, cores 20, kg 2.5e8, growth 2, max 3, order 101); tender-cheap (kg -3000 and e -500, cores 15, kg 1.5e8, growth 2, max 2, order 102).

**useful rule**

Built only once at least 200 cutters, and at least tender_share (default 0.1) of all slot cutters, are past tender_old (default 0.8) of a life. A flock's pooled hot wear also counts, in whole lives. On tutorial-0 the first tenders come at about 14 min; on the 2 km and 3 km bodies at about 14-15 min.

**knobs**

Through self.knob() with the same keys and defaults: tender_mend_s, tender_kg_per_s, tender_cool, tender_ration_e, tender_reach_m, tender_e_per_s, tender_hull_s. New (used only when the swarm builds it): tender_old 0.8, tender_share 0.1, tender_drift_m_s 30.

**tests**

tutorial-0-1km, 6 bodies, means, final rule: core 1156 s, 24.1 / 56.2 / 81.8% at 8 / 12 / 15 min, against baseline 1160 s and 24.1 / 56.2 / 81.8%. Neutral: 3 built at about 14:20 (36 t, 6 GJ), 4-16 t of parts welded. Earlier rule (built at about 6 min, mending every cohort): core 1141-1156 s, 55.2-56.8% at 12 min, about 1,000 fewer cutters built; within noise. Researched branch (research.paths=0): core 1250 s, 46.7% at 12 min (much worse). The same run with hulls.tender.research=1 and no tenders built gives 1252 s and 46.7%, so the whole loss comes from the run tree paying for tender levels from 1:45 while no tender exists. tutorial-1-2km, seeds 0-1, final rule, at 15 / 20 / 25 min: baseline 31.2 / 56.4 / 81.8%, worn out 7,221 and 7,051; tender 31.2 / 56.1 / 83.1%, worn out 6,508 and 6,472; Elite 31.2 / 56.2 / 83.3%. test-planetoid-3km, 40 min, final rule, at 20 / 30 / 40 min: baseline 17.7 / 35.7 / 52.3%, 17,295 cutters alive at 40 min, 26,455 worn out, 44,930 built. Tender keep 3: 18.0 / 36.7 / 53.0%, 21,881 alive, 25,030 worn out. Tender keep 10: 18.0 / 36.1 / 53.4%, 22,125 alive, 20,094 worn out (-24%), 43,315 built (1,600 fewer, about 160 t and 70 GJ). With 2 express couriers too, an extra 10 tenders added nothing (54.1% against 54.3% at 40 min). Cutters harmed: 0 (Normal and Elite tiers do no harm).

**gaps closed**

These apply only to tenders the swarm builds (hull_on("tender")). A tender summoned through a replay input behaves exactly as before. (1) It used to go to the nearest flock within 600 m and get stranded where flocks had died; it now picks the flock with the most old cutters, discounted by distance (half the score at 250 m), favours the flock it is already on (x2), and drifts at 30 m/s instead of 10. (2) Its reach was measured to the hauler cloud in 3D, and the cloud sits up to 120 m above the docks, so a tender hanging over the workers mended nothing. Reach is now measured along the ground to the cloud or the workers. (3) It mends only cutters past tender_old, back to that age; before, it made every cohort younger and spent parts and energy on cutters that were not going to retire. (4) It refuels only from a store over half full. Refuelling swaps store energy for load mass, which loses while energy is short; it cost about 18 GJ for nothing on tutorial-0. Debug: the DFT_RIGDBG line now also prints near / cloud distance / parts.

**gaps open**

I could not make it speed up eating anywhere in the tutorial-0 economy. It does keep cutters alive, but neither the cutter count nor retirements are what limits the swarm (see roadblocks). Tenders can't see each other while stepping (rigs_work takes the whole rig list), so two can choose the same flock; mending lowers that flock's need, which spreads them out over time.

**roadblocks**

- The run tree pays for a hull's branch before the hull exists. research.rs level_applies() returns true for any key without a known prefix, so tender_*, express_* and every other hull's knobs count as applying from minute 0. With research.paths=0 the tender branch alone pushed the tutorial-0 core from 1160 s to 1252 s with no tender ever built, and 56% eaten at 12 min fell to 47%. Every hull branch opened takes a fifth of the run tree's share for the whole run (adopt_hulls gives it weight 1). Express research was a net loss on tutorial-0 for the same reason (1136 s researched against 1116 s unresearched).
- Energy is the main limit through the first half of every run: the store sits at its floor until about 10 min on tutorial-0 and until 27 min on tutorial-1-2km. Any hull with an energy price waits for a spare moment; at 2,500 E an express waited until minute 8.
- Waiting for haulers is the second limit. Debug counts showed 200 to 3,000 cutters (10-25% of them) standing at their flocks waiting for a hauler through most of tutorial-0. Two express streams take back about 4-6 points of eaten share at 12 min.
- Late in long runs, neither energy, cutters nor haulage is the limit. On test-planetoid-3km at 40 min, eaten share stays at 52-54% whatever is added: 2 or 6 express streams, haulers twice as fast with 3x quicker loading, or 10 tenders holding 6,000 more cutters. The store is full by then. My guess is the cutting face (room to cut) or hard rock; that is a job for the tiller, fracker or sapper.
- Cutters die of old age faster than they are rebuilt in long runs. On test-planetoid-3km the cutter count falls from 24,600 at 30 min to 17,300 at 40 min (26,500 worn out by 40 min). Tenders hold the count up (22,100 with 10 out), but that doesn't buy speed, because of the roadblock above.
- On tutorial-1-2km the core was never taken in 60 game minutes: the body was 99.9% eaten by about 33 min and about 11,000 cutters sat idle afterwards. This is in the baseline, with no hulls on.
- Results swing a lot from body to body (a seed change moves the core time by up to ±100 s, and tutorial-0 at seed-off 1 is 2.7 Mt instead of 1.9 Mt), so differences under about 1 point eaten or 20 s on fewer than 6 bodies are noise. The 40-minute runs on the 3 km body were one seed each.

**shared changes needed**

- research.rs level_applies(): treat a mult key that starts with a hull sheet's kind plus '_' (tender_, express_, tiller_ ...) as applying only while hull_count(kind) > 0, or while one is on order. Then a hull's branch costs nothing until the hull is out, and its share goes to the other branches.
- economy.rs adopt_hulls(): consider a plan weight below 1 for hull branches (for example 0.5), or no weight until the hull exists. As it stands, opening any hull branch takes 20% of the run tree from the cutter, hauler, cargo and energy branches.
- hullrun: world.tune is empty in headless runs and DFT_TUNE is not read, so you cannot try a knob from the command line. I tested knobs by swapping in a temporary 1 kg research level (out/knobtest.sh). A --tune 'k=v,...' flag that sets sim.world.tune would make tuning sweeps easy.
- units/hulls.rs: rigs step with self.units.rigs taken out, so a rig can't see the others of its kind. A small per-kind claims list on Sim, filled in rigs_work before the step, would let tenders and express streams avoid doubling up on one flock.

**questions for benjamin**

- Should express couriers have a job on the small start, where the cutters fly their own loads home? For example, catching cutters on their way up and taking their loads so they turn back sooner. Right now they are simply never built there.
- The tender keeps cutters alive (24% fewer worn out with 10 tenders on a 3 km body), but the swarm doesn't eat faster for it, because it isn't short of cutters. Should the tender stay a quality-of-life unit that mainly saves rebuilding, or should it get a second job that does speed things up? Two options: raise the dig speed of the cutters it tends while it is near them, or cut the energy the swarm spends building replacement cutters.

## siphon + helios flock

Files: `src/units/rig_siphon.rs`, `src/units/rig_helios.rs`, `data/hulls/siphon.toml`, `data/hulls/helios.toml`, `out/test-sappers-hot.toml (scratch test body, ignored folder: test-sappers with day_k 700, run as --body ../../out/test-sappers-hot)`

### siphon

**sheet**

Cost 25,000 kg and 1,000 E (about 20 cutters' energy), build_s 30, keep 2, per_cutters 0, after_min 5. Run-tree lines (costs rise along each line): Pumps has 3 levels: siphon_rate x1.4 / x1.4 / x1.5, costing 15 t+10k E / 40 t+28k / 90 t+60k. Abdomen has 2: tank x1.5 with unload x0.8, then unload x0.6 (12 t+8k / 35 t+22k). Reach has 2: reach x1.3 with depth x1.5, then seek x1.6 (10 t+7k / 30 t+20k). Deep stylet (opens after Reach:1) has 2: siphon_deep_m x1.8, then x2.5, taking the bore from 220 m to 396 m to 990 m (20 t+15k / 70 t+50k). Gills has 2: air x1.6 each (10 t+7k / 35 t+22k). Meta entries: 'siphon' unlock (35 cores, 4.5e8 kg, HULLS, order 110). 'siphon-elite' (90 cores, 1.4e9 kg, order 410). 'siphon-more' (keep +1; 18 cores, 2e8 kg, growth 2, max 3, order 111). 'siphon-cheap' (kg -4000, e -170; 15 cores, 1.5e8 kg, growth 2, max 2, order 112).

**useful rule**

Looks at the busiest flock (where rigs land). The siphon is useful if any of these is true: (1) the body has air and some is left; (2) a cool surface liquid lies within siphon_seek_m and holds at least 150 drinkable cells within 16 m of where it would drink; (3) with the hull on, the bore stylet reaches a buried liquid at least 6 m under the ground and within siphon_deep_m of its root, with at least 150 cells within 12 m of the tip. The 150-cell minimum was added after the comet: there it built 2 siphons for a few transient melt cells, and both went home having drunk nothing. Result: a dry airless rubble pile (tutorial-0) or the comet builds none.

**knobs**

Converted to knob(): siphon_seek_m 600, siphon_reach_m 34, siphon_depth_m 60, siphon_rate 12, siphon_tank_t 600, siphon_unload_s 10, siphon_air_kg_s 2000. New: siphon_deep_m 220, read only while hull 'siphon' is on. Kept on tune: siphon_cone (the spectacle lever), siphon_air_rho, and LUNG's numbers (Overclocked/lottery, left alone).

**tests**

Each test is a single deterministic run. The chaos band matters: changing research.e_per_s by only 0.3% moved the planetoid by -7% and -3.5% at 20 min, and the dev planet by +25% and +19% at 15 min. Units built cost 50 t + 2,000 E per pair. Cutters lost (crushed) stayed within the baseline's range. test-planetoid-3km (magma bodies 150-750 m down), 20 min, mined kt: seed 0: baseline 4131.4, siphon 4257.9 (+3.1%), Elite 4040.3 (-2.2%), research 3322.8 (-19.6%). Seed 1: 3452.8, 4167.3 (+20.7%), 3930.8 (+13.8%), 2465.4 (-28.6%). Seed 2: 3648.7, 4003.0 (+9.7%), 3987.2 (+9.3%), 3196.2 (-12.4%). Two siphons drank 29-37 kt of magma per run; Elite pairs drank 58-90 kt. Before two fixes, seed 2 was 2558 kt (-30%) with 14 siphons built: drained buried cells had been made open space (dig face 300 m down), and siphons went home and were rebuilt. dev-planet, 15 min: baseline 1110.8 (seed 0) and 1126.5 (seed 1). Siphon 1355.8 (+22%, drank 10 kt of water) and 1644.9 (+46%, 2 kt of air); Elite 1040.9 (-6%); research 1058.5 (-5%, earlier build). These are inside the dev planet's chaos band. tutorial-0-1km: none built, identical to baseline (core 18:36, 1916.1 kt). With its research open (paths=0): core 19:13 (+0:37). comet: none built, identical (1299.0 kt at 15 min).

**gaps closed**

The liquid outer core, as a bore stylet carried only by the swarm's own siphons (hull on). With nothing at the surface, it drives the stylet down to the shallowest buried liquid within siphon_deep_m: a water pocket, a magma body or layer, or the molten outer core once the swarm has eaten down to it. Molten is drinkable when buried; open pools stay the heat sink's. It drains outward from the tip, booked like the sea's cells, and its lift is paid. Drained buried cells are left as natural voids (dig face removed, sandbox woken so liquid flows in); they only become open space if they touch open space. When drained in reach it walks to the next buried liquid within its seek, or to another flock with liquid by it, instead of going home and being rebuilt. The liquid drinking loop was moved into siphon_drink with the same behaviour. Everything new is inert with the hull off: tutorial-0 with no hulls is byte-identical.

**gaps open**

The stylet cuts no shaft, and the game draws the proboscis to the tip underground, so how it looks should be checked on screen. The dev planet's outer core is 2.75 km down, out of reach until the swarm eats down to it. In this economy a siphon drinks about 10 t/s, roughly 40 cutters' worth of mass, so its value is clearing liquids and hazards, not raw mass. Elite drinks about 2.4x as much but showed no clear extra gain in the runs. Research costs runs because its lines always 'apply' (see shared changes). rig_work only counts siphons still alive.

### helios

**sheet**

Cost 2,000 kg (60 gossamer kites) and 1,000 E, build_s 20, keep 2, per_cutters 0, after_min 4. The first draft (6 t, 1,500 E, built from minute 1) cost 8.6% of the run by delaying the first cutters. Lines (MIRRORS: kites, mirror size, tracking): Kites has 3 levels: helios_kites x1.5 each (10 t+8k / 30 t+22k / 80 t+55k). Mirror size has 3: helios_kite_m x1.2 / x1.2 / x1.25, i.e. area x1.44 / x1.44 / x1.56 (12 t+9k / 35 t+25k / 90 t+60k). Tracking (opens after Kites:1) has 2: helios_eff x1.25 each (15 t+10k / 45 t+30k). All levels together multiply yield by about 17. Meta entries: 'helios' unlock (40 cores, 5e8 kg, HULLS, order 120). 'helios-elite' (100 cores, 1.6e9 kg, order 420). 'helios-more' (keep +1; 20 cores, 2.5e8 kg, growth 2, max 4, order 121). 'helios-cheap' (kg -350, e -170; 12 cores, 1.2e8 kg, growth 2, max 2, order 122).

**useful rule**

Built only under a star where it pays. A flock's mean over a whole day must reach helios_min_e_s = 2 E/s. That mean is: kites x 0.35 span^2 x eff x sigma T^4 / 4e6, times 0.48 (the share of the day the star lights it), limited by what its dives can carry (a third of the kites at once, 9 s trips, each kite's hold; Elite banks into the night). With today's kites that needs a day temperature of about 460 K; researched in full, about 230 K. Never built on sunless bodies.

**knobs**

Converted to knob(): helios_kites 60, helios_kite_m 32, helios_eff 0.3, helios_kite_cap 1.0, helios_cell 3.0. New: helios_min_e_s 2.0 (the useful threshold). Kept on tune: helios_alt_m, and helios_reflect and helios_glass_h (Overclocked burning glass, lottery, untouched). Added pub fn helios_mean_e_s(elite) for the useful rule and for reports.

**tests**

Hot copy of test-sappers (day_k 700, 3 km), 20 min. Baseline: 2888.7 kt mined, cutter peak 10,511, furnace 1.22 ME. Helios: 2 flocks built 4:20 for 4 t + 2,000 E; mined 2928.6 kt (+1.4%), peak 11,971; the flocks delivered 16,353 E, about 1% of energy made. That is 8 E/s per flock against the predicted 8-10. Helios with research (paths=0): 3086.1 kt (+6.8%), 46,317 E (2.7%), with More kites, Wide sails, Sun trackers and Kite brood researched. Elite: 3019.0 kt (+4.5%), 18,989 E (+16% over Normal). All of these are within run-to-run chaos except the energy delivered. test-sappers at 280 K: none built (0.27 E/s mean); identical to baseline at 25 min (3616.1 kt). With research it reached 5.8x by 22:36, short of the 7.5x needed, so still none built. comet (250 K) and tutorial-0 (no sun): none built, identical to baseline. tutorial-0 with its research open: core 20:13 against 18:36 (+1:37), because research is spent on a hull that can never be built.

**gaps closed**

The useful rule keeps it off sunless and dim bodies. Near a bright star, a 1 E hold had capped a flock at 2.2 E/s of delivery while 22 E/s fell on it. The swarm's own flocks (hull on) now size each kite's hold so it fills in about 30 s, so delivery keeps up with the light; summoned flocks with the hull off behave as before. Cost and after_min are set so it no longer hurts the start.

**gaps open**

With honest sunlight it is weak below about 460 K: at 280 K a flock makes 0.27 E/s against a furnace's 800-1000 E/s. Even at 700 K it is about 1% of the swarm's energy, or about 3% researched. Elite only smooths delivery through the night (+16% delivered). Research is wasted on sunless or dim bodies (see shared changes).

**roadblocks**

- Chaos swamps single comparisons. Changing research.e_per_s by only 0.3% moved the dev planet's mined total by +19% and +25% at 15 min, and the planetoid's by -3.5% and -7% at 20 min. Every economy comparison needs 3+ seeds (--seed-off) or small perturbations before a gain of ±10-25% means anything.
- Cutters stall with full energy and plenty of held mass. On dev-planet the cutter count sits at about 3,400 from 7 to 9 min and about 7,000 from 12 to 15 min, with energy full and 0.2-0.9 Mt held. On test-sappers it falls from 10,500 to 5,900 after 17 min with energy full and research stuck at 4/9. try_build looks room-limited (no new cutters while any stand spare; at most last_room), not mass- or energy-limited. This stall is the biggest swing in the runs and what the chaos moves.
- Opening a hull's run-tree branch slows the core run. adopt_hulls gives it weight 1 beside the 4 core branches, and research.rs level_applies treats every '<hull>_' key as applying ('_ => true'). So research pays for siphon air levels on airless bodies and helios levels on sunless ones. Measured: tutorial-0 core +1:37 with helios research open, +0:37 with siphon research; planetoid mined -12% to -29% with siphon research.
- Energy: the furnace makes about 800-1000 E/s at about 3.8 E per kg of fuel. Units that make energy from sunlight are around 1% of the swarm's energy unless the star is hot. Energy is binding early (0-100 E in store from minute 3 to 10 on most bodies), but often full late in the run (test-sappers, dev planet).
- Cutters mine about 200-370 kg/s each for 100 kg of hull. Any specialist that gathers raw mass is worth only tens of cutters, so specialists must pay by unblocking the cutters (liquids, hazards, hard rock), not by gathering mass.
- hulls.rs checks a hull's useful rule at the busiest flock when it is ordered, but spawn_rig lands it at the busiest flock at launch, build_s later, and the busiest flock can change in between. Siphons landed where there was nothing and went home, so the swarm built 14 instead of 2. I worked around it in rig_siphon.rs (it walks to a flock with liquid), but every rig shares the problem.
- Reports: rig_work counts only rigs still out. Siphons that drained their reach and left took their totals with them.

**shared changes needed**

- research.rs level_applies: a mult key '<kind>_...' for a kind with a hull sheet should apply only while that hull has a use, i.e. hull_count(kind) > 0 or its useful rule says yes. For the helios, apply while the body has a sun (Sim::helios_mean_e_s(false) > 0, now public), so research can make a dim star worth it but sunless bodies spend nothing.
- economy.rs adopt_hulls: every opened hull branch gets weight 1 in every plan step, which dilutes the 4 core branches by 20% or more each. Suggest weight 0 until the hull is out, or a lower default.
- rigs.rs and hulls.rs: add worked and thrown kg per kind to HullBook, adding a rig's worked_kg and thrown_kg when it leaves, so hullrun reports a hull's whole run.
- hulls.rs hull_launch: land a rig where its useful rule found the work (pass the place to spawn_rig), or re-check the rule at launch.
- Energy unit: the economy runs E = 4 MJ (per_mj 0.25; rig_helios and rig_lift_cost divide by 4e6), but game/src/power.rs labels E as megajoules. Either the HUD reads 4x low or the sim's physical figures are 4x high; pick one.

**questions for benjamin**

- Helios flock: with honest sunlight it pays only near hot stars, from about 460 K of day with today's kites, or about 230 K with the whole Mirrors tree. At 280 K a flock makes about 0.27 MW-equivalent (E/s) against a furnace's 800. Keep it a bright-star unit, so the generated bodies' suns decide where it shines, or give it a game gain so it helps under any sun?
- Siphon: the swarm's own siphons now bore down to buried liquid, including magma bodies and the molten outer core; the heat sink keeps the open lava pools. Is drinking molten rock and metal underground what you meant by the liquid outer core?
- The siphon earns most where liquid blocks the cutters, but no small test body has a big sea or lava near the start (the dev planet's lowland sea is rarely near the first flocks). Should we add a 2-3 km ocean or lava test body so it can be tested quickly?

## sapper

Files: `src\units\sapper.rs`, `data\hulls\sapper.toml`

### sapper

**sheet**

Cost 15 t (kg 15000, about 150 cutters' mass) and 6 GJ (e 6000); build_s 20; keep 2; per_cutters 0. It is also gated by units.sapper.order_gap_s, 90 s between orders, which is what limits it in practice. LINES: Charge: sapper_yield x1.25 (20 t / 12 GJ), x1.25 (45 t / 27 GJ), x1.3 (100 t / 60 GJ). Dispatch: sapper_gap x0.75 (15 t / 10 GJ); x0.75 with sapper_speed x1.4 and sapper_arm x0.6 (35 t / 22 GJ); x0.75 (80 t / 50 GJ). Shaping (opens after Charge:1): sapper_loosen x1.15 (25 t / 15 GJ), x1.15 (60 t / 36 GJ). Warning: sapper_harm x0.7 (15 t / 10 GJ), x0.7 (40 t / 25 GJ). Survey (opens after Dispatch:1): sapper_stall x0.8 (20 t / 12 GJ), x0.8 (50 t / 30 GJ). META: 'sapper' unlock 20 cores + 1.5e8 kg, sets hulls.sapper.enabled and research, HULLS, order 30. 'sapper-elite' 50 cores + 6e8 kg, after sapper, sets hulls.sapper.elite (yield x1.5 via tiers.rs), order 330. 'sapper-bays' 15 cores + 1e8 kg, growth 1.8, max 3, units.sapper.order_gap_s -15 per level (90 s down to 45 s), order 31. 'sapper-pair' 25 cores + 2e8 kg, growth 2, max 2, after sapper-bays, hulls.sapper.keep +1, order 32. 'sapper-lean' 10 cores + 8e7 kg, growth 1.6, max 3, hulls.sapper.kg -3000 (15 t down to 6 t), order 33.

**useful rule**

The specialist path is already in hulls.rs: hull_special_want orders one while stalled_sites() or far_stalled() finds a stalled flock, at most one per order_gap_s. With the hull on, stalled_sites (sapper.rs) now uses a new measure, flock_hard. It averages the flock's recent cuts by mass (flock_mix, roughly the last 200 t), scoring each material's hardness as 1.6^(h-3). 1.6 is economy.toml's hardness step, the one stall_ratio 3 was set by ('granite and harder'). A flock counts as stalled at stall_line = stall_ratio x rmult('sapper_stall'). A flock whose timing reads faster than hardness-3 rock is eating loose ground (a blast's column, a slide) and never counts as stalled. When a built sapper launches (summoning, line 0), it goes to the flock on the hardest ground that no other sapper is headed for. Why the change: the old timing rule never reached 3 in tutorial 0's economy. That economy uses hardness_step 1.2, so granite cuts only 1.7x slower, and specks and slides are picked up as loose. On the sapper testbed granite read 1.3 to 2.2 and no sapper was ever built. The old rule is untouched when the hull is off.

**knobs**

All read through rmult at the point of use, so every value is exactly 1 until researched. sapper_yield: new sapper_kt(), used by sapper_radius, sapper_depth and launch_sapper. sapper_speed: fly, crawl and drill speed in sappers_work. sapper_arm: countdown. sapper_loosen: the loosened column's top width in blast_setup. sapper_harm: blast_harm kill margin and hauler harm reach; spall_harm wreck threshold for cutters only (walkers and animals unchanged). sapper_stall: stall line, hull only. sapper_gap: order gap, hull only. hulls.rs sets next_sapper_tick = order + gap; launch_sapper moves it to order + gap x factor, once, for a sapper actually launched. If the lead moves the gap into hulls.rs, delete that block.

**tests**

Tutorial 0's economy, hullrun, RAYON_NUM_THREADS=2. SAPPER TESTBED (test-sappers, 101 Mt, granite under 8 m), 40 game min. Baseline: 7,698 kt mined, 7.6% eaten, 32,603 cutters built. Sapper (after the booking fix): 14,672 kt (+91%), 16 built for 240 t and 96 GJ, 15 blasts, 4,360 cutters killed, 237 haulers vs 146. Before the booking fix the same rule gave 11,214 kt with 22 built and 4,403 killed. Branch researched (research.paths=0): 13,182 kt (+71%), 17 built, 2,804 killed. An earlier branch layout (Drives instead of Dispatch) gave 12,225-12,397 kt. Research comes out below no-research because the 5th branch delays the cutter, hauler and energy upgrades (2:28 to 2:56, 9:38 to 11:53, 16:18 to 20:13). Elite: 14,891 kt (+93%), 15 built, 3,484 killed, mother swarm struck once. Elite + research: 14,681 kt, 11 built, 2,140 killed. 600 m PEBBLES (core times; tutorial runs end at the core): Stony shard 23:03 vs 30:47 (-7:44), launch 26:36 vs 32:23, 10 built (150 t, 60 GJ), 4,553 killed. Metal-rich seed 4242: 28:43 vs 31:34, 2 built, 1,505 killed (both at the iron core). Metal-rich seed 777: 27:41 vs 29:06, 5 built, 2,062 killed. TUTORIAL 0 (1 km): no sapper built, identical run (core 18:36). With the branch open but no sapper ever built: core 20:14 vs 18:36, pure research dilution. TUTORIAL 1 (2 km, 60 min): 1 built, 32 killed, about the same as baseline (8,231 vs 8,237 kt). TUTORIAL 2 (3 km, 70 min): none built, identical. Both tutorial 1 and 2 report the core NOT TAKEN at 99.9-100% eaten with or without sappers, so that is not a sapper effect.

**gaps closed**

1) Sappers are now built at all. Before this, zero were built in any tutorial-0-economy run, even 75 min on the sapper testbed. 2) Cells booked by a lost cutter were never given back. slots.rs slot_lose drops a trip without releasing the booking on its next cell, so a fully booked cell is never cut. After three blasts on a metal-rich 600 m pebble, two iron-nickel core cells floated booked for ever (reserved=1) and the core was never taken in 50 min (baseline 31:34). Workaround in sapper.rs wreck_cutters, hull on only: snapshot each working trip's last uncut stop, then release the bookings of trips the wreck removed. After the fix the core came at 28:43. 3) A full run-tree branch with 5 lines, plus Elite and 3 meta boosts. 4) A DFT_SAPPERDBG=1 print once a game minute: each flock's timing and hull stall reading and top material, plus what is left of the core.

**gaps open**

a) far_stalled (far.rs) alone can make hulls.rs want a sapper, but a built sapper always launches near (summon_launch zeroes stall_ratio), so far sectors never get a blast from a built sapper. Headless runs never showed a far stall. b) In Elite runs (15 kt) one blast engulfed the mother swarm: 22% burnt, 2.6 kt of stockpile dropped. The likely cause is a sapper set off near the surface by another blast. Not guarded. c) The booking leak is general and lives in slots.rs (crushes, burns and rig harm too), so the real fix is shared; see shared_changes_needed. d) Research dilution, see roadblocks.

**roadblocks**

- The timing stall rule could never order a sapper in the early economy. tutorial-0.toml sets hardness_step 1.2 (granite 1.7x, iron 2.1x), so 'stall_ratio 3' needed hardness 9 or more. Fixed for the hull by the mass-mix hardness measure.
- Cells booked by lost cutters are never released (slots.rs slot_lose). Any wreck mid-trip leaves the slot's next cell booked for ever: blasts, falling-rock crushes, burns, rig harm. Near the end of a run that can leave the core unharvestable: 2 floating iron-nickel cells, reserved=1, nobody cutting, 3,600 cutters idle for 20+ min. This will bite every hull that harms cutters, not just the sapper.
- Opening a hull's run-tree branch costs the run even when the hull does nothing. On tutorial 0 the sapper branch (no sapper ever built) moved the core from 18:36 to 20:14. On the testbed it cut the sapper's gain from +91% to +59-71%. With equal research weights, every new hull branch dilutes the cutter, hauler, cargo and energy upgrades. That applies to all 14 hulls once their branches open together.
- The sapper is gap-bound. With order_gap_s 90, at most one goes out every 90 s, and keep 2 rarely binds. Throughput upgrades (Dispatch line, sapper-bays meta) matter far more than speed. A Drives (speed only) line was tried and showed no gain.
- Sappers are a big win wherever flocks cut hardness 6 or more: granite crust, iron cores, stony shards' pyroxenite and anorthosite. They are sent to the iron core itself and finish it 1.5 to 8 minutes sooner. On chondrite rubble they are correctly never built.
- Large yields (Elite 15 kt, or Elite plus researched yield, about 30 kt) can engulf the mother swarm and drop stockpile (seen once per Elite run on the testbed). That cost will grow with the yield upgrades.

**shared changes needed**

- slots.rs slot_lose (around line 1674): when the removed trip is a working trip (home_at == u64::MAX) whose last stop has grab == None, decrement self.reserved for that stop's cell. Then remove the matching workaround block in sapper.rs wreck_cutters (marked 'A slot lost on its way to a cell...'). Also check the crush path (around line 1530): it releases `cell` after slot_cut has already released it, which looks like a double release, and the stop slot_next then booked leaks.
- research.rs: keep a hull's branch out of the run's research, at weight 0 or OUT OF REACH, until that hull has been built at least once this run (hull_book.built), or while hull_useful says no. That stops a branch the body can't use from diluting the core branches. Seen: tutorial 0 core 18:36 to 20:14 with the sapper branch open and no sapper built.
- Optional, hulls.rs hull_special_want (Unit::Sapper): use order_gap_s x self.rmult("sapper_gap") there, then delete the next_sapper_tick rescale at the end of sapper.rs launch_sapper. The current workaround is correct only while build_s (20 s) is shorter than the shortened gap (at least 38 s after three Dispatch levels).
- Optional, hulls.rs or platform.rs: when only far_stalled() wants a sapper, a built one should do far_sapper_blast. Today summon_launch zeroes stall_ratio, so it always goes near. hull_launch also needs to count a far blast as launched, or the order would retry every second.

**questions for benjamin**

- Sappers aim at the iron core when the flocks there stall, and in every test that finished the core 1.5 to 8 minutes sooner. Is blasting the run's prize all right, or should sappers keep clear of the core?
- In-run research is spread evenly across every open branch, so opening a hull's branch slows the cutter and energy upgrades even on bodies where that hull is never built. Should a hull's branch stay closed in a run until that hull has been built at least once?
- Each sapper blast kills 100 to 450 cutters (4,360 in a 40-minute testbed run). Mining still nearly doubles. Is that level of losses the feel you want, or should the Warning line, which cuts kills by about 40%, be cheaper or part of the base unit?

## tunneler + heat sink (deep)

Files: `src/units/opener.rs`, `src/units/tunneler.rs`, `src/units/heatsink.rs`, `data/hulls/tunneler.toml`, `data/hulls/heatsink.toml`

### tunneler

**sheet**

kg 60000 (60 t), e 20000 (20 GJ), build_s 60, keep 2, per_cutters 6000 (a second only at 12,000 cutters). Lines: Drill (Hardened bits 20 t/12 GJ x1.3, Hot bits 60 t/36 GJ x1.4, Fission drill 160 t/100 GJ x1.5 on tunneler_drill); Crew (Wide chutes 24 t/14 GJ x1.4, Spoil lifts 80 t/48 GJ x1.5 on tunneler_crew); Hoppers (16 t/10 GJ and 50 t/30 GJ, tunneler_backlog x2 each); Survey after Drill:1 (40 t/24 GJ reach x1.5 + lean x1.5; 120 t/72 GJ reach x1.5); Crew drills after Crew:1 (90 t/54 GJ crew x1.3 + drill x1.2; 200 t/120 GJ crew x1.5). Meta: tunneler (30 cores, 3e8 kg, set enabled+research, HULLS, order 70); tunneler-elite (80 cores, 1e9 kg, after tunneler, order 370: drill and crew x1.5); tunneler-pair (25 cores, 4e8 kg, growth 2, max 2, economy hulls.tunneler.keep +1 and units.tunneler.keep +1 (the director's scan stops at units.tunneler.keep), order 71); tunneler-frame (20 cores, 2e8 kg, growth 1.8, max 2, hulls.tunneler.kg -15000, order 72).

**useful rule**

The director's opener_work, set by opener_scan in my file. For a swarm-built tunneler (hull_on) the scan keeps only worthwhile work. The core counts at any time when: a prize exists and is not taken; the ground over the core is at least 150 m above it; no live flock or staging point is within about 40 m of the core's edge; and no capped, not-yet-frozen breach lies over the way down. Other work counts only once the swarm has 8,000 cutters: a magma layer, hard rock under stalled flocks, a frozen passage's foot, or ground 200 m or more down. Launch applies the same test; with no worthwhile target the paid tunneler waits in the mother swarm. Replicator-built tunnelers keep the old rule.

**knobs**

opener_spec() multiplies [units.tunneler] by rmult(): tunneler_drill (drill_power), tunneler_crew (crew_kg_per_s), tunneler_backlog (crew_backlog_t), tunneler_hubs (hub_every_m), tunneler_reach (reach_m, ahead_m, max_depth_m), tunneler_lean (max_lean_deg), tunneler_energy (energy_per_tonne), tunneler_speed (fly_speed). It is used everywhere the opener read its spec: openers_work, opener_target, opener_views, and unit_tunneler for the old bores. Elite adds crew x1.5 (ELITE_CREW) for swarm-built tunnelers. All factors are 1 until researched, so values are identical by default.

**tests**

tutorial-0-1km: baseline core 18:36, launch 20:13, eaten 99.8%, mined 1916 kt, crushed 1026. Tunneler (final): core 13:21, launch 17:08, eaten 83.1%, mined 1594.5 kt, haul 1559 kt, crushed 54; 1 built for 60 t and 20 GJ. It left at 6:28 (short of energy before that) and reached the core 436 m down at 12:35; the core fell 46 s later. Branch researched (research.paths=0, old lines): core 14:16, worse, because research shared with 5 branches slowed the cutter branches and the tunneler came at 10:34. Elite before the crew bonus: 13:21, no change (crew-limited). Before the safe-end rule, its end blasts engulfed the mother swarm twice (626 kt and 640 kt of stockpile fell, 312 cutters killed). Generated stony shard, 1000 m radius, 9.5 Mt: baseline core 38:42, launch 42:19, eaten 95.8%, mined 9080 kt, crushed 1669. Tunneler: core 31:42, launch 35:53, eaten 80.2%, mined 7595 kt, crushed 945 (a 967 m bore from 4:06 to 23:20). Elite: core 26:43, launch 30:42, eaten 63.3%, mined 5994 kt (core reached 17:03). Researched with the new lines: core 26:14, launch 30:08, eaten 60.4%, mined 5718 kt, 2 built (120 t). Haul per minute: baseline 212 kt, tunneler 208, Elite 192, researched 187. Intermediate versions: a shaft hub alone at the core, 39:27 (worse); a flock 6-14 m short of the core, 40:07; touching but without crew lifting, 35:52. test-planetoid-3km (no core, 40 min): tunneler alone (pre-gate) 12,491 kt against 12,207 baseline (+2.3%), capped 8. test-tunnelers (30 min): baseline 7,408 kt (seed 0) and 6,192 kt (seed 1). Ungated tunneler built at 2:41: 5,897 kt (-20%) with cutters stalled from 8 to 22 min. Gated: 7,611 kt (+2.7%) on seed 0 and 7,254 kt (+17%) on seed 1. Wall time 54-114 s against 41-48 s.

**gaps closed**

The swarm builds it, and the scan finds it work (verified in runs). New core job: bores to the core's edge (Aim::Core), opens a real flock there (statistical cutters never join shaft staging points), crunches the hard iron core loose with drill time and energy, and its crew lifts the exposed loose core. Without this, cutters skipped the core and the flock wandered up the shaft's cracked walls. Safe end: goes off only at least the blast's reach deep and 220 m from a core still to be taken, otherwise climbs its shaft and docks in the mother swarm (Aim::Home). Gated so its early energy doesn't stunt growth. Elite now speeds the crew, the real bottleneck. Debug flag DFT_OPENERDBG=1.

**gaps open**

Shaft staging points (hub_every_m, the tunneler_hubs knob) still get no statistical cutters; needs slots.rs. Old loop: when a target column lies over an old shaft, ground_at finds the shaft's capped foot and it re-caps the same breach every few seconds (seen 49 caps in 5 minutes before the gate). Its opener scans plus drill heat (the whole world is 'seen' headless) make the 6 km body run 2-3 times slower in wall time. No magma body with a core exists to test core work through a magma layer; the path is coded (core_capped, cone search from a passage foot) but untested. Saves map Aim 3 and 4 back to Hard (platform.rs).

### heatsink

**sheet**

kg 25000 (25 t), e 6000 (6 GJ), build_s 40, keep 2, per_cutters 0. Lines: Fins (Wide fins 12 t/8 GJ x1.4, Fin stacks 40 t/26 GJ x1.5, Cryo fins 120 t/80 GJ x1.6 on heatsink_freeze); Tentacles (16 t/10 GJ and 60 t/40 GJ, reach x1.3 + grow x1.5 each); Heat exchange (Thermocouples 14 t/6 GJ power x1.6, Heat engines 50 t/20 GJ x1.8); Crew after Fins:1 (20 t/12 GJ and 70 t/44 GJ, heatsink_crew x1.5 each); Thrusters after Tentacles:1 (Thrusters 18 t/10 GJ speed x1.5; Deep passages 60 t/36 GJ heatsink_depth x1.5). Meta: heatsink (35 cores, 4e8 kg, set enabled+research, HULLS, order 90); heatsink-elite (90 cores, 1.2e9 kg, after heatsink, order 390: freeze x2 through tiers.rs); heatsink-more (25 cores, 3e8 kg, growth 2, max 2, hulls.heatsink.keep +1 and units.heatsink.keep +1, order 91); heatsink-yield (20 cores, 2e8 kg, growth 1.8, max 3, units.heatsink.power_per_tonne +1.0 a level = +50%, order 92).

**useful rule**

The director's reckoning in hulls.rs: skills.magma, then bots + heat_work_waiting + pools. Its work comes from my files. Tunnelers' capped magma layers count at any time. For a swarm-built heat sink with no replicator bays, scan_molten finds pools only once the swarm has 8,000 cutters and cutters have been burned (self.burned > 0), and makes no passages through open pools. Idle, it waits up to 90 s for work before powering down (the 'life' field counts down). Never built on tutorial-0 (no magma).

**knobs**

heatsink_spec() multiplies [units.heatsink] by rmult(): heatsink_freeze (freeze_per_s, rounded, untouched at 1.0), heatsink_reach (reach_m, also the small-pool test in scan_molten), heatsink_grow (grow_m_per_s), heatsink_power (power_per_tonne), heatsink_crew (crew_kg_per_s), heatsink_speed (speed), heatsink_depth (passage_max_m). Used by bots_work and scan_molten.

**tests**

test-planetoid-3km, 40 min. Baseline: 12,207 kt, 52.3%, crushed 1180 (seed 0); 11,950 kt, 49.0% (seed 1). First version (ungated): seed 0 12,746 kt (+4.4%), 13 built (325 t, 78 GJ), made 126 GJ, froze 51 kt, 90 passages; seed 1 11,310 kt (-5.4%). So its effect was within run scatter. Researched (ungated): 11,100 kt (-9%), 27 built (675 t, 162 GJ), made 458 GJ; research share taken from the cutter branches. Elite (ungated): 11,939 kt. With 90 s waiting: 11,947 kt (17 built); researched 11,758 kt (9 built, 316 GJ made). Final gates: seed 0 12,472 kt (+2.2%), 4 built (100 t); seed 1 11,880 kt (-0.6%), 2 built (50 t). With the tunneler (before heat sink gates): 12,802 kt (+4.9%), 97 passages, 172 caps. test-tunnelers, 30 min, both units: before the burn gate 6,756 kt (-8.8%); final 6,781 kt (-8.5%) on seed 0 and 7,060 kt (+14%) on seed 1, against 7,408 and 6,192. Freezing harmless magma near flocks (21-33 kt) seemed to cost mining; cutters burned 0 in every run on these bodies.

**gaps closed**

The swarm builds it and it finds magma: pools and deep jobs in runs on test-planetoid-3km and test-tunnelers, passages for the tunneler's caps. Idle heat sinks wait for work instead of powering down and being rebuilt. The swarm-built heat sink no longer does harmful busywork (freezing harmless magma, passages nobody uses) or takes energy in the growth phase.

**gaps open**

No measurable mining value on any existing body: magma burns no cutters on them, so cooling pools has nothing to save. Its value would need dangerous magma, or a magma body with a core; no campaign kind has magma. hulls.rs hull_special_want counts bots.len(), so with one bot out and no work the builder orders a spare that can't launch and waits paid for (keep 2 limits it to one).

**roadblocks**

- Early-game energy starvation compounds: any unit bought in the first minutes delays the growth curve. The ungated tunneler (20 GJ at 2:41) cost 20% of mining at 30 min on test-tunnelers. The hull builder pays whenever free energy is at least e, so it takes energy in the growth phase.
- On big bodies the core is the run's time sink. Cutters skip the hard iron core (hardness 7, about 1 minute a cell for a cutter), so it falls only after about 95% is eaten. The tunneler now fixes that (core 7-12 min sooner on a 2 km body), but runs then end with 60-80% eaten and haul per minute falls from 212 to 187-208 kt. Is the core or the mass carried home the currency to optimise?
- Statistical cutters (the default) never join shaft staging points (slots.rs filters on HubKind::Seed), so the tunneler's staging points and their knob do nothing in default runs.
- Research dilution: opening a hull branch with research.paths=0 slows the cutter branches. Tutorial-0 core went from 13:21 to 14:16; researched heat sinks gave -9% mining. With the default paths=4 a hull branch is never researched at all.
- Run scatter: the baseline differs by 18% between seeds on test-tunnelers (7,408 against 6,192 kt at 30 min) and by about 4% on test-planetoid. Effects under 10% need 3 or more seeds per point in the economy test.
- No body to test the heat sink on: no campaign kind has magma (the stage 3 active planetoids aren't offered), no magma body has a core, and magma on the test bodies burns no cutters.
- Wall time: tunnelers on the 6 km body make the sim 2-3 times slower (opener scans of 96 columns every 30 s, drill heat stepped everywhere headless).

**shared changes needed**

- platform.rs save/load: the opener's aim loads through [Aim::Value, Aim::Magma, Aim::Hard][min(2)]. Add Aim::Core and Aim::Home ([...][min(4)]), or a saved swarm-built tunneler bound for the core or home loads as Hard.
- hulls.rs hull_special_want(HeatSink): it counts self.units.bots.len(), so with one bot out and no work the builder still orders more, which can't launch and wait paid for in the mother swarm. Use heat_work_waiting() plus the uncovered pools.
- slots.rs: let statistical cutters join HubKind::Shaft hubs (slot_spawn, slot_pool_round, moves), or the tunneler's staging points (and tunneler_hubs) stay dead in default runs.
- hulls.rs / HullSpec: a growth gate per sheet (for example after_cutters) or paying only from surplus energy, so hulls aren't bought during the growth phase. I worked around it inside the two unit files (8,000 cutters).
- tiers.rs: the Elite tunneler's crew x1.5 lives in opener.rs (opener_spec, through hull_tier); it could move into set_hull_tier beside the drill x1.5.
- Tests: the gated changes should leave tests/ground_units.rs (replicator bays) unchanged, but I didn't run it.

**questions for benjamin**

- The tunneler now goes straight for the core: it bores down, opens a flock beside it and crunches the iron core loose. On a 2 km body the core comes 7 minutes sooner (12 with Elite), but the run ends with 60-80% of the body eaten instead of 96%. Is that the trade you want, or should it open the core only late in a run?
- Its nuclear end: a tunneler the swarm builds goes off only deep underground and well away from the core; otherwise it flies home and docks. On the 1 km asteroid the old blast went off under the mother swarm and knocked about 630 t of stockpile loose each time. Is coming home right?
- On every body we have, magma never kills a cutter, so the heat sink makes no difference to how much is eaten, and freezing harmless magma slows the cutters. Should magma be dangerous (lava over the flocks), or should the heat sink be mainly a power plant? Its heat-exchange upgrades about tripled its power.
- No body the Gateway offers has magma, so the tunneler and heat sink have only test bodies to work on. Add a magma body type with a core for the middle game?

## forester + abductor (life hulls, ladder 130 / 140)

Files: `src\units\forester.rs`, `src\units\abductor.rs`, `data\hulls\forester.toml (new)`, `data\hulls\abductor.toml (new)`

### forester

**sheet**

kg 30 t, e 6000 MJ, build_s 45, keep 2, per_cutters 1500, after_min 4. after_min is there because at minute 1-2 the 30 t (300 cutters' worth) cost the early swarm a third of its cutters: 1417 against 1739 at 3:00. Four lines, 10 levels, 526 t in all. Claws: Long claws (15 t, reach x1.3), Shear blades (45 t, shear x1.5), Rending jaws (120 t, shear x1.5 and reach x1.2). Legs: Long stride (12 t, stride and creep x1.3), Folding flight (40 t, stride x1.3, flight x1.4). Bags: Bigger bags (14 t, bag x1.5, couriers x1.25), Seed press (50 t, plants worth x1.25), Pulp press (140 t, x1.25). Carapace (opens after Legs:1): Bark plates (20 t, hp x2, life x1.5), Heartwood shell (70 t, the same again). The laser is left out of the tree on purpose: its fires burn plants it could have harvested. Meta entries: 'forester' (unlock, 45 cores, 6e8 kg, HULLS, order 130); 'forester-elite' (110 cores, 1.8e9 kg, order 430, after forester); 'forester-more' (+1 keep, 25 cores, 3e8 kg, growth 2, max 2); 'forester-cheap' (hull 6 t cheaper a level, 15 cores, 2e8 kg, growth 1.8, max 3); 'forester-bags' (units.forester.bag_kg +20 t a level, 20 cores, 2.5e8 kg, growth 1.8, max 3).

**useful rule**

Uses the director's own reckoning in hulls.rs: Skills::useful(Forester), meaning the body has flora materials, and units.flora not empty, meaning the flora scan, run every 30 s while hull_on('forester'), found real plant stands. On every lifeless body nothing is built: on tutorial-0 with it switched on the run was identical, core 18:36, 0 built, 0 s short.

**knobs**

forester.rs walker_spec(u) multiplies these at the point of use by rmult: forester_stride_speed, forester_work_speed, forester_reach_m, forester_bag_kg, forester_burn_every_s, forester_hp, forester_life_s, forester_fly_speed, forester_courier_speed. Two new ones: knob('forester_shear', 1.0) sets the section a claw shears (depth 4 m x shear, half-width 4.5 m x sqrt(shear), cap 60 cells x shear; exactly the old numbers at 1). rmult('forester_yield') sets how much harvested plant cells are worth when their bag reaches the mother swarm (new credit_worth; credit() still calls it with 1). The Elite tier (tiers.rs) was already applied through eco.

**tests**

dev-planet (5 km, tutorial-0 economy), 15 game min, seed 0. Baseline: mined 1110.8 kt, held 933 kt, crushed 933. Forester and abductor on (final code): mined 1330.5 kt, held 1112 kt. 2 foresters built at 5:13 and 6:14 (60 t, 12 GJ), plants 2084 t, so they returned about 35x their cost. Before the near-stand fix: plants 1156-1459 t, and foresters took up to 5 min to start cutting. Forester alone (before the fix): mined 1230.6 kt, plants 1459 t. Runs with the knobs changed by hand, forester only, 15 min: base 1020 t of plants; reach x1.3 with creep x1.3 gave 1286 t; stride x1.3 with creep x1.3 gave 1264 t. Foresters spent about 70% of their time in Work and were cutting in 44% of those samples, so finding plants is what limits them. Branch researched (research.paths=0), 20 min: plants 1556 t. Same with the abductor's branch, 30 min: plants 3728 t against 4418 t unresearched, and the run mined 5543 kt against 7181 kt (the core branches lag). Two more seeds at 20 min, unresearched then researched: seed 1, 2174 then 2661 kt mined, plants 439 then 1043 t; seed 2, 2956 then 2230 kt, plants 2185 then 874 t. Run-to-run noise is about ±25%, which swamps the branch's effect. Elite with abductor Elite, 15 min: mined 1463 kt, plants 1467 t. tutorial-0-1km: on but not researched, identical (core 18:36). With its branch (and the abductor's) open: core 21:51 against 18:36, research 595 t against 514 t. Cutters lost: no difference I could pin on it (crushed ranges 9-2290 across seeds either way). Tests: tests/specialists foresters_take_plants_on_a_living_world passes; tests/ground_units walkers_fly_out_and_work passes.

**gaps closed**

1) Buildable and upgradable through the sheet: every number reads through walker_spec. 2) Swarm-built foresters (hull_on) pick a stand by its plant count / (1 + flight s / 60), not the thickest on the whole body. They used to fly up to 4-5 min across the planet before the first cut, against their job of clearing ahead of the flocks. 3) Swarm-built walkers with no replicator bay no longer power down and get rebuilt when the next stand is far. They fold and fly there (WalkState::Fly) when that is quicker, because a rebuild now costs the sheet's kg. 4) The retire rule's build time comes from the hull sheet when there is no bay. All of these are gated on hull_on and no bays, or on factors that are 1 until researched. Default economy (replicator bays) behaviour is unchanged, and both walker tests pass.

**gaps open**

Today's life is worth very little: by 30 min on dev-planet two foresters had taken about 4.4 kt while the swarm held 7.5 Mt (0.06%). The laser's fires out of sight burn plants to the sky (2000-3500 cells lit a run), which works against its own harvest; left as designed. How much plant matter there is on a body varies a lot by seed (439 to 2185 t in 20 min). No new life systems were built.

### abductor

**sheet**

kg 8 t, e 3000 MJ, build_s 45, keep 2, per_cutters 1500, after_min 4. Five lines, 11 levels, 96 t in all. Levels cost about a third of the forester's because animals are worth little: two abductors take about 6 t a minute. Palps: Long palps (2 t, reach x1.4), Lashing palps (7 t, reach x1.4, chase range x1.3). Legs: Sprinting legs (3 t, chase and stride x1.3), Hunting gait (9 t, chase and stride x1.3, flight x1.4). Stasis: Bigger sacs (2.5 t, sacs x1.5, couriers x1.25), Deep stasis (10 t, live catches worth x1.5), Living stores (30 t, x1.33). Laser (after Palps:1): Focused laser (3.5 t, range x1.3, recharge x0.75), Burst capacitors (12 t, recharge x0.7). Shell (after Legs:1): Chitin plates (4 t, hp x2, life x1.5), Ablative shell (13 t, the same again). Meta entries: 'abductor' (unlock, 50 cores, 7e8 kg, HULLS, order 140); 'abductor-elite' (120 cores, 2.1e9 kg, order 440); 'abductor-more' (+1 keep, 25 cores, 3e8 kg, growth 2, max 2); 'abductor-menagerie' (units.abductor.live_multiplier +0.25 a level, 30 cores, 3.5e8 kg, growth 2, max 3).

**useful rule**

Uses the director's reckoning in hulls.rs: Skills::useful(Abductor), meaning the body spec has [fauna] with herds_per_km > 0 (only dev-planet and dev-planet-earth-g), and fauna.animals not empty. On tutorial-0 with it switched on: identical run, 0 built.

**knobs**

abductor.rs abductor_spec() multiplies these by rmult: abductor_reach_m, abductor_chase_m, abductor_chase_speed, abductor_bag_kg, abductor_live_multiplier (also in credit_live), abductor_laser_m, abductor_laser_every_s, abductor_hp. Through walker_spec(Abductor), its legs, life and flight have their own keys: abductor_stride_speed, abductor_life_s, abductor_fly_speed, abductor_courier_speed. Elite is already applied through eco in tiers.rs.

**tests**

dev-planet, 15 min, both walkers on (final code): 2 abductors built at 4:45 and 5:56 (16 t, 6 GJ, never rebuilt). Animals 52.8 t: 45 caught alive (10.1 t), the rest burst by the laser, so about 3.3x the cost. Before the fly-instead-of-retire fix, 5-6 were built in 15 min (40-48 t) because they kept powering down. Abductor only, 20 min: unresearched, 58.9 t of animals, mined 2818 kt. Branch researched (the cheaper levels): 127.5 t of animals (2.2x; 139 caught alive, 28.5 t), mined 2010 kt; the core branches' third tier slipped from 582 s to 714 s, and some of the mined gap is noise. 30 min with both on: 160 t unresearched, 196 t researched. Elite with forester Elite, 15 min: 75.7 t (103 caught, 23.8 t) against 52.8 t Normal. The herds thin out under two researched abductors: 620 animals at the start, 124-345 left after 20-30 min, even with new herds coming in every 20 s.

**gaps closed**

1) Buildable and upgradable through the sheet. 2) Swarm-built abductors launch to the herd that scores best on animals within 200 m / (1 + flight s / 60), not the densest herd anywhere. The first take now comes about 1 min after it is built, against about 3 min before. 3) The same fold-and-fly in place of powering down and being rebuilt. All gated as for the forester; defaults unchanged.

**gaps open**

The animals are placeholders (Benjamin: life comes later). The whole dev-planet population is about 136 t, so no abductor can matter to the economy yet. About 75-80% of its take is laser bursts at 1x worth, not live catches, so the live_multiplier upgrades (Deep stasis, Living stores, Menagerie) only act on the small live share. hullrun's report doesn't show animals (see shared changes).

**roadblocks**

- Hull run-tree branches take their full research share even where the hull has no work. With the forester and abductor branches open (research.paths=0) on lifeless tutorial-0-1km, nothing was built, yet the core came at 21:51 against 18:36 (+17%), with 81 t more research spent on levels that do nothing. On dev-planet they push the core four branches' third tier back 2-5 min, and at 30 min the run had mined 5.5 Mt against 7.2 Mt. The weights-only plan gives every adopted hull branch weight 1 (economy.rs adopt_hulls). This will hit every hull whose work depends on the body (heat sink, siphon, Helios...).
- Life is economically negligible today: dev-planet's animals total about 136 t, and plants reachable by two foresters run 0.4-4.4 kt in 20-30 min against a swarm holding Mt. The walkers' late-ladder unlocks (45-50 cores, 6-7e8 kg) can't be earned back until life on planets lands. Expect the meta climb's ordering to want forester and abductor after life is real, or made cheaper.
- Run-to-run noise on dev-planet at 15-20 min is about ±25% of mined mass (seed offsets 0-2). Any single comparison of a small unit is meaningless; the economy test needs several seeds per verdict, or a measure of the unit's own take, as I used.
- Unlocking a hull mid-run on a small swarm is expensive: at minute 1-2 a 30 t forester is 300 cutters' worth and knocked the early swarm back by about a third. I used after_min = 4. A general rule (no specialist hull before the swarm holds N times its kg) may be better than per-sheet after_min.

**shared changes needed**

- research.rs or economy.rs adopt_hulls: give a hull's branch zero weight (out of reach) while the hull has no work on this body (Skills::useful false, or hull_useful never true), or until the first one has been built (hull_book.built > 0 or hull_count > 0). Without this, opening the life hulls' branches costs a lifeless run 17% of its core time.
- hulls.rs specialist_report(): add animals taken, e.g. ("animals t", (fauna.caught_kg + fauna.burst_kg)/1000) and ("animals alive", fauna.caught). The new pub fn Sim::walkers_taken_kg() in forester.rs returns (plants kg, animals kg) for hullrun or the report.
- platform.rs ~809 (unit view bag fill): uses eco bag_kg; it should use self.walker_spec(w.kind).bag_kg for foresters and self.abductor_spec().bag_kg for abductors, so a researched bag doesn't show over 100% full on screen. Visual only.
- Optional, hulls.rs: a hull's first build could wait until the swarm's mass is several times its kg (a general form of the after_min I set on both sheets).

**questions for benjamin**

- The forester's laser starts fires that burn plants out of sight; that matter is lost to the sky, the very plants the forester harvests. Keep it as the fun it was meant to be, or should fire become something you choose (a run-tree line) once plants are worth something?
- Swarm-built foresters and abductors now go to the nearest good stand or herd (a minute's flight halves a stand's worth), not the thickest anywhere on the body. That fits 'clears plants ahead of the cutters'. Is that what you want for them?
- About three quarters of what an abductor takes are animals burst by its laser (biomass), not caught alive, so the stasis and menagerie upgrades only touch a quarter of its take. Should the laser stay for spitters only, so live catches dominate?
- Today's animals and plants can't pay back late-ladder unlocks (45-50 core value). Hold the forester and abductor unlocks until life on planets is in, or keep them on the ladder at 130/140 as you ordered?

## The sheet check

HULL SHEET CHECK (data/hulls/*.toml only. No .rs files edited, nothing committed.)

1. LOADING: everything loads now. One real bug fixed.
- Build is clean: `CARGO_BUILD_JOBS=1 cargo build --release --bin hullrun --bin targets`.
- out/hullcheck.exe (a copy of hullrun) ran on tutorial-0-1km for 3 min with all 13 buildable sheets switched on, `:research` and then `:elite:research` (RAYON_NUM_THREADS=2). Both ran clean.
- `targets.exe --offers 1` ran, so Campaign::load accepts all 65 [[meta]] entries.
- I wrote a temporary check (now deleted): every meta upgrade bought at its max level, economy_overlay applied, then the starter economy loaded over both the pebble and tutorial-0 scenarios. Both load.
- My script check ((scratch) check.py) found:
  - no unknown keys in sheets, lines, levels or meta entries;
  - no duplicate meta keys, and every `after` points to a real upgrade;
  - every line `after = "Line:n"` names a line in its own branch that has at least n levels;
  - level kg and E never fall along a line;
  - every rig/specialist research key is read through knob() or rmult(). The forester and abductor keys are built with format!("{p}_{k}"), and I checked them by hand: all valid;
  - every set/economy path exists in the merged economy, or as a serde-default struct field (storage.*, research.kg_per_s and e_per_s, furnace.burn_kg_per_s).
- FIXED: the haulers sheet had no `elite` switch, but haulers-elite sets "hulls.haulers.elite" = 1. apply_overlay put it in as the integer 1, and loading the economy then failed ("invalid type: integer `1`, expected a boolean in hulls.haulers.elite"). So buying ELITE HAULERS would have broken the starter economy. I added `elite = false` to data/hulls/haulers.toml. Note that apply_overlay quietly creates any path that is missing, so a misspelt path never errors; the check script catches that.
- After all hulls are bought at max, nothing goes to zero or below. Lowest values: tiller 8 t built in 6 s; sapper 6 t with a 45 s order gap; helios 1.3 t and 660 E; maw 60 t built in 30 s.

2. COSTS: I changed the meta prices; build costs and research levels are left as they were.
- Unlock and Elite prices did not rise along the ladder:
  - express (order 50) cost 15 cores, cheaper than the tiller;
  - dowser (80) cost 60 cores and 1.2e9 kg, about twice its neighbours;
  - tender (100) cost 30 cores, below the heat sink's 35;
  - sapper's kg (1.5e8) was below the tiller's;
  - maw jumped 3x, from 50 to 150 cores (Elite 350 cores, 8e9 kg).
- New unlock prices: +5 cores a step (forester to abductor and the Maw step further), kg ≈ cores × 1e7, the Maw 2e9.
- New Elite prices: about 2.5x the unlock in cores and 3x in kg.
- Boost entries (keep +1, cheaper hull, and the like) scaled by the same factor as their hull's unlock, so each agent's ratios stay. Tiller and fracker boosts are unchanged.
- Build costs are left as each agent measured them. Their reasons are in their reports: express at 1 GJ (at 2.5 GJ the first one waited until minute 8), siphon at 1 GJ, helios at 2 t, maw at 10 GJ, tunneler at 20 GJ behind its 8,000-cutter gate.
- Research levels already rise along every line. Whole-branch costs run from 94 t (tender) to 860 t (tunneler). The tender, abductor and express branches are cheap on purpose (they add little).

3. THE UNITS NOW (build kg / E / build_s, keep / per_cutters, after_min; unlock cores and kg; Elite cores and kg):
| Unit (order) | Build | Keep | Unlock | Elite |
|---|---|---|---|---|
| tiller (20) | 20 t / 2 GJ / 30 s | 6, +1 per 150 cutters | 20 cores, 2e8 kg | 50, 6e8 |
| sapper (30) | 15 t / 6 GJ / 20 s | 2 (90 s order gap) | 25, 2.5e8 (was 20, 1.5e8) | 60, 7.5e8 (was 50, 6e8) |
| fracker (40) | 30 t / 6 GJ / 40 s | 2, per 2500 | 30, 3e8 | 75, 9e8 (was 90) |
| express (50) | 15 t / 1 GJ / 20 s | 2, per 2000 | 35, 3.5e8 (was 15, 1.5e8) | 90, 1.05e9 (was 45, 6e8) |
| accumulator (60) | POWER branch | - | 4 whole cores, 1e8 (not touched) | - |
| tunneler (70) | 60 t / 20 GJ / 60 s | 2, per 6000 | 40, 4e8 (was 30, 3e8) | 100, 1.2e9 (was 80, 1e9) |
| dowser (80) | 25 t / 5 GJ / 40 s | 2, per 3000 | 45, 4.5e8 (was 60, 1.2e9) | 110, 1.35e9 (was 180, 3.6e9) |
| heatsink (90) | 25 t / 6 GJ / 40 s | 2 | 50, 5e8 (was 35, 4e8) | 125, 1.5e9 (was 90, 1.2e9) |
| tender (100) | 12 t / 2 GJ / 20 s | 3, per 1500 | 55, 5.5e8 (was 30, 4e8) | 140, 1.65e9 (was 80, 1.4e9) |
| siphon (110) | 25 t / 1 GJ / 30 s | 2, after_min 5 | 60, 6e8 (was 35, 4.5e8) | 150, 1.8e9 (was 90, 1.4e9) |
| helios (120) | 2 t / 1 GJ / 20 s | 2, after_min 4 | 65, 6.5e8 (was 40, 5e8) | 165, 1.95e9 (was 100, 1.6e9) |
| forester (130) | 30 t / 6 GJ / 45 s | 2, per 1500, after_min 4 | 75, 7.5e8 (was 45, 6e8) | 190, 2.25e9 (was 110, 1.8e9) |
| abductor (140) | 8 t / 3 GJ / 45 s | 2, per 1500, after_min 4 | 85, 8.5e8 (was 50, 7e8) | 210, 2.55e9 (was 120, 2.1e9) |
| maw (150) | 150 t / 10 GJ / 90 s | 1 | 120, 2e9 (was 150, 3e9) | 300, 6e9 (was 350, 8e9) |

Boost prices now (cores, kg):
- sapper: bays 20/1.2e8, pair 30/2.5e8, lean 12/1e8
- express: more 30/2.3e8, early 25/1.9e8
- tunneler: pair 35/5e8, frame 25/2.5e8
- dowser: pack 30/3e8, lean 20/2.2e8
- heatsink: more 35/3.8e8, yield 30/2.5e8
- tender: more 35/3.4e8, cheap 25/2.1e8
- siphon: more 30/2.7e8, cheap 25/2e8
- helios: more 30/3.3e8, cheap 20/1.6e8
- forester: more 40/3.8e8, cheap 25/2.5e8, bags 35/3.1e8
- abductor: more 40/3.6e8, menagerie 50/4.3e8
- maw: herd 100/1.3e9, moulds 50/6.7e8
- tiller (15/1e8, 10/1e8) and fracker (20/2e8, 15/1.5e8): unchanged

STILL WRONG OR OPEN (not data fixes):
- The biggest one, reported by all seven agents: a hull's research branch draws budget from minute 0 even when no hull of that kind exists. research.rs level_applies falls through `_ => true`, and adopt_hulls gives every open branch weight 1. Measured on tutorial 0: core +0:37 to +3:15 with no hull built. Every unlock sets both `enabled` and `research`, so in the ladder test each unlock bought will slow the runs until this is fixed in code.
- Two kinds of meta currency are mixed. Early entries (cargo, haulers, furnace, accumulator, haulers-elite) cost whole cores (`core_n`); the hull ladder costs core value (`cores`). The ladder test will show whether 20-300 core value is reachable.
- Order clashes: tiller-pack (21) and tiller-moulds (22) share orders with the Forge's warp (21) and pulse (22). Harmless for loading, but the greedy buyer's ties break by list position.
- The helios research branch (317 t, levels of 10-90 t) is large for a 2 t unit that makes about 1% of the energy. Left as designed, because it pays only near hot stars; flagging it.
- Shared code fixes the agents asked for, untouched here:
  - slots.rs slot_lose never releases a lost cutter's booked cell. Real roadblock: it can leave the core untakeable.
  - fissure.rs divides by zero when a field is laid through the body's middle.
  - platform.rs saves map the tunneler's new aims (core, home) back to Hard.
  - hull_launch lands a hull at the busiest flock at launch, not where its useful rule found the work.
  - There is no per-source harm key for the fracker.
  - tutorial-1-2km and tutorial-2-3km never take their core.

Files changed: data\hulls\haulers.toml (elite switch), and the [[meta]] cores and kg in sapper, express, fracker, tunneler, dowser, heatsink, tender, siphon, helios, forester, abductor and maw .toml in the same folder. Check script: (scratch) check.py (run it with the repo path as its argument).
