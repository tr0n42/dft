# The destructive toybox

Benjamin, 3 Dec: put orbital weapons (orbital strikes, ion cannons, matter
annihilation devices and the like) into the explosions list, each with its
explosion and effects, ordered in with the weapons we have, with their
upgrade and efficacy levers.

Every entry is a kind of `Charge` (src/charge.rs). The ones marked
*coming* are listed in the test-blast panel greyed out. Each is built one at
a time with its own sequence of events, on the shared physics and look rules
(docs/explosion-rules.md). Nothing here is a new engine. Each kind is told
by **what its energy does to the ground**, and the shared pieces do the rest:
- **Crater and throw:** craters, thrown rock and a direction downrange.
- **Shock:** the shock in the rock and the dome.
- **Air blast:** the air blast scouring the ground and the rolling wave
  of material.
- **Heat:** melt and glass, the fireball and the light.

**Levers.** Two kinds of lever, kept apart:
- **Efficacy:** what the player or the spotter sets for each shot (yield,
  mass, aim). Free to change, within what has been unlocked.
- **Upgrades:** what research and production buy (bigger caps, cheaper
  shots, faster recharge, better aim). Each upgrade raises a cap or lowers
  a cost.

**Delivery.** These are the main ways a weapon gets to its target:
- **Buried:** a sapper digs it in.
- **Dart:** shot in from the ground.
- **From orbit:** a spotter drone marks a spot and a platform in orbit
  fires on it.
- **Swarm-made:** the swarm makes it on the ground.

**How real each kind is** (Benjamin, 8 Dec: "When in doubt, think about
how real of a thing you are planning. If it is science fiction then you can
defer to spectacle and art. If it is real and has measurable effects then
science takes precedence. Art is always the arbiter of the visual
representation to ensure continuity."). Every kind has a grade, and the
grade settles who leads when physics, spectacle and art pull apart:

| Grade | What it means | Who leads | Kinds |
|---|---|---|---|
| **Real** | It exists, and its effects are measured (tests, footage, craters on record) | **Science**, at spectacle 0. Spectacle goes only on the lever, above 0 | conventional, nuclear, kinetic strike, kinetic rain, solar lance, seismic resonator |
| **Real physics, never built** | Nobody has built one, but known physics says what it would do | **Science** for what that physics settles (energy, craters, what glows and why). **Spectacle** where physics leaves it open (the device itself, how it fails, what it looks like coming in) | antimatter, annihilation beam, ion cannon, plasma bolt, shaped charge |
| **Invented device** | A made-up machine doing real things (real chemistry, real ground) | **Science** for the chemistry and the ground. **Spectacle** for the device | fissure, acid; the swarm's machines (cutters, haulers and every other bot: made-up machines mining real ground; 13 Dec) |
| **Science fiction** | No known physics behind it | **Spectacle**. Science keeps only conservation (matter and energy are budgeted) and the kind's own consistency | gravity collapse, singularity seed |

At every grade, **art decides how it is drawn**: blocks, palettes,
painters, light, motion. That keeps the game looking like one game.
Science says what is there (hot rock glowing at 1,500 K, say). Art says
how the game draws it (the palette the game uses for glowing rock).

Orbital shots have a **lead time**: the screen gives the strike a few
seconds' warning (a real one from orbit would be on its way for a minute
or more; the accuracy critic, 10 Dec), so its crater is worked out ahead
and the screen shows it coming. Within
each tier, the order is roughly the order to build them.

## Tier 1: chemical (the start)

| Kind | Delivery | What it does | Efficacy levers | Upgrades | Status |
|---|---|---|---|---|---|
| **Conventional** | buried (sapper) | Chemical blast: a crater, brown fumes, vents early, no glow | yield; depth | charge recipe (RDX or slurry), yield cap, cost per kt | built |
| **Fissure** | dart from the ground | Cracks a fan of fissures, fills them with flowing explosive and fires them from the dart outward. The ground heaves, loosens and slumps into them, with no crater | yield (sets how far it reaches); where the dart goes in | fissure reach, explosive flow, dart depth | built |

