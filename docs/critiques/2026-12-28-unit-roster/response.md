# Response: new drone types, the third tier, PROVISION (28 Dec 2026)

The revised roster is docs/design/unit-roster.md. Its units and nodes are in data/meta-tree.toml
as ideas. New evidence after the reviews: sets3.txt/sweep3.csv (a noise check on numbers that
are read, and the untried levers) and sets4.txt/sweep4.csv/summary4.txt (16 sets, each nine times
with ±1-2% perturbations, medians and spreads).

## Accuracy

1. PROVISION makes energy: **accepted.** BANKED CHARGE and CHARGED ARRIVAL are dropped. Energy goes
   as fuel (FUEL STORES, 2.2 E/kg, booked through the starter load). TITHE debits both kg and E
   for the levels it pre-pays. The arrival's 30,000 E `cache_e` is not in `starter_kg`. That is
   recorded as a fault to fix when PROVISION is built (it's today's code, not this proposal).
2. Eaten mass unbooked: **accepted.** It is a strain rule now: every kg is kept, packed into
   mineable walls, or sent home, with PHAGE as the model. SOWER is cut (it made matter on
   airless bodies). THE WORM carries its tunnel up its gut. THRALL is built from its catch's
   mass.
3. Gravity tug: **accepted.** SHEPHERD grapples and tows under the warp, which is ungraded and
   held to conservation. The moonlet is booked as a slice.
4. SLING runs backwards: **accepted.** Cut. Its stand-in (haulers 3x) measured nothing over nine
   runs (18.7, spread 17.7-19.9).
5. Conclusion 4 unsupported: **accepted.** It is removed. The doc says the factory isn't measured
   because tutorial 0 has none, and parts are made as needed. The seed slowdown: over nine runs
   10x seed gave 19.5 (17.7-20.0), inside the baseline's 18.2-19.8, so it is noise, not a
   slowdown. A factory scenario is still to do (the overlay can't add a bay; it needs a scenario
   file).
6. HARROW on rubble: **accepted.** It is now for stony, carbon-rich and metal bodies, with anchor
   tendrils. Basalt (hardness 4) is in the base harrow, and the elite reaches 5-6.
7. MAW energy: **accepted.** It saves machines, not energy; it draws at least the cutters' energy
   per kg.
8. CHAIN and QUAKE CALLER: **accepted.** CHAIN is chemical, with fuzes for nuclear. QUAKE CALLER
   is cut (the resonator).
9. Budgets: **accepted.** LEECH is capped at Carnot and has steam only with water. ALCHEMIST is
   cut, folded into Transmutation and Philosopher's maw. HYDRA halves the mass. THROAT draws at
   least g·h per kg.
10. Star distance: **accepted.** HELIOSTAT works it out from the body's temperature, using your
    figures.
11. Campaign seed: **accepted.** It is 300 t; corrected.
- Challenge (more rate machines as mass): **accepted.** STARTER RIGS, beside TITHE: the sweep
  says rates bind, and research draw is one of them.

## Cinematic

1. Four worms: **accepted.** One worm (THE WORM, lottery). MAW grinds sideways. FURROW WORM is
   now CREEP. LEVIATHAN is gone.
2. Copies of toybox weapons: **accepted.** SUN TRAP and QUAKE CALLER are cut. BURNING GLASS feeds
   the furnace, and ECHO maps rather than cracks.
3. Cables break the cellular swarm: **accepted.** The LIFT is a rope of couriers. TAPROOT and
   BUDDING are folded in.
4. Strains need a visible danger: **accepted.** It is a strain rule: within a minute, near the
   unit. Each strain now names one.
5. Danger on the payoff: **accepted.** Never the core: BLIGHT and THE WORM stop short of it.
6. The spectacle lever: **accepted** for `harrow_wake`, `dowse_wave` and `maw_spew`. `worm_heave`
   and `strain_flare` are noted for the build. `sling_arc` went with the sling. Looks are
   deferred to the director's design stage, unit by unit.
