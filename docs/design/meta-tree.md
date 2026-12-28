# The meta tree: every upgrade we've talked about, sorted

Benjamin, 23 Dec 2026: "run the game flow critic or director through all of our previous
communications to pick out and determine regular upgrades from Meta upgrades for everything that
we talked about ... Put the Meta tree fully visible for now and what we will help figure out is
where along our journey between these rounds we can make the most impact with these Meta
upgrades ... I just want to see an overview of all the items in game, so we can discuss them one
by one".

The data is **data/meta-tree.toml**: 222 nodes (56 added on 28 Dec: the PROVISION branch, the drone roster proposal and the TILLER, docs/design/unit-roster.md; the counts below are from 23 Dec), one per item, each with its tree, branch, stage,
what it follows, its state, a blurb and its source. The game-flow critic sorted them from
Benjamin's messages in every session since 30 Nov (only his own words, extracted from the
transcripts), docs/design/ (upgrade-flow, upgrade-ideas, home-base, tutorial-0, ground-units,
energy, swarm-production, element-abundance, flora, game-design-plan), docs/destructive-toybox.md,
docs/claude-memory/, the taste files and the data (economy.toml, campaign.toml,
scenarios/tutorial-0.toml, levers.toml, cores.toml). Nothing here can be bought yet. It is a map
to talk over.

## The counts

| | Run | Meta | Lottery | All |
|---|---|---|---|---|
| Nodes | 54 | 88 | 24 | 166 |
| Built | 18 | 7 | 0 | 25 |
| Partly | 21 | 35 | 1 | 57 |
| Idea | 15 | 46 | 23 | 84 |

By branch: SWARM 21, HULLS 8, ORBITAL 11, MACHINES 27, WEAPONS 14, POWER 41, MATTER 13, VOYAGE 18, KNOWLEDGE 13.
By stage: 1: 32, 2: 40, 3: 37, 4: 27, 5: 16, 6: 14.

"Partly" means the thing exists but the upgrade doesn't: the unit is in the sim but not deployed
in the game (sapper, tunneler, heat sink, forester, abductor: `units.game_deploys = []`), or the
lever is in the code with no run upgrade (cutter health, reach, thrift), or the hook is built and
nothing drives it yet (the body `bias`, `research.paths`, `research.steps`).

## How run and meta were split

The rule is Benjamin's (15 Dec, docs/design/upgrade-flow.md):

- **Run** is numbers. Capacity, rates, caps, costs, a unit's levers. Reset every round, researched
  all at once by priority share. If it's "+x% to something a unit already does", it is run.
- **Meta** unlocks things. A unit, a device, a weapon, a feature, a new kind of choice, or
  something that decides how the run tree is played (more paths, finer shares). It
  is linear, paid at the Forge with core samples and elements, and permanent. "It does things like
  unlocks the Sapper and then the nuclear sapper."
- **Lottery** is permanent and passive, from a small +x% to a lever ("permanently upgrade our
  swarm right off the bat"), through new behaviour, to tech that changes the game.

So every unit appears twice: its meta node unlocks it (SAPPER), and its run nodes give the
numbers once it's there (CHARGE, SAPPER CREWS). A run branch for a unit shows in the run tree
only after its meta unlock; the `after` lines say which.

Edge cases, decided this way (each is an open question below):

- **The run tree's own shape is meta.** More paths, finer shares, research draw and game speed
  change how a round is played, not what a unit does.
- **The Accumulator's devices are meta, their tuning is run.** Each device (fission, fusion,
  antimatter, black hole) is a new machine with new behaviour. Throat, refinement, export pods,
  containment and accretion are its numbers.
