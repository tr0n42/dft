## Game-flow critic: the 100-hour playthrough (meta tree, run tree, offers, galaxy reset, lottery, AI players)

**Leverage:** rich. 73 nodes, 12 capstones, offers, a reset and a lottery all drive one fast model. But the model doesn't include the in-run priority choice, and the capstones and lottery reduce to flat multipliers.

**Theme:** The core loop is on theme. The galaxy bonus grows with the largest body eaten (src/progression/play.rs:425-427), and the win is eating a world. But the two best specialists are bookkeeping branches: in the rerun specialist summaries (seed 1), MATTER wins at 71.8 h and HOARD at 72.2 h. The eating branches trail: DEPTH 83 h, SWARM 90 h, BROOD 93 h. The hunt is missing: bodies have no richness and no Hearts (play.rs:107-110).

### Levers found
1. **Priority picks / paths** (meta, KNOWLEDGE > MORE PATHS; run tree): this is Benjamin's main active choice. More picks should mean more branches getting a lion's share, which the player sees as more machines refitting at once. It is inert in the model; see hook 1. Tier ladder: 1 pick of 3, then 2 of 5, then 3 of 8.
2. **Reach (depth)** (meta DEPTH; in-run tunnelers): this is the late game's lever (depth-x2 wins at 71 h against 89 h). The player sees shafts lengthen and the core come sooner (core_share). Tiers: BORE LATTICE, then SHAFT CREWS levels, then the class gates.
3. **THE HERD** (meta POWER): the only way off the asteroid plateau. In engaged-1.txt, bodies stay at 0.7-2.8 km asteroids from 19 h to 41 h, and the first planetoid comes right after THE HERD (41.35 h). The player would see Accumulators multiplying with the swarm.
4. **Survey offers** (meta VOYAGE; progression.toml:55-63): the easy, step and bold bands and the bold offer's harder rock.
5. **Galaxy carry-over** (meta at the reset; progression.toml:138-142): bonus_per_decade, start_mult and keep_known.
6. **Capstone points** (meta; progression.toml:126-129): four points from twelve capstones.
7. **Home time** (progression.toml:24-25): 534 home visits × 75 s is about 11 of the engaged player's 89 h. That is most of cruise's 10-hour lead.
8. **Meta price** (TRANSMUTATION, price x0.6, progression.toml:829): a multiplier on everything the tree sells.

### Wouldn't it be cool if...
- **In-run:** every fifth level of a branch were a **molt**. The units' look changes and they gain a small behaviour; for example, TUNNELERS level 10 sinks one shaft to the core and core_share drops for that run. Late runs reach 20-26 levels a branch (engaged-1.txt, last run), and all of those are invisible ×1.04 steps today. Molts give those levels breakpoints worth aiming priority at, like Cookie Clicker's building-count upgrades. It would build on `Bind` (run.rs:177): the swarm shows what binds it (energy, stock or reach), so a priority pick is an informed choice.
- **Meta:**
  - **ROVING** (VOYAGE, after THE FREIGHTER): the swarm goes straight from one body to the next for N runs. The freighter carries the haul home, and home is visited every N bodies. Consumption never pauses.
  - **Capstones as doctrines in opposed pairs**: HOLLOW WORLDS (inside-out, core first) against LOCUST TIDE (outside-in). Taking one closes the other for the galaxy. Today both are in all 12 specialists' capstone sets.
  - **INSTINCTS** (KNOWLEDGE): cruise stays free, but the AI modules' foresight is bought. The advisor looks two purchases ahead, and the survey picker learns bold picks. That would give KNOWLEDGE a purpose; its specialist is the slowest, at 110.5 h.
  - **Galaxy character**: each new galaxy is young (soft, small bodies), old (dense giants) or Heart-thick. This is the planet mutators idea (upgrade-ideas.md:137) at galaxy scale, so the reset becomes a choice.
