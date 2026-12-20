# Response: the Accumulator (20 Dec) and the energy storage ships

## Accuracy
1. **Ship rule hoards; big cells fire it at an empty reserve.** Bug part **accepted**: the rule no longer uses the cell size (cells are only a picture). It is "full" when one second of an awake Accumulator's burn would overflow the reserve and the fuel is there to burn. The hoarding itself (storage sized to surplus, not need) is **deferred to Benjamin**: it is the same question as his proposal (cap on the tech tree, ships of varying size), and the critic's challenge (size storage to the deepest draw-down, scrap idle ships) is one of the answers to put to him.
2. **Flame doesn't follow the burn.** **Accepted.** `AccView.burn_frac` (the share of its device's rate burnt this second) now scales the flame's fuel and rise. The flame is out under 1% (belches still show). Rise at full burn is 14 m/s (was 32), at a low burn half that. Film flame-c2: on the dev planet the swarm is in brownout, so it burns at full rate and a full flame is right there.
3. **Burns before it wakes.** **Accepted:** burning starts at landing + `wake_s`.
4. **Fuel that can't be burnt.** **Accepted:** `best_fuel` burns what there is when an element has less than the load (and its oxygen likewise).
5. **Black hole eats at a full reserve.** **Deferred:** to the black hole's next pass (not under review here: the devices' effects). Written here.
- What he'd need to see, the dev planet's brownout: deferred to the storage work, which needs the make/spend split anyway.

## Cinematic
1. **The feet aren't in the shot.** **Accepted, to do:** the watch camera frames the stack tops to the mean foot.
2. **The claw reads as a flat skid.** **Accepted, to do**, with the art critic's finding 4 (same fault). The shape waits on the director's answer to the art critic's question 4.
3. **The machine doesn't show the economy.** **Partly accepted:** the flame now follows the burn (accuracy 2). The banked and starving states (heart, stacks, couriers) go to the director (cinematic question 1).
4. **The flame floats.** **Accepted:** the lift is now 1 m (was 6), and the jet 1 m wide at the lip (`stack_fire_r`). In flame-c2 the flame sits on the stack tops. Lighting all mouths at once: deferred to the director's flame answer.
5. **Ships invisible where they live.** **Accepted**, to be carried into the new ship design (director's style choices 11-12).
- Challenge (the footing beat: probe, test, clench, stamp, belch): **deferred to Benjamin** as an option on the spectacle lever.

## Art
1. [blocking] **Flame cut loose and still a fireball.** Lift **accepted** (1 m, the slider can go to 0; 0 ran fire down the chimney before, 17 Dec). The fireball shape is **not yet fixed**: it is still a lump at times in flame-c2, so this stays open until the director answers question 1 and it is filmed again. Written in the dev log as open.
2. **Flame doesn't light its smoke.** **Deferred** to the flame rework with the director's answer.
3. **The smoke is a flat sheet.** **Deferred:** smoke is the smoke_night work Benjamin queued next.
4. **Claws a pancake.** **Accepted, to do** (with cinematic 2).
5. **Ship membrane dithered static.** **Accepted**, for the new ship design (director's style choice 8: three steps in patches, no per-block dither).
6. **Legs lighter than the hull.** **Deferred** to Benjamin's eye: the 17 Dec direction has no choice.md.
7. **Shimmer halved, not gone.** **Accepted.** The challenge (shading each cell from its nearest point on the curve) is the next step for the legs.

## Performance
1. **No milliseconds.** **Accepted:** herd.sh at 8 and 16 Accumulators, today against 29a2603, before the legs are touched again.
2. **Ships drawn whole every frame, off screen too.** **Accepted**, to be built into the new ships: skip off-screen ships, cache each ship's quads, and use the baked picture (the challenge) at far zoom.
3. **A new ship's model built on the main thread.** **Accepted**, likewise: built off the main thread when the sim books the ship.
4. **The shimmer figure isn't `put_at`'s.** **Rejected as stated:** the two takes (legs-near0, legs-near1) were filmed on one build before the bends and the planted-leg change existed, with only DFT_ACC_LEGNEAR switched. The figure is `put_at`'s alone. It was one take each, though, so repeats are **accepted** (three each, median and range).
5. **The rank taxes every machine.** **Accepted, to measure** with herd.sh and the hauler crowd. If it costs anything, it becomes opt-in per Raster.
6. **Soot 7.5x.** **Accepted, to measure** (smoke step ms at 0.004 and 0.03).
7. **Env lookups per leg.** **Accepted:** read once per frame.
- Replays: the power booking changed the sim, so recordings from before 20 Dec diverge. That is expected; recordings made after it are replay-checked with the next test round.

## Game flow
Ideas and hooks copied to docs/design/upgrade-ideas.md (status: idea).
- Hook 1 (ships as records) and hook 2 (the cap in E): **accepted** as how the storage work is built, if Benjamin goes ahead with his proposal.
- Hook 3 (storage from need): with accuracy 1, **deferred to Benjamin**.
- Hook 4 (an efficiency factor): **accepted**, later; the flame already follows `burn_frac`, so the factor can feed it.
- Hook 5 (cell size from the first Accumulator): **accepted**. The ship rule no longer reads it, and the remaining use is checked with the storage work.

## Art director (design stage)
The direction is saved in docs/art-direction/2026-12-20-energy-storage/direction.md. The three directions (Replete Comb, recommended; Volta's Pile; the Siphonophore) go to Benjamin to pick from. Nothing is built until he chooses.
