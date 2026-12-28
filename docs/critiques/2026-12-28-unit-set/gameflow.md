## Game-flow critic: the unit set (12 new units, Normal / Elite / Overclocked)

**Leverage:** rich in design, thin in hooks. Each unit reads 3 to 7 numbers (`world.tune.get("<kind>_<lever>")`, about 60 keys in all), so every run branch has real material. But no upgrade can reach any of them yet: rigs are free summons, and the numbers are code defaults, not data.

**Theme:** Mostly on mandate. Nearly every unit turns ground into food: the Tiller, Fracker, Dowser, Maw and Eater loosen or heap ground for the cutters; the Express, Phage and Shepherd turn it into credit; the Helios flock turns sunlight into energy. The Necromancer has the swarm eat its own dead. The hunt is the weak side. The Dowser is the set's only finder, and in the sim its sight does nothing (hook 3). Overclocked (OC) harm falls only on the swarm's own cutters (`rig_harm` → `slot_lose`, src/units/rigs.rs:452). That fits "barely tamed", and the wrecks are real scrap (src/units/slots.rs:1632), so the harm can be turned into consumption (see Combos).

Grade: invented device. Look, physics and frame cost go to the other critics.

### Levers found (default → rough tier ladder; what shows)

1. **TILLER, CLAWS** (in-run, MACHINES stage 1). `tiller_reach_m` 4 → 6 → 9 → 13 m: deeper ruts and longer claws. `tiller_rate` 14 cells/s, ×1.3 a tier: clumps fly more often. Hardest rock 6 / Elite 8 is **not a key** (src/units/rig_tiller.rs:34), though CLAWS names "rock hardness". Patience of 3-8 s at a spot (rig_tiller.rs:122) could become a "stubborn" lever: it stays on rich seams. Meta: Elite. Lottery: +x% reach.
2. **FRACKER, TENTACLES** (in-run, MACHINES 2). `fracker_tentacles` 6 → 8 → 10 → 12 (more arms on the spool), `fracker_reach_m` 40 → 55 → 75, `fracker_band_m` 3.5 → 4.5 → 6 (churn width), `fracker_depth_m` 20, `fracker_burrow_mps` 2.5, `fracker_hardest` 4, `fracker_spread_s` 6. Ground loosened scales as count × reach × band, so three sets compound almost cubically. Put them in one branch and let cost growth do the gating (23 Dec rule).
3. **EXPRESS, DISPATCH** (in-run, MACHINES 2). `express_loads_s` 12 → 18 → 27 → 40 (a thicker column), `express_spots` 2 → 3 → 4 (more funnels), `express_shift_m_s` 20, `express_reach_m` 140, `express_climb_m_s` 24. `express_e_per_t` 0.05 is the natural "energy reduction" lever.
4. **DOWSER, SOUNDING** (in-run, VOYAGE 3). `dowser_range_m` 320 → 450 → 640, `dowser_step_m` 30 (fog lifted per slam), `dowser_rate` 1.0, `dowser_loosen` 8 → 12 → 16, `dowser_hear_m` (3 × range, Elite). OC: `dowser_echo_m` 2500.
5. **TENDER, CARE** (in-run, MACHINES 3). `tender_ration_e` 1500 → 2250 → 3400 (bigger belly sacs, fewer trips up), `tender_mend_s` 3, `tender_cool` 0.25, `tender_reach_m` 70, `tender_hull_s` 15 (Elite, haulers). `tender_e_per_s` is the energy lever.
6. **SIPHON** (in-run). `siphon_rate` 12, `siphon_tank_t` 240 (abdomen size), `siphon_reach_m` 34, `siphon_depth_m` 60, `siphon_air_kg_s` 2000, `siphon_unload_s` 6. The Elite fixes the unload stall (rig_siphon.rs:101-102).
7. **HELIOS, MIRRORS** (in-run, POWER 4). `helios_kites` 60 → 90 → 135 → 200 (the murmuration visibly thickens), `helios_kite_e` 0.4, `helios_kite_cap` 12 (fewer dives), `helios_shadow` 0.35 (Elite), `helios_glass` (OC). All act on the energy delta, as the 20 Dec ruling wants.
8. **MAW, GULLET** (in-run, MACHINES 5). `maw_layer_m` 3 → 4 → 5.5, `maw_push_m_s` 6, `maw_power_cells` 60, `maw_passes` 6, `maw_strip_m` 300, `maw_thrift` 1.0 (energy). The blurb's "blade width" has no key and can't show in a cross-section; layer depth is the visible one.
9. **Lottery units** (each a lottery +x% target). Necromancer: `necromancer_reach_m` 160, `necromancer_weld_s` 1.2, `necromancer_energy_share` 0.6. Phage: `phage_radius_m` 16, `phage_rate` 30, `phage_walk_m` 14. Shepherd: `shepherd_radius_m` 7, clamped to 2-40 (rig_shepherd.rs:36); the slice's mass grows as r², so 7 → 10 → 14 → 20 m doubles it each step. `shepherd_cut_s` 8. Eater: `eater_speed_m_s` 4, `eater_length_m` 700, `eater_depth_m` 80.
10. **Tier levers** (meta and lottery). Elite pace ×1.25 (rigs.rs:352), and the OC surge pattern: 2-2.5× for 1-2 s, a 1 s stall, gaps of 4-15 s (rigs.rs:353-368). These are what TAMING and any "Elite +x%" lottery prize would act on.

