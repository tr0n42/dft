# More drone types: the roster, the third tier, and PROVISION

28 Dec 2026. A proposal for Benjamin, revised after four critics (accuracy, cinematic,
performance, game flow: docs/critiques/2026-12-28-unit-roster/). Nothing is built. Every unit
and node here is in data/meta-tree.toml as an idea, so it shows on the Forge's ideas page.

Benjamin, 28 Dec: "brainstorming additional unit types to help desconstruct planets more quickly
... including special ones that can only be procured through the lottery system ... a third tier
to each drone that can only be procured through the lottery system ... a branch at the base of the
meta tree that lets you bring more material back as well as start with more material and energy
upon entering orbit ... any logistical drone types would be boons to that system".

## What makes a run faster (measured)

Tutorial 0 played headless, each change nine times with small perturbations, the median and the
spread (docs/critiques/2026-12-28-unit-roster/evidence/summary4.txt). The baseline: 18.4 min to
the core, 18.2-19.8 over nine runs. Only a median outside that band counts.

| Change (a stand-in for a unit) | Median (min) | Spread | Real? |
|---|---|---|---|
| baseline | 18.4 | 18.2-19.8 | |
| cutting 2x | 15.4 (-16%) | 15.1-16.9 | yes |
| cutting 4x | 14.7 (-20%) | 14.3-14.8 | yes |
| research draws 4x | 16.6 (-10%) | 16.5-17.4 | yes |
| four drop-off points | 17.0 (-8%) | 17.0-17.6 | yes, but 183 haulers instead of 55 |
| haulers load and unload 10x faster | 17.4 (-6%) | 17.0-18.3 | yes |
| cutters a quarter of the energy | 17.3 (-6%) | 17.3-17.7 | yes |
| cutting 4x + fast loading | 12.4 (-33%) | 12.2-12.6 | yes |
| that + haulers 3x + cutters fly 2x | 10.8 (-42%) | 10.6-11.0 | yes |
| cutters fly 2x | 18.0 | 16.6-19.6 | no |
| haulers fly 3x | 18.7 | 17.7-19.9 | no |
| mother swarm lower (100 m, not 150) | 17.8 | 17.0-20.3 | no |
| loose rock picked up 3x faster | 18.9 | 18.2-19.6 | no |
| 10x seed material at arrival | 19.5 | 17.7-20.0 | no |
| 4x energy at arrival | 17.9 | 17.6-18.9 | no |
| 10x seed + research 4x | 16.8 | 16.2-17.9 | the research does it |

What it says:
1. **Cutting is the first wall; carrying is the second.** Faster cutting stops paying at -20%,
   because cutters then wait for haulers (31% of their time). Fix the carrying too and the run is
   a third faster. Diggers and carriers multiply each other, so units come in pairs.
2. **A stock at landfall doesn't help.** More seed or energy does nothing on its own. What helps
   is anything that raises a rate: cutting, carrying, research.