## Tier 2: nuclear and the first orbital shot

| Kind | Delivery | What it does | Efficacy levers | Upgrades | Status |
|---|---|---|---|---|---|
| **Nuclear** | buried; on or over the ground | Fireball and flash, glowing gas, baked rock and glass. Prompt radiation; uranium left in the rubble | yield; depth or burst height | yield cap, uranium per kt, the fuser recovering uranium | built |
| **Kinetic strike** (orbital) | spotter marks it; a rod or slug from orbit | **All from motion**, ½mv²: <br>• **Rod or ball:** a long rod goes in deep and acts like a buried charge, raising a dome and venting. A ball stays near the top and acts like a surface blast. <br>• **Angle:** shallow strikes throw downrange, with a lopsided crater and little thrown uprange. <br>• **Speed:** above 12 km/s it vaporises into a glowing fireball. <br>• **Coming in:** a streak down at its angle, glowing in air. <br>• **Clean:** no radiation, no uranium. | mass; speed; shape (rod to ball); material (tungsten, iron, rock, ice); angle; heading | launcher speed (cap), mass per shot, tungsten (density), guidance (how close it lands), salvo size, recharge | **being built** |
| **Shaped** | buried, or dropped | A jet punched straight down: a narrow glowing shaft, then a plume shot back up the hole. Digs deep and narrow | yield; jet length (deeper or wider) | liner metal (deeper), standoff | coming |

## Tier 3: orbital platforms

| Kind | Delivery | What it does | Efficacy levers | Upgrades | Status |
|---|---|---|---|---|---|
| **Kinetic rain** (an upgrade of kinetic, not a new kind) | one call, many slugs | Dozens to thousands of small kinetic strikes over an ellipse, at staggered times. The ground is churned: craters overlap, and their thrown rock and waves of material cross each other | count; mass each; spread ellipse; how long it lasts | salvo size, spread control, dispenser reload | coming (with kinetic) |
| **Ion cannon** | spotter marks a point or a line; beam from orbit | A charged-particle beam heats a narrow column through air and rock: <br>• **Shaft:** rock flashes to plasma along it, drilling a glass-lined shaft. <br>• **Steam:** water and ice in its way blow out as steam. <br>• **Sweeping:** cuts a trench, with sprays of molten rock either side. <br>• **Look:** a blue-white beam with an ionised air sheath, a crackling glow at its foot, a plume of rock vapour. <br>• **No shock front:** steady, not a blast. The power, not a yield, sets how fast it bores. | power (MW to TW); beam width; time on target; sweep path and speed | power cap, focus (narrower is deeper), duty cycle, cooling (how long it can fire) | coming |
| **Solar lance** | an orbital mirror array focuses sunlight on a spot | Wide and slow, the opposite of the ion cannon: <br>• **Melt:** the ground glows red, then melts into a spreading pool of lava. <br>• **Burn:** plants burn and dark smoke rises. <br>• **Ice and water:** they boil off. <br>• Daylight side only. Cheap to run and very slow. | spot size (wider is cooler); time on target; drift path | mirror area (power), focus quality, tracking speed | coming |
| **Plasma bolt** | a magnetised plasma toroid fired from orbit | A ring of plasma that hits like a ball of fire: <br>• **Surface blast:** a dazzling flash, a broad shallow scorch and melt, and a strong air blast with its wave of material. <br>• **Shallow:** almost no penetration, so little crater depth. <br>• **Electrical:** wrecks the swarm's machines near it, but less widely than an EMP would (no swarm-wide EMP: Benjamin, 27 Nov). | energy; spread (focused or wide) | accelerator energy, compression (focus), recharge | coming |

## Tier 4: exotic

