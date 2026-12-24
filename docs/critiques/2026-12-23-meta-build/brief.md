Subject: building the meta tree: its currencies, prices, build order and pacing (design proposal)

How real it is: an economy and progression design, not a physical effect. The elements and
their abundances are the game's own data (data/materials.toml, docs/design/element-abundance.md);
the bodies are asteroids and comet nuclei the game generates (data/campaign.toml `[[kind]]`).

What it is meant to do (quoted, not summarised):
> "run the game flow critic or director through all of our previous communications to pick out
> and determine regular upgrades from Meta upgrades ... where along our journey between these
> rounds we can make the most impact with these Meta upgrades"
(Benjamin, 23 Dec 2026; docs/design/meta-tree.md:3)
> "okay, do another critic run and think about how we want to build the meta tree. maybe run some
> tests to see what the economy is like."
(Benjamin, 23 Dec 2026)

Benjamin's decisions on the tree, 23 Dec 2026, are in docs/design/meta-tree.md, section "How run
and meta were split" (the edge cases) and "Open questions, one at a time" (each struck out with
his answer). The ideas themselves: data/meta-tree.toml (166 nodes: tree, branch, stage, after,
state, blurb, source).

Proposal: docs/critiques/2026-12-23-meta-build/proposal.md

Code: none yet for the tree. The economy tool: src/bin/economy.rs (new, uncommitted). Today's
Forge: data/campaign.toml `[[upgrade]]`, src/master.rs (`Master`, `cost`, `buy`, `RunReport`),
game/src/homepages.rs (the Forge page), game/src/ideas.rs (the ideas page). The run tree:
src/units/research.rs, data/scenarios/tutorial-0.toml. Cores: data/cores.toml, src/cores.rs.

Evidence (measured 23 Dec 2026, `economy --runs 24 --jobs 8`, Forge at level 0, seed 12345):
- docs/critiques/2026-12-23-meta-build/economy-summary.txt: each run's body, core, times, haul,
  core mass and worth, share eaten; medians; the elements gathered over all runs.
- docs/critiques/2026-12-23-meta-build/economy-runs.csv: one line a run.
- docs/critiques/2026-12-23-meta-build/economy-elements.csv: kg of each element, a column a run
  (the first column after the total is tutorial 0, then the bodies in the order listed in
  economy-summary.txt).
- Times are game time at 1x speed.

Scope: the proposal's currencies, prices, build order and pacing, against Benjamin's decisions
and the measured economy. The ideas' placement and Benjamin's answers are settled and not under
review; how to build on them is.
