---
name: critic
description: Run a feature past the independent critics (accuracy, cinematic, art; performance when frame cost changes; game flow, the "wouldn't it be cool if" upgrade-tree critic, for anything an upgrade could build on), record their reviews, answer them, and put their observations in the dev log. Use for anything worth evaluating, a new weapon or kind, a new visible effect, a design proposal before building it, a rule or tuning change that alters how blasts look or behave widely. Not for bug fixes, refactors, speed work or small tunings.
---

# The critic engine

Benjamin, 8 Dec: three critics that challenge the author's first thoughts
on a feature. They aren't there to help:

- the **accuracy critic** holds to science and the laws of physics;
- the **cinematic critic** holds entertainment value most valuable;
- the **art critic** makes sure everything conforms to the game's art style.

A fourth, the **performance critic** (10 Dec 2026, the performance
sub-milestone: "Include the critics on this"), holds work to the frame
budget (60+ fps with headroom under massive change, effects in order) and
to honest measurement. Spawn it alongside the three for anything that
changes how much work a frame or a simulation step does: optimisations,
level-of-detail and other "smoke and mirrors", new effects that are
expensive. On how it looks and what physics says it defers to the others.

A fifth, the **game-flow critic** (15 Dec 2026), is the "wouldn't it be
cool if..." critic: it finds every lever in a feature and **how** it could
be leveraged as an upgrade (in-run: a dynamic tree for in-run optimisation;
meta: swarm and game progression, unlocks; lottery: from a plain +x% to a
lever up to absolute game changers), proposes ideas for the trees, notes
hooks to keep open, and holds the feature to the theme (the swarm is the
monster in the dark that keeps everything quiet; "Destruction is our hobby
but consumption is our mandate"). Benjamin: "it doesn't really have
precedence over implementation of game features, it will be essential to a
complex and rewarding run-based meta progression." Spawn it alongside the
others for every feature worth a review (units, weapons, unit behaviours,
economy and swarm changes; less for pure drawing or speed work). It never
blocks; its findings go to Benjamin as options.

Beside them, the **art director** (16 Dec 2026, `.claude/agents/art-director.md`;
Benjamin: "make a director that the critic talks to for ideas and
communicates style choices. the director should be able to research and find
inspiration as needed. It'll also need to communicate with the cinematic
critic as well for ideas"). It is the creative lead, not a critic: it
researches (the web, real machinery, nature, art), names the obvious version
of a design, proposes three directions (one strange), recommends one and
writes style choices the art critic then holds work to. For anything with a
look (a unit, a machine, a visible effect):

- **Design stage:** run the director first, on a facts-only brief like the
  critics'. Save its direction word for word to
  `docs/art-direction/<date>-<subject>/direction.md` (and the brief as
  `brief.md`) and show Benjamin the directions; write his pick to
  `choice.md` (style choices for every unit go to
  `docs/art-direction/style-choices.md`, only with his approval) and taste
  entries to `docs/critiques/taste/director.md`.
- **Build stage:** the art and cinematic critics' briefs name the subject's
  direction folder; their reviews end with "Questions for the director".
  Carry them: spawn the director again with the reviews (word for word) and
  the evidence, and save its answers to `answers.md`. Build from them.
- The agents can't message each other: the author carries every message,
  word for word, and keeps it in the folder (docs/art-direction/README.md).
- If the `art-director` type isn't loaded, use `general-purpose` with the
  prompt starting: "Your instructions are in .claude/agents/art-director.md
  in this repo. Read that file and follow it exactly; then:" and the brief.

They are independent agents that know nothing of the author's context:
third-party evaluators programmed with the project's knowledge (its
documents and code), not with the author's ideas. The point is the
tension: stay physically accurate at the lever's real end, offer
entertaining options on the spectacle lever, and keep to the art style.

Their definitions are `.claude/agents/critic-{accuracy,cinematic,art,performance,gameflow}.md`
and the rules they share are `.claude/skills/critic/common.md`. Edit those
files to change what they know; never brief them with it.

## When

- **Design stage:** before building a new weapon or feature, write its
  proposal and run the critics on it. That's when challenging the first
  idea is cheapest.
- **Build stage:** when it's built and filmed, run them again on the
  films and the code.
- Not for bug fixes, refactors, speed work, or small tunings.

## 1. Write the brief (facts only)

The brief is the only thing a critic gets from you. It must hold **facts
about the subject, and none of your opinions.** Copy
`.claude/skills/critic/brief.md` and fill it in:

- the subject's **grade** (how real it is: docs/destructive-toybox.md,
  "How real each kind is"). It settles who leads: science for real
  things, spectacle and art for fiction, and art always for how it's
  drawn (Benjamin, 8 Dec). A new kind gets its grade in that table first;
- the subject, its stage, and what it is meant to do, **quoted** from the
  spec (docs/destructive-toybox.md row, the proposal file, Benjamin's
  words with their date), with path:line;
