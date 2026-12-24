# Response: building the meta tree

The author's answers to the accuracy, cinematic and game-flow reviews of proposal.md. The revised
plan is in docs/design/meta-tree.md, "How to build it (proposed, 23 Dec)".

## Samples (accuracy 1 and challenge, game-flow hook 1, cinematic 5)

**Accepted.** The three agree: kt x rung grows with core mass (with R², about 36,000 a core on a
30 km planetoid), loses the meaning of a whole-sample spin price, and lets a small Copper core pay
less than a big Iron one. Revised: **a core pays a fixed number of samples set by its rung, times
its purity**, rounded: Iron 10, Nickel 25, Copper 60, Silver 140, Gold 320, Platinum 700 (each
rung about 2.3x the last, so no rung's worst overlaps the one below's best at purity 0.86-0.99).
Size feeds the elements, which carry the growth from kilotons to teratons. This follows
Benjamin's "a number of core samples per harvest". The game-flow critic's log-of-mass option is
kept as a fallback if fixed counts feel flat.

## The element stock (accuracy 2, game-flow hook 2)

**Accepted.** `Master::elements` is gross, before the pulse, with the core already in it. Revised:
the stock is the post-pulse hold broken down by composition (master.rs finish_run), the core taken
from the vault, never added twice; spends and pulses draw from it. A reconciliation test per run
(gathered + starter - spent - pulsed = home, within 0.1%) comes first. The two books' 12% gap
(RY56 2.14 Mt of elements against a 2.00 Mt haul) is to be explained by that test before any price
is set.

## Conversion (accuracy 3, game-flow hook 3)

**Accepted.** Efficiency below 100% leaves residue in the hold, which later levels can work
again; nothing is deleted. Conversion gets a clock: it runs during the next run's game time (the
game-flow critic's "home digests while you hunt"), so CONVERSION RATE does something. Node text to
change: "More of each tonne of ore comes out as elements" becomes "Less of each tonne left as
residue."

## Prices and pacing (accuracy 4 and 5, game-flow hooks 5 and 6, cinematic 1 and challenge)

- **Accepted:** price from post-pulse medians, not means; a lode element priced as a share of one
  median lode; prices budgeted by a stage's income and split across its nodes; prices quoted
  against runs on the right kind of body, shown on the card. The example prices took a median of 6
  runs (90th percentile 10) for three nodes, which proves the point.
- **Accepted:** the Iron range is 7-21 kt, not 5-24 (the 24 kt core was Nickel).
- **Accepted, as a constraint on the price script:** a "new sight" tag on every node that changes
  what is on screen in a run (hulls, weapons, devices, cell tiers, elites), and a cap on the gap
  between them: about 1.5 runs in stages 1-2, about 3 hours at 1x later. Hull doubling stays as
  the power curve, and weapons, orbital and elites fill the gaps.
- **Accepted:** the Accumulator 1-2 runs after the sapper, not 3-4 (Benjamin, 17 Dec: "a visual
  centerpiece in the early game").
- **Rejected:** "the measured runs had the Accumulator on". Offered bodies are written with
  `scenario = "tutorial-0"` (src/targets.rs:86) and played with the starter swarm's furnace ship.
  The measurements stand.

## Game speed and blasts (cinematic 3)

**Deferred to Benjamin.** Today slow motion applies only at 2x or less (game/src/sim.rs:1090). The
critic asks for a show rule: drop to 1x for any blast of 1 kt or more in view, at every speed.
Benjamin agreed to an ease-back for frames. Whether it's also a show rule is his call, so it's
offered as a lever part (`slow_motion` at every speed).

## The prize beat and debuts (cinematic 4 and 6, the lever)

**Accepted into the plan, to design with the director:** the core freed whole and lifted by
couriers, its rung readable, the samples counted out (`prize_beat`); a bought hull forged at home
and its first use given a moment (`debut`). The critic's three questions for the director are
carried to it when this is built.

## Densities (accuracy 7)

**Deferred to Benjamin.** The game's bodies are 1.3-3x denser than Bennu, Ryugu, Itokawa and 67P
(`voids` 0.25-0.4 against about 0.5 and 0.75). Making them real lowers every haul by that much and
changes how bodies dig and slump. A generator change for him to decide, before the price script
runs.

## Lodes and cores (accuracy 8)

**Deferred (defers to spectacle).** Lodes of 13-35% gold, silver or uranium and copper-to-platinum
cores are the game's fiction (Benjamin, 22 Dec: cores "named after increasingly valuable
materials"). Kept. element-abundance.md's "real geology turned up" wording to be softened.

## The tonnage ladder (accuracy 6)

**Accepted.** Kilotons (stage 1-2), megatons and gigatons (stages 3-4), teratons (stage 5-6).
Later stages' prices predicted from pi R² rho x share eaten, then checked with sweeps at those
sizes.

## Conversion energy (accuracy 9)

**Noted.** Refining is free for now (15 Dec). If it gets a cost, it can't come out of one run's
energy (about 6x10⁹ E against 2.3x10⁶ E made): it would be a home cost.

## Game-flow hooks 4, 7, 8

**Accepted:** the Survey cards rank elements by what the Forge wants (pinned node) instead of
hiding the commonest five; the economy tool gets a meta loadout input; each purchase records what
it built and of which elements, for the city to draw.
