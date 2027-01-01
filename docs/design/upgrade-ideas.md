# Upgrade ideas: the ledger

Ideas for the upgrade trees, collected feature by feature (mostly from the
game-flow critic, `.claude/agents/critic-gameflow.md`), kept here until the
trees take shape. Game flow and the three kinds: docs/design/upgrade-flow.md.
The levers themselves: data/levers.toml.

The game-flow critic reads this file before each review. It builds on the
ideas here and doesn't repeat them.

Each idea has:

- **kind**: in-run, meta or lottery;
- **where**: the branch and set it belongs to;
- **how**: the lever it raises or the behaviour it adds, and what the
  player sees change;
- **from**: the review it came from (docs/critiques/...);
- **status**: idea, liked (Benjamin), built, or dropped (with his words).

Benjamin decides what moves past "idea". The author (Claude) adds ideas
from each review here, and never marks them liked on its own.

## In-run (reset every run; numbers and in-run optimisation)

- **Ship volume** (Swarm > Grid > Gestation). Raises the segment range (`segs` [4,9], then [6,12], then [8,16]) and `new_segs`: longer beetles. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Lean tanks** (Grid). A segment's hull mass (`seg_mass`) 80, 60, 45, 30 t: thinner plates, fewer cosmetic parts. Laddered against density so neither is clearly the better pick. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Faster budding** (Grid > Gestation). `build_when_full_s` 30, 20, 10, 0. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Containment** (Accumulator). The density multiplier as an in-run pick, worth nothing until deeper kinds are unlocked. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Settling.** Old light cells re-packed into the best kind at a rate (E/s): the top layer thins, the bottom thickens, the cap rises with no new hull; makes an unlock land at once. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Ballast pick.** While Grid is the priority pick, segments are cheaper but cutters lose share. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Accumulator branch** (its own branch). Throat raises the burn rate: the maw widens and the stacks pour harder. Omnivory makes "anything else" burn better. Cells raise the buffer and cell size. A priority pick trades growth now for energy. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Ship capacity** (Swarm > grid). Raises `ship_e` and `max_ships`: longer cell banks. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.