- **Cell density is meta (decided, Benjamin 23 Dec).** "Cell density is a meta upgrade. It
  permanently unlocks better energy tiers for every run after that. These are major upgrades and
  won't be easy to move to." Four tiers, each a node of its own in a line: **fission cells**
  (stage 3), **fusion cells** (4), **antimatter cells** (5), **singularity cells** (6). Each
  holds twice the last in the same tank (data/economy.toml `density_mult`) and is priced as a
  major step. Not built yet: today `cell density` is an in-run upgrade in data/economy.toml
  (`[[upgrade]]`, four levels, reset each round). It moves out of the run tree when the Forge
  can sell. COMPRESSION (the density multiplier) stays run until Benjamin says otherwise.
- **Elite variants, not premium units (decided, Benjamin 23 Dec).** "We will be revamping all
  of the special units. Each special unit will get an elite variant that mitigates its weaknesses
  and makes it more efficient, all through the meta tree. When the elite version is unlocked, it
  is buildable at the start of every run so not tech tree dependent." So the sapper, tunneler,
  heat sink, siphon, forester and abductor each get an ELITE node after it in the meta tree. Once it's
  unlocked, every run can build it from the first minute, with no run-tree research in front of
  it. The five premium units of swarm-production.md (magma diver, seer, beam relay, deep hauler,
  core lance) are gone as units of their own. Their ideas are seeds for the revamp: the core lance
  and the seer suit the elite tunneler, the magma diver the elite heat sink, and the deep hauler
  the hauler castes. What each elite fixes is designed with the revamp.
  - **Elites in the lottery too (Benjamin, 23 Dec).** "Because these will be expensive, the elite
    units can be won as a shortcut in a research breakthrough on the lottery." An elite can come
    up there only if its base hull is unlocked and its meta upgrade hasn't been bought yet. One
    lottery node, RESEARCH BREAKTHROUGH, stands for all of them.