3. **Not measured yet:** the factory (tutorial 0 has none: parts appear as needed, so the parts
   rate is never read), bigger bodies (the campaign's 26-73 min runs), danger (magma, blasts),
   and anything about power (no run browned out).

## Three tiers for every drone: Normal, Elite, Overclocked

- **Normal:** the unit's meta unlock.
- **Elite (meta, decided 23 Dec):** fixes its weaknesses, built from a run's first minute; also a
  lottery RESEARCH BREAKTHROUGH.
- **Overclocked, OC for short (lottery only; Benjamin, 28 Dec: "the verbage for higher tier
  units will be Normal, Elite, and Overclocked. OC Units behave erratically as you outlined."):**
  the Evolutionary Accelerator overclocks the elite. Each overclock has its own name (CREEP,
  THROAT ...). Rules, from the critics:
  - It can come up only once that unit's elite is owned.
  - It is a new trick, not a bigger number, and no overclock copies a weapon in the toybox.
  - It is barely tamed, like the exotic devices: within a minute of watching, it visibly harms
    ground or craft near it. The harm never falls on the core, the prize every run builds to.
  - Every kilogram it eats is booked: kept in its body, packed into walls the cutters can mine,
    or sent home.
  - Its run branch ends in TAMING (its hazard x0.7 a level), so a priority pick buys output or
    safety.
  - The first time it appears in a run, the elite is shown being taken over, on the spot.
  - It reaches the sim as a recorded economy change, and its accidents use the sim's seeded
    random numbers, so replays hold.

## Where they unlock: the hull line (Benjamin, 28 Dec: "place these units where you'd unlock them in the meta tree with all the other units")

His order of 23 Dec is kept (sapper > Accumulator > tunneler > heat sink > siphon > forester >
abductor); each approved unit goes in at the wall it answers. Each unit's elite hangs under it in
MACHINES, a stage on, and its run branch at its own stage.

1. **TILLER** (stage 1): the first wall is cutting (measured), and the first small asteroids are
   surface rock. The cheapest, steadiest digger comes first.
2. **SAPPER** (2): cutters stall deeper than the Tiller reaches.
3. **FRACKER** (2): built on the sapper's way down and the fissure charge; whole fields at once.
4. **EXPRESS COURIERS** (2): once cutting is fast, haulage is the wall (measured: with cutting
   4x, cutters wait for haulers).
5. **ACCUMULATOR** (2): a swarm that digs and hauls faster runs into the energy crisis.
6. **TUNNELER** (3): harder material, and digging to value through the fog.
7. **DOWSER** (3): active planetoids are past 25 km, where the opening survey stops; its sight
   finds what the tunneler goes for.
8. **HEAT SINK** (3): the magma layer.
9. **TENDER** (3): after magma, cutters start dying early; this is where repair first pays.
10. **SIPHON** (4): seas, air, liquid cores.
11. **HELIOS FLOCK** (4): rocky and living worlds are the inner, sunlit planets, and the swarm
    is big enough by then for energy to bind again.
12. **FORESTER** (4): plant life in mass.
13. **ABDUCTOR** (4): life that fights back or runs.
14. **MAW** (5): Earth-size worlds, where machine counts and frame cost bind.

The lottery-only units come up only once the hull that makes sense of them is unlocked: PHAGE
after the FRACKER, SHEPHERD after EXPRESS COURIERS, THE EATER OF WORLDS after the TUNNELER, the
NECROMANCER as before. WEDGEROOT and BROOD SHIP stay where they were, as ideas.

## The new units

Each one is built the way the sweep measured it: as a change to flock, region or fleet numbers,
with the machine drawn as a picture of that math (the performance critic's rule; cutters stay
statistics). Its spectacle-lever part is named.

### FRACKER: approved 28 Dec (HULLS 3 of 14, stage 2, after the sapper; was HARROW)
Benjamin, 28 Dec: "Harrow: Approved but call it the Fracker. It works a lot like the fuel air bomb
we have implemented. It buried itself much like the sapper, extends its tentacles acorss a field,
then emerges back to the surface, detonating the tentacles to create an explosion that churns the
ground up around the tentacles."

- **What it does, in order:** it burrows down like a sapper (the sapper's way down: cracks,
  caves, or a bore); underground it pushes tentacles out sideways across a field; it climbs back
  out to the surface, leaving the tentacles in the ground; it sets them off from its end outward,
  each running like detonating cord. The ground over and round every tentacle heaves, is churned
  to rubble and slumps back. No crater is thrown, and the Fracker lives to do it again.
- **Built on the fissure charge** (src/units/fissure.rs, Charge::Fissure, the flowing explosive
  that replaced the fuel-air charge on 28 Nov): its tentacles are fissures laid sideways across a
  field at a shallow depth, instead of the dart's downward fan. The blast after detonation is the
  fissure's: the tentacles blown open (their rock lost as gas, booked), the rock round them
  loosened, the ground heaved as spall and slumped. What is seen before it goes off (the burrow,
  the tentacles creeping out, the climb back up) is the screen's alone, from the same shapes.
- **What it buys:** loosened ground the cutters scoop instead of cut. The measured stand-in:
  cutting twice as fast on tutorial 0 saved 16% of a run, four times 20%; with EXPRESS COURIERS' stand-in, 33%.
- Pair: FRACKER (cutting) with EXPRESS COURIERS (carrying): the -33% pair.
- Grade: invented device, like the fissure charge (science for the ground, spectacle for the
  machine).
- Run branch TENTACLES: tentacle count, reach, burrow speed. Elite: deeper tentacles that reach
  hardness 5-6.
- Overclocked **CREEP:** the churned ground keeps slumping in slow waves for minutes after the
  blast, spreading past the tentacles; the slumps bury cutters.
- Lever: `spectacle_fracker`, how high the ground heaves.
- Still to settle when it is built: its yield per tentacle, how far it walks between fields, and
  whether a tentacle can be caught in its own blast (none should: it is out before it fires).

### EXPRESS COURIERS: approved 28 Dec (HULLS 4 of 14, stage 2; replaces THE LIFT)
Benjamin, 28 Dec: "Express Couriers:  Cover areas of high traffic where Haulers are struggling to keep up with demand.  A stream of couriers that visit waiting batches of cutters, grabs material, and heads up.  It's purpose is to help even our demand spikes for haulage."

- **What it does:** the haulers stay the steady service. When a flock's cutters pile up waiting
  for them, a stream of couriers pours down from the mother swarm to that spot, takes the loads
  off the waiting batches and carries them up. When the spike passes, the stream moves on to the
  next one. It flattens the peaks; it doesn't replace the haulers.
- **In the sim:** a flow in kg/s (no courier is tracked one by one: the performance critic's rule
  for cutters holds here too). Each step it goes to the flocks whose cutters have waited
  longest for a hauler, which the slots already know, and the loads are booked up the same path a
  hauler's are. The couriers launch from the mother swarm and land back in it (nothing from
  nowhere), and they are drawn as a stream, never one cable (the 13 Dec ruling).
- **Not the old couriers:** those are free, can't die and only show work done. These cost what a
  machine costs and carry real loads, so they need a look of their own (faster, heavier, and
  bunched where the trouble is).
- **What it buys, measured on tutorial 0:** loading faster (the stand-in for taking loads off
  waiting cutters) took cutter waiting from 17% to 1% and saved 6% alone; with cutting four times
  as fast, 33%. Four times the docks (183 haulers against 55) saved 8%: haulage is the wall once
  cutting speeds up, so this pays most after the FRACKER.
- Pair: FRACKER (cutting) with EXPRESS COURIERS (carrying): the -33% pair.
- Run branch DISPATCH: stream throughput, hot spots served at once, how fast it moves to a new one.
- Elite (to settle): it reads where a queue is growing, not only where it is long, so it is there
  before the haulers fall behind; and it can drop straight into a cargo ship or the furnace.
- Overclocked **THROAT:** over the busiest flock the stream fuses into a mouth that swallows
  loads and brings them out in the mother swarm. Cutters stop waiting there. It draws at least
  the lift's energy (g times height a kilogram), and it flares, swallowing craft that stray near
  it.
- The sling is cut. On a 1 km asteroid a toss slow enough to catch takes 17 minutes, and its
  stand-in (faster trips) measured nothing.

### TILLER: approved 28 Dec (HULLS 1 of 14, stage 1, the first unlock; new)
Benjamin, 28 Dec: "Tiller:  Works its way along the surface, preferring harder ground, crunching up the nearby material into easily collectible loose rock for collectors to quickly grab.  It works more laterally than deep but tries to stick to deposits of harder material exposed to the surface.  it reaches an upgradeable number of meters under the surface and becomes the main scouring agent.  I prefer it actually dig and toss material around like a creature instead of a precision instrument."

- **What it does:** it roams the surface looking for hard ground: outcrops and deposits of
  harder rock where they show at the surface. There it digs in, crunches the rock around it into
  loose rubble and moves along the deposit, working sideways rather than down. Cutters (and
  Express Couriers) scoop the rubble instead of cutting it. It is the main scouring agent, the
  steady worker between the Fracker's blasts.
- **A creature, not an instrument:** it digs and throws. Rubble flies off it in heaps and spills
  over its back; it ploughs ruts, wallows into a seam, stops to worry at a hard knob, lurches on.
  No straight passes, no neat furrows.
- **In the sim:** real ground changes. The cells it reaches become loose rubble (the kind the
  sapper's blasts leave), some of it thrown to the sides as spoil, all of it booked. It reaches
  only a set number of metres under the surface, which the run tree raises. A few per run, so
  each can be its own machine (unlike cutters).
- **What it buys:** it turns the hardest surface ground into the easiest. The measured stand-in
  for faster cutting saved 16% (2x) to 20% (4x) on tutorial 0; that body is soft, so the Tiller
  should pay more on stony and metal bodies. Its own measure comes when it's built.
- Grade: invented device (science for the ground, spectacle for the machine).
- Run branch CLAWS: reach under the surface (metres), how fast it crunches, how hard a rock it
  can take.
- Elite (to settle): hardness 7-8, and it follows a deposit down when the seam dives.
- Overclocked **RAMPAGE** (to settle): it frenzies, crunching far faster, but flings boulders into
  cutters and haulers nearby and wanders off its deposit to tear at anything. Never the core.
- Lever: `spectacle_tiller`, how far it throws.
- Overlaps WEDGEROOT (hard ground too, by prying): Benjamin to say whether the Tiller replaces it.

### WEDGEROOT: hard ground, silently (MACHINES, stage 2-3)
Seed pods ahead of the face grow roots into cracks and pry the rock apart. Expanding grout and
hydraulic splitters reach 30-120 MPa against rock's 5-25 MPa, so it holds up (the accuracy
critic). The opposite of the sapper's few big booms: slow, cheap, constant. It reads in stages:
cracks, then a slab breaking off, then falling.
- Hook first: ground that is partly softened (a weakening fraction per region), not only loose
  or not.
- Run branch ROOTS: growth rate, depth, rock hardness. Elite: roots through magma crust, fed by
  heat sinks.
- Overclocked **BLIGHT:** the roots spread across the body on their own and strangle craft that sit
  still near them: drop-off points tangle and haulers are torn loose. They stop at the core.

### BROOD SHIP: the factory's second site (MACHINES, stage 2, after PRODUCTION WORKS)
A forward hatchery low over the busiest faces, building cutters there and taking spent cutters
back in for parts. Measured: cutters flying 2x everywhere did nothing, so it isn't about the
flight. Its worth is the reclaim (20/40/60% of the dead back as parts), and that needs a body
with a factory to measure.
- Run branch BROOD: bays, reclaim share. Elite: builds haulers too.
- Overclocked **BROODMOTHER:** a second cohort of cutters made from ground it eats; they live half as
  long and fly wild, striking haulers.

### TENDER: approved 28 Dec (HULLS 9 of 14, stage 3)
Benjamin, 28 Dec: "Tender:  Almost exaclty as described.  it has tiny repair drones that fix and refuel cutters with small lasers."

A field nurse that drains a flock's pooled wear and heat, and tops up its energy. It carries tiny
repair drones that dart out to the cutters and fix and refuel them with small lasers. In the sim
the repair stays a rate on the flock's pool (the cutters are statistics); the drones and their
short laser beams are the picture of that rate, drawn in hard-edged blocks and the game's own
light, never smooth lines. The energy it hands out comes from the swarm's store, booked. Cutters
living twice as long measured nothing on tutorial 0, so it waits for magma, blasts and defences,
where cutters die early.
- Run branch CARE. Elite: heavy hulls too.
- Overclocked **SURGEON:** grafts wreck parts onto a cohort, which works much faster. The grafts fail
  in showers of sparks and falling cutters.

### DOWSER: approved 28 Dec (HULLS 7 of 14, stage 3)
Benjamin, 28 Dec: "Dowser:  Good idea.  It applies seismic surveying equipment to reveal more and more of the fog of war in a semicircular pattern, revealing a bit more every time it strikes.  Those strikes also loosen grouns nearby kind of like the Tiller does but less effective."

- **What it does:** seismic surveying. It strikes the ground and the wave runs down and out in a
  half circle below it, lifting the fog a little further with every strike. Each strike also
  loosens the ground near it, like the Tiller but less.
- **What it buys:** sight on big bodies (bodies up to 25 km round are surveyed whole at the start,
  so the sight pays beyond that; cutters looking 2x as far measured nothing on tutorial 0), and
  some loosening anywhere.
- Run branch SOUNDING: range, depth, strike rate, how much each strike loosens. Elite: hears
  Hearts.
- Overclocked **ECHO:** one strike maps the whole body, but on living and civilised worlds every
  defence turns toward it.
- Lever: `dowse_wave`.

### MAW: approved 28 Dec (HULLS 14 of 14, stage 5, after the abductor)
Benjamin, 28 Dec: "Maw:  WOrks like a tiller but much larger.  It's closer to a bulldozer that uses it's incredible power to scrape up layers of material in a single direction and is irrespective of any specific material."

- **What it does:** a bulldozer the size of a district. It scrapes a layer of ground up in one
  direction, pass after pass, whatever the layer is made of: it doesn't pick its rock the way the
  Tiller does. The cross-section shows the planet losing its skin a layer at a time.
- **In the sim:** real ground removed or heaped as loose spoil for the cutters, all booked. It
  saves machines and frame cost, not energy: breaking rock costs per tonne whoever does it (about
  1 kWh/t), so it draws at least what cutters pay a kg. One or two per run, given a measured cost
  per unit before it's built.
- Run branch GULLET: blade width, layer depth, push speed. Elite: deeper layers in one pass.
- Overclocked **GORGE:** it scrapes two layers at once and leaves an overhang that falls on
  anything beneath.
- Lever: `maw_spew`.

### HELIOS FLOCK: approved 28 Dec (HULLS 11 of 14, stage 4; was HELIOSTAT FLOCK)
Benjamin, 28 Dec: "Helios Flock:  A supplementary energy generation unit useful on planets with high solar energy, flying around and generating passive energy for the swarm."

A flock of mirror kites flying over the swarm and feeding the energy colony: a supplementary
producer on the energy delta. Its yield falls with the square of the star's distance, worked out
from the body's temperature (180 K is about 2.4 AU and 240 W/m²; a 30 K comet is 86 AU and almost
nothing), so it is worth taking to worlds with strong sunlight. No run browned out on tutorial 0,
so it answers a wall of bigger bodies.
- Run branch MIRRORS. Elite: works in the body's shadow.
- Overclocked **BURNING GLASS:** the kites focus onto the Accumulator's furnace and double it. The
  focus wanders, scorching ground and couriers.

