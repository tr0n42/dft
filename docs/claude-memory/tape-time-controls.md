---
name: tape-time-controls
description: Review anything that moves with the frame-locked tape (tools/film/tape.sh, tape.py), not shots every few seconds
metadata:
  type: feedback
---

When checking how anything moves or changes over time (blasts, smoke, cutters, the swarm), film it with the tape (`sh tools/film/tape.sh <name> "<plan>" <game args>`, game/src/tape.rs) and go through it with `python tools/film/tape.py` (activity trace first, then sheets, single frames enlarged, slow-motion GIFs). Slow motion over the first seconds, and frames kept often enough over the whole stretch that nothing happens between them.

**Why:** Benjamin, 14 Dec 2026, after I filmed a five-minute blast with one shot every 10 to 30 s and missed what he had seen: "if you're only taking one shot every few seconds you're not going to catch the details that you need. tie your screen recording to the frame timings so you can slow-mo, pause, and fast forward in any increment you want. it's clear to me that you're not fully analyzing critical things."

**How to apply:** before filming, read his own run's log (logs/game-*.jsonl without `--corner`: the body, the view, when each blast went off) and reproduce that, not a guess at it. Keep a "before" tape and an "after" tape of the same plan for a fix. `--shots` films are for quick single pictures only. Related: [[show-films-in-chat]], [[visual-not-sim-accuracy]].