### Wouldn't it be cool if...

- **In-run:**
  - **Shovelling** (CLAWS, last set): the Tiller's throws lean toward the nearest working flock. Rubble lands where cutters already are. Builds on the velocity `rig_throw` takes (rigs.rs:411).
  - **Aftershock** (SOUNDING): each slam's loosening grows with the slams at that spot (the count kept in `pts[25]`). A Dowser that stays put turns into a slow Fracker, so it trades sight against yield.
  - **Prepositioning** (DISPATCH, late): the stream waits where the *Fracker last fired*, before the queue builds. Reads `fracker` `d` (when it last fired).
  - **Taming** for every OC branch, as on record: first it shrinks the harm, then it *aims* the harm at defenders and fauna, not cutters. Destruction becomes the hunt.
- **Meta:**
  - **Doctrine**: one node per kind that sets where a rig goes. The Dowser goes to uncharted frontier, the Shepherd to the richest disc, the Tender to the most-worn flock, the Express to the fastest-growing queue. This changes how the swarm plays, not only how fast.
  - **Assay halter** (Shepherd): it cuts its sphere where the disc holds most of an element the Forge is pricing (forge-prices, 23 Dec). The 1:1 cash-in becomes a targeted buy.
  - **Seismic census** (Dowser line, Elite+): what the Dowser hears on this body raises the odds the next survey offers a Heart or a rich body. This is the 23 Dec detection path ending in "choosing what a target holds".
- **Lottery:**
  - *+x%*: +15% `fracker_band_m`; +1 `express_spots`; +25% `helios_kites`; +1 Shepherd charge a run.
  - *New behaviour*: **Carrion**. Cutters an OC unit kills fall as wrecks (slots.rs:1632), and a Tender nearby re-welds them at a share of a cutter's energy. The self-harm loops back into the swarm.
  - *Game changers*:
    - **Gravid**: at the end of its length, the Eater of Worlds splits into two worms of half its length, each splitting again while energy lasts. Replication without end, the mandate made literal.
    - **Budding hive**: a full Phage splits into two before it walks on.
    - **Swarming sun**: Helios kites are carried home as mass and keep a ring at the master swarm, landing with every run. This is legal under the pulse rule: machines cross the pulse, energy doesn't.

### Hooks missing now

