# Response: tutorial 0, how the swarm builds and how the run ends (23 Dec 2026)

Reviews: cinematic.md, art.md, gameflow.md (word for word). The art director's answers to the
critics' questions: docs/art-direction/2026-12-23-tutorial-finish/answers.md.

Found while the critics read: **the cargo ships Benjamin saw "falling out of the sky" were a
drawing fault.** game/src/storage.rs dropped the emptiest drawn ship whenever the swarm's stock
fell (spent on cutters and haulers); the sim still had it, so the game built it again at once,
and that one emptied and fell too. Fixed: a ship the sim still has stays up, its hold drawn empty.
Measured with a log of every drop (DFT_STORAGEDBG=1) over the whole tutorial on the tape: 14
ships dropped with the old rule, 0 with the fix.

## Cinematic

1. [blocking] The prize never shows; its harvest reads as an explosion. **Deferred to Benjamin**
   (the art director's F8-F10: the core as an etched slice per rung, a glint from 90%, a whirlpool
   lifting the last nugget, sparks drawn inward). A new painter, and F9 (core colours outside the
   body's glamour) needs his word. The yellow shower's source is not yet traced.
2. [major] The breakdown is a counter over an empty sky. **Accepted.** The ships now sit in the
   band (finding 6) and come apart with the build's sleeve back round them and every block flown
   into the band in two ropes from the cut ends (storage.rs; the director's F3-F6). The barges and
   the furnace ship still come apart the old way: next.
3. [major] The haul doesn't show (ring unchanged). **Deferred**: the director's F7 (the band
   swelling where the ropes land, pods on the drones) is later work.
4. [major] The departure is hidden. **Accepted in part:** the end card moved to the top right
   under the swarm's readouts (runtree.rs); `arc` 0.15 -> 0.6 rad; `depart_s` 40 -> 20. The hold
   before the climb, the prograde slide and the bearing home (F11) are not done.
5. [major] Too long. **Accepted in part:** departure 40 -> 20 s, breakdown 30 -> 24 s with 7 cargo
   ships instead of 26. Recall overlapping the breakdown is not done.
6. [major] Cargo ships outside the swarm as clutter. **Accepted:** cargo ships hold 4x (7 for the
   body), hulls never taller than 16 cells of hold (more hold goes into length), and the lanes
   centred on the band's middle line (one lane is the middle line).
7. [minor] Numbers: prefer c5-s15. **Accepted:** the tutorial now uses it (hauler 1 kt hold, 1.5x
   speed, one drop-off point a flock, cargo ships 240 kt), cutter cost growth left at 1.

Lever parts (`core_glint`, `swarm_engorge`, `scrap_carriers`, `depart_follow`): **deferred** with
the work they would steer.

## Art

1. [blocking] Breakdown with no crew, sending nothing anywhere. **Accepted** for cargo ships (as
   cinematic 2); barges and the furnace ship next.
2. [major] Cargo ships in stacked rows outside the swarm. **Accepted** (as cinematic 6).
3. [major] Too many hulls. **Accepted:** 7.
4. [minor] The core burst in thin lines. **Deferred** with cinematic 1.
- Challenge (cargo growing in segments like the energy ships): **deferred**, the director agrees
  it is the target and not cheap.

## Game flow

Hooks:
1. [major] The director's new orders are hard caps. **Accepted:** they stay off (0 / 1) and are
   used only by the sweep tool; the tutorial is tuned on hauler size, speed, drop-off points and
   cargo size, not on caps.
2. [minor] Every cargo ship built at one size. **Deferred** (Keels, in the ledger).
3. [minor] `SCRAP_S` a code constant. **Accepted:** now `exit.scrap_each_s` in the data, read by
   the cargo ships, barges and furnace ship on screen.
4. [minor] Levers that do nothing here (fabrication rate, idle recycle, Lean drives). **Deferred**
   to the run tree's next pass; noted.
5. [minor] Late energy surplus has no sink. **Deferred**, unmeasured.

Ideas copied into docs/design/upgrade-ideas.md.

## The director fix

Cutters are no longer built while cutters stand at drop-off points with loads (src/swarm.rs
`try_build`, `slots_waiting`): with haulers held to 8, cutters built 42,131 -> 19,280 and their
peak 41,205 -> 6,515. The default tutorial: core 35.9 min, peak 10,471 (37.3 and 8,749 before;
within run-to-run spread).

## Measured (headless, src/bin/tutsweep.rs, the tutorial as it now stands)

| | core min | cutters built / peak | haulers built / peak | cargo ships |
|---|---|---|---|---|
| before, default options | 37.3 | 15,752 / 8,749 | 231 / 239 | 26 |
| now, default options | 36.6 | 13,991 / 8,743 | 56 / 64 | 7 |
| before, recommended plan | 32.5 | 9,671 / 9,659 | 217 / 225 | 26 |
| now, recommended plan | 33.6 | 13,056 / 9,136 | 52 / 60 | 7 |
