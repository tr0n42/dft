---
name: critic-engine
description: "Benjamin's three independent critics (accuracy, cinematic, art) must review every feature worth evaluating; run via the critic skill, blind, facts-only briefs"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 70d65385-3d36-458c-a4e6-83ba28a946e2
  modified: 2026-12-09T04:17:02.066Z
---

Benjamin (8 Dec 2026) wants three critics to challenge my first ideas on any feature worth evaluating: new weapons and kinds, new visible effects, design proposals before building, and changes that alter blasts widely. They don't need to see bug fixes or small tunings. They are third-party evaluators that know the project's docs and code, never my thinking, and their observations go into the dev log.

**Why:** he wants the work kept physically accurate, with the entertaining options on the spectacle lever, and the art style considered every time. Critics that share my context just agree with me.

**How to apply:** use the `critic` skill (.claude/skills/critic/). Spawn `critic-accuracy`, `critic-cinematic` and `critic-art` in one message. Each brief holds facts only: the spec quoted, the files, the films with their real scale (a sheet is at 2x the view's m/px; full frames in `<sheet>-frames/`), a before frame, and launch overrides. Never put my opinions or known issues in it. Keep reviews word for word in docs/critiques/, answer every finding in response.md, and put a critics block in the dev log. They were calibrated 8 Dec (docs/critiques/calibration.md) and judged trustworthy. Still check their pixel measurements and line citations.

**Who leads (Benjamin, 8 Dec night):** "think about how real of a thing you are planning. If it is science fiction then you can defer to spectacle and art. If it is real and has measurable effects then science takes precedence. Art is always the arbiter of the visual representation." Every brief states the kind's grade, as listed in docs/destructive-toybox.md "How real each kind is" (real / real physics never built / invented device / science fiction). I use the same rule to settle any disagreement between critics myself, and send Benjamin only the disagreements it leaves open. Each brief also states what time zero is: a fissure's dart is shot at 0 and fires at 5 s, and a round-two brief got this wrong. Related: [[weapon-pass-cadence]], [[chunky-art-rule]], [[devlog]].

**A fourth, 10 Dec 2026:** for the performance sub-milestone ("Include the critics on this") I added `critic-performance` (.claude/agents/critic-performance.md, taste/performance.md): frame budget under massive change, effects in order, honest measurement. Spawn it with the three whenever work changes what a frame or step costs. Related: [[perf-submilestone]].

**A fifth, 15 Dec 2026: game flow, the "wouldn't it be cool if..." critic.** It lives in `.claude/agents/critic-gameflow.md`, with its taste in taste/gameflow.md.

- It finds every lever in a feature and HOW each could be leveraged: in-run (a dynamic tree for in-run optimisation), meta (swarm and game progression, unlocks) or lottery (from a plain +x% up to game changers).
- It proposes tree ideas, names hooks to keep open, and holds the feature to the theme: the swarm is the dark-forest monster that keeps everything quiet; "Destruction is our hobby but consumption is our mandate."
- It never takes precedence over implementation and never blocks.
- Spawn it with the others for any feature an upgrade could build on.
- Its ideas go to docs/design/upgrade-ideas.md with status "idea". Only Benjamin moves an idea on.
- Related: [[upgrade-flow]].

**The art director, 16 Dec 2026.** Benjamin wanted art that's "a little less like your default designs", then: "make a director that the critic talks to for ideas and communicates style choices. the director should be able to research and find inspiration as needed. It'll also need to communicate with the cinematic critic as well for ideas."

- It lives in `.claude/agents/art-director.md`, with its taste in taste/director.md. It is a creative lead, not a critic: it researches on the web, names the obvious version, proposes three directions (one strange), recommends one and writes checkable style choices.
- Its files are in docs/art-direction/ (see the README there): style-choices.md (standing, only with Benjamin's approval), habits.md (defaults to break), and a folder per subject with brief, direction, choice and answers.
- The agents can't message each other, so I carry every message word for word: the director goes first at design stage, Benjamin picks, then the art and cinematic critics read the direction and end with "Questions for the director", and the director answers them.
- The art critic decides rules, the director decides direction, and Benjamin decides between directions.
- Until the agent type loads in a new session, spawn it as general-purpose pointed at its file.