- **Lottery:**
  - *+x%:* +10% depth, because depth is the late lever.
  - *New behaviour:* **Scent**: one survey card each visit always holds a Heart. This is the detection path.
  - *Game changers:* **Unbroken swarm**: the next run lands with a share of the last run's swarm instead of the starter swarm (x0 = k × the last run's X), so replication carries across bodies. Or **Memory of the dark**: one lottery win survives the galaxy reset. That answers open question 2.

### Hooks missing now
1. [major] **Priority shares and paths aren't modelled.** run.rs:133-153 buys one level at a time from a single pool. `cands.truncate(paths)` is followed by taking `cands[0]`, so paths changes nothing. That leaves MORE PATHS (progression.toml:834-842) and HIVE MIND's +3 paths (:879-885) inert. HIVE MIND's research ×1.5 is also clipped by `s.research.min(0.9)` (run.rs:123), because research is already 0.90 by run 201 (engaged-1.txt:496). The game splits research by weights (src/units/research.rs:13-25). Split the model's pool the same way, so the 100-hour curve prices the choice Benjamin called "first and foremost".
2. [major] **Bodies carry no richness, core kind or Hearts** (play.rs:107-110). DEEP SURVEY only narrows the time estimate (progression.toml:417), and HEARTSEEKER is a plain core-value multiplier. The detection path (23 Dec) has nothing to act on. Add a per-offer richness and Heart chance now; bolted on after tuning, it would rebalance all 100 hours.
3. [minor] **The lottery is one scalar** on mining and income (mod.rs:370-371, run.rs:105-106). Every spinner ends at 17-19% off, so runs don't differ. Keep prizes as a table of named wins that use the nodes' effect syntax. Also, the base engaged player spins, so the roughly 90-hour target is tuned with the lottery on. The 30 Dec ruling says nothing may depend on it.
4. [minor] **Capstones follow reach order, not choice.** shop() buys a point whenever any capstone is waiting (play.rs:307-315). Add an `excludes` field and a rule-changing effect kind.
5. [minor] **Home time is a constant** (progression.toml:24-25). Make it a stat so ROVING and INSTINCTS can act on it.

### Combos and trade-offs
- In the late game, time goes with radius over (mining × depth × cover), so SWARM, DEPTH and TENDING/MACHINES multiply. Before THE HERD, energy binds instead, and seven specialists make their first planetoid at the same 43.1 h. **Half the game, the branch choice doesn't matter.** Specialisation only starts at stage 3; the design should say so, or open branch nodes earlier.
- TRANSMUTATION's price cut multiplies every branch, which is why MATTER is the best specialist. That dominates the trade-off. Cap it, or tie it to something consumed (the Forge eats a share of the haul).
- The lottery and capstone points compete for cores; that is a healthy trade-off (the gambler wins at 109 h, the engaged player at 90 h).
- The AI beats every player profile: cruise 80 h, engaged 90, optimizer 88. Leave room for human judgement to win, for example by keeping the AI myopic about bold picks.
- The hull line from TUNNELER (21.3 h) to HELIOS (32.2 h) lands in the flattest stretch. Each of those hulls could open an offer type (a cored asteroid, a molten planetoid), so the 40 hours of asteroids climb in steps.
- The casual player (safe picks) finishes behind the hands-off one (186 h against 159 h): playing safe is a trap that's worse than making no choices at all.

### Confidence
Medium. This review rests on the code, data/progression.toml, out/levers/base/engaged-1.txt and the specialist summaries that were rewritten at 19:07-19:08 while I read.
- **The lever table is out of date.** Its lever rows (files from 18:32-18:44) were run under an older capstone rule: every row shows THE ARK, UNDYING and FOUNDRY WORLD, against LOCUST TIDE, HOLLOW WORLDS and THE ARK in base/summary.txt. Its specialist table (71-189 h) doesn't match the rerun (72-110 h), so its deltas aren't measured against a matching base.
- **I couldn't read the player profiles.** out/levers/profiles/ was deleted during the rerun, so the profile numbers above come from docs/economy/levers-2026-12-31.md.