1. [major] **No economy path for any rig.** `spawn_rig` is "made at once and free" (src/units/rigs.rs:227-259). Its only callers are the recorded summon input (src/replay.rs:313, game/src/sim.rs:985-989). There is no mass or energy cost, no build, no per-run count, no cost growth. Count, "fewer parts" and the whole cost-gated run tree (23 Dec) have nothing to attach to. Keep open: a production entry per kind (cost in kg and E, growth per extra unit) and a per-run count on `Units`.
2. [major] **The levers are dev-slider reads, not progression data.** None of the about 60 rig keys is in data/tune.toml, data/levers.toml (whose `unit` list stops at the abductor, data/levers.toml:13-14) or data/economy.toml. Cutters go through `CutterLevers`; rigs read `world.tune` with literal defaults. A run tree writing into the live tuning file would mix dev sliders with save state. Keep open: one `RigLevers` table per kind in economy.toml (recorded like "meta"), and levers.toml rows with `part`/`shows`/`per_tier`.
3. [major] **The Dowser's sight never reaches the sim.** Its charting is drawn by the screen alone (game/src/fog.rs:507 via game/src/rigs.rs:208). The sim's survey (src/swarm.rs:2754 `surveyed_whole`, `zones_opened` at :1097, the 25 km cut at data/economy.toml:22) never hears it. The Elite's Heart sets only `pts[26]` for drawing (src/units/rig_dowser.rs:218-227). So on exactly the bodies it is placed for (past 25 km), it opens no dig face, guides no tunneler and finds nothing. The set's only hunter is decoration. Keep open: charted cells open survey zones and frontier in the sim, and "heard" becomes sim state that tunnelers and target offers can read.
4. [major] **TAMING has nothing to turn down.** OC harm radii and counts are literals at each call: rig_tiller.rs:106 (6 m, 4), rig_fracker.rs:339/342, rig_dowser.rs:187 (24/50 m), rig_helios.rs:199, rig_maw.rs:197, rig_siphon.rs:309, rig_tender.rs:206, plus the surge constants at rigs.rs:356-366. And no TAMING node exists in data/meta-tree.toml (grep), though docs/design/unit-roster.md ("Three tiers") says every OC branch ends in it. Keep open: one `oc_hazard` factor per kind that scales radius, count and surge odds.
5. [minor] **Tier effects are code, and they double-dip.** Elite pace ×1.25 (rigs.rs:352) stacks on per-file Elite multipliers, so the Tender's mend is ×1.56 (rig_tender.rs:44). Others: Tiller hardness 6/8 (rig_tiller.rs:34), Fracker +2/×1.6/+2 (rig_fracker.rs:59-62), Express OC ×3/×4 (rig_express.rs:43,48), Dowser ×1.5 (rig_dowser.rs:43). "Elite as a breakthrough" and "Elite +x%" lottery prizes need tier rows in data.
6. [minor] **Where a rig goes ignores its kind** (`rig_site(_k)`, rigs.rs:263). Every rig lands over the busiest flock. That is the most-charted ground (wrong for the Dowser) and not the richest disc (wrong for the Shepherd). The Doctrine idea needs a per-kind site rule.
7. [minor] **Rigs have no health** (struct at rigs.rs:138-172). Durability, the first of the three shared levers (15 Dec), has nothing to act on, and defences can't delay a rig (23 Dec: "defences only delay").
8. [minor] **Six rigs draw no energy**: tiller, fracker, dowser, phage, shepherd, eater (no spend call in their files). Yet the Maw pays a cutter's cost per cell broken (rig_maw.rs:18-22). Energy reduction, the third shared lever, has nothing to cut, and the Helios flock has fewer consumers to answer.
9. [minor] **Use counts aren't tracked.** The Shepherd's single use and the Eater's "once a run" are prose. Nothing counts them, which blocks a "charges" lever.
10. [minor] The Express Elite's cargo-ship climb tests `tier == Tier::Elite` (rig_express.rs:104), so OC loses it. Every other file has OC inherit Elite (`tier != Normal`).
11. [minor] Run-branch blurbs name levers with no key: GULLET "blade width", SOUNDING "depth", CARE "salvage", MIRRORS "tracking" (data/meta-tree.toml, nodes gullet/sounding/care/mirrors). Key them or reword the blurbs.

### Combos and trade-offs

- **Looseners × carriers** is the set's spine. The roster's own sweep measured cutting 4× alone at -20%, and with fast loading -33% (unit-roster.md table). A pick on TENTACLES or CLAWS starves DISPATCH, and the player can *see* it: the Express already reads `SlotFlock::waiting` (rig_express.rs:63). Show that queue as the cue to switch priority. That is the idler's choice working as intended.
- **Fracker × Tiller × Dowser × Maw** all make the same thing, loose rubble. Without "Rubble economy" or "Scoops" (both on record), their branches compete for one cutter pickup rate and saturate. The cutters' pickup speed is the shared multiplier.
- **OC × Necromancer (or Carrion)**: OC kills leave wrecks; the Necromancer raises them for energy. Owning both makes TAMING less needed: output or safety, a real meta trade.
- **Shepherd × PULSE LENS**: the Shepherd's 1:1 is worth most when the pulse burns most, so every Lens level cheapens it. The two are a fork in meta spending, not a stack.
- **Energy**: the Express, Tender and Maw draw from the store, the Helios flock and BURNING GLASS feed it. A Maw run on a dim world without MIRRORS starves (state 3 at rig_maw.rs:22). The cross-branch tension Benjamin asked for on 15 Dec holds, but only if hook 8 gives the other six a draw.

### Confidence

Medium-high on what exists: from reading src/units/rigs.rs, every rig_<kind>.rs, data/meta-tree.toml, data/levers.toml, and greps of tune.toml and economy.toml. I did not view the films; I leave look and motion to the other critics. Ladder numbers are proposals, not measurements.
