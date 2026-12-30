# Game-flow critic: Benjamin's taste

Read before every review. Newest last. Form: docs/critiques/taste/README.md.

## 15 Dec 2026: the game flow and the three kinds of upgrade

Benjamin, explaining game flow after the hauler levers and refits:

> "First and foremost, this game is an idler. You're watching things happen
> most of the time and you're making active decisions on upgrade PRIORITY,
> not the individuals themselves."

> "the selection we make is not for the individual upgrade, but for the
> tree of upgrades, unlocked sequentially."

> "All trees are reserached at the same time but our priority choices (the
> number of which will be upgradable via the meta), will get the lion's
> share. So for example, choosing Cutter will allocate 50 percent of
> research energy and resources to the Cutter branch and 25 percent to
> Swarm and Hauler."

> "That meta tree is the feature-unlocker and special effects hub. It does
> things like unlocks the Sapper and then the nuclear sapper, etc. It's job
> is to enhance the functionality of the swarm while the in-run upgrade tree
> is reset every time and are largely numerical upgrades like capacity and
> unit caps and in-run optimization."

> "I will be implementing a lottery system for permanent stat bonus and rare
> special upgrades. We will be using the lottery system to allow us to
> permanently upgrade our swarm right off the bat and to unlock exotic tech
> that can change the course of the game."

The whole explanation is in docs/design/upgrade-flow.md.

**Lessons.**
- Propose upgrades as parts of branches researched in parallel, with
  priority shares. Don't propose them as one-off purchases or as clicks
  the player makes.
- In-run ideas are numbers and in-run optimisation. Meta ideas unlock
  features and units, or change what a run can hold. Lottery ideas are
  permanent, and can be exotic.

## 15 Dec 2026: what this critic is for

Benjamin, on adding this critic:

> "In-Run is a dynamic tree for in-run optimization, meta are swarm and game
> progression, and lottery can range from simple +x% to a lever to absolute
> game changers. This critic should note HOW a feature can be leveraged so
> when the tech trees begin to take shape as our gameplay takes shape."

> "it doesn't really have precedence over implementation of game features,
> it will be essential to a complex and rewarding run-based meta
> progression."

> "Destruction is our hobby but consumption is our mandate."

**Lessons.**
- Every lever you name comes with how it is leveraged.
- Lottery ideas span the whole range, from small to game-changing.
- Destruction alone is off theme until it feeds consumption.

## 15 Dec 2026: the thrusters

Benjamin, on the hauler's levers: "flight speed and agility are the levers
for the thrusters. We'll have to invent levers as we go."

**Lesson.** Levers are invented as features are built, so this critic's
job is to find them in each new feature.

The hauler's first upgrade sets were Thrusters (flight speed, agility) and
Hauling Capacity (cargo); superseded the same day (below): one Thrusters upgrade.

## 15 Dec 2026: one movement upgrade; loading; what every ship gets

Benjamin's answers on the hauler's thrusters:

> "We can combine up/down/lateral movement as one upgrade."

> "Just combine movement into one upgrade type but multiple tiers of that type."

> "we also need upgrades to loading and unloading speed for haulers."

> "every ship type should also get durability upgrades, construction cost optimization (fewer parts, which all ships should be composed of), and energy reduction (not functional yet)."

**Lessons.**
- Prefer one upgrade type with many tiers over several narrow upgrades for the same function.
- Every unit kind has three shared levers: durability, fewer parts (construction cost) and energy reduction. Look for them in every new unit.
- For a carrier, throughput (loading and unloading) is a lever alongside capacity and speed.

## 15 Dec 2026: the energy economy

Benjamin:

> "Energy is not a cumulative economy like mass is. It's an economy of deltas with a usable reserve pool. If you review the old game "Total Annihilation" and later "Supreme Commander", it's energy is defined as a positive or negative delta with an expandable reserve pool. As long as you produce more energy than you consume, you are good. You can produce whatever you want. However, if enough damage is done to your energy production, you go into the negative and everything you produce starts eating the energy debt from your reserve pool. I want energy to work like that, with producers and consumers."

