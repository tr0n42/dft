# Proposal: more drone types, a third tier from the lottery, and a PROVISION branch

28 Dec 2026, design stage. Nothing here is built.

## What Benjamin asked (28 Dec 2026, word for word)

> "spend some time brainstorming additional unit types to help desconstruct planets more quickly
> while fitting into the ethos of the game's current structure, assuming our upgrade paths are
> relevant. I'd like to add more progression to the game in the form of additional drone types,
> including special ones that can only be procured through the lottery system. I'd suggest we even
> add a third tier to each drone that can only be procured through the lottery system. One thing
> I'd like to point out as far as meta upgrades that will affect future runs is that there should
> be a branch at the base of the meta tree that lets you bring more material back as well as start
> with more material and energy upon entering orbit. Use relevant critics to determine the
> potential efficacy of additional drone types that can even affect logistics, etc. Keep in mind
> that we haven't implemented the factory system of the game but it will simply be a
> representation of the simulation and therefore any logistical drone types would be boons to that
> system that's currently underdeveloped."

## What holds a run back today (measured, 28 Dec)

Tutorial 0 played headless (src/bin/tutsweep.rs) under stand-ins: each set changes the economy
number a unit would move, not the unit itself. Evidence: `evidence/sets.txt`, `sets2.txt`,
`sweep.csv`, `sweep2.csv`. The sim is deterministic: three baseline repeats with tiny changes
gave the same 18.4 min to the core.

| Stand-in | Core (min) | vs 18.4 | Cutters out / waiting for a hauler |
|---|---|---|---|
| baseline | 18.4 | | 49% / 17% |
| cutting 2x | 15.4 | -16% | 52% / 23% |
| cutting 4x | 14.7 | -20% | 47% / 33% |
| cutters fly 2x | 16.6 | -10% | 41% / 19% |
| cutters a quarter of the energy | 17.3 | -6% | 44% / 13% |
| haulers load and unload 10x faster | 17.3 | -6% | 56% / 1% |
| four drop-off points a flock | 17.0 | -8% | 58% / 1% (192 haulers, not 57) |
| haulers fly 3x | 19.4 | +5% | 43% / 12% |
| cutters live 2x / look 2x as far / furnace 2x | 18.2 / 18.4 / 18.8 | none | |
| seed material 4x / 10x at arrival | 19.4 / 19.9 | none | |
| energy 4x at arrival | 17.9 | none | |
| seed 4x and energy 4x | 18.6 | none | |
| starting cutters 5x | 18.7 | none | |
| parts made 20x slower / 4x faster | 18.4 / 18.4 | none | |
| cutting 4x + quick loading | 12.5 | -32% | 68% / 3% |
| cutting 4x + quick loading + haulers 3x | 12.3 | -33% | 62% / 2% |
| the same + cutters fly 2x | **10.8** | **-41%** | 58% / 4% |

What it says, for tutorial 0 (a 1 km asteroid; bigger bodies are not measured here):

1. Cutting is the first wall. Faster cutting alone stops paying at about -20%, because the
   haulers become the wall (waiting rises from 17% to 33%).
2. Logistics alone pays little (-6 to -8%). Logistics with faster cutting pays the most: the
   two together reach -33 to -41%. Diggers and carriers multiply each other.
3. Starting with more material, energy or cutters changes nothing on this body: the run's pace is
   set by rates (cutting, carrying, research draw), not by the opening stock.
4. The parts rate isn't binding (the factory is a placeholder today, as Benjamin says).

## The tiers: base, elite, and a third tier from the lottery

- **Base:** the unit as its meta unlock gives it (the HULLS line, or MACHINES/POWER).
- **Elite (tier 2, meta, decided 23 Dec):** fixes the base unit's weaknesses, buildable from a
  run's first minute. Can also be won as a RESEARCH BREAKTHROUGH.
- **Tier 3 (lottery only, Benjamin 28 Dec).** Working name **STRAIN** (the Evolutionary
  Accelerator mutates the elite; alternatives: ABERRANT, APEX). Proposed rules:
  - It can come up only once that unit's elite is owned.
  - It is a change of behaviour, not a bigger number: one new trick per unit.
  - It is barely tamed, like the exotic devices (fusion star, antimatter, black hole): every
    strain carries a cost or a danger to the swarm or the ground around it.
  - It replaces the elite in the build list (the player can switch back at the Forge).
  - For the cutter and the hauler, tier 2 is the MK II-V line and CASTES respectively.

## New drone types

Each one names the wall it answers, where it sits, what it does to the measured numbers, its run
branch (numbers, cost-gated, no caps), its elite and its strain. Every craft launches from a real
point and lands back (nothing from nowhere), is pure math off screen, and is drawn biomechanical.

### Diggers (eat faster)

