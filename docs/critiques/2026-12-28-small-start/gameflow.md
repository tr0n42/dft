## Game-flow critic: a small start and remote sites (RETURN TO SWARM)

**Leverage:** rich. The pebble ladder makes the meta tree the early game, and sites make every body a lever that keeps paying. But four missing hooks decide whether it works: units can't be unlocked through the overlay, a run with one branch gives no choice, the site's rate is measured in the wrong window, and the departure gate is placed wrong.

**Theme:** Sites are the mandate you can see: a found world is never left. The star map goes dark one body at a time. As written, though, a remnant only eats at a fixed rate and then stops. It should replicate and move on.

### Levers found
1. **Cutters fly their own loads home** (meta, HULLS head > HAULERS; run, Cutters > Flight/Reach). Today every load goes to a hauler (src/units/cutter.rs:394-405), and the reach is hard-coded at 800 m (:78). A direct trip costs about 2 × lift ÷ cutter speed per load. The hauler unlock is therefore worth more on each bigger rung, but only if the mother swarm's altitude grows with the body; today it is a fixed 150 m (tutorial-0.toml `mother_alt_m`). What the player sees: streams of cutters climbing to the sky give way to hauler shuttles.
2. **Rung size** (meta, VOYAGE > BIGGER BODIES, which already exists in data/meta-tree.toml). Offers are one fixed band of 380-760 m (data/campaign.toml:122). Ladder: 50, 100, 150, 250, 400 m.
3. **The mother swarm's store as the run's budget** (meta, PROVISION > FUEL STORES; run, Swarm > Grid). With no energy producer, 30-50k E is a fixed purse that research and cutters both draw on. Ladder: +25% a tier. The mother swarm's organs visibly thin as it drains.
4. **Remnant share, site efficiency, site count**: as proposed (OUTPOSTS).
5. **Transit loss.** Use the existing `pulse_share(ly)` (src/master.rs:449-453), not a new 10%. Then PULSE LENS, PULSE ORDER and TIGHT PULSE also pay off for sites.
6. **The offline window**, in hours (rate and length). Cookie Clicker's Twin Gates starts offline production at 5% for about an hour, and later upgrades raise both.

### Wouldn't it be cool if...
- **In-run:** The first pebble gets a **Swarm** branch with Descent (the mother swarm hovers lower). On a pebble the lift is nearly the whole trip, so Descent finally pays; on the 1 km rock it measured no effect (docs/design/upgrade-ideas.md:76). Late in a run, a **Remnant brood** line breeds long-lived cutters for the site, so leaving one costs this run less.
- **Meta:** **SITE DOCTRINE**: the remnant's make-up set by priority weights (cutters, haulers, weapons), like Universal Paperclips' probe trust split. **GARRISON**: weapons left with a remnant. Defences only delay, so an unarmed remnant can be held off for good and the site shows HELD. **HEART WATCH**: a site never takes a Heart, but when it bares one it calls the swarm back, a short active run to claim it. Idle play then feeds active play.
- **Lottery:** +10% site efficiency (small). **Remnant brood** (new behaviour): the site puts a share of what it eats back into machines, so its rate climbs on an S-curve until the body runs out. **Spore drift** (game changer): a finished site pulses its remnant to the nearest uneaten body on the map, pays that pulse and starts again. The sector goes quiet on its own.

### Hooks missing now
1. [major] **Unlocking a unit through meta.** `apply_overlay` only adds to or sets numbers (master.rs:600-633). `units.game_deploys` is a list (data/economy.toml:456). Run branches are fixed tables in each scenario file (data/scenarios/tutorial-0.toml:134-212), and `research_paths` takes the first N in file order (src/units/research.rs:88-92). HAULERS as the first unlock needs an on/off number per unit and per branch, readable through the overlay, that also hides a locked branch. Every later unlock depends on it.
2. [major] **A run with one branch has no choice.** A branch's share is split evenly over its lines (research.rs:11-12), and weights exist only per branch. With cutters alone the player decides nothing, which contradicts the proposal's "one decision is real". Fix it with weights per line, or a second branch: Benjamin's own first asteroid had Cutter, Hauler and Swarm (docs/design/upgrade-flow.md:12-14).
3. [major] **The site's rate is measured in the worst window.** The core finale is limited by peeling its surface (docs/design/tutorial-0.md:62-63), and pace falls as the rock shrinks (:84). The proposal's own gate (leave only after the core) guarantees that window. Also, RunReport keeps no rate over time (master.rs:181-232). Instead, run the calibrated estimate in src/targets.rs (`eta`; data/campaign.toml:131-138) on the remaining body, times the remnant's share times site efficiency.
4. [major] **The gate after the core contradicts SITE CORE**, and Benjamin's "passive income from planets as they're consumed". Gate on share eaten instead, and make the core the site's finale (samples only, as with CORE SALVAGE).
5. [minor] **Which clock.** The stardate is cosmetic by ruling (campaign.toml:33), so sites run on play seconds. Master holds only one `away` (master.rs:346): it needs a list of sites, each with a real-time stamp (`ended` already exists, :516). It also needs an end-of-site rule: the remnant's machines come home as mass, since nothing vanishes.
6. [minor] **The arrival assumes a cargo ship comes first** (src/units/arrival.rs:27-28). The estimate's fixed 450 s ramp and its fit on 389-752 m bodies (campaign.toml:131-138) can't price a 3-minute run.
7. [minor, defers to accuracy] **The pebble's mass.** 120-165 kt is the whole sphere. The game counts a slice: the 1 km rock is about 2 Mt (tutorial-0.md:48), so a 50 m pebble holds about 5 kt. Its few-metre core would be worth about 2 under today's mass × rung pricing (a 10 kt core is worth about 100, :49). "One unlock from run one" only works with samples paid as a fixed count (docs/design/meta-tree.md:252).

### Combos and trade-offs
- **The first real meta choice:** HAULERS against PROVISION's start with more energy (Benjamin, 28 Dec, the base branch).
- **The hauler trap.** Unlocking haulers pays, but their run branch doesn't: fleet size follows flocks, so every best plan leaves haulers at 0 (tutorial-0.md:189-194, 223). Fix that before haulers become unlock #1, or the second branch to appear is a dead one.
- **EARLY LAUNCH comes fifth** in the proposal, but it is meant to be one of the first unlocks (meta-tree.md:187). With a store that only drains, runs 1-2 can soft-lock. Move it up, or size the store so the core is always reached.
- **Sites only pay on bodies that take hours**, and pebbles take minutes. Pair RETURN TO SWARM with BIGGER BODIES.
- **A remnant is mass not brought home** (the exit breaks machines down into mass, src/units/exit.rs). REMNANT SHARE trades this run's haul for hours of income, a real decision at departure. MORE SITES competes with MORE PATHS for the same samples.
- **Overlap with existing ideas.** TAPPED WORLDS (lottery, POWER 5) is a power trickle home, but energy doesn't cross the pulse (upgrade-ideas.md:203) and power is a rate plus a store (20 Dec). So sites ship mass only. Recast TAPPED WORLDS and SPORE PULSE as site upgrades.

### Confidence
Medium-high on the hooks: I read the code. Medium on pacing: nothing has been measured on a pebble yet, and the ladder's timings need the tutorial tool.

Sources: [Cookie Clicker wiki, Prestige](https://cookieclicker.wiki.gg/wiki/Prestige); [Ascension guide](https://cookieclicker.wiki.gg/wiki/Ascension_guide); [fdaytalk guide](https://www.fdaytalk.com/cookie-clicker-ascension-guide/)