- **Cores and Hearts are two things (decided, Benjamin 23 Dec).**
  - **Cores** belong to mundane planets and planetoids and are basic elements (iron, copper and
    the like). They're common. A harvest pays a number of **core samples** on top of a payload of
    the core's element. Cores add to the Hoard and pay for the early meta unlocks.
  - **Hearts** are a single tile at the centre of the more valuable planets, made of exotic,
    sci-fi materials (some may come from the existing material list). A Heart's material is
    spent in **advanced meta research**. A Heart can sit at the centre of an ordinary core
    ("it's even acceptable to surround a heart with common core materials to offer more of a
    bonus"), so a rich world pays core samples and its Heart.
  - **The compendium:** every core and Heart taken goes into a CORES tab on the Hoard page. It's
    the main "pokemon" layer of collecting. The 500+ minable materials are the easier layer (the
    common cards); cores and Hearts range from common to superbly rare.
  - **Early launch (decided, Benjamin 23 Dec)** is one of the first meta unlocks. It lets the
    swarm leave any body before the core, so nothing soft-locks a run. The cost: a lower share
    of material (less is harvested in all) and no core. **CORE SALVAGE** upgrades bring home a
    growing fraction of the core on an early departure, but never a Heart.
  - Not built yet: today a core pays one currency figure (mass x rung x purity, data/cores.toml).
    Samples, the element payload, Hearts and the CORES tab are still to come. The exotic rungs
    cores.toml lists as still to come (strange matter, neutronium) become Hearts.
- **What the Forge costs (decided, Benjamin 23 Dec).** "Every unlock requires both core samples
  and kilotons to megatons to teratons of elemental materials." Every meta unlock costs core
  samples plus named elements. The tonnage climbs with the journey: kilotons early, megatons,
  then teratons. Prices never ask for complex materials (ores, compounds). Complex material
  that comes home in the haul, if the planetary swarm hadn't processed it yet, is broken into
  elements by the mother swarm. That gives the meta tree its own path, **conversion rate** and
  **conversion efficiency** (MATTER). Elements on prices replace the old BOUNTIES node: every
  price names elements now, so a body's element list always matters when picking the next
  target.
- **HULLS, a linear branch of new hull types (decided, Benjamin 23 Dec).** "This allows us to
  gate content based on the unique functionality of each hull ... each unlock represents a tier
  of planet clearing ability." The order, and the wall each one answers:
  1. **Sapper:** it speeds up gathering in general.
  2. **Accumulator:** it solves the early energy crisis as the swarm grows.
  3. **Tunneler:** it makes digging efficient and gets the swarm through harder material.
  4. **Heat sink:** the magma layer comes next.
  5. **Siphon:** drinks liquids and gas (seas, air, a liquid outer core). Placed the same day:
     "The siphon should probably sit after the heat sink but before the walkers."
  6. **Forester:** for planets that hold plant life in mass.
  7. **Abductor:** when life becomes a problem, with defences or lots of things that run away.
  These moved into HULLS (from WEAPONS, POWER and MACHINES), each following the one before.
  The Accumulator also still follows the furnace ship, so the POWER line hangs off it. Each
  hull's run branches and its elite (question 1) still hang under it. The Forge page's legend has
  the new branch. Bodies can now be gated on a hull: a body that needs the tunneler's tier
  shouldn't be offered as a good target until it's unlocked.
  **28 Dec:** the units Benjamin approved went into the line at the wall each answers ("place
  these units where you'd unlock them in the meta tree with all the other units"), his order
  kept: tiller > sapper > fracker > express couriers > accumulator > tunneler > dowser > heat
  sink > tender > siphon > helios flock > forester > abductor > maw. Why each sits where it does:
  docs/design/unit-roster.md, "Where they unlock".
- **The quiet belongs to the prey, not the swarm (decided, Benjamin 23 Dec).** "Sentient species
  are quiet because they fear the swarm, not because the swarm is silent." The swarm never hides,
  so THE QUIET and the lottery's DARK HULL and DARK WAKE are gone. The upgrade path is **target
  detection**: "we get better chances of finding life, plants, valuable material, and special
  hearts. Eventually we can upgrade to choose what we're looking for as to guarantee it's
  generation on a planet picker." Nodes: DETECTION (stage 2), STEER THE ROLL (now after it), and
  CHOSEN PREY (stage 5, the guarantee). Defences: "Once the swarm is at your planet, it's already
  too late. There is no defeating the swarm, only holding it off longer (early swarms without
  enough weaponry or force could be held at bay permanently for an Impossible rating)." So
  defences delay and never win, and a world strong enough to hold off today's swarm for good
  rates Impossible on the difficulty scale (question 10). The game-flow critic's brief
  (.claude/agents/critic-gameflow.md) was corrected the same day.
- **In-run upgrades are gated by cost, not caps (decided, Benjamin 23 Dec).** "All in run
  upgrades for a unit are available but most are hidden until the one before them is revealed.
  The gate to a full upgrade tree is not a hard cap, it's the cost of the upgrade. For example, a
  higher level cutter speed upgrade could cost more in materials than a whole asteroid is worth.
  Therefore, it would never finish." A unit's branch is in the run once the unit is (its meta
  unlock). Inside it, nothing is sealed by meta and no level is capped. Each upgrade shows once
  the one before it is revealed, and the rising price is what stops a branch on a small body.
  The run tree has no tier ceilings. A branch whose next upgrade costs more than the body has
  left goes OUT OF REACH: it takes no research, its priority share flows to the branches still
  in reach, and "once it's out of reach, it's out of reach, it'll not unlock for that round".
- **Weapons come in families (decided, Benjamin 23 Dec).** "Orbital strikes are a meta branch
  that occurs after the second sapper upgrade when we learn to harvest nuclear explosives.
  Families are correct. The in run upgrades are in their own branch as well and we can allocate
  more to them to unlock their upgrades faster than other things if the player prefers orbital
  destruction. Most of the destruction sandbox will be in that branch."
  - **WEAPONS** (meta) is the sapper's family of charges: fissure dart, shaped charge, acid,
    nuclear sapper, antimatter charge, gravity collapse, singularity seed (plus the seismic
    resonator off the tunneler).
  - **ORBITAL** (meta) opens after the nuclear sapper. It holds the spotter, the kinetic family
    (strike, rain, asteroid hammer), the beam family (ion cannon, solar lance, plasma bolt,
    lance barrage) and the annihilation beam. The orbital run nodes (LAUNCHER, BEAM) are listed
    under ORBITAL too.
  - **In-run, destruction is its own run-tree branch.** Once orbital strikes are unlocked, the
    weapons' in-run upgrades get a branch of their own (the run tree has one branch per unlocked
    unit kind, docs/design/upgrade-flow.md). A player who prefers orbital destruction puts a
    priority on it and its upgrades finish sooner. The toybox's "upgrade levers" (caps,
    recharge, cost) live there. Its "efficacy levers" (yield, mass, aim) are still set per shot
    by the director.
  - **The whole destruction sandbox is unlocked through meta, and its upgrades are in-run**
    (Benjamin, 23 Dec: "the destruction sandbox will be unlockable via meta. their upgrades will
    be part of the in-run tree."). Every weapon in the toybox is a meta node, in its family, and
    every upgrade to one is a run node in the destruction branch.

## Where the meta unlocks sit on the journey

The stages follow the progression ladder (game-design-plan.md) and the toybox's tiers. A meta
node sits where it changes the most, which is usually the first stage whose bodies can't be
eaten well without it.

**Stage 1, the first rounds near home** (1 km asteroids, the furnace ship, tutorial 0). What the
Forge sells today: warp coils, pulse lens, deep and wide survey, brood seed. Add **more paths**
here: the run tree has four branches and one set of weights, and more paths is what makes the
priority choice a choice. The lottery opens here too, small: head start, tight pulse.
**Conversion rate**: the first hauls come home as ore, and prices are paid in elements.
**Early launch**, one of the first unlocks: no body can soft-lock a run.

**Stage 2, bigger and metal asteroids** (several km, hard iron, comets). Hard rock stalls cutters
(iron at full hardness put tutorial 0 at 44-52 min), so **the sapper** lands here, with the
fissure dart. Bodies outgrow a furnace ship, so **the Accumulator** comes in with the arrival
fleet. Production works (fabricator and factory bays) for when the swarm builds by the dozen.
Finer shares, research draw, game speed, more targets, bigger bodies, core salvage, material
multipliers, Mk II cutters, conversion efficiency.

**Stage 3, active planetoids** (magma, the first deep cores). The magma wall:
**tunneler and heat sink** together. The fuser and the **nuclear sapper**. The **spotter** and the
**kinetic strike** open the orbital toybox, after the nuclear sapper. The **fission heart** and **fission cells**. Refiner,
parts library, rare parts, castes, prospector (steering the roll), sector reach,
triage and hunger. The compendium, as cores start to vary. **The elite sapper**: sappers are the stage-2 tool, and by stage 3 they are
worth having at full strength from a run's first minute.

**Stage 4, rocky and living worlds** (strata, oceans, plants and animals; the first Hearts,
at the centre of the richer worlds). Life to eat:
**forester and abductor**, biomass and the menagerie. Seas and air: **the siphon**, the hull between the heat sink and the walkers. Bigger bodies need
more power: the **fusion star** and **fusion cells**, the herd, the reinforcement drop, the living battery, brood
chambers. The toybox widens: kinetic rain, **ion cannon** ("an alternate digging mechanism in the
long run"), solar lance, acid, seismic resonator.

**Stage 5, civilised and Earth-size worlds.** Defences fire back and escalate as the swarm comes
near. They can only hold it off; force (hulls and weapons) is the answer, never stealth. **Chosen
prey**: name what you seek and the picker guarantees it. The
**antimatter motes** and **antimatter cells**, antimatter charges, plasma bolt and annihilation beam. The sky city over
worlds this big. **The elite tunneler, heat sink, forester and abductor**, for cores at Earth
depth and for life that fights back.

**Stage 6, the endgame** (giants, stars, exotic worlds, rival swarms). The **black hole**, **singularity cells** and
the singularity seed, gravity collapse, the asteroid hammer and lance barrage. Exotic Hearts,
the star eater, devouring rival swarms. The **universe census**: the count of every kind of
matter, which Benjamin held back from the Hoard on 23 Dec as an endgame goal.

## The five meta unlocks with the most impact

1. **The sapper, stage 2.** The first unlock that changes how the swarm plays, not only how fast.
   Hard rock stops being a wall, and destruction starts feeding consumption (loose ground for the
   cutters). It also opens WEAPONS, the branch with the most nodes after it.
2. **The Accumulator, stage 2.** Takes power from a fuel tanker to a walking reactor and roots the
   whole POWER spine: devices, cell density, the herd. Tutorial 0 showed energy binds the first
   15 minutes; on bigger bodies it binds longer.
3. **More paths (with finer shares), stages 1-2.** In an idler the decision is priority. With
   four branches and one set of weights the choice is thin; every unit unlocked later adds a
   branch, and paths decide how many get real research. "As we unlock more unit types via the
   meta tree ... the priority choices matter more."
4. **Tunneler and heat sink, stage 3.** The gate from asteroids to planets: without them cutters
   die on the first magma layer and the core (the meta currency) is out of reach.
5. **Spotter and kinetic strike, stage 3.** The orbital toybox starts here, and ion cannon, rain,
   hammer and the rest follow from it. It's the most spectacular new behaviour per unlock, and
   the spotter is the screen's warning for every strike after.

## How to build it (proposed, 23 Dec; not yet approved)

From the economy measured on 23 Dec (24 runs headless, `economy`: src/bin/economy.rs) and the
critics' review (docs/critiques/2026-12-23-meta-build/: proposal, three reviews, response).

**The economy today, at the Forge's level 0:** a run takes 26-73 game minutes to the core (median
48), hauls 0.8-4.4 Mt (median 2.4), and brings O 790 kt, Fe 470, Si 400, Mg 190, S 100, Al 66, Ni 53
kt a run on average. Fe and Ni swing by body kind: metal-rich bodies give about 1.3 Mt of Fe a run,
comets about 0.1. Precious and heavy elements come in lumps from one body's lode (gold 502 kt from
one body in 24), so their medians are zero.