### Cut or merged
SLING (physics and evidence against it); ASSAYER becomes PULSE ORDER, a node; TETHER, MASS
DRIVER, TAPROOT, BUDDING and GATEMOUTH went into the LIFT (now EXPRESS COURIERS); FURROW WORM and LEVIATHAN are replaced
(one worm only: THE WORM, now THE EATER OF WORLDS); QUAKE CALLER and SUN TRAP were copies of the resonator and the solar
lance.

## Lottery-only units

They can't be bought; won once, they are permanent. Gated by the hull line like every outcome.
- **NECROMANCER** (already in the tree): a fast ship raising wrecks while energy lasts.
- **PHAGE** (approved 28 Dec; Benjamin: "Phage:  a localized flock that is driven by a large machine that generates specialized cutters that are far more effective than existing cutters, digging out a radius of material, recalling said drones, then moving on to another spot."): a big hive machine that settles on a spot and
  breeds a local flock of special cutters, far better than the swarm's own. They dig out a circle
  of ground around it, it calls them back inside, and it moves on to the next spot. Its cutters
  are built from booked mass and go back into it, nothing from nowhere; in the sim the flock is a
  local slot pool with a much higher cut rate.
- **SHEPHERD** (approved 28 Dec; Benjamin: "Shepherd:  Same basic idea, but it's a single use unit that flies down from the swarm, uses specialty lasers to cut a solid sphere of material out of the ground, then attaches a towing beam to it and flies directly back to the master swarm, cashing in the material 1 for 1 back home."): single use. It flies down from the swarm,
  cuts a solid sphere out of the ground with special lasers, locks a towing beam on it and flies
  straight back to the master swarm. The sphere is credited at home one for one: none of it is
  burned by the pulse. The hole is real (the ground over it can fall in), and the sphere's mass is
  booked off the body and onto the master swarm's book. Replaces the moonlet tow.
