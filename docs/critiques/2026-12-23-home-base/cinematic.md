## Cinematic critic: the home base between runs, and the loop around it

**Verdict:** rework. The proposal skips the one enormous moment in the loop (the pulse) and covers the trip with a black loading screen that leaves out the swarm. The city's growth, which is the run's payoff, is never shown happening.

**Grade:** this is fiction, so I lead on what happens (what the pulse does, how the trip and the homecoming play out), within conservation (the haul's mass and the energy are spent where they are shown). How it is drawn is art's call. There is no folder for this in docs/art-direction/, so I had no direction.md or choice.md to work from.

### Findings
1. [blocking] **The pulse happens off screen.** proposal.md:55 says the swarm spends its energy and mass "When the swarm is Gone". In the code, Gone just sets energy to 0 and logs a line (src/units/exit.rs:258-270), and the camera goes to the whole view (game/src/camera.rs:438). The run ends with no climax. It should be a 4-6 s sequence the player watches at the end of every run:
   - **Anticipation:** the arc (exit.rs:283-287) closes into a spearhead. The swarm's lights dim as all its energy is drained forward. The pulse's share of the mass (10%) peels off as ropes of drones that flare and burn at the tip. This extends the 20 Dec ruling that power should read as a condition.
   - **Hit:** the flash over 3-4 frames ("nothing pops", art-style.md:79). A slow-motion beat, as for blasts.
   - **Aftermath:** the recoil throws the body's leftover rubble outward. That extends the 9 Dec ruling (material thrown out sideways, not a tame column). The last thing on screen is the scarred, hollowed body lit by the flash. That is the payoff shot.
2. [major] **The trip is a loading screen, and the subject is missing.** proposal.md:58-61 gives black, streaking stars, a route line and a moving mark, with no swarm in the frame. The 9 Dec ruling says the swarm owns the orbital view. Streaks are also the most familiar warp look there is. The game already has a real galaxy panorama (game/src/galaxy.rs:1-20). Use it: as speed builds, the sky crowds toward the heading (aberration), turning blue ahead and red and dim behind. That is a remap of the panorama's texels, so it stays blocky, and it looks like nothing else. Keep the swarm in the frame as a sentinel rope (14 Dec).
3. [major] **The stardate has no beat.** 0.1 LY at warp 1 is 36.5 days (proposal.md:62), so the year never turns over. At warp 2 (8c, proposal.md:57) it is 4.6 days. The counter shrinks as the player upgrades, which takes the payoff away. Fixes:
   - Count it like an odometer that is fast at first and slows to the end (art-style.md:82). The last digits click into place like a slot machine landing, which fits the gamba theme.
   - Show hours so the counter visibly spins even on a short trip.
   - Show the warp upgrade in the sky: the crowding goes deeper as warp rises.
4. [major] **The homecoming isn't shown.** Benjamin's words are "arrives back home and joins the master swarm" (proposal.md:12-13). The proposal cuts to "a full-screen picture" (proposal.md:63) whose growth with mass you never see happen. The last 1.5 s of the trip should be the city resolving out of the crowded stars ahead. The returning swarm streams in, and couriers build the haul into the city on screen, so the difference is visible. Mass grows by orders of magnitude over a playthrough, so growth should be stepped on a log scale with visible stages, or later hauls will add nothing you can see.
5. [major] **"A picture" contradicts how he sees the mother swarm.** He wants it loose and cellular, "a sky city at some point" (15 Dec, 13 Dec), full of drones of every kind in sentinel motion (14 Dec). The city should be that crowd thickened into five districts, with traffic ropes between them. It should not be a static skyline. Each building's life should show what it does:
   - the Hoard swells with the mass held;
   - the Forge burns like the furnace;
   - the Survey array's eye sweeps the sky and stops on the three candidates (extending the 9 Dec spotter ruling).
   Scale cue: a hauler on the same scale, and the home star.
6. [major] **The outward trip repeats the return trip.** "The trip screen runs again outward" (proposal.md:85-86) means the same 8 s twice per loop. The outward trip starts with a launch: the city gathers itself and fires the 300 t seed swarm, which is menace building anticipation (9 Dec). It ends on the target seen whole and growing before the arrival (src/units/arrival.rs) plays.
7. [minor] **Cores as trophies.** Draw each core taken as a real object in the Hoard, from its own cells. Over many runs the city then shows the player's meals as consequence.
8. [minor] **The pulse should show upgrades as mastery, not as shrinking.** Efficiency lowers the mass burned, which would make the pulse smaller. Instead: early pulses are ragged FIRE with drones burning out (the 18 Dec "barely tamed" theme), and upgraded ones are tight and pure ION.

**Parts for the spectacle lever** (new; at 0 a quiet version, at 1 as below):
- `pulse_flash`: at 1, a screen-wide flash with a ring of blocks.
- `pulse_burn`: at 1, three times as many drone ropes visibly burning.
- `pulse_scatter` (sim): at 1, the body's rubble flung twice as fast.
- `warp_crowd`: at 1, the sky squeezed into a 20-degree cone ahead.
- `warp_shake`
- `homecoming_build`: at 1, twice as many couriers and twice as long.
- Extend `slow_motion` to the pulse's hit.

### Challenge
**One unbroken shot from the pulse to the city, with no black screen.** The camera stays on the swarm. The pulse fires over the scarred body, the galaxy sky does the travelling through aberration, the stardate rolls, and the city comes out of the crowded stars to take the swarm in and grow. Every part of it changes from run to run (the haul, the warp, the distance, the body left behind), so it holds up on the fiftieth viewing, which matters given his 9 Dec ruling on things seen a lot. A loading screen only gets more boring each time. It also reuses what exists (galaxy.rs, the exit's arc, the arrival stream) rather than adding a separate screen.

### What I'd need to see
- A tape of the exit's last 40 s (depart_s, data/scenarios/tutorial-0.toml:42), to see whether the arc reads.
- A mock-up of the city at three mass stages.
- The trip at warp 1 and warp 3 side by side.

### Confidence
Medium. This is a design stage review with no pictures. It rests on the proposal's text, exit.rs and camera.rs, and the taste rulings cited.

### Questions for the director
1. How does the megacity stay a loose, cellular swarm (15 Dec) while giving five buildings silhouettes you can click and read at a glance?
2. What is the pulse's signature motion: a spearhead closing, a ring collapsing, something else? And what does it look like in blocks at the far zoom?
3. Can the aberration crowding of the galaxy panorama keep the dithered, stepped look, or does it want a palette of its own (blue ahead, red behind)?