1. **The books first.** An element stock made from the hold after the pulse, the core taken from
   the vault once (never counted twice), and a reconciliation test per run: gathered + starter -
   spent - pulsed = home, within 0.1%.
2. **Samples are a count, not a mass.** A core pays a fixed number by its rung, times its purity:
   Iron 10, Nickel 25, Copper 60, Silver 140, Gold 320, Platinum 700. The elements carry the growth
   (kilotons, megatons, gigatons, teratons).
3. **Conversion with a clock.** Ore converts at home during the next run's game time, at the
   conversion rate. Below full efficiency the rest stays as residue to work again; nothing is lost.
4. **Prices from a script** (tools/meta_prices.py) over the measured economy: post-pulse medians,
   a stage's income budgeted across its nodes, lode elements priced as a share of one lode, and a
   cap on the gap between unlocks that add something new to the screen (about 1.5 runs early).
5. **The Forge sells meta nodes** from data/meta-tree.toml, gated by `after`; the ideas page stays
   a map. Survey cards rank elements by what a pinned node needs.
6. **First unlocks wired:** early launch, conversion, game speed, core salvage, then the hull line
   (the sapper, the Accumulator 1-2 runs after it).
7. **The prize beat:** the core freed whole and lifted by couriers, its rung readable, the samples
   counted out (with the director).
