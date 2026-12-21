---
name: fidelity-for-speed-ledger
description: Note every option that trades a little fidelity (~5-10%) for a big speed gain (~50%) in docs/perf/tradeoffs.md; Benjamin decides later
metadata:
  type: feedback
---
Benjamin, 18 Dec 2026: "If you find that something will reduce fidelity by 5 to 10%, but increase performance by 50%, or something like that, make a note of it, and we will ..." (message cut off there).

**Why:** he wants the cheap-but-slightly-worse options on record rather than silently taken or silently dropped.
**How to apply:** whenever a measurement or review turns up such a trade, add a row to docs/perf/tradeoffs.md (what, fidelity cost measured, speed gain measured, switch to try it, status). Don't switch defaults on my own for these; present them. Related: [[perf-workflow]], [[visual-not-sim-accuracy]].

18 Dec ruling on the first two rows: "The smoke pressure and smoke grid sacrifices seem worth it. Remember, this isn't a computer assessing realistic smoke, it's a player looking for a pretty design." So judge such trades by what a player sees, not by solver error; lean toward taking them when the picture holds up.