- **THE EATER OF WORLDS** (approved 28 Dec, was THE WORM; Benjamin: "The Eater of Worlds:  a giant worm, working its way through the earth with a wormhole entrance at its mouth.  That then sucks up material and then spits it back out at a wormhole exit for cutters to pick up easily, falling out of the wormhole exit and creating a mound of material."): a giant worm boring
  through the planet with a wormhole opening in its mouth. What it swallows comes out of a
  wormhole exit at the surface and falls as a mound of loose material for the cutters. It stops
  short of the core and eats craft in its path. Queued over many steps, never in one frame.
- **GATEMOUTH HOME:** needs the THROAT. Its far mouth opens in the master swarm itself, so the
  haul skips the return pulse.

## Overclocks for the units already planned

- Cutter **GORGER:** digests as it cuts and carries 3x; gorged cutters glow, and some burst,
  scattering their loads as rubble.
- Sapper **CHAIN:** chemical charges set off buried neighbours (sympathetic detonation is real;
  nuclear charges need fuzes for it); more cutters die.
- Accumulator **GLUTTON:** feeds from the ground under its feet and leaves glass the cutters cut
  slowly.
- Tunneler **HYDRA:** splits at a fork, each half with half the mass; every split shakes the
  shaft down onto the cutters in it.
- Heat sink **LEECH:** turns the magma's heat into energy (up to the Carnot limit, 79% here);
  where there is water, steam bursts.