7. Rhythm: **accepted.** WEDGEROOT reads in stages. The rest is deferred to each unit's design.
8. ASSAYER: **accepted.** It becomes PULSE ORDER, a node.
9. PROVISION on screen: **accepted.** It is in the doc: a swollen colony, parts dropping as
   machines, a heavier swarm.
10. Strain born on screen: **accepted.** It is a strain rule.
- Challenge (one lift growing through the tiers): **accepted whole.**
- Questions for the director: deferred to the first unit's design stage.

## Performance

1. Parts rate untested: **accepted.** See accuracy 5.
2. Noise: **accepted.** It was re-run nine times per set. Fly 2x was -10% on one run and is noise
   over nine (-2%, spread 16.6-19.6). The effects that hold are in the doc's table.
3. Fly 2x overstates BROOD SHIP: **accepted.** It is noise anyway. The brood ship's case is
   reclaim, which isn't measured.
4. Per-cutter units: **accepted.** TENDER drains pooled wear. SURGEON, BROODMOTHER and THRALL
   are cohorts.
5. Terrain pipeline: **accepted.** HARROW and WEDGEROOT are region multipliers (no cell
   rewrites). THE WORM is queued over steps. A plan per unit comes at its build.
6. Big units' cost: **deferred.** It is measured per unit by the herd bench's method before
   building MAW, HELIOSTAT and SHEPHERD.
7. Replay: **accepted.** It is a strain rule.
8. Arrival fleet: **accepted.** Fuller ships, not more.
9. PHAGE: **accepted.** It is a slot flock.
- Challenge (units as overlays plus a place, drawn as pictures): **accepted** as the build rule.
- Still to measure: a factory body, the campaign bodies, a hauler's draw cost.

## Game flow

- Core-shrinking costs: **accepted** (see cinematic 5).
- Levers: loose-rock time (measured: 3x faster gave nothing on its own, 18.9; kept as an idea for
  pairing with the harrow); the hover (measured: 100 m gave nothing, 17.8, spread 17.0-20.3);
  starter load as a choice (accepted: TITHE); taming (accepted: a strain rule); suiting the body
  (accepted, below); reclaim share (accepted, BROOD); the lift's throughput as a flow (accepted).
- Hook, partly softened ground: **accepted**, before WEDGEROOT.
- Hook, "works here" as data: **accepted.** Each unit gets a fit worked out from the body
  (gravity, star distance, hardness, size), read by the run tree and the survey card. Recorded
  in upgrade-ideas.md's hooks.
- Hook, lottery weights: **accepted.** Recorded in the hooks.
- Repeats: **accepted.** Merged: PULSE ORDER (Assay and Pulse draw order); FUEL STORES replaces
  CHARGED ARRIVAL; BANKED CHARGE is dropped (Charge goes home and DARK BATTERY stay in the ledger
  as they were); ALCHEMIST into Transmutation; TAPROOT and BUDDING into the LIFT.
- SLING: **accepted**, cut.
- The table hides slowdowns / noise floor: **accepted.** Re-run (see performance 2).
- Research rate untried: **accepted** and measured: 2x -6% (one run), 4x -10% over nine runs. That
  is TITHE's case.
- Ideas (TITHE, MUTATE, Rubble economy, Herd of moons, GATEMOUTH HOME, +10% loose): copied to
  upgrade-ideas.md. TITHE, Herd of moons (in SHEPHERD) and GATEMOUTH HOME are in the roster.

## Disagreements for Benjamin

None between critics that the grade doesn't settle. One rule pulls against another:
art-style.md §3 allows sagging sinew cables on a machine, and the 13 Dec ruling says nothing
reaches from the mother swarm as one thing. The LIFT follows the 13 Dec ruling.

## After: the tiers named (28 Dec)

Benjamin: "the verbage for higher tier units will be Normal, Elite, and Overclocked. OC Units behave erratically as you
outlined." STRAIN, the working name in the proposal and the reviews above, is now Overclocked (OC) in
docs/design/unit-roster.md, docs/design/upgrade-ideas.md and data/meta-tree.toml (nodes "OC <UNIT>"; each overclock
keeps its own name, CREEP, THROAT ...). The reviews keep their words.
