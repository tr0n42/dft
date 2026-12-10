## Cinematic critic: performance bedrock (design proposal)

**Verdict:** pass with changes. The order of work is sound, but the bench can't see the frames that matter most to a player (the moment of impact and a long ion beam), and the budget queue has nothing that keeps the hit itself on time.

**Grade:** Not a kind; this applies to every kind. So I lead on what the player sees under load (impact, rhythm, follow-through) and on what the spectacle lever's movie end should be able to afford. How things are drawn stays art's call, and each kind's physics stays science's.

### Findings
1. [major] **The bench cuts out the detonation second.** `measure` (tools/perf/stress.py:67) starts the window at the sample after the blast. In the 1 Mt log (logs/game-2026-12-10_20-36-19.jsonl) the second at game_s 32.6 shows 40.4 fps and one 250 ms frame (the "slow frame" event at t=31.69, main 13 ms, so about 237 ms of it falls outside the game's systems). That second is outside the window, so the table reports a lowest second of 53.2 fps and a worst frame of 37.1 ms. The same happens in every blast scene: the 1 kt, 10 kt and salvo detonation seconds all fall outside it. The first frame of the biggest blast freezes for a quarter of a second before the flash. That is the headline moment falling flat.
   *Fix:* start the window 1 s before the blast and give the impact second its own column. Warm up shaders, pipelines and buffers at load. Make the flash frame cheap and show it first, so any setup cost lands under the whiteout rather than before it.
2. [major] **The 1 Mt hitch keeps coming back.** It is not one 341 ms step. 24 of the 42 seconds after the blast have a step of 195 to 341 ms, nearly all of it in prof[1] (the sandbox and blast work). It happens every second for 6 s, then every 2 s up to 73 s. Proposal step 5 should be framed as a stall that repeats through the aftermath, which is the beat art-style.md:113 says must keep holding events. Whether it shows as ground that stops and then lurches (3 Dec ruling: ground moving in steps reads as wrong) is not shown.
3. [major] **The queue in step 4 must never delay the hit.** "May appear a few frames late" has no upper limit under load. In a salvo, the staggered timing *is* the show. Put a hard rule in the design: the first ~0.5 s of any blast on screen (flash, fireball, first ejecta, shake) bypasses the budget. Only follow-through may slip, and it may only slip, never be cut short (art-style.md:111). A plume that was stepped at half rate off screen must be caught up before it comes into view, and the switch from coarse to fine grid must blend in, because nothing may pop (art-style.md:69).
4. [major] **The bench measures today's look, not the headroom critics will spend.** Every scene runs at spectacle 0.35. At 1 the lever brings sparks and embers ×4, `bursts` 5, `smoke_life` ×1.8 and `flung_fire` ×3 (docs/spectacle-lever.md:36-64). Already at 0.35, fx::draw takes 6.6 ms in the 1 Mt impact frame. The biggest salvo is 8 kt in total, which is hardly "massive changes".
   The ion, which Benjamin will watch most (9 Dec ruling), gets slower the longer it runs. Drawing went from about 4 ms at game_s 34 to 45 ms at 62.7, and frame rate fell to 18.5. The window closed while it was still climbing, and the 47.4 fps mean hides a second half at 26 to 36 fps. Duration is one of his three levers for the ion (9 Dec).
   *Add scenes:* 1 Mt and a salvo at spectacle 1, the ion at the longest duration it can be set to, and one barrage of 20 × 10 kt or more.
5. [minor] **Halving the velocity grid suits one kind and threatens another.** For blast clouds it fits the 10 Dec ruling (motion inside should read slow and heavy). For the ion it risks the "far more chaotic" smoke torn by debris (9 Dec), because debris injects its chaos at fine scale. Decide per kind, and show Benjamin an A/B film of the ion plume.
6. [minor] [defers to art] **The ion's knots: 3.7 ms that no step removes.** Ion knots are drawn "as a body of its own" (game/src/plume.rs:85). The 10 Dec ruling rejected exactly that on blast clouds, but the ion was signed off with knots on 9 Dec. Ask Benjamin whether the 10 Dec ruling reaches the ion. If it does, the largest stage in the ion timing goes away and the plume comes into line with the house style.

### Lever
Once step 2 lands, push `smoke_life`, `bursts` and `embers` further toward 1. Those are the parts the new headroom pays for.

New parts:
- **`salvo_cadence`** (sim): at 0 every charge goes off as fired. At 1, impacts within one view are spaced at least ~0.2 s apart, in firing order, so each flash and shake is its own beat. This gives one focus at a time (art-style.md:107) and also spreads the load.
- **`cloud_inner_fire`**: the fluid cap lit from inside by its fireball and bursts, block by block. It becomes cheap once shading runs on the GPU. At 1 it glows for the fireball's whole life and flickers with each burst. How it is drawn is art's call.

### Challenge
**Hide the cost inside time, not inside lateness.** The game already has authored slow motion (`slow_motion`, `SLOW` in sim.rs). Let the simulation's own backlog drive `SLOW`: when a tick runs long, the game eases into about 0.5× and eases back out, recorded for replay. Then a 250 ms stall reads as the movie beat ("the slowed peak is the most movie thing there is", spectacle-lever.md:51) rather than a freeze followed by a lurch. Order is kept and the frame rate stays at 60 by construction, and it is the "smoke and mirrors" he asked for. A budget queue only makes things late; this turns lateness into rhythm. It could be its own lever part, `slow_cover`: at 0, only as much slowing as the backlog needs; at 1, every heavy peak.

### What I'd need to see
- A frame-by-frame film of the 1 Mt from 0.5 s before detonation to 3 s after.
- A film of the crater rim from game_s 33 to 45 (does it lurch?).
- The bench rerun with the window starting before the blast.
- The ion at its longest duration.
- A/B films of the ion plume on the half-resolution velocity grid.

### Confidence
Medium-high on the numbers, which I recomputed from logs/game-2026-12-10_20-36-19.jsonl (the 1 Mt run) and 20-37-42 (the three ion beams). Low on what the player actually sees: there are no films.
