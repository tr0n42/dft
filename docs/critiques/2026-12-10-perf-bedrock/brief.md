Subject: performance bedrock for the whole game (design proposal: before building)

How real it is: not a kind of blast; it applies to every kind. By docs/destructive-toybox.md ("How real each kind is"): "At every grade, art decides how it is drawn: blocks, palettes, painters, light, motion." Each kind's own grade still settles what it shows.

What it is meant to do (quoted, not summarised):
> "take until 9am tomorrow to work on performance. Include the critics on this. the idea is to use online resources, critic feedback, and common sense to try getting this simulation and it's visual experience so a point where we can perform massive changes in short periods of time with the effects thereof happening in order, at 60+fps, with enoug smoke and mirrors to allow us the headroom to do so. consider this a sub-milestone ... I just think we need good bedrock for the critics to build their ideas off of as we implement more elborate things." (Benjamin, 10 Dec 2026)

Proposal: docs/critiques/2026-12-10-perf-bedrock/proposal.md (its table is measured; its plan is the author's).

Code: none yet (commit 5e67962 is the starting point). Reference: docs/perf/frame-map.md (where a frame's time can go, with file:line), docs/perf/research.md (sourced techniques from other games), tools/perf/stress.py and perf/stress.csv (the bench and its baseline rows, tag "baseline").

Evidence: the proposal's table; the raw logs of each bench run are logs/game-*.jsonl (one JSON line a second; fields explained in game/src/log.rs). No films: nothing is built yet.

Scope: the plan in the proposal: what it should do, in what order, what it risks, and what is missing from it.