8. **The lottery and the difficulty slider.**

For Benjamin to decide: fixed sample counts (above); whether every blast of 1 kt or more slows to
1x at any game speed (the cinematic critic); whether bodies get real densities (the game's are
1.3-3x denser than Bennu, Ryugu and 67P, which lowers every haul if fixed).

## Open questions, one at a time

1. ~~**Premium units** (magma diver, seer, beam relay, deep hauler, core lance): meta unlocks, as
   placed here, or reached through the run tree as swarm-production.md says?~~ **Answered,
   23 Dec:** neither. Every special unit gets an elite variant in the meta tree, buildable from
   the start of every run once unlocked (see the edge cases above).
2. ~~**Hearts and cores.** The plan's Hearts (the last pixel at a core's centre, 12 classes,
   collected) and today's cores (the meta currency, a ladder Iron to Platinum) look like the same
   thing. Merge them, or keep Hearts as a collection beside the currency?~~ **Answered, 23 Dec:**
   two things. Common cores (samples and an element payload, early unlocks) and rare exotic
   Hearts (advanced research), both collected in the Hoard's CORES tab (see the edge cases
   above).
3. ~~**What the Forge costs.** Cores and mass today. Should prices also name elements (bounties),
   so a target's element list decides which body to take?~~ **Answered, 23 Dec:** every unlock
   costs core samples and kilotons to teratons of elements, never complex materials. The mother
   swarm converts ore brought home (conversion rate and efficiency, a meta path).