- the code: the commit range and the files it touches;
- the evidence: each picture's path, and for each frame its time,
  saying what time zero is for this kind (the shot fired, the impact,
  the detonation: a fissure's dart is shot at 0 and fires at 5 s, so
  film past the moment it fires as well), the scale (m a pixel), the body, the lever and the settings.
  Say that the view is a cross-section of the ground. **Mind the scale:**
  film.sh renders 1280 wide and the contact sheet shrinks each frame to
  640, so a sheet is at twice the view's metres a pixel. Give both, and
  the full-size frames (`<sheet>-frames/`, which film.sh keeps): the
  critics need them to judge edges pixel by pixel. Give a frame from
  before the blast too, to measure change against, and any launch
  setting that overrides a data file (`--radius-km 30` over the body's
  own radius, say);
- the scope: which parts are new and up for review.

**Never put in the brief:** what you think is right or wrong with it, what
you tried, known issues, your plans, earlier critics' reviews, or "focus
on X" steering. Facts about how to read a picture are fine ("the dark
band at the top is the sky"); judgements are not.

## 2. Spawn the three at once

In one message, three Agent calls, each with the same brief:
`subagent_type: critic-accuracy`, `critic-cinematic`, `critic-art` (and a
fourth, `critic-performance`, when the work changes what a frame costs, and `critic-gameflow` for any feature an
upgrade could build on). If
those types aren't loaded (a session started before they existed), use
`general-purpose` with the prompt starting: "Your instructions are in
.claude/agents/critic-<kind>.md in this repo. Read that file and follow it
exactly; then review this:" followed by the brief.

Never pass one critic's review to another. A second round, after changes,
is a fresh spawn with a fresh brief (the new evidence), not told about the
first round.

## 3. Record them, word for word

Save each review **unedited** to
`docs/critiques/<yyyy-mm-dd>-<subject>/<accuracy|cinematic|art>.md`, the
brief to `brief.md`, and the proposal, if there was one, to `proposal.md`.

The game-flow critic's review has its own form (levers found, ideas, hooks,
combos). Save it as `gameflow.md`, and copy its ideas and hooks into
**docs/design/upgrade-ideas.md** (kind, where, how, from, status "idea"),
merging with what is there. Only Benjamin moves an idea past "idea".

## 4. Answer every finding

Write `response.md` in the same folder: for each finding, one of

- **accepted:** what you changed (commit), and the evidence it's fixed;
- **rejected:** why, with evidence (a source, a measurement, a rule). A
  rejected **blocking** finding is a disagreement for Benjamin to settle:
  say so in the dev log;
- **deferred:** to Benjamin's eye test, or to later work, and where it's
  written down.

The game-flow critic's hooks are answered like findings (accepted, rejected,
deferred). Its ideas need no answer beyond the ledger. It never outranks the
others: where an idea conflicts with physics, the look or the frame budget,
they win, and the idea is kept in the ledger with the conflict noted.

When critics disagree, the grade settles it: on a real thing the accuracy
critic wins at spectacle 0 (the others' wishes go on the lever); on
fiction the cinematic critic wins on what happens; on how anything is
drawn the art critic wins. Only a disagreement the grade doesn't settle
goes to Benjamin.

Take the challenge seriously: if a critic's alternative is better, change
course. If it's worth offering as an option, put it on the spectacle lever.
Then run the films and tests again.

## 5. Put it in the dev log

On the current page's live log (see the devlog-update skill), the entry
for the feature gets a critics block:

```html
<div class="critics">
  <div class="critic acc"><h4>Accuracy <span class="v">pass with changes</span></h4>
    <ul><li>finding in plain words</li>...</ul></div>
  <div class="critic cin"><h4>Cinematic <span class="v">...</span></h4><ul>...</ul></div>
  <div class="critic art"><h4>Art <span class="v">...</span></h4><ul>...</ul></div>
  <p class="answer"><b>What I did with it:</b> accepted ..., rejected ... because ...,
    left for Benjamin: ...</p>
</div>
```

Keep each critic to its two or three strongest findings and its challenge,
in plain words, and link the folder in docs/critiques/. Then republish the
dev log and commit.

## 6. Teach the critics (Benjamin, 9 Dec: "the critics learn and adapt")

The critics learn Benjamin's taste through `docs/critiques/taste/`
(README.md says the form). Add an entry to the right critic's file,
**the same day**, whenever Benjamin:

- asks for or rules out a look, a style, a feel or a behaviour (art: how
  it's drawn; cinematic: what makes it exciting or dull; accuracy: what
  must be real), in a review or out of one, even in passing;
- agrees with, overrules or goes past a critic's finding (under "Verdicts
  on the ... critic"), including when he rejects something a critic
  passed, or likes something a critic called a fault.

Quote his words with the date and what he was looking at, then the
narrowest lesson they support. Never put the author's own opinions in.
One ruling can teach two critics (a plume "like a weather balloon" is art
and cinematic). Commit the files with the work. When a lesson has held
across several features, fold it into the standing rules
(docs/art-style.md, or the critic's definition) and mark the entry
"folded in"; keep each taste file short enough to read in a minute.

## Trust

How well the critics did on cases with known answers is recorded in
`docs/critiques/calibration.md`. Re-run a calibration case when you change
a critic's definition.
