---
name: lottery-spins
description: 23 Dec: lottery spins cost core samples (instead of Forge unlocks), price rising in whole cores; rerolls (mutation and survey) are meta upgrades; gated by the hull line (for now)
metadata:
  type: project
---

Benjamin, 23 Dec 2026 (meta-tree open question 11): "lottery spins cost cores so they're a direct expenditure in lieu of the meta tree. the issue I see is balance. I think the cost should increase over time, to the nearest whole core. we also need to gate the available bonuses with tech level. I don't know how to do that yet. rerolls become meta upgrades along with planet selection rerolls."

**Why:** the lottery competes with the Forge for the same currency, so each spin is a choice.

**How to apply:** a spin's price is core samples, rising over time and rounded to a whole sample. Rerolls are bought in the meta tree: MUTATION REROLL for the lottery, SURVEY REROLL for the offered bodies. Gating, agreed for now ("good for now. we'll reasess later"): the hull line is the tech level. Each outcome's `after` line in data/meta-tree.toml is its gate, and the pool's top end widens with each hull. Census (question 14, leaning, not settled: "I don't know yet"): the universe census rewards in tiers with a special currency. One token supercharges the next lottery spin (far better outcomes for that spin), spent when the player chooses, or is cashed in for a bounty of random already-discovered cores. The node is SUPERCHARGE, a placeholder name. Capped the same day: "I don't think the player needs more than 20 census tokens ever. even if we make new census tabs (like a galactic life menagerie), I think we cap the number of tokens at 20 for now. we'd dynamically adjust tiers based on that because these tokens remain valuable throughout the entire game." So there are 20 tokens across every census tab, including future ones, and the tiers are spaced to fit. Related: [[cores-and-hearts]], [[forge-prices]], [[hull-ladder]], [[elite-variants]].