4. ~~**Sapper or Accumulator first?** Both sit at stage 2. The Forge's sealed list has sappers
   first. Which body size should each first show at?~~ **Answered, 23 Dec:** the sapper, then
   the Accumulator, in a linear HULLS branch: sapper, Accumulator, tunneler, heat sink, forester,
   abductor, each a tier of planet clearing (see the edge cases above).
5. ~~**Cell kinds.** Move `cell density` from the run tree to meta, unlocked with each Accumulator
   device as you described on 20 Dec?~~ **Answered, 23 Dec:** cell density is meta. Each tier
   (fission, fusion, antimatter, singularity) unlocks for every run after, and each is a major,
   costly step (see the edge cases above).
6. ~~**Weapons.** One meta unlock per weapon (as placed), or a spotter/orbital platform unlock with
   the weapons as run branches under it?~~ **Answered, 23 Dec:** families. Orbital strikes are a
   meta branch after the nuclear sapper, and the weapons' in-run upgrades are their own run
   branch, prioritised like any other (see the edge cases above).
7. ~~**Game speed** (2x, 4x in the meta tree, decision log round 4): still wanted?~~ **Answered, 23 Dec:** yes, meta unlocks: 2x, 4x, 6x, 10x. The game eases
   the speed back on its own when a big blast would cost frames.