- Siphon **LUNG:** drinks the air into the pulse as warp mass, so the pulse eats less of the
  haul; the winds it raises fling cutters.
- Forester **WILDFIRE:** its fires sweep whole forests to ash for the cutters, and jump to
  couriers.
- Abductor **THRALL:** catches rebuilt as a short-lived digging cohort (from the catch's own
  mass); they wander into the swarm's traffic.
- Hauler: open.

## PROVISION, the branch at the base (Benjamin, 28 Dec)

A meta branch from the Stellar Forge, stage 1. Two findings shape it: energy can't cross the
pulse (it "uses all its energy and a portion of its mass", the 23 Dec ruling), and a stock at
landfall does nothing unless it raises a rate. So "start with more" means more machines carried as
mass, and seed spent on research, all of it booked through the starter load and the outward pulse.
Sending a swarm already draws on the home stock, so every node is a trade against Forge spending.

**Bring more home**
- PULSE LENS (built): the pulse burns less of the haul.
- PULSE ORDER (was Assay and Pulse draw order): the pulse burns the cheapest matter first,
  oxygen, then silicon, never what a price names.
- TIGHT PULSE (meta now; a bigger version stays in the lottery).
- KEPT PARTS: the run's ships come home as parts, and the next run's first machines need no
  building.

**Start with more**
- TITHE (the game-flow critic): at the Gateway, choose what share of the stock goes down as seed.
  The seed pays for the run tree's first levels at landfall, in the order of the weights, debiting
  their mass and their energy. Research is the measured rate (4x draw: -10%).
- STARTER RIGS: more rate machines in the landfall fleet, carried as mass: haulers, a furnace
  ship, a fracker.
- FUEL STORES: energy goes as fuel (2.2 E a kg, booked) instead of a cache from nowhere.
- BROOD SEED (built) and ARRIVAL FLEET (fuller ships, not more of them).
- OUTWARD LENS: the outward pulse burns less of the seed.

On screen: the energy colony arrives swollen, kept parts drop as built machines, and the swarm
leaves heavier and slower when more comes home.

## For Benjamin

1. ~~The third tier's name.~~ Answered 28 Dec: Normal, Elite, Overclocked (OC).
2. Whether an OC unit replaces its elite in the build list, or is built beside it.
3. Which other units to keep. Approved 28 Dec: the FRACKER (was HARROW) and EXPRESS COURIERS
   (in place of the LIFT), the measured pair, to build first.
4. TITHE: is choosing the seed share at the Gateway a decision you want the player to make?