> "We generate energy from specific units both in the swarm and on the ground (heatsink, and more to come). This production is offset by drone creation, parts creation, maintenance, research, and other end-of-run mechanics I'll define later."

> "begin the game flow critic thinking about how we can integrate this into upgrades and the game at large."

**Lessons.**
- Energy is a flow: production minus consumption, plus a reserve pool that can be expanded.
- Look in every feature for its producers and its consumers.
- Treat energy as its own branch of tension: losing production is a threat; the reserve is a buffer you can upgrade.

## 15 Dec 2026: the Accumulator and the energy storage ships

Benjamin:

> "It will start out churning and burning but evenutally we'll be able to make it more efficient as we go. This will cost mass (starting with the most efficient elements to burn or use in abundance) and give energy. This way, the swarm only consumes energy and the accumulator produces it along with the heatsink."

> "the accumulator's spare energy is containerized in some form and hauled back to the swarm for storage in energy storage ships."

**Lessons.**
- Energy production lives in units in the world, and the swarm only consumes.
- A converter's efficiency is an upgrade ladder that starts crude.
- Energy moves as cargo (cells) between the producers and the storage ships, as mass does.

### 20 Dec 2026: energy storage
Benjamin, told the swarm built 28 storage ships in 20 minutes once power was booked by the economy: "I think we should
have a storage cap that is upgradeable via the tech tree. I also think we need a procgen system that allows us to
build ships of varying capacity, kind of like we did with the mass storage ships."

**Lessons.**
- Capacity caps are upgrade levers, not fixed rules.
- Storage machines come in procedurally varied sizes, as the haulers do.

### 20 Dec, energy storage as one creature
Benjamin, shown the director's three directions for procedural energy storage ships (Replete Comb recommended, Volta's
Pile, the Siphonophore): "i like 3 actually. why don't we make an exppandable creature that acts as the status for our
current power situation, engorged when storage is full and anemic when empty. all power-based couriers emanate from
it's hatcheries. give power several types of density, which will also be an upgrade path. each is a color and
lighting based on it's origin following each tech level of the accumulator. I'd imagine it floating above the swarm."

**Lessons.**
- Power density (one per Accumulator tech level, each its own colour) is an upgrade path.
- Distribution over large planets is a growth he wants to see: children and orbital umbilicals growing with the swarm.

### 20 Dec, power is a delta and a store
Benjamin, on whether distance should matter for power on large planets (relays, umbilicals, runners): "also the general
rule for power is that it's a delta and storage so we don't need to track every power cell movement. you're right that
it's picture only."

**Lesson.** Power levers act on the delta and the store (rates, cap, density), never on per-place delivery or logistics.

### 20 Dec, the energy creature picked
Benjamin, picking among the director's takes on the energy creature: "I like the colony. let's make it about 75 percent
mechanical and 25 percent bio. correct on the ring following the swarm's growth. accumulators shouldn't be traversing
the whole planet earlier than the swarm arrives on the other pole. if we complete these two rings, then the mass side
and energy sides of the economy get a visual representation. Right respect to the umbilicals, since we're going to have
so much of it (gaps are acceptable here, too), we chould design a system much like normal ships to allow us procedural
generation of all connective objects."

**Lesson.** Nothing runs ahead of the swarm: Accumulators and the energy colony spread only as far as the swarm has. The mass ring and the energy ring are milestones of a run.