| Kind | Delivery | What it does | Efficacy levers | Upgrades | Status |
|---|---|---|---|---|---|
| **Antimatter** | buried; on or over the ground | Annihilation: a white-violet gamma flash and air glowing hundreds of metres round. A tight hot core, a crater twice a nuclear one's, a weak air blast, wide radiation | grams (yield); depth or height | containment (more grams), trap stability | built |
| **Annihilation beam** (orbital) | a stream of antimatter pellets fired down a line | A row of antimatter blasts walking along the ground, each with its white-violet flash and glow. A chain of craters merges into a gouge, and their waves of material cross | pellets; spacing; grams each; line length and direction | containment, pellet rate, aim | coming |
| **Gravity collapse** | buried, or dropped | Everything dragged inward and crushed: <br>• **Inward:** ground caves inward toward a point, the opposite of every other blast. <br>• **Glow:** a glowing ball of crushed matter forms. <br>• **Rebound:** a flash and rebound throw it back out. <br>• **Look:** the surroundings smeared toward it. | mass of the collapse; how long it holds before rebounding | field strength, hold time | coming |
| **Singularity seed** (orbital, a gravity upgrade) | a micro black hole dropped in | It falls through the ground and keeps going, eating a narrow tunnel. The ground caves into the tunnel behind it. It evaporates in a final flash deep down, a buried blast from inside the planet | seed mass (how long it lives and how hard its last flash is); where it goes in | seed mass cap, containment for the drop | coming |
| **Acid** | swarm-made pool, or dropped | Not a blast: superheated acid digests what it touches into hot slurry, which runs downhill and eats its way down. Built on the liquids and pouring, not the shock | volume; strength (how fast it digests); where it is poured | strength, volume per batch, neutraliser (stopping it) | coming |
| **Seismic resonator** | buried by a sapper or a tunneler | Shakes the ground at its own frequency: <br>• **Loose ground:** soil turns to slurry, slopes slide, and caves and old workings collapse into sinkholes. <br>• **Little blast,** and a long slow quake that spreads. Everything happens through the caving and settling we have. | power; frequency (loose soil or rock); time running | range, frequency tuning, run time | coming |

## Tier 5: end-game (scale, not new kinds)

| What | Built from | What it does | Levers |
|---|---|---|---|
| **Asteroid hammer** | kinetic, with the mass cap removed | A captured asteroid (10^9 to 10^15 kg) dropped at 20 to 70 km/s. Mt to Tt: <br>• **Crater:** a crater kilometres wide, its rim upturned. <br>• **Ejecta:** a curtain of rock thrown round the body. <br>• **Shock:** the ground shocked far round, the air blast scouring the planet. <br>• **After:** dust high over half the body. | asteroid mass; speed (how it is brought in); angle |
| **Lance barrage** | ion cannon, solar lance and plasma bolt together | Platforms working one target: the ion cannon cuts, the lance melts, the bolts clear the slag | which platforms; their timings |

## What each needs from the engine

- **Kinetic:**
  - A direction on a blast: built 3 Dec (`BlastTimeline::lean`, `Crater::lean`).
  - Penetration: built (units/kinetic.rs).
  - Strikes on their way told to the screen: built (`Sim::strikes`).
  - Spotters: to come (a drone that marks a spot and calls in a strike).
- **Kinetic rain, annihilation beam:** many blasts on one call, at staggered times and places. The working ahead of a blast (rule 10) must handle many at once.
- **Ion cannon, solar lance:** a heat source that moves over time, adding heat to the ground's cells as it goes. The sandbox's heat and melting are there already. New: a beam's way down through air and rock, and boiling as a blast (vapour pressure throwing rock).
- **Plasma bolt:** a surface blast with no penetration, plus wrecking the machines nearby.
- **Gravity, singularity:** ground moving inward. Caving and settling must handle a pull toward a point, not just down.
- **Acid:** a reacting liquid (the sandbox has liquids and reactions).
- **Seismic resonator:** ground loosened by shaking, then settling and caving as now, over a growing area.
