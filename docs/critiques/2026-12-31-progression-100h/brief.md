Subject: the 100-hour playthrough: its meta tree, run tree, body offers, galaxy reset, lottery placeholder and AI players (design proposal, with a fast model of it)

How real it is: an economy and progression design, not a physical effect; the game's own model of
its numbers (fiction graded as the game's swarm machines are).

What it is meant to do (quoted, not summarised):
> "I plan on this game being a 100h experience start to finish with the option to reset around
> the 60 hours mark ( new galaxy). run some sims to determine various runtimes with various
> pricing on various levers between the meta tree, in game tech tree, research selections, etc.
> I want a highly customizable meta tree with many branches to select from to allow players to
> specialize their playthroughs. I know this doesn't involve life or other means of slowing the
> player down yet but a bare rock playthrough being manageable is the best idea I can come up with
> right now. also, try playing through with varying degrees of idleness (between managing multipl
> planets to the player making no choices at all in run). In addition, come up with a "self play"
> AI that lets the player just cruise and enjoy watching the game happen while the CPU plays the
> game itself. I'd emphasize building per-playthrough statistics then designing a series of plug n
> play AIs that can help the player with all avenues of gameplay. Perhaps the player doesn't want
> to make in-game choices... they he enables the in run AI to do it for him. Maybe he wants the cpu
> to play the lottery for him. there would be an AI module for that. Maybe the player wants you to
> recommend meta choices for max efficiency. Come up with a placeholder lottery system that can cut
> a run by up to 25 percent when fully utilized. also, feel free to add meterials, techs, tiers,
> and any other sim feature you'd like within the confines of current game design to facilitate
> this and a smooth progression curve."
(Benjamin, 31 Dec 2026.) His answers the same day: winning is "the ability to eat a 5x earth in
about an hour" (5x Earth's width); hours counted with the game running and its speed-ups used; the
new galaxy keeps a bonus and the next climb is faster; capstones: "Limited capstone points.
perhaps 1/3 of the totel tech branches' worth", bought with cores; lottery wins permanent for the
galaxy; body offers: "sometimes it'll be a little step up, a little step down, or maybe a larger
step up". Weapons the director can fire are left out (30 Dec), and so is anything for life.

Proposal: docs/critiques/2026-12-31-progression-100h/proposal.md (a copy of
docs/design/progression-100h.md).

Code: src/progression/ (mod.rs, run.rs, play.rs, ai.rs), src/bin/playthrough.rs,
data/progression.toml (the model's numbers, body classes, run tree, 73 meta nodes in 12
branches, capstones, stages, lottery, galaxy, players). The game's own meta tree today:
data/campaign.toml and data/hulls/*.toml ([[meta]]); the overview of every upgrade discussed:
data/meta-tree.toml and docs/design/meta-tree.md.

Evidence:
- out/levers/*/summary.txt and *.txt (one playthrough each, run by run), from out/levers.sh: the
  engaged player at each lever halved and doubled, the advisor specialising in each branch, and
  every player profile over 5 seeds. docs/economy/progress.md: the curve so far.
- The model's fit to the full simulation: `playthrough --calibrate out/cal-1/runs.csv,...` (77
  runs, rms 30%).

Scope: the whole progression design: the branches and their capstones, the stage pricing, the
run tree, the offers, the galaxy reset, the lottery placeholder, the AI modules and profiles.