### 28 Dec, a third tier from the lottery, and a branch for carrying home and starting out
Benjamin, asking for more drone types (after the meta tree's 14 questions were answered): "I'd like to add more
progression to the game in the form of additional drone types, including special ones that can only be procured
through the lottery system. I'd suggest we even add a third tier to each drone that can only be procured through the
lottery system. One thing I'd like to point out as far as meta upgrades that will affect future runs is that there
should be a branch at the base of the meta tree that lets you bring more material back as well as start with more
material and energy upon entering orbit." And: "we haven't implemented the factory system of the game but it will
simply be a representation of the simulation and therefore any logistical drone types would be boons to that system
that's currently underdeveloped."

**Lessons.**
- Every drone has three tiers: base, elite (meta), and a third that only the lottery gives.
- Some drone types are lottery-only and can never be bought.
- The meta tree's base holds a branch for carrying more home and starting each run with more material and energy.
- Logistics drones are welcome as boons to the factory, which is a picture of the simulation's flows.

### 28 Dec, the tiers named
Benjamin, reading the roster (docs/design/unit-roster.md), whose third tier was called STRAIN as a working name: "the
verbage for higher tier units will be Normal, Elite, and Overclocked. OC Units behave erratically as you outlined."

**Lessons.**
- The three tiers are Normal, Elite and Overclocked, OC for short. Use those words on screen and in proposals.
- OC units behave erratically: the roster's rules stand (a new trick, visible harm near it within a minute, never the core).

### 28 Dec, the Fracker approved (was the harrow)
Benjamin, going through the roster: "Harrow: Approved but call it the Fracker. It works a lot like the fuel air bomb we
have implemented. It buried itself much like the sapper, extends its tentacles acorss a field, then emerges back to the
surface, detonating the tentacles to create an explosion that churns the ground up around the tentacles."

**Lessons.**
- A loosening unit he approves works by blasting, not by dragging tools: the proposal's ripper tines became a buried
  machine that lays explosive tentacles and fires them.
- New units reuse what is built (the fissure charge, the sapper's way down) and say so.

### 28 Dec, Express Couriers approved (in place of the lift)
Benjamin, going through the roster, after THE LIFT (a courier rope per flock): "Express Couriers:  Cover areas of high
traffic where Haulers are struggling to keep up with demand.  A stream of couriers that visit waiting batches of
cutters, grabs material, and heads up.  It's purpose is to help even our demand spikes for haulage."

**Lesson.** Logistics units answer demand where it spikes, not by fixed assignment: the haulers are the steady service
and a support unit flattens the peaks.

### 28 Dec, the Tiller approved (new)
Benjamin: "Tiller:  Works its way along the surface, preferring harder ground, crunching up the nearby material into
easily collectible loose rock for collectors to quickly grab.  It works more laterally than deep but tries to stick to
deposits of harder material exposed to the surface.  it reaches an upgradeable number of meters under the surface and
becomes the main scouring agent.  I prefer it actually dig and toss material around like a creature instead of a
precision instrument."

**Lesson.** The swarm's ground work has roles: the Fracker's blasts, a steady scouring agent at the surface (the
Tiller), the cutters gathering. Depth reached is an upgrade lever.

### 28 Dec, six more approved: Dowser, Maw, Helios Flock, Phage, Shepherd, the Eater of Worlds
Benjamin, going through the roster, word for word:
"Dowser:  Good idea.  It applies seismic surveying equipment to reveal more and more of the fog of war in a semicircular
pattern, revealing a bit more every time it strikes.  Those strikes also loosen grouns nearby kind of like the Tiller
does but less effective."
"Maw:  WOrks like a tiller but much larger.  It's closer to a bulldozer that uses it's incredible power to scrape up
layers of material in a single direction and is irrespective of any specific material."
"Helios Flock:  A supplementary energy generation unit useful on planets with high solar energy, flying around and
generating passive energy for the swarm."
"Phage:  a localized flock that is driven by a large machine that generates specialized cutters that are far more
effective than existing cutters, digging out a radius of material, recalling said drones, then moving on to another
spot."
"Shepherd:  Same basic idea, but it's a single use unit that flies down from the swarm, uses specialty lasers to cut a
solid sphere of material out of the ground, then attaches a towing beam to it and flies directly back to the master
swarm, cashing in the material 1 for 1 back home."
"The Eater of Worlds:  a giant worm, working its way through the earth with a wormhole entrance at its mouth.  That then
sucks up material and then spits it back out at a wormhole exit for cutters to pick up easily, falling out of the
wormhole exit and creating a mound of material."

**Lessons.**
- Units that only show something (sight) also do a little real work (the Dowser loosens).
- Units scale by doing the same job bigger (Tiller to Maw) and differ in what they pick (the Tiller seeks hard ground,
  the Maw takes everything).
- Lottery-only units are big set pieces with a clear cycle (settle, dig, recall, move on; cut, tow, cash in) and a
  payoff the player can count (material home one for one).

## 28 Dec 2026: the small start and remote sites

Benjamin, asked whether RETURN TO SWARM should open after a share of the body is eaten (the game-flow and accuracy
critics' recommendation: cutters eat from the outside in, so little is left after the core) or only after the core:

> "After a share eaten"

And on offline income from remote sites:

> "I agree with a meta upgrade concept, but I think we should wrap it into a ship hole called the freighter. It is used
> when we return to the swarm and jumps material to the master swarm through a wormhole. That way, it doesn't take
> thousands of years to return home. This enables a partial passive income on other planets. Upgrades to this would be
> maximum number of concurrent planets being harvested, size of the freighter, speed of the freighter, and whether or
> not we can retrieve hearts from the core"

**Lessons.**
- An idle mechanic is carried by a machine the player can see and upgrade (a freighter), not an abstract rate or cap.
- Its upgrades are the machine's own numbers (how many, how big, how fast) plus one capability gate (Hearts).
- Distance is solved in fiction (a wormhole) rather than paid as years of travel, when it would otherwise stall play.

**Verdict on the game-flow critic.** Agreed with its hook 4 (gate on share eaten, the core as the site's finale). Went
past its "a site never takes a Heart" (HEART WATCH): retrieving Hearts becomes a freighter upgrade.

## 29 Dec 2026: no tiers for the cutter or the Accumulator

Benjamin, looking at the unit-set page (every unit in Normal, Elite and Overclocked):

> "there are no elite variants of cutters. also there are no variants of the accumulator. go ahead and remove those."

**Lessons.**
- Not every unit takes the tier ladder: the cutter (the swarm itself) and the Accumulator (the reactor every run lands)
  stay one tier. Don't propose Elite or Overclocked versions of them.

## 29 Dec 2026: the start's base economy, and a swarm that doesn't ring the body

Benjamin, reassessing the start of the game:

> "let's reassess the start of the game and establish a base economy. you should be able to play through the first
> couple levels (all procgen) without any upgrades whatsoever."

> "Also alter these beginning swarms to not engulf the entire body but to sit over the entry point and not grow much in
> width. we'll star surrounding a body when haulers come into play."

**Lessons.**
- The first rungs must be finishable on the base economy alone: upgrades speed a run, they never unlock finishing it.
- Measure the base economy (material, energy made and spent, parts, cutters, time) before pricing anything on it.
- How far the mother swarm spreads is itself progression: a small swarm sits over its entry point; ringing the body
  comes with haulers.

### 30 Dec 2026: the economy test before life; no lottery, no director weapons in it

Benjamin, asking for every unit usable in the sims with a full set of upgrades and "a full economy test as we work up the meta tree to find where our roadblocks occur before we implement life on planets": "Do not apply any weapons sandbox attacks that the director can fire. that is going to be our big end-game push is better ways of removing life from planets." And: "The lottery function should not be tested now because that's what adds flavor to runs and nothing should directly depend on it."

**Lessons.**
- The lottery is flavour: no step of progression may need a lottery win (no lottery-only unit or overclock on a required path).
- Director-fired weapons (orbital strikes and the like) belong to the end game's life-removal push, not to the planet-eating economy.
- The economy is proven end to end (bigger planets, meta bought, run tree climbed) before the biggest features are built on it.