- **Grid** (Swarm > grid). Three upgrades in order. Capacitors raise the reserve cap, ×1.5 a tier. Digestion speeds up processing (`digest_s`; processing yield moves here). Trickle raises the mother swarm's own output. On screen, the mother swarm's storage organs swell and glow as the reserve fills. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Speed costs power.** Each thruster tier raises a hauler's running draw, and energy reduction in the same branch pays it back. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Heat sink output and count** (Heat sink > thermal). Raises `power_per_tonne` and `keep`. On screen, its tentacles glow brighter. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Refit Crews** (Swarm > refit crews). Raises the refit numbers: more refits at once (`per_fleet` 20, 10, 5), faster work (`work_s` 20 down to 5), faster descent. You see more courier strands, and faster ones. A priority pick on Swarm makes Hauler tiers spread faster. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Logistics** (Hauler > after Hauling Capacity). Hold doors (`unload_s`), then a fourth and fifth drop-off point per flock (`max_docks`), and patience (`max_stay_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Carapace** (Hauler). Raises service life (`life_s`). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Event horizon reach** (Accumulator > Containment). The black hole's `pull_m`, `ground_m`, `eat_cells_s` in a ladder (reach 30/40/55 m, cells 6/10/16 a second); its field arcs widen. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Digestion of the hole** (+x%, also lottery). `eat_e_per_kg` 2 -> 20 -> 200; the jets fire more often as it pays more. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Flare cadence and size** (Accumulator > Antimatter). Strikes every 90/60/40 s, 0.01/0.03/0.1 kt: more loose ground for the cutters (each costs its charge). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Zap discipline** (durability). `zap_m` shrinks to 0 over tiers, the gimbal's ribs drawn tighter. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **One more arch, rod or claw** per tier of a device: the upgrade shows on the machine. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Gait** (Accumulator > Legs). `walk_mps`, `step_m`, `roam_m`: walking raises antimatter's strikes, so Legs and Antimatter multiply. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Scavenger gait.** The black hole walks to the spot with the most loose ground (sappers' craters) to vacuum it. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Slag recovery** (furnace). Its drips and pours become a crust the cutters mine back, a share of the burnt mass. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **The Accumulator's parts as tier ladders** (Accumulator branch). Export pods 4 / 6 / 8 / 10 (Cells: buffer and cell size, lit from the bottom as it charges); chimneys 2 / 3 / 4 and a wider maw (Throat: burn rate, more smoke); a per-device crown ladder (spikes, horns, tower, ring); plate bands (durability: thicker plates); "fewer parts" (cheaper: a leaner outline, traded against the bands). Each tier lands as a part fitted by couriers, so the machine visibly grows. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **What runs through the veins** (Accumulator > Omnivory). The colour in the conduits' sight glass is the fuel being burned (`AccView.el`); each Omnivory tier adds a fuel that shows. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Containment** (Accumulator > each exotic device). Keeper drones 3/5/7/9 (fusion), talons 4/6/8 (black hole), the field pulled in (antimatter); each tier first lowers harm, then aims it (flares onto bare rock, then onto signals and defenders): destruction to consumption to silence. Pairs with Throat: a priority pick buys power or safety. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Flare pressure** (fusion). Flare odds rise with burn rate over containment; the star swells and flares more when overfed. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Accretion and Bite** (black hole). Held mass grows its reach (pull and ground radius as mass^1/3); Bite eats loose, then soft solid, then rock, the groove 4/8/16 m wide. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Showers into scree** (antimatter). Each strike's tracks shatter glassed cells to loose ground for the cutters. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Grid: Gestation and Lean Hulls** (Swarm > grid, beside Capacitors). Gestation raises the largest energy ship the swarm may design (25k → 100k → 400k E a ship): the line turns from many small honeypots into a few swollen ones. Lean Hulls lowers `ship_mass` per E stored (16 → 10 → 6 kg a E): thinner membrane, fewer back plates, mass freed for cutters. The cap pulls against the Accumulator's Throat: burning stops at the cap, so Throat without Capacitors stalls. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Burn efficiency** (Accumulator > Refinement; meta tiers too). A factor on E per kg: the stack flame shrinks, soot 0.03 → 0.01 → 0, the plume goes dark (Benjamin, 15 Dec: "churning and burning but eventually more efficient"). A stealth lever if waste is ever a signal. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Footing** (Accumulator > Legs). Widens `acc_secure`'s search (a fifth of a stride today) and adds a talon: the machine walks onto rubble fields it now avoids. Where the Scavenger gait goes. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Creature size** (Swarm > Grid > Growth). Continuous size: E per kg of creature (×0.8/0.6/0.4 mass per E) and a size limit in E (×1.5 a tier). from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Density refinement** (Accumulator > Containment). "Compression" ×1.25/1.5/2 within a tier; tiers roughly ×1/3/10/30/100. Split from size so the two picks compete. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Metabolism** (energy reduction). The creature leaks a small share of its store a second (0.1% → 0.05% → 0.02% → 0): something real for energy reduction to cut. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Glow** (silence). How bright the creature is at a given fill, for when light becomes a signal. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Engorged surge.** Above 95% full, builds and research run faster. **Peristalsis:** growth as a steady kg/s while full, not lumps. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.



- **Pulse capacitors** (Swarm > Grid, late): with the core below 25%, energy over the cap is banked into the pulse. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea (conflicts with accuracy: a kg is 2e10 E).
- **Departure drill** (Swarm > Exit): `recall_s`, `scrap_s`, `depart_s` shrink. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Assay** (Hauler or Swarm branch). Haulers sort ore into named elements before the pulse, so the haul comes home already converted; cargo glows by element. A run pick that competes with home conversion. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Appetite** (priority). Cutters lean toward cells holding the element the Forge wants, +10/20/30% of their time. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Brood pressure** (Swarm). Each level lowers the cutter cost growth (`harvester.energy_cost_growth`: 1.0003 -> 1.0002 -> 1.00015 -> 1.0001); a priority pick visibly fattens the ring. Needs a base growth above 1 (the tutorial's is 1 today). from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Drop-off points** (Hauler > Logistics). `fleet.max_docks` 1 -> 2 -> 3 -> 4 (the tutorial now runs on 1): cutters queue at one hauler, then more stations open. Cutter time spent waiting: 36% at 1 point, 19% at 2, 8.5% at 4 (sweep). Could take Lean drives' place. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Keels** (Cargo > Hulls). Each new cargo ship built 1.5x the last: the ship count grows with the log of the haul; a staircase of ever-longer hulls. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **The core finale on Cutting power** (Cutters, late levels). The core alone takes the run's last 5 min whatever the swarm's size; Cutting power is the one branch that shortens it, a moment to switch priority when the core is bared. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.

- **Scoops** (Cutters). `loose_s` 1.0 -> 0.6 -> 0.35 s: rubble behind every loosener goes faster; multiplies with Cutting power. Measured alone (0.35x): no effect on tutorial 0 (18.9 min, spread 18.2-19.8 baseline); worth it beside a fracker or sapper. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **Descent** (Swarm). The mother swarm hovers lower (400/300/200/150 m), shortening every lift. Measured 150 -> 100 m on tutorial 0: no effect (17.8, spread 17.0-20.3). from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **Rubble economy** (Cutters, while picked). Loosened cells stay loose longer, so fracker and sapper work piles up for the flocks. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **Taming** (last set of each OC unit's branch). The overclock's hazard x0.7 a level: a priority pick buys output or safety. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.

- **Shovelling** (Tiller CLAWS, last set). Its throws lean toward the nearest working flock: rubble lands where cutters already are. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Aftershock** (Dowser SOUNDING). Each slam's loosening grows with the slams at that spot: a Dowser that stays put becomes a slow Fracker, sight traded against yield. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Prepositioning** (Express DISPATCH, late). The stream waits where the Fracker last fired, before the queue builds. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Taming, aimed** (every OC branch). First it shrinks the harm (the `<kind>_oc_hazard` factor, built 28 Dec), then it aims it at defenders and fauna, not cutters: destruction becomes the hunt. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **The rigs' levers as tier ladders** (each unit's run branch): tiller reach 4 -> 6 -> 9 -> 13 m; fracker tentacles 6 -> 8 -> 10 -> 12, reach 40 -> 55 -> 75, band 3.5 -> 4.5 -> 6; express loads 12 -> 18 -> 27 -> 40, spots 2 -> 3 -> 4; dowser range 320 -> 450 -> 640, loosen 8 -> 12 -> 16; tender ration 1500 -> 2250 -> 3400; helios kites 60 -> 90 -> 135 -> 200; maw layer 3 -> 4 -> 5.5; shepherd radius 7 -> 10 -> 14 -> 20. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.

- **Descent** (Swarm, on pebbles). The mother swarm hovers lower; on a pebble the lift is nearly the whole trip, so it pays where it measured nothing on the 1 km rock. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Remnant brood** (late in a run). Breeds long-lived cutters for the site, so leaving a remnant costs the run less. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Cutter flight / reach for direct delivery** (Cutters). While cutters fly their own loads home (before HAULERS), each trip is about 2 × lift ÷ speed; worth more on each bigger rung if the mother swarm's height grows with the body. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Molts** (every run-tree branch). Every fifth level of a branch is a molt: the units' look changes and they gain a small behaviour (TUNNELERS level 10 sinks one shaft to the core: core_share down for the run), giving the long tail of small levels breakpoints worth aiming priority at; the swarm shows what binds it (energy, stock, reach) so a priority pick is informed. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.


## Meta (between runs; swarm and game progression, unlocks)

- **One cell kind per Accumulator device.** Unlocking the fission device unlocks fission cells, and so on (Benjamin, 20 Dec: "following each tech level of the accumulator"). from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Kits as trophies.** Each kind of world eaten unlocks an insect kit; the fleet becomes a record of what was eaten. Replaces the `ship_kit` slider. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Arrival fleet.** More, longer and fuller ships at landfall (`start_ships`, `start_segs`, `start_fill`). from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Device tiers.** Meta fits fission, then fusion and the rest; in-run tiers tune each. A new organ grows in its back. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Grazing.** It walks to fuel in the ground (coal seams, sulfur, plants) and eats it with its maw. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Herd.** A second and a third Accumulator, each fitted differently. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Charge goes home.** The ships' charge at launch is the next run's starting fill. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.

- **The swarm is the battery.** Every unit's power cells (the recipes' "stores beamed energy") add to the reserve cap. The reserve grows as the swarm replicates, and a hauler that is lost takes its power with it. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Hunger.** While in debt, the mother swarm burns its own stockpile for energy rather than stopping: a starving swarm eats itself. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Triage.** Choose which consumer is fed first while in debt: a priority choice, which suits an idler. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Mother trickle grows with the mother swarm.** `base_power` scales with how far the mother swarm has grown. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **The Reactor**, a producer to unlock (docs/design/game-design-plan.md). from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Castes.** The swarm keeps a hauler design per flock instead of one for all: sprinters (agility) for far flocks, barges (hold) for near ones, chosen by trip length. It changes how the swarm plays, not only how fast. Needs a target per hauler (hook below). from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Overhaul.** Each refit also renews service life, and couriers break down spent haulers for their mass: the swarm eats its own dead. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Tier ceilings.** The meta tree raises a lever's `max_tier`; this is how meta decides what a run can hold. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Hybrid hearts.** A higher device keeps a lower one's effects (the black hole with antimatter's strikes): the effects are separate data rows. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Feeding the hole on purpose.** Cutters near the end of their life fly into the hole as their last trip. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **The parts library is the meta tree** (meta). Each unlock adds a family of parts (shared or device-only) that later runs' generators draw from, so the machine you land with shows how far the meta has come. **Adaptation** turns on planet-weighted picking: parts that fit the world pay (a gas-class lung burns volatiles better on an ice moon). from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Recapture** (meta). A hole Accumulator drinks the furnace's real exhaust (10/25/50%). **Lens survey**: the hole's lens shows the next body's make-up at launch. **Wardens**: old cutters retire as keepers. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Brood chambers.** An energy ship full for N minutes splits and spends its charge building cutters at a discount: storage becomes replication. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Mid-run reinforcement.** At a share of the body eaten, a second Accumulator falls from orbit as a kinetic strike (the testbed's `drop_accumulator`); meta upgrades choose its device and where it lands. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Build trigger.** The rule for building energy ships as data: from "full with fuel waiting" to "bought before a deficit". from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Density tiers** unlocked with each Accumulator device; **arrival size and fill**; **durability** (membrane and armour plates). from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **The creature comes home.** It keeps 10/25/50% of its size into the next run. **Reflexes:** its fill moves the priority shares. **Ring closure** as a milestone. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.



- **Pulse lens** (built 23 Dec): the pulse's share of the mass 10% -> x0.8 a level. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: built.
- **Warp coils** (built 23 Dec): warp +0.25 a level (speed = warp^3 c). Empty until the years passed feed something. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: built.
- **Brood seed** (built 23 Dec): +60 starting cutters and +150 t seed a level, through the recorded "meta" economy change. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: built.
- **Deep survey / Wide survey** (built 23 Dec): more samples, narrower bands, the core named (and its purity); more elements read. A third tier, **core reading** (kind, then size, then purity), partly built into Deep survey. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: built.
- **Research paths and steps**: `paths` 4 -> 5, `steps` 10 -> 20 -> 100 from the Forge. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Cards**: 3 -> 4 -> 5 offered; one reroll a visit; one card held over. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Grade multiplies the reward** (core value, lottery spins), so the F card isn't always taken. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea (for Benjamin).
- **Bounties**: Forge costs name elements (Ni, Co, S) on top of mass, so the cards' element lists decide the pick. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Megacity milestones**: districts at mass and run milestones; each core set in the city as a reliquary. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Shopping list** (VOYAGE). Pin a node: the cards rank elements by its price, and a card is marked "finishes SAPPER". from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Home digests while you hunt** (MATTER). The hold converts over the next run's game time, so conversion rate means something; a refinery to watch at home. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **First of its kind** (MATTER). A first-capture bonus per core kind (+1 sample on every later core of that kind): the CORES tab pays like a Pokédex. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Transmutation** (stage 4, paid in Hearts). Bulk elements turned into a scarce one at a poor rate, so a bad run of Surveys can't block a node for good. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Pulse draw order** (VOYAGE, beside Pulse lens). What the pulse and a launch burn: O first, then Si, never anything a price names. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Replicator lineage** (SWARM). A permanent cut to the cutter cost growth, bought with cores: replication gets cheaper run to run. Paired with Lean frames (the in-run cut to base cost). from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Cargo keel classes** (MACHINES). Bigger cargo hull classes for good, so bodies 1,000 times the tutorial's don't need thousands of ships. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Planet mutators** (VOYAGE / the star map's offers, beside the difficulty slider). Each body on offer carries mutators that make it harder or easier (Benjamin, 24 Dec: "we can always adjust the overall difficulty of a planet later. Maybe we apply mutators to planets to make them more or less difficult later on. an idea to check out during gameplay testing."). The base economy stays fixed (cutters 2x cut and 2x hold since 24 Dec), and a planet's difficulty moves through its mutators. from: Benjamin, 24 Dec. Status: idea (to try in playtesting).

- **TITHE** (PROVISION). At the Gateway the player sets the share of the stock sent as seed; the seed pre-pays the run tree's first levels in weight order (kg and E). Research draw 4x measured -10% on tutorial 0. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **MUTATE** (Accelerator). A costlier spin rolling only within one named elite's overclocks. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **The roster of 28 Dec** (FRACKER, approved 28 Dec, was HARROW; EXPRESS COURIERS, approved 28 Dec, in place of the LIFT; TILLER, TENDER, DOWSER, MAW and HELIOS FLOCK, approved 28 Dec; WEDGEROOT, BROOD SHIP; PROVISION's nodes): docs/design/unit-roster.md. from: docs/critiques/2026-12-28-unit-roster/. Status: idea.

- **Doctrine** (one node per kind). Where a rig goes: the Dowser to uncharted frontier, the Shepherd to the richest disc, the Tender to the most-worn flock, the Express to the fastest-growing queue. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Assay halter** (Shepherd). It cuts its sphere where the disc holds most of an element the Forge is pricing: the 1:1 cash-in becomes a targeted buy. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Seismic census** (Dowser line, Elite+). What the Dowser hears on this body raises the odds the next survey offers a Heart or a rich body. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.

- **OUTPOSTS** (with RETURN TO SWARM): site efficiency, more sites, remnant share, site core (samples only), as proposed; the transit loss through the existing `pulse_share(ly)`, so PULSE LENS, PULSE ORDER and TIGHT PULSE pay for sites too. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **The offline window** (hours, rate and length): starts small and is raised by nodes (Cookie Clicker's Twin Gates: 5% for about an hour to start). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **FUEL STORES** (PROVISION). The mother swarm's store as the cutters-only run's purse, +25% a tier; its organs thin as it drains. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **SITE DOCTRINE.** The remnant's make-up set by priority weights (cutters, haulers, weapons). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **GARRISON.** Weapons left with a remnant; an unarmed one can be held off for good by defences (the site shows HELD). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **HEART WATCH.** A site never takes a Heart, but when it bares one it calls the swarm back for a short active run to claim it. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **BIGGER BODIES paired with RETURN TO SWARM**: sites only pay on bodies that take hours. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **ROVING** (VOYAGE, after THE FREIGHTER). The swarm goes straight from one body to the next for N runs; the freighter carries the haul home; home every N bodies. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **Doctrines in opposed pairs** (capstones). HOLLOW WORLDS (inside-out, core first) against LOCUST TIDE (outside-in): taking one closes the other for the galaxy. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **INSTINCTS** (KNOWLEDGE). The AI modules' foresight is bought: the advisor looks two purchases ahead, the survey picker learns bold picks; cruise itself stays free. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **Galaxy character.** Each new galaxy is young (soft, small bodies), old (dense giants) or Heart-thick: planet mutators at galaxy scale, so the reset is a choice. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.


## Lottery (passive, permanent, special; from +x% to game changers)

- **+10% `seg_e`**, or +1 segment on every ship at arrival. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Gravid fleet** (new behaviour). A full ship at its most segments buds a free 2-segment daughter every N minutes. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Lightless keel** (new behaviour). Singularity fluid emits nothing; ships mostly singularity go dark: the first silence lever. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Collapse** (game changer). At a run's end every ship holding singularity sinks into the core as a seed singularity; the world's mass comes home as next run's fleet, packed densest. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **+15% energy per kg from one element**, rolled each run. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Antimatter cells into charges** (new behaviour). The fuser makes sapper charges from its cells, so overflow becomes blasts. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Event horizon** (game changer). The black hole eats anything. At the run's end it drops its singularity into the core: the planet's last flood of energy. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **Brood** (game changer). An Accumulator kept full long enough lays a juvenile. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: idea.
- **A silence ladder** (theme). The furnace is loud and the black hole silent. from: docs/critiques/2026-12-15-accumulator/gameflow.md. Status: dropped 23 Dec (Benjamin: the prey is quiet out of fear; the swarm never hides).

- **+10% reserve cap** (small). from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Blast harvest** (new behaviour). Each sapper blast pays back a share of its yield as energy: destruction feeds the mandate. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Overflow becomes growth** (new behaviour). Energy wasted over a full reserve lengthens the mother swarm. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Cold world** (game changer). Once the mother swarm surrounds a body, it drinks the core's heat, so power grows with how much of the planet has been eaten. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Dark battery** (game changer). The reserve carries over between runs. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.
- **Waste is a signal** (theme). Energy wasted is heat given off, which a dark forest notices. from: docs/critiques/2026-12-15-energy/gameflow.md. Status: idea.

- **Head start** (small). Every run starts at hold 1 and agility 1. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Digestion in flight** (new behaviour). Haulers process their load on the way up and arrive with the energy already made: the hold becomes a stomach. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Budding** (game changer). A full top-tier hauler stops at the end of its lift and roots as a new segment of the mother swarm (`mother_kg_per_m`), so every later trip is shorter: the swarm replicates through its own logistics. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: idea.
- **Dark hull** (game changer, silence). Biomechanical fins replace the flames, and civilisations don't escalate against haulers: silence as a stat. from: docs/critiques/2026-12-15-levers-refit/gameflow.md. Status: dropped 23 Dec (Benjamin: the prey is quiet out of fear; the swarm never hides).
- **Zapped matter is caught** (new behaviour). A zap books its mass into an antimatter cell. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Hawking bloom** (game changer). At the run's end the held hole evaporates in one flash worth all it ate, which the next run starts with as charge. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Feral orbit** (game changer). An antimatter Accumulator throws its strikes at whatever on the surface makes signals: the strike becomes a silencer. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **Matter-class parts** (small). +5% energy from one matter class for each part of that class fitted. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Trophies** (new behaviour). A silenced civilisation or caught fauna leaves a piece grafted onto the Accumulator for good (a dish antenna, a skull), with a small bonus: the menagerie worn on its back. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Heredity** (game changer). Each run's Accumulator is bred from the last run's best: its build sheet carried over and mutated, parts that paid kept. The machine evolves across runs. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Solar wind** (new behaviour): fusion's flares strip the air above into its hopper. **Heirloom singularity** (game changer): the hole keeps its mass from run to run. **Unmastered** (game changer): every cutter a device kills is rebuilt from its own mass. from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **+10% ship capacity** (small). from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Hunting drop** (new behaviour). The reinforcement's strike aims at the loudest signal on the surface; the crater silences a civilisation and the machine eats what is left. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Clean burn** (new behaviour). The furnace runs at efficiency tier 3 from the start: no flame, only heat shimmer. The loudest machine goes quiet. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Swollen queen** (game changer). One energy ship has no cap and grows all run, its membrane spreading over the mother swarm; at launch its charge becomes the next run's starting pool and seeds a second mother swarm. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **+15% density** for one tier (small). **Anemic frenzy:** below 10% full, cutters cut faster and wear out faster. **Grid drinker:** runners drain civilisations' power plants. **Tapped worlds** (game changer): each finished world keeps a relay in its core, a permanent trickle into later runs. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.



- **+5% of the haul survives the pulse** (small). from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Spore pulse** (new behaviour): the return pulse seeds the two bodies not chosen; met again, they start part-eaten, more so the more years have passed. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Husk drive** (game changer): the pulse burns what is left of the body, not the haul; the world goes to nothing and the haul comes home whole. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: idea.
- **Dark wake** (game changer, silence): the pulse leaves no flash; civilisations near the route never notice. from: docs/critiques/2026-12-23-home-base/gameflow.md. Status: dropped 23 Dec (Benjamin: the prey is quiet out of fear; the swarm never hides).
- **+10% samples from Nickel cores; +5% conversion efficiency** (+x%). from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Marrow** (new behaviour). The core's inclusion (troilite, pyrite) pays samples too. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Lode sense** (new behaviour). Every card shows one lode element. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Philosopher's maw** (game changer). The hold's oxygen (32% of everything gathered) converts into whatever the cheapest unaffordable price lacks. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Hoard interest** (game changer). The vault's unspent cores yield samples every run, compounding. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **+1 drop-off point a flock from the start; cutter cost growth -10%** (small). from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Carrion rain** (new behaviour). Worn-out cutters dive onto the bared core as their last bite, so the swarm's size speeds the finale (thousands wear out each run). Near "Feeding the hole on purpose". from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **Engulf** (game changer). Once a share of the core's surface is bare, the swarm closes over it and lifts it out whole: the finale gone, the core one purity step better. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.

- **+10% loose pickup speed** (small). from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **Herd of moons** (new behaviour). SHEPHERD's towed moonlet becomes one of the next survey's offers, already part-eaten (builds on Spore pulse). from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea. Conflict: Benjamin's SHEPHERD (28 Dec) cuts a sphere from the ground and takes it home instead of towing a moonlet.
- **GATEMOUTH HOME** (game changer). The THROAT's far mouth opens in the master swarm: the haul skips the return pulse. from: docs/critiques/2026-12-28-unit-roster/gameflow.md. Status: idea.
- **Overclocked units** (the third tier, lottery only, named Normal / Elite / Overclocked by Benjamin 28 Dec) and the lottery-only units PHAGE, SHEPHERD, THE EATER OF WORLDS (all three approved 28 Dec): docs/design/unit-roster.md. Status: idea.

- **+x% on the rigs** (small): +15% fracker churn band; +1 express spot; +25% helios kites; +1 Shepherd charge a run. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Carrion** (new behaviour). Cutters an OC unit kills fall as wrecks, and a Tender nearby re-welds them at a share of a cutter's energy: the self-harm loops back into the swarm. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Gravid** (game changer). At the end of its length the Eater of Worlds splits into two worms of half its length, each splitting again while energy lasts. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Budding hive** (game changer). A full Phage splits into two before it walks on. from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.
- **Swarming sun** (game changer). Helios kites are carried home as mass and keep a ring at the master swarm, landing with every run (machines cross the pulse, energy doesn't). from: docs/critiques/2026-12-28-unit-set/gameflow.md. Status: idea.

- **+10% site efficiency.** from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Remnant brood** (new behaviour). A site puts a share of what it eats back into machines: its rate climbs on an S-curve until the body runs out. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Spore drift** (game changer). A finished site pulses its remnant to the nearest uneaten body on the map, pays the pulse and starts again: the sector goes quiet on its own. TAPPED WORLDS and SPORE PULSE recast as site upgrades (sites ship mass only; energy doesn't cross the pulse). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **+10% depth** (+x%), depth being the late lever. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **Scent** (new behaviour). One survey card each visit always holds a Heart. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **Unbroken swarm** (game changer). The next run lands with a share of the last run's swarm instead of the starter swarm. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.
- **Memory of the dark** (game changer). One lottery win survives the galaxy reset. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: idea.


## Hooks to keep open

- **Consumers ask at a rate** (E/s), and orders waiting for energy count as asked, so the stall measures real demand. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A stall per use, in priority order**, so triage is possible. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A running draw per unit, in the data** (zero today), so energy reduction has something to cut. from: docs/critiques/2026-12-15-energy/gameflow.md.
- **A record per producer** (where it is, what it makes, whether it is alive), so damage to production can be modelled. from: docs/critiques/2026-12-15-energy/gameflow.md.

Things the code should keep as data or track per unit, so that a lever
stays possible later.

- **Tiers as a list per unit**, indexed by its levers.toml rows, not `[u8; 3]` (src/units/hauler.rs). Due when a second unit's levers go live. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit target per hauler**, not one for the whole swarm (`refit_work`'s `want`). Needed for castes. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Tier = run + meta + lottery, and cap = catalogue + meta extra**, not just the sum of run levels. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **A refit event** (`Happening`), so the camera, the stats and "on refit" effects can react. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **The refit numbers in levers.toml** (Swarm branch). from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- **Thrusters: speed barely shortens a trip** (acceleration-limited at tier 2 and up): let speed tiers raise thrust too, or order agility first. For Benjamin. from: docs/critiques/2026-12-15-levers-refit/gameflow.md.
- Per-device in-run levels in `AccView` (the drawing can't show tiers of arches, rods, claws yet). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Accumulator rows in data/levers.toml. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Cell size travelling with the cell, not read from the first Accumulator (mixed devices). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- A "fed" happening for swallows and zaps (camera, stats, on-swallow effects). from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- Overflow (eaten with the buffer full) counted as a waste flow. from: docs/critiques/2026-12-17-accumulator-devices/gameflow.md. Status: idea.
- **The parts engine takes a build sheet** (seed, device, levels per part family, unlocked parts, planet weights) as its input and cache key. Partly done: game/src/acc_parts.rs `Sheet{seed, tier, levels}` keys the layout; levels are not yet read, nor unlocks or planet weights. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: accepted (in part).
- **Parts stable and additive**: slots fixed when the design is made, levels fill them, so a refit reads as "it grew" (pods today are spaced over the count). from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Library entries tagged with their device**, not one match on `tier`, so hybrid hearts and chimeras draw without new code. from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **The heart seeded** (it ignores the design seed today). from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Device stacks as ranges** (`tower_h`, `ring_r`, `horn_h`, `crown_spikes` single numbers today). from: docs/critiques/2026-12-17-acc-variety/gameflow.md. Status: idea.
- **Hazard rows per emitter** (kind, reach, cadence, yield, charge cost, targets), any unit an emitter. Partly: fusion's Lash is a third kind beside zap and swallow (src/units/accumulator.rs). from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Eaten mass held per Accumulator in the sim** (for growth, Heirloom, the seed mass). from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Scares and escapes as sim events with a rate** (so containment can lower it). from: docs/critiques/2026-12-18-exotic-devices-design/gameflow.md. Status: idea.
- **Energy ships as records, not a count.** `energy_ships: u32` and the cap `count × ship_e` can't carry ships of varying size, lost ships or brood: each ship needs a record (capacity, seed, mass, built at, fill) in the sim and the save. Cheap now, a save migration later. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: done (src/cells.rs `Ship`, 20 Dec).
- **The cap in E, not ships.** `max_ships = 48` can't be the upgradeable cap once ships vary: make it `cap_max_e`, the ship count a result. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **Storage from need, not surplus.** The build trigger as data (surplus, deficit, target), so the meta tree can change it; Research bursts need a reserve sized for them. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **An efficiency factor on E per kg**, passed through `AccView` so the flame follows it. from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **The cell size read from the first Accumulator** (mixed herds and drops make it wrong). from: docs/critiques/2026-12-20-accumulator-and-storage/gameflow.md. Status: idea.
- **One `reserve_cap()`** (size × E per kg × density × bonuses) for building, loading and hashing; save size and density (today the load recomputes the cap from the ship count). from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Density never falls** (best medium unlocked); the colour mix is picture only. from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **Size can fall** (harm, hunger, carried home). from: docs/critiques/2026-12-20-energy-creature/gameflow.md. Status: idea.
- **The cell kind tied to the Accumulator's devices**: a sim record of devices unlocked and a `requires` on upgrades. Partly: upgrades now have `after` (the density multiplier waits for "cell density"). from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: accepted (in part).
- **Charge per ship**, the totals summed (a lost ship takes its charge; Gravid fleet and Collapse can pick a ship). from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **The ship seed mixed with a run seed**, and the kit in the sim or meta state, not a screen slider. from: docs/critiques/2026-12-20-energy-ships/gameflow.md. Status: idea.
- **Meta effects as a recorded economy overlay** (built 23 Dec: `Master::economy_overlay`, the "meta" change). from: docs/critiques/2026-12-23-home-base/gameflow.md.
- **The haul by element in every run's record** (built 23 Dec: `RunReport.materials/elements`). from: docs/critiques/2026-12-23-home-base/gameflow.md.
- **Time and place as state** (built 23 Dec: stardate, days, light-years, galaxy home in the book). from: docs/critiques/2026-12-23-home-base/gameflow.md.
- **Samples on a human scale** (not linear in core mass; a log or root, rung floors that never overlap). from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **A per-element stock** to spend, with a draw order for pulses and launches. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **A clock for conversion** (the next run's game time, or the trip's days). from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Survey cards rank elements by what the Forge wants**, not hide the commonest. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Prices budgeted by stage income**, split across a stage's nodes. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Prices against runs on the right kind of body**, shown on the card. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **A meta loadout for the economy tool** (src/bin/economy.rs). from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **What each node built, by element**, so the city can draw each unlock. from: docs/critiques/2026-12-23-meta-build/gameflow.md. Status: idea.
- **Cost growth per unit kind in data** (haulers, cargo ships, not only cutters), the director's hard caps kept for the sweep tool only. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: accepted (the caps stay off; growth for other kinds not built).
- **The cargo ship size rule in data** (`cap_kg` is kept per ship), so the count doesn't grow in step with body mass (`MAX_SHOWN` 240). from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: idea.
- **The breakdown time in data** (`exit.scrap_each_s`; was the code constant `SCRAP_S`). from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: done 23 Dec.
- **The breakdown counts up the mass taken back**, not down the ships. from: docs/critiques/2026-12-23-tutorial-finish/gameflow.md. Status: done 23 Dec (TAKEN BACK on the end card).

- **Partly softened ground.** A weakening fraction (or cut-time multiplier) per region beside `loose`, for WEDGEROOT and anything that weakens without loosening. from: docs/critiques/2026-12-28-unit-roster/gameflow.md.
- **"Works here" as data.** Each unit's fit worked out from the body (gravity, star distance from temperature, hardness, size), read by the run-tree generator (branches that can't work drop out) and shown on the survey card. from: docs/critiques/2026-12-28-unit-roster/gameflow.md.
- **Lottery weights.** A weight per outcome in meta-tree.toml; overclocks for hulls not used lately come up rarely. from: docs/critiques/2026-12-28-unit-roster/gameflow.md.
- **An economy path for every rig** (major). Today a rig is made free on request (`spawn_rig`): a production entry per kind (kg and E, growth per extra unit) and a per-run count are needed before any count, cost or "fewer parts" upgrade can attach. from: docs/critiques/2026-12-28-unit-set/gameflow.md.
- **The rigs' levers as progression data** (major). They are read from the live tuning file with code defaults; a `RigLevers` table per kind in economy.toml (recorded like "meta") and levers.toml rows are needed before the run tree can raise them. from: docs/critiques/2026-12-28-unit-set/gameflow.md.
- **The Dowser's sight in the sim** (major). Its charting is drawn on the screen only; charted cells should open survey zones and frontier in the sim, and "heard" Hearts become state tunnelers and offers can read. from: docs/critiques/2026-12-28-unit-set/gameflow.md.
- **Rig health, use counts, a site rule per kind, energy draw for every rig** (minor). Durability has nothing to act on; the Shepherd's single use and the Eater's once a run are prose; every rig lands over the busiest flock. from: docs/critiques/2026-12-28-unit-set/gameflow.md.
- **Unlocking a unit and a run branch through meta** (major). `apply_overlay` only adds or sets numbers; an on/off per unit and per branch, read through the overlay, hiding a locked branch, is needed before HAULERS can be the first unlock. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **A choice inside a one-branch run** (major). Weights per line, or a second branch from the first run (Benjamin's own first asteroid had Cutter, Hauler and Swarm). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **A site's rate from the calibrated estimate on the remaining body**, not the run's last minutes (the core finale is its slowest window); RunReport keeps no rate over time. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **A site gate on share eaten**, the core as the site's finale (samples only). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **A list of sites in the master book**, each with a real-time stamp, on play seconds; the remnant's machines come home as mass when a site ends. from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **An arrival without a cargo ship first**, and a time estimate that can price a 3-minute pebble run (today's fit is on 389-752 m bodies with a fixed 450 s ramp). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Fix the hauler run branch before HAULERS is unlock #1** (every best plan leaves haulers at 0 today). from: docs/critiques/2026-12-28-small-start/gameflow.md. Status: idea.
- **Bodies with richness, core kind and Hearts in the playthrough model** (src/progression/play.rs): the detection path and HEARTSEEKER have nothing to act on until they do; add before the final tuning. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: open.
- **Home time as a stat** (data/progression.toml [time]) for ROVING and INSTINCTS. from: docs/critiques/2026-12-31-progression-100h/gameflow.md. Status: open.

