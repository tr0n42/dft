# Response to the build round (20 Dec)

The director's answers (docs/art-direction/2026-12-20-energy-colony/answers.md) set the reworked network: tendon
sacs with bridles, yokes, comb nests, relay pumps, squeeze boluses. Built from them in game/src/colony.rs.

## Accuracy
1. Relay sacs show power the store doesn't hold. **Accepted.** One budget: every sac drawn is one of the store's;
   relays hold none (a yoke and a pump that squeezes once per bolus, lit by its burn). Test: none needed beyond the
   code path; the mother's sacs are the only ones drawn.
2. Umbilicals arch away. **Accepted.** `Filament` clamps slack at 0 (test: a strand can't bow away). Where a sagging
   span would dip into the band, junction yokes hold it up (the fewest pieces whose middles clear by 30 m).
3. Pulse direction from angle order. **Accepted.** Boluses run from the far end toward the mother on every link.
   The delta's sign shows in the mother: a bolus runs down the filling sac's filament only while made > spent.
4. Sacs off plumb, sway the same on every body. **Accepted in part.** Sacs hang plumb; spread comes only from
   bridles. Sway is now a shear of whole rows (1-2 blocks, 16-24 s), not a turn. **Deferred:** scaling sway with
   the body's gravity (spectacle's call; noted).
5. Halo in vacuum. **Accepted in part.** One emitter per sac at its belly, radius 1.0 L, strength 0.3 f (was 2 L,
   0.45 f). The light pass lighting empty sky is the engine's, shared by every emitter: left as is.
6. A budding sac holds power before it's drawn. **Accepted.** A bud is drawn from the start (its filament paying
   out, the furled sac), and it is always the youngest, filling last.

## Cinematic
1. Pulses teleport. **Accepted.** Phase is summed over time (phase += v·dt); the flow's width eases over 3 s.
2. Empty is dull. **Accepted.** Empty sacs are long ribbed spindles with dregs; they gasp every 6-10 s (the tip
   lifts 0.06 L and the belly narrows, then sags back past rest); ports gutter; nests close to one cell, its lamp
   guttering; the yoke's window gutters under 5%.
3. Growth and swelling pop. **Accepted.** 33 fill states with a continuous profile (test: no step jumps over 3
   blocks wide or 2 tall); the heartbeat moves rows by a block, not the picture index; budding runs 14 s (filament
   paid out with an overshoot, the sac unfurling row by row); relays no longer change sac count.
4. Too small. **Accepted.** First sacs 110 and 96 m, the mother at least about 260 m across with nests at
   ±70-110 m. **Deferred:** whether it reads at planet zoom (needs a later-run film).
5-6. Saturation, the light box. **Accepted** (art's call): see art 5, 7.
7. The wave is two plain sines. **Deferred.** Umbilical waves are capped at 8 m and sag carries the shape; revisit
   on film.
Spectacle lever parts: **deferred** to a pass with the lever (`spectacle_colony_*`), noted here.

## Art
1. Pops. **Accepted** (see cinematic 3; relays and umbilicals grow in with the swarm's edge, `inside()`).
2. Umbilical seed from angles. **Accepted.** Seeds from persistent ids: the mother 0, a relay its Accumulator's
   id, a budded relay its slot.
3. Shimmer. **Accepted.** Every picture block goes through `put_at` at its exact middle; filament grain by metres
   along it.
4. Empty cones. **Accepted.** See cinematic 2; plumb drapes widest low, never fir trees.
5. Flat polka-dot eggs. **Accepted.** One light sweep across the sac (director's choice 4), dithered; fixed-size
   scutes on tendons; the core pool; saturated colour ≤ 45% of a full sac (test).
6. Umbilical reads as a rail. **Accepted.** Uneven valve collars every 40-80 m, squeeze boluses (+1/+2/+1 blocks,
   lit lumen), 3-5 blocks wide.
7. The box. **Accepted in part**, as accuracy 5.
8. Cog hub; dark strands. **Accepted.** The yoke; filaments 2 blocks with an armoured lit edge. Hard-coded colours
   replaced by palette steps.
9. Small at play zoom. **Accepted**, as cinematic 4.

## Performance
1. Whole-ring filaments every frame. **Accepted.** Filaments make points only for the stretch on screen
   (`Filament::on_screen`, test: a stretch is a slice of the whole).
2. Every relay laid out each frame, O(R²). **Accepted.** Only relay slots near the view are laid out (fewer when
   zoomed far out); the nearby-centre check is gone (only the mother suppresses a slot).
3. Bake spikes. **Accepted.** Sacs bake one fill state at a time, only when drawn.
4. Recolouring every cell every frame. **Deferred.** Colours depend on the tier and time (ports, window, lamps);
   measure first.
5. No measurement. **Deferred**, to the stress runs on a ringed 40 km world (next).
6. Env lookup every frame. **Accepted.** Read once.

## Not built yet
Couriers from the nests, runners, the Furnace drip, valve pinch and slowing, Bagworm (the director's strange
direction, for Benjamin).
