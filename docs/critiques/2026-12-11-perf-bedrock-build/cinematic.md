## Cinematic critic: performance bedrock (build, 5e67962..HEAD)

**Verdict:** pass with changes. The build gives the show back its tempo, which is the biggest cinematic gain on offer. The frames it still drops fall on the headline beats, though, and the lever's movie end hasn't been proven at scale.

**Grade:** not a kind of its own; every kind keeps its own grade. This work changes no physics, so I lead on how the show plays (impact, rhythm, the lever above 0) and leave drawing to art.

What works: before this build, "10Mt close" lost 16.9 s of game time with a lowest second of 8 fps. That is an unintended slow motion and a slideshow. Now it loses 0.0 s and its lowest second is 59 fps (table.py baseline3 vs snapshot3). Every beat now holds its designed time.

### Findings
1. [major] **The frames still dropped land on the beats.** Every blast scene's worst frame is 26-49 ms, against 18 ms at idle (perf/stress2.csv, frame_max). I matched each scene to its log by its worst frame:
   - 10 kt: a 30.0 ms frame in the very second the blast's work starts (logs/game-2026-12-11_04-37-15.jsonl, t=6.1). The game's own work in that frame was only 9.9 ms, so the time went outside it.
   - 3 ion: 48.7 ms (three missed refreshes) at t=24.2, which is about when the first 20 s beam ends (04-41-04).
   - Fissure: frames of 29-34 ms through 10-16 s (04-41-45).

   A stutter at the flash reads as the game choking, the opposite of impact. The impact frame must be the smoothest frame in the show (see Challenge).
2. [major] **The lever's movie end is benched only at 1 kt.** The only movie-end row is "salvo 8x1kt movie" (tools/perf/stress.py:55). At 1, fireball_size is ×2.2 (about 4.8× the area), embers and sparks ×4, big_pieces ×3, smoke_life ×1.8 and ion_plume ×1.8 (docs/spectacle-lever.md). 10Mt close already spends 19.2 ms on the game's own work in its slowest 5% of frames, more than a 60 fps frame allows. Until 1 Mt, 10Mt close and 3 ion are benched at spectacle=1, the top of my lever isn't bedrock.

   Parts to push once that holds:
   - `slow_motion`: it is 1.0 (no slow motion) at today's 0.35 and slows the game to 0.35× at 1. It is the most "movie" part, and it cuts simulation work per real second.
   - `smoke_life`.

   New parts, both made from the fluid itself (10 Dec ruling):
   - `debris_trails`: at 0, none. At 1, each piece `big_pieces` throws streams dust into the dust fluid along its path, so material visibly goes out sideways and every which way. This extends the 9 Dec ion rulings. It is cheap now that the fluid is stepped off the frame.
   - `surge_size`: the base surge's reach and life, already item 4 on the doc's to-wire list. Real 1.0, movie 1.5.
3. [major] **A hard-edged box in the 10 Mt aftermath sky.** In 10mt-close-frames 12.8-24 s there is a straight horizontal edge at y≈179 px and a vertical one at x≈980 px. That is world (+680 m, 20,460 m) at 2 m a pixel. It stays fixed for 11 s, with grey 121 inside against 108 outside (row 100). The aftermath frame is the payoff, and this reads as a rendering bug. It is probably a fluid's edge: plume.rs:1725-1739 paints only inside the box round cells over 0.03, and the grid has edges of its own. That code isn't in this diff, so it probably predates the build. Bedrock still to build: fluid domains that grow or fade to nothing at their edges. How the fade is drawn is art's call.
4. [major] **The surge dust now moves at half rate.** With fluid smoke on, flow.rs now steps only whole 1/30 s steps and paints each new picture off the frame from a snapshot. Between steps the old picture is put back unshifted (flow.rs `put_runs_cached(..., (0, 0), ...)`), whereas plume.rs moves its held picture by `carry`. Before, the surge stepped to each frame's clock. The base surge is the fastest smoke in the first seconds. Benjamin judges motion frame by frame (3 Dec). Not shown: no film covers a blast's first 3 s at 60 fps. Fix: shift the held picture by the field's outward speed, or step at 60 Hz while the front is fast.
5. [minor] **Catch-up steps blur the churn when it's busiest.** A plume that falls behind now takes up to three steps of up to 0.15 s each (plume.rs: `n` 1..3, `dt` at most 3×STEP_S). Coarse steps smooth the density shifts Benjamin liked (9 Dec, B over A). Falling behind happens in the heaviest moments. Not shown how often it happens.
6. [minor] **Ground repaint now yields more.** live.rs builds two squares per helper thread in each batch and starts a batch only if one as long as the last fits in the frame's time (live.rs:504-512). Moving ground may now update later, square by square. The fissure is still over budget in 6 of 30 seconds, and ground motion is the cross-section's signature. Not shown.
7. [minor] **The surge's two flat grey domes sit inside the fireball for 9 s.** In 10mt-close 3-12 s they are unlit and grow only from about 330 m to 580 m, like the "eyes" that the comment at drones.rs:2033 says were fixed for 1 Mt. They probably predate this build.

### Challenge
Spend the frame budget by drama, not first in, first out. The proposal's item 4 (an ordered presentation budget) wasn't built: jobs go to `job_pool().spawn` with no order or priority. Build it as a ladder of what gives way first:
1. Off-screen work.
2. Old aftermath smoke at half rate.
3. Fine churn.
4. Never the first second of a new blast.

Then pay for the impact during the wind-up. The spotter's mark, the dart's 5 s flight and the sapper's meltdown are free seconds in which to build fluid grids, walls and the falling-ground map ahead of time. Benjamin wants the menace that builds anticipation (9 Dec), and that same anticipation can carry the cost. Events still happen in order; only the refresh rate is shared out by importance.

### What I'd need to see
- 60 fps captures of the first 0-3 s of 1 kt and 10 Mt.
- Stress rows at spectacle=1 for 1 Mt, 10Mt close, 3 ion and fissure.
- A baseline 10Mt close film, to tell whether the box is new.
- A count of how often a plume falls behind (n>1) per scene.

### Confidence
Medium. The numbers and logs are solid. The films are sampled at 5-8 fps and start after the impact, so motion costs (findings 4-6) are inferred from code.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-perf\f14-corner.png (the box), C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-perf\domes.png, C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-perf\10mt-trans.png