**1. HARROW** (HULLS, stage 1-2, before the sapper). A low, wide crawler that drags ripper tines
through soft ground (hardness 4 and under), turning it to loose rubble ahead of the flocks. Loose
cells take 1 s to pick up against 13 s to cut. Answers: cutting speed on soft bodies (rubble piles,
carbon-rich, comets), the measured first wall. Useless on hard rock, which is the sapper's job.
- Run branch TINES: rip depth, width, crawl speed, tine wear.
- Elite: rips hardness 5-6 (basalt).
- Strain, FURROW WORM: burrows under the surface, rippling it loose in waves; the ground it
  leaves slumps and can bury cutters.

**2. WEDGEROOT** (MACHINES, stage 2-3, after the sapper). Seed pods dropped ahead of the face
grow root tendrils into cracks and pry the rock open over minutes (root wedging, sped up by
heating and cooling). Slow, cheap and silent: idle-friendly, the opposite of the sapper's few big
booms. Hard rock becomes loose by the time the flocks arrive. Pairs with the tunneler's shafts.
- Run branch ROOTS: growth rate, depth, how hard a rock it splits.
- Elite: roots fed by the heat sink's heat grow through magma crust.
- Strain, BLIGHT: roots that spread on their own across the whole body, loosening everything
  slowly; they also eat into the core, so the core comes out smaller.

**3. MAW** (HULLS, after the abductor: the wall of Earth-size worlds, where cutters are too small
for the volume). One colossal grinding mouth that crawls a front, swallowing strata whole and
passing them up a train of its own haulers. The run's floor rate on big bodies. One or two per
run; capped by frame cost first.
- Run branch GULLET: bite width, chew rate, train length.
- Elite: chews hardness 8-10.
- Strain, LEVIATHAN: it dives, spiralling down toward the core; it eats any of the swarm's craft
  in its path.

### Carriers (the logistics wall, a boon to the factory)

**4. TETHER** (MACHINES, stage 2). A living cable grown from the mother swarm down to a busy
flock's drop-off point; loads climb it in a steady stream. It replaces hauler trips on one column
(the mother hovers 150-400 m up, so the cable is short). Answers: hauler waiting, the second wall,
without the 3x hauler count that four drop-off points cost (192 against 57).
- Run branch CABLE: climb rate, tethers at once, regrowth when the flock moves.
- Elite: branches, feeding several drop-off points.
- Strain, TAPROOT: the mother swarm roots into the body through a thick trunk; everything nearby
  climbs it, and haulers in its reach are broken down for parts.

**5. SLING** (MACHINES, stage 1-2, small bodies). A ground-anchored launcher that throws bagged
loads straight up to the mother swarm. On a 1 km asteroid escape speed is under 1 m/s, so a toss
is cheap. Its cost grows with gravity, so it fades as bodies grow: a small-body tool that hands
over to the tether.
- Run branch ARM: throw rate, bag size, aim.
- Elite: throws from medium bodies.
- Strain, MASS DRIVER: a rail throwing a continuous stream, so fast that some loads overshoot and
  are lost to space.

**6. BROOD SHIP** (MACHINES, stage 2, after PRODUCTION WORKS). A forward hatchery that flies low
over the busiest faces and builds cutters there from parts brought down, so new cutters don't fly
down from the mother. It also takes spent cutters back in for parts. Answers: fly-down time (cutters
flying 2x measured -10%), and it is the factory's first visible logistics: the production system
gains a second site.
- Run branch BROOD: bays, build rate, reclaim share.
- Elite: also builds haulers.
- Strain, BROODMOTHER: lays cutters from the ground it eats, with no parts, but they live half as
  long.

**7. TENDER** (MACHINES, stage 2). A field nurse that tops up cutters' wear and heat and salvages
wrecks into parts on the spot, so fewer cutters are rebuilt and the factory carries less. The
measured effect on tutorial 0 is none (cutters living 2x: no change), so its value is on hot and
dangerous bodies (magma, blasts, defences), where cutters die early.
- Run branch CARE: repair rate, reach, salvage share.
- Elite: repairs haulers and the heavy hulls.
- Strain, SURGEON: grafts parts from wrecks onto living cutters, making a few of them much
  stronger; the grafts fail at random.

**8. ASSAYER** (MATTER, stage 2-3). A swarm machine that sorts the holds by value, so the pulse
burns the cheapest matter first (oxygen, silicon) and the metals come home. It also pre-sorts ore,
so the conversion at home has less to do. Serves the PROVISION branch: more of what matters
reaches home.
- Run branch SORTING: sort rate, purity.
- Elite: sorts in flight, in the haulers.
- Strain, ALCHEMIST: turns some slag into the element the next Forge price needs; it eats energy
  ravenously while it works.

### Sight and power

**9. DOWSER** (VOYAGE/KNOWLEDGE, stage 2). A heavy walker that thumps the ground and listens, mapping
ore and caves ahead of the fog for the flocks and the tunneler. Measured on tutorial 0: cutters
looking twice as far changed nothing (the whole rock is surveyed at the start there), so it
matters on bodies too big to survey whole (`full_survey_m`) and for lodes.
- Run branch SOUNDING: range, depth, thump rate.
- Elite: sees Hearts.
- Strain, QUAKE CALLER: its thumps resonate and crack the ground; it also cracks the swarm's own
  shafts.

