## Game-flow critic: the home base between runs, and the loop around it

**Leverage:** rich. Every number on the trip screen and on a target card could be a lever. But as proposed, three of the four working Forge upgrades only change information or flavour (warp, survey accuracy, survey breadth). Nothing yet compounds from one run to the next.

**Theme:** Bringing the haul home and seeing the megacity grow is replication you can see, so that part is on theme. Two parts aren't yet:
- The pulse is the loudest thing the swarm does, and the proposal gives it no silence angle.
- The two cards the player doesn't pick are thrown away. A swarm whose mandate is consumption should never pass up a meal for good.

### Levers found
1. **Pulse mass share** (meta Forge; lottery +x%): 10%, 7%, 5%, 3%. On screen, a smaller pulse flash and a bigger tally on arrival home. A better rule: the swarm's energy pays the pulse first and mass covers the rest. Today the energy left at the end is simply thrown away (exit.rs:261-262), so this rule gives the end of a run a reason to bank energy.
2. **Warp factor** (meta): speed = warp³ × c (proposal:57). The trip is always 8 s, so warp only changes the stardate. It is an empty lever until the years passed feed something (hook 3).
3. **Distance** (card): 0.08-0.6 LY (proposal:77), and it costs nothing. It should scale the pulse cost and the years, so a distant card has to offer more to be worth it.
4. **Starter swarm size** (meta, the main compounding lever): the seed is 300 t (tutorial-0.toml:26) against a haul of about 1,800 kt, which is 0.02%. Master mass buys nothing that changes the next run. A ladder: seed 300 t, 1 kt, 3 kt; `start_harvesters` 60, 120, 240 (tutorial-0.toml:70). On screen, a thicker arrival stream. Seed Mass is already worked out at departure (exit.rs:267) and then dropped (game-design-plan.md:376 makes it the prestige payout).
5. **Research paths and steps** (meta): both are already data (`paths = 4`, `steps = 10`, tutorial-0.toml:120-121). A Forge tier can raise them today: 10, 20, then 100 steps. This changes how a run plays, not just how fast it goes.
6. **Survey tiers** (meta): accuracy, breadth, and a third, **core reading**. The card leaves out the run's prize. Cores vary in purity (0.86-0.99, cores.rs:81), and value = mass × value_per_t × purity (prize.rs:46). Tiers: kind only, then kind and size, then purity as a range.
7. **Cards** (meta): 3, 4, then 5 offered; one reroll a visit; one card held over for later.
8. **Grade** (meta reading): make it multiply the reward (core value, lottery spins). Otherwise everyone takes the F card.
9. **Megacity growth** (visual): new districts at milestones of mass and runs; each core taken set in the city as a reliquary (the Hearts collection, game-design-plan.md:388).

### Wouldn't it be cool if...
- **In-run:** *Pulse capacitors* (Swarm > Grid, late): once the core is below 25%, energy over the cap is banked into the pulse. Raising the energy branch's weight near the end then trades growth now for mass kept.
- **In-run:** *Departure drill* (Swarm > Exit): `recall_s`, `scrap_s` and `depart_s` shrink (tutorial-0.toml:40-42). The fleet files out tighter and faster.
- **Meta:** *Bounties*. Forge costs name specific elements (Ni, Co, S) on top of mass. The card's "uncommon elements" list then becomes the reason to pick a body, and survey breadth earns its place.
- **Meta:** swap survey breadth in the first four for **Brood seed** (lever 4) or **a fifth path** (lever 5). Then one early purchase visibly changes the next run.
- **Lottery, small:** +5% of the haul survives the pulse.
- **Lottery, new behaviour:** *Spore pulse*. The return pulse throws spores at the two unchosen targets. When one comes round again, it starts partly eaten, more so the more years have passed. Years now ripen worlds, so slow warp has a payoff.
- **Lottery, game changer:** *Husk drive*. The pulse burns what is left of the body instead of the haul. The world goes to nothing, 100% consumed, and the haul comes home whole.
- **Lottery, game changer:** *Dark wake*. The pulse leaves no flash, so civilisations near the route never notice. This is the first silence stat between runs.

### Hooks missing now
1. [major] **Meta and lottery effects reach the sim only as a recorded economy overlay.** Right now the game's UI code writes the ledger (runtree.rs:78-98), and Master holds only `mass_kg` and `core_value` (master.rs:13-17). Keep open: Master records purchases and lottery wins, and one function compiles them into an `[economy]` overlay at the start of a run. Scenario options already work this way (tutorial-0.toml:8-10, 216+). Record it as the arrival is recorded, or replays break.
2. [major] **The haul by element.** RunRecord keeps only `haul_kg` (master.rs:26). Departure books recycled units into `self.mass` alone (exit.rs:116-119), while elements live in `stock.kg` (swarm.rs:893). The Hoard needs the per-element numbers, and so does spending special materials in the meta tree (upgrade-flow.md:33). Write the per-element stock into each RunRecord now, and decide which elements recycled hulls go back to.
3. [major] **Time and place as state.** Keep the stardate, the years passed and coordinates in Master, and have the target generator read them (spore ripening, civilisations rising over centuries, distance as a cost). The sky's `Spot::for_body` places each body from its own seed at r 5.5-10.5 and ignores the galaxy (galaxy.rs:105-114). Two bodies 0.1 LY apart get unrelated skies, and later galaxy-scale territory has nothing to stand on. Keep a home position, with targets placed as offsets from it.
4. [minor] **Card count, size range, distance range and "fleet strength (1 today)"** (proposal:74-83) should be data derived from meta state, not constants.
5. [minor] **Statistics recorded per run in the sim.** The counters exist: `burned`/`crushed` (swarm.rs:1139-1140), `starved` (:976), `deaths` and `harvesters_built` (:1061-1062), `brownout_ticks` (:1055). Copy them into RunRecord at Gone, so Archive milestones can later grant bonuses, not only display numbers.

### Combos and trade-offs
- The pulse paid with energy first, combined with the energy branch's weight near the end of a run, makes a real choice: grow now or keep the haul.
- Each card is a triangle of **time** (estimate), **distance** (pulse cost and years) and **prize** (core reading, grade multiplier). With three cards, no single corner should win every time.
- With spores in play, warp cuts both ways: fast trips keep the haul fresh, slow ones ripen the worlds you skipped.
- At the Forge, mass split between the seed, pulse efficiency and survey tiers starves the others, which is the trade-off you want. Bounties then tie the survey to which planet you pick.

### Confidence
Medium. It rests on the proposal, master.rs, exit.rs, prize.rs, cores.rs, runtree.rs, galaxy.rs, tutorial-0.toml and the design docs. There is no code or picture of the home base yet. The figures for seed against haul come from the tutorial's data and the proposal's ~1,800 kt.