8. ~~**Early launch** (leave a body before its core, the plan's "launch from anywhere"): in?~~
   **Answered, 23 Dec:** in, one of the first meta unlocks. It prevents soft locks, at the cost of
   less material and no core. Upgrades bring home growing fractions of the core, never a Heart.
9. ~~**Necromancer and siphon** are in the plan's old class list but not the 10 Nov roster. Keep?~~
   **Answered, 23 Dec:** both stay. The necromancer is a lottery win: "a super fast ship that just
   goes around resurrecting rapidly as long as there's energy to do so." The siphon is a hull
   between the heat sink and the walkers (forester, abductor), with its own elite.
10. ~~**Does the grade multiply the reward** (core value, lottery spins), so harder bodies pay more?~~ **Answered, 23 Dec:** the grade becomes a
    difficulty relative to the swarm's current tech ("I had originally planned on the difficulty
    tier to be relative to the current swarm tech"). It's shown as a sliding scale with Trivial at
    one end, a notch for each level, and Impossible at the other: "I'd have it as a sliding scale
    with Trivial on one end and notches for each level, ending with Impossible." Seven levels
    (Benjamin, 23 Dec: "Trivial, Easy, Fair, Moderate, Hard, Brutal, Impossible"), laid out like
    a thermostat: "the scale should start in the center with Fair and push left towards trivial
    or right towards impossible." With seven notches the middle one is Moderate, three a side;
    Benjamin confirmed it ("Moderate is the middle"): Moderate at the centre for a body matched to
    the swarm, Fair and Easy and Trivial to the left, Hard and Brutal and Impossible to the right. It weighs the estimated time with today's swarm, the hull
    and power tiers the body needs that the swarm lacks, and danger (defences, magma, life that
    fights back). As the swarm unlocks more, the same body slides toward Trivial. No reward
    multiplier (Benjamin, 23 Dec): "Difficulty rewards are not in right now. The planet is more
    rewarding by virtue of its difficulty. It likely contains more and better material."
11. ~~**What a lottery spin costs** (cores, rare matter, a share of the haul?) and whether outcomes
    can be rerolled or only stacked.~~ **Answered, 23 Dec:** "lottery spins cost cores so
    they're a direct expenditure in lieu of the meta tree." A spin is paid in core samples, the
    same money the Forge takes, so every spin is an unlock not bought. "The issue I see is
    balance. I think the cost should increase over time, to the nearest whole core." The price
    rises and is always a whole number of samples. "Rerolls become meta upgrades along with planet
    selection rerolls": new nodes MUTATION REROLL (KNOWLEDGE) and SURVEY REROLL (VOYAGE, split from
    MORE CARDS).
    Still open: "we also need to gate the available bonuses with tech level. I don't know how to
    do that yet." Then agreed, for now (Benjamin, 23 Dec: "Lottery cards by tech level as
    determined by the hulls meta tree is good for now. we'll reasess later."): use the hull line
    as the tech level (with the cell-density
    tier for power). Every lottery outcome names what it needs, and the `after` lines in
    data/meta-tree.toml already do (TROPHIES needs the abductor, FERAL ORBIT the antimatter motes,
    the research breakthrough an unlocked hull). An outcome can come up only once what it follows
    is unlocked. The pool's top end widens with each hull: small +x% from the start, new
    behaviour from the tunneler, game changers from the walkers on.
12. ~~**The quiet.** How do civilisations notice the swarm (flame, glow, waste heat, the pulse's
    flash)? That decides what the silence upgrades lower.~~ **Answered, 23 Dec:** misread. The prey is quiet out of
    fear, and the swarm never hides. The path is detection: better odds of finding life, plants,
    rich matter and special Hearts, and at last choosing what a target holds. Defences only hold
    the swarm off. One that can hold off today's swarm for good rates Impossible (see the edge
    cases above).
13. ~~**Run branches per unit.** Should a unit's run branch appear only after its meta unlock (as
    the `after` lines here assume), or always show, sealed?~~ **Answered, 23 Dec:** every in-run upgrade for a
    unit is there, most hidden until the one before is revealed, and cost is the only gate (see
    the edge cases above). Open: locking out a branch once its next upgrade is unaffordable.
    A proposal for Benjamin: compare the next upgrade's price with what is left to eat on this
    body (the remaining mass and energy, from the estimate). When it costs more, the branch shows
    OUT OF REACH, takes no research, and its priority share flows to the branches still
    in reach. **Decided:** "once it's out of reach, it's out of reach, it'll not unlock for that
    round." The lockout is final for the round, and the branch is open again on the next body.
14. ~~**The universe census.** What does completing it give: a number on the Hoard, or a reward?
~~ **Leaning, 23 Dec, not settled** ("I don't know yet"): the
    census rewards in tiers, paid in a special currency. A token **supercharges the next lottery
    spin**, raising the quality of its outcomes dramatically for that one spin, so the player
    chooses when to spend it. A token can also be cashed in for a bounty of random cores of kinds
    already discovered. Node SUPERCHARGE (lottery, stage 6, a placeholder name). **At most 20
    tokens in the whole game** (Benjamin, 23 Dec): "I don't think the player needs more than 20 census tokens ever. even if we make new census tabs (like a galactic life menagerie), I think we cap the number of tokens at 20 for now. we'd dynamically adjust tiers based on that because these tokens remain valuable throughout the entire game." Every census tab, today's and any
    added later (the menagerie, say), shares the 20, and the tiers are spaced to pay them out
    across all of it. Still open: the token's name and the size of the boost.