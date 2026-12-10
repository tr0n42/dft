# Response: the conventional charge's cloud as a fluid, round one (10 Dec)

All in game/src/cine.rs (the `Mushroom` beat under `fluid_smoke`), game/src/plume.rs (`Style`, `carry`, `fade`) and game/src/look.rs (`SOOT`).

## Accuracy
1. **The fire not on the lever**: accepted. The first knots pour in at the cloud's own glow (`glow`, fading with `FireballLife`). A knot's fire now cools on `Style::knot_cool_s` = 0.4 s × the lever's fireball life (was 1.6 s for every plume, the ion's).
2. **A moving emitter, not a body of matter**: accepted. One load of soot is poured in once and kept: no feeding after, thinning over 40 s (it was 5 s). To keep a fixed load from smearing into a column as the cap rises, the plume's whole frame is carried up at the thermal's rise (`plume::carry`: `thermal_rise`). The fluid's own wind churns and rolls the cloud within that frame, and a carried plume takes nothing from the ground it leaves.
3. **The doc's palette**: accepted. docs/spectacle-lever.md is corrected for TNT (black smoke). The palette is still chosen on or off by `smoke`; a sliding black-smoke share is deferred to the lever work.
4. **No fade into space; a pop at the end**: accepted. The plume's opacity is the beat's envelope times the fade into space (`plume::fade`). It is drawn for 15 s past the cloud's life, unfed, so it thins out instead of vanishing.

**Challenge (a fixed load, conserved)**: taken, as in 2. Sizing the load from the charge's carbon and the crater's fines is deferred.

## Art
1. **The texture boils** (blocking): accepted. The cause was every source resetting the texture wherever it passed, including sources that only push air, and a cap fed every frame. Texture now mixes in only in proportion to the smoke a source adds, and the cap is no longer fed. Its body is now knots, which carry their own texture: `Style::knot_r` 0.8 of the source's size, against the ion's 0.22, and almost no veil of gas (0.03).
2. **A weather balloon** (blocking): accepted, with the challenge. The cap is a cluster of thermals: seven lobes at three sizes (1:2:4) round its top and flanks, its knots started in clusters at them, each lobe pushed out at its own pace. The main rolling pair is weaker and lopsided, one side strong and the other 0.3-0.65 of it (which side by the shot), drifting as it rises.
3. **Knots as stepped discs; camouflage inside**: accepted in part. There are many smaller knots, with no veil. Whether the inside now reads as churn is for round two.
4. **No slow way out; a pop**: accepted (accuracy 4).
5. **SOOT outside FIRE's range**: accepted. It now spans exactly FIRE's two smoke steps. Adding it to docs/art-style.md §1 is done.
6. **Two smoke painters**: accepted in the documents. docs/art-style.md names `plume::draw` as the smoke painter, with `look::cloud` until each kind is retrofitted.
7. **The stem a ghost**: deferred to science. The dust over the crater is its own plume (pale rock dust, light enough to be drawn up); how long an explosive's stem lasts is open.

## Cinematic
1. **Mirror-symmetric**: accepted (art 2). The pair is lopsided by the shot and knots are torn off the rim all its life.
2. **No stem from 13 s**: deferred to science (art 7), as the critic asked; a `stem_life` lever part is noted.
3. **No thinning; a pop**: accepted (accuracy 2 and 4).
4. **Nothing thrown sideways**: accepted. Six knots are thrown out low to the sides, laden with rock, to fall back and run along the ground.
5. **The same shape at every yield**: in part. The lopsidedness and lobes are by the shot now; by the yield, not yet.
6. **Texture**: art's call (art 1).
7. **Bigger than the painted cap**: science's call. The accuracy critic measured R/z ≈ 0.27, a real thermal's spread.

**Lever parts** (`smoke_tear`, `cap_fire`, `stem_life`, black smoke share, `smoke_life` on the fluid): deferred, written in HANDOFF.md.
**Challenge (the blast's own ejecta tear the cloud)**: deferred. The sim's flying rock isn't handed to the screen's cloud yet.
