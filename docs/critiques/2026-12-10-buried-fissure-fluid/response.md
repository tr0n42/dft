# Response: buried charge and fissure as fluid smoke (10 Dec 2026)

All three said rework. The art and cinematic critics set the same
challenge (fold the base surge into the one dust fluid), and the accuracy
critic's challenge (weight and heat by kind) was the other half of it.
Changes in commit 58a3303. Films after: out/crit7/r3-bur.png (buried,
-0.5 to 40 s), out/crit7/r2-fis.png (fissure, made after the weight and
heat change, before the last burst and surge change, which do not touch
the fissure).

## Accuracy

1. **No weight, every pour warm (blocking): accepted.** `settle` 1 for the
   dust fluid; ground, skirt, crack and surge dust poured cold; a chemical
   charge's gas 0.25, a nuclear one's 1.2. The buried cloud now shoots up,
   slumps and spreads down the slope (r3-bur 2 to 24 s); the fissure's dust
   stays low and settles (r2-fis 7 to 40 s).
2. **Height fixed by constants: partly accepted.** Billows and eddies now
   sized by what is poured (`Patch::scale`). The height now comes from the
   pours' speeds and the column the burst is poured along (both scale with
   the crater). Not measured at 10 Mt yet: open.
3. **Deleted in mid-air on a timer (major): accepted.** No fade; it lives
   30 s x `smoke_life` after the last pour and ends by tearing.
4. **The surge stops at a box: accepted by removal.** With the switch on
   the base surge is poured into the dust fluid (its grid reaches 700 m
   either side) instead of flow.rs's own box.
5. **Light through rock: accepted.** Rock stops it again; only a solid run
   of two cells or less (a tree's canopy) passes about a fifth.

Challenge (two parts, coarse and fine): taken in part. One weight for the
whole fluid; thin gas sinks more slowly than thick (plume.rs weight goes as
d/(d+2)), so the haze lingers while the dense part falls. A separate fine
fraction is not made: open.

## Cinematic

1. **First two seconds flat (blocking): accepted.** Drag 0.35 (was 0.9);
   the burst poured along the column it shoots up over its first half
   second or so; jets poured up their whole columns. r3-bur: about 120 m by
   1 s.
2. **Two bodies, one dead: accepted** (the surge is the same fluid now).
3. **The fissure has no focus: partly accepted.** The dart's hole now
   breathes a dark, hot, faster pour. In r2-fis at 5.2 s it is not yet a
   clear column: open.
4. **The fissure's aftermath cut short: accepted.** It lingers as a low
   haze to 40 s (r2-fis).
5. **Variety not shown: deferred** (a deeper charge and a longer fissure
   to film).

Lever proposals (`burst_punch`, `fissure_spouts`, `dart_breath`,
`surge_reach`): not made this round; written down here for the next.

## Art

1. **Sky light through rock (blocking): accepted** (as accuracy 5).
2. **The surge a flat pill: accepted by removal** (the surge is the dust
   fluid, drawn by plume.rs).
3. **One blast, two materials: accepted.** One fluid, SOOT with a DUST
   tracer, one grain.
4. **Not fast in: accepted** (as cinematic 1).
5. **The surge hangs in the air: accepted by removal**; the heavy dust now
   runs down the slope (r3-bur 12 to 24 s).
6. **Vent dome combed with streaks: not checked** after the change; the
   vent is no longer a plume of its own. Open.
7. **Possible pops at the burst: partly accepted.** The boil's clock is
   started before the burst so it pours from the first frame; the vent's
   pour rate still drops at the end of its burst. Not filmed at 30 fps:
   open.
8. **Overlapping patches: accepted.** JOIN 0.9 of the reach.

The fissure's earlier pass (DUST, fine blocks, lit, tearing) is kept; its
dust is now darker, on SOOT's ladder with its DUST tracer: to check.