**10. HELIOSTAT FLOCK** (POWER, stage 2-3). Mirror kites spread over the swarm, beaming
starlight to the energy colony. A producer, so it acts on the energy delta. Its yield falls with
the square of the body's distance from its star, so bodies near a star are power-rich and far ones
need the Accumulator: a reason to choose between targets.
- Run branch MIRRORS: kites, mirror size, tracking.
- Elite: works in shadow by relaying from orbit.
- Strain, SUN TRAP: focuses the kites into a burning point that cuts the ground and burns
  couriers that cross it.

## Lottery-only units (they cannot be bought)

Each is a rare outcome of the Evolutionary Accelerator, permanent once won, gated by the hull line
as every lottery outcome is. Each is barely tamed.

- **NECROMANCER** (already in the tree): a fast ship raising wrecks while energy lasts.
- **PHAGE:** self-copying motes that build their own bodies from the ground they eat; cutters
  without the factory. Untamed: they eat a share of the haul, and at the run's end they are
  broken down (the mass comes home).
- **SHEPHERD:** a gravity tug that takes a small moonlet or asteroid in tow and drags it home
  behind the swarm: a second body's worth of material comes home each run. Untamed: the tow costs
  warp, so the pulse eats more.
- **GATEMOUTH:** a pair of wormhole mouths, one at a drop-off point and one in the mother swarm.
  What goes into one comes out of the other, seen on both sides. Hauler trips from that point
  stop. Untamed: the throat flares and swallows craft near it, and it drinks power.
- **THE WORM:** once a run, a vast worm bores a spiral from the crust to the core, leaving a
  tunnel the flocks spread from. Untamed: it eats whatever is in its way, cutters included, and
  may take part of the core.

## PROVISION: the branch at the base of the meta tree (Benjamin, 28 Dec)

A meta branch from the Stellar Forge, stage 1, in two halves. Existing nodes move into it.

**Bring more home.**
- PULSE LENS (built): less of the haul burned by the pulse.
- TIGHT PULSE (now a lottery idea): proposed as meta here, with a bigger lottery version.
- BANKED CHARGE (new): today the energy is lost on the trip home. Store a share of it, which
  opens the next run as energy.
- KEPT PARTS (new): the run's ships come home as parts, not elements, so the next run's first
  machines need no factory time.
- CORE SALVAGE stays in VOYAGE, after EARLY LAUNCH.

**Start with more.**
- SEED STOCK (new): more material in the first cargo ship (the arrival's seed, today 300 t in
  the tutorial, 100 kt in the campaign).
- CHARGED ARRIVAL (new): more energy in the swarm's own cache at landfall.
- BROOD SEED (built): more cutters and seed.
- ARRIVAL FLEET (partly): more and fuller ships at landfall.

**The measured catch.** On tutorial 0, starting with 4x or 10x seed, 4x energy or 5x cutters
changed nothing. Opening stock doesn't help unless it can be spent faster than the rates allow.
Proposed sinks, so the PROVISION branch pays every run:
- the seed pre-pays research at landfall: the first levels of the run tree are already bought
  when the swarm arrives, in the order of the player's weights (swarm-production.md: "a small
  share of that total down with the swarm as seed stock, which fast-unlocks part of the per-run
  tech tree");
- the starting energy buys a burst of research draw (the research `e_per_s` cap lifted while
  the cache lasts);
- KEPT PARTS arrive as built units (a hauler or two, a harrow), not as stock.

## Where they slot

- HULLS line: harrow, sapper, Accumulator, tunneler, heat sink, siphon, forester, abductor, maw.
- MACHINES: tether, sling, brood ship, tender, wedgeroot. MATTER: assayer. VOYAGE: dowser.
  POWER: heliostat flock.
- Each new unit: a meta node, a run branch, an elite (meta), a strain (lottery).
- Strains for the units already planned: cutter, hauler, sapper, Accumulator, tunneler, heat sink,
  siphon, forester, abductor. Proposed:
  - cutter GORGER: digests as it cuts and carries 3x, but burns hot and lives half as long;
  - hauler BUDDING (moved from the lottery's BUDDING): roots into the mother swarm, trips shorten;
  - sapper CHAIN: its blast sets off buried neighbours; more cutters die;
  - Accumulator GLUTTON: feeds straight from the ground under its feet and leaves it glass;
  - tunneler HYDRA: splits in two at a fork; both self-destruct at the end;
  - heat sink LEECH: stores the magma's heat as energy; steam bursts;
  - siphon LUNG: drinks the air into the pulse as warp mass, so the pulse eats less of the
    haul; the sky is stripped;
  - forester SOWER: plants a fast weed on reaped ground and reaps it again; the weed spreads onto
    the swarm's ground;
  - abductor THRALL: rebuilds catches as short-lived biomech diggers that wander.

## Questions for Benjamin

1. The third tier's name (STRAIN, ABERRANT, APEX or another).
2. Whether a strain replaces the elite or is built beside it.
3. Which of the ten new units go into the tree, and where.
4. Whether starting stock should pre-pay research (the measured catch above).
