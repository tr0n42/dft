# Proposal: building the meta tree (design stage)

The author's proposal for turning data/meta-tree.toml (166 ideas, sorted and answered by
Benjamin on 23 Dec 2026, docs/design/meta-tree.md) into a meta tree the player buys from, with
the economy measured first (economy-summary.txt, economy-runs.csv, economy-elements.csv in this
folder; src/bin/economy.rs).

## What the economy is today (measured 23 Dec, 24 runs headless, Forge at level 0)

- Tutorial 0 plus 23 bodies the Survey offers (rubble piles, stony shards, metal-rich, carbon-rich,
  comet nuclei, 399-754 m radius), each played with the starter swarm to the swarm's going.
- A run to the core: 26-73 min of game time, median 48. To the swarm's going: median 50 min.
- Haul: 0.76-4.40 Mt, median 2.39 Mt; 27-74 kt a game minute, median 47.
- Core: 5-24 kt of core material, median 14 kt. Its worth in today's currency (mass x rung value x
  purity, data/cores.toml): Iron cores 74-204, Nickel 161-646, Copper 473-1243. 14 Iron, 8 Nickel,
  2 Copper in 24 runs.
- Elements a run (mean): O 787 kt, Fe 469 kt, Si 404 kt, Mg 192 kt, S 97 kt, Al 66 kt, Ca 54 kt,
  Ni 53 kt, C 28 kt, Na 19 kt, Ti 16 kt, Co 9 kt, Mn 7 kt, Cr 3 kt. Rarer ones by the tonne or kg:
  P 2.2 kt, Zn 1.6 kt, Cu 0.7 kt, Ge 75 t, Ga 7 t, Li 2 t, In 0.3 t.
- Precious and heavy elements come in lumps from a body's specialty (a rolled lode): gold 502 kt
  from one body and 48 kt from another, none from the other 22; silver 897, 445 and 315 kt from
  three bodies; platinum 195 kt from one; uranium 490 and 73 kt from two; antimony from three. The
  means (Ag 69 kt, Au 23 kt, U 23 kt, Pt 8 kt a run) hide that most runs bring none.
- Research done in a run: 16-30 upgrades, median 24.
- Today's Forge (data/campaign.toml): five upgrades, priced in mass (0-600 kt a first level) and
  core worth (0-60 a first level), growing 1.8-2.5x a level. One tutorial run's Iron core (worth
  100) buys the first level of most of them.

## The currencies, as Benjamin set them (docs/design/meta-tree.md)

1. **Core samples.** A core pays "a number of core samples per harvest on top of a payload of
   their originating element". Proposed: samples = the core's mass in kilotons x its rung (Iron 1,
   Nickel 2, Copper 4, Silver 8, Gold 16, Platinum 32), rounded down, at least 1. Today's runs
   would pay 5-24 samples for Iron, 11-48 for Nickel, 20-56 for Copper. The core's material
   joins the hold as elements.
2. **Elements.** Every unlock also costs kilotons, then megatons, then teratons of named elements,
   never ores. The master swarm's book already keeps every element gathered (`Master::elements`);
   proposed: the hold becomes an element stock, ore converted at home at the conversion rate and
   efficiency (meta), the unconverted rest waiting in the hold.
3. **Hearts** (later, stage 4 on): material for advanced research.
4. **Census tokens** (endgame): at most 20 in the whole game.

## Prices

Proposed: each meta node in data/meta-tree.toml gets a price (samples, plus one to three
elements with tonnage), written by a script (tools/meta_prices.py) from the measured economy,
not by hand:

- A node's stage sets how many runs of that stage it should take to afford: stage 1 about 1-2
  runs, stage 2 about 3, stage 3 about 4, rising after.
- Its elements are ones that stage's bodies give in bulk (Fe, Si, Mg, Al, Ni, S, Ca), with at most
  one lump element (Ag, Au, Pt, U, Sb ...) for nodes that should send the player looking for a
  body with that lode (the Survey's element reads and DETECTION decide which bodies have it).
- Tonnages from the measured mean a run of each element, times the runs it should take.
- Stage 1 example (measured economy): EARLY LAUNCH = 10 samples + 300 kt Fe; CONVERSION RATE = 15
  samples + 500 kt Si; SAPPER (stage 2) = 40 samples + 1.2 Mt Fe + 200 kt Ni.

## The order to build it

1. **Currencies in the book:** samples replace core worth; the element stock; conversion at home.
   Saves carry them (`Master` is saved).
2. **The Forge sells meta nodes** straight from data/meta-tree.toml: a node is for sale when what
   it follows (`after`) is owned and its state is built or partly. The ideas page stays a map
   (Benjamin, 23 Dec: "don't allow me to actually upgrade anything" on that page) and shows
   what's owned.
3. **The first unlocks wired** (the ones that need least new code): EARLY LAUNCH, CONVERSION RATE
   and EFFICIENCY, GAME SPEED, CORE SALVAGE, then the HULLS line in order (the sapper first:
   `units.game_deploys` turns a unit on in the game).
4. **The lottery:** a spin's price in samples, rising in whole samples; the pool gated by the hull
   line; rerolls as meta.
5. **The difficulty slider** on the Survey's cards, relative to the swarm's tech, Moderate at the
   centre.

## Pacing target

The first hull (the sapper) bought after about 4-5 runs (about 4 hours at 1x, less at game speed),
the Accumulator after about 8, each later hull roughly doubling the play before it.
