# Response: the fluid cloud's break-up (10 Dec 2026)

All three critics said rework. During the round Benjamin also ruled on the
cloud's knots: "I don't like those puffs of smoke coming off the muschroom
cloud. it kind of usurps the fluid concept of the smoke"; "looks like
there's sprites drawn over the fluid sim and it's ugly". Shown the cloud
with no knots, he chose pure fluid with the churn made in the fluid itself
(logged in taste/art.md and taste/cinematic.md). That changed the answers
below, since the knots were the cloud's texture until then.

Films after the changes: out/crit6/c2-1kt.png, c3-1kt.gif (1 kt, pure
fluid, 1 to 62 s), n3-10kt.png and n3-ion.png (before the knots came out),
knots-abc.png (the three looks shown to Benjamin).

## Accuracy

1. **Breaks up mid-rise, gone at ~68 s (blocking): deferred to Benjamin.**
   How long a cloud lasts at the lever's real end is `smoke_life`'s real
   anchor, already his to settle (docs/spectacle-lever.md says so). The
   break-up still starts at about 20 s and ends at life + 15 s, a game rule.
   Written in the dev log as a disagreement for him.
2. **Air speeds from the cloud's timer: accepted.** One wind for the whole
   body, the same way round it, still at the ground and growing as the 1/7
   power of height: 10 m/s at 1 km today (7 m/s at the real end, on the new
   lever part `smoke_wind`). Eddies as fast as (eps L)^1/3 with
   eps = 0.0043 m^2/s^3, at the cloud's size and 2.5 and 5 times smaller,
   so the small ones tear hardest. Today's are four times a real day's
   (new part `smoke_stir`, real 0.25), standing in for the break-up's
   compressed clock. Not tied to the timer any more.
3. **Thins without spreading: accepted.** The out-of-slice thinning is now
   the ratio of its widest sideways spread so far to its spread when the
   break-up began (plume.rs `width`, `widest`), so it thins only as it
   widens. What makes it go is the tearing (art's call), not the thinning.
4. **Hand-over throws smoke away: accepted, then made moot.** The cap at
   `HAND_FULL` is gone; all of a knot's smoke goes to the gas. Since the
   knots came out (Benjamin's ruling), the blast cloud's smoke is poured
   straight into the gas and none is dropped.
5. **The ion plume's height and life: deferred to Benjamin** (with
   `AFTER_S`, alongside finding 1). Its narrowing as it broke up is fixed:
   it now tears into forks and rags (n3-ion.png, 42 to 54 s).
6. **Wind only at break-up, roll stopped while it rises: accepted.** The
   wind acts from 0 s, and the thermal drifts with it as one body
   (`drift`): its roll and its sources are moved downwind, so the wind
   doesn't blow its cap out of its own roll (the first try made a hook).
   The roll is kept at full strength while it rises (`hk` gone).

## Cinematic

1. **It goes uniform instead of tearing (blocking): accepted.** Tears come
   from a texture carried in the gas (advected coordinates), stretched by
   the eddies, with no block-by-block term, thin parts torn first, growing
   to take all of it by the end; rags under a couple of cells across go.
2. **Shrinks where it should spread: partly accepted.** The thinning no
   longer outruns the spread, and the wind leans and drags it. A cap that
   stops and flattens into a shelf is rejected for now: at 20 to 60 s the
   thermal is still rising (the accuracy critic, finding 1), and it
   stabilises only if Benjamin makes it last minutes.
3. **Motion mostly the whole cloud sliding: accepted.** The eddies are now
   the cap's size and smaller, the smallest strongest. The cloud's own
   churn (new, `smoke_churn`) moves its insides as it rises.
4. **The ion plume is tidy as it ends: partly accepted.** It now tears
   into forks and rags (eddies at its column's width and smaller). It still
   stands as a smooth column from 34 to 42 s, and its flat top is the
   grid's ceiling (older). Both stay open.
5. **No parts on the lever: accepted in part.** `smoke_wind`, `smoke_stir`
   and `smoke_churn` are new parts. `smoke_tear` (how it's drawn: art's)
   and `smoke_fallout` and `smoke_spread` (waiting on finding 1 above) are
   not made.
6. **Every yield ends the same; wind from one seed bit: rejected on the
   wind.** The accuracy critic's one wind per body wins at a real grade.
   The windows still differ only through `life` (finding 1).
7. **Hard round knots in the stem: fixed by removal.** The knots are gone
   from the blast cloud (Benjamin's ruling).

## Art

1. **Ends as a dithered veil: accepted.** The quarter-opacity veil and the
   lowered edge are gone, and the hole test has no per-block noise: hard,
   ragged holes, then rags.
2. **The grain slides under the drifting smoke: accepted.** The grain,
   the tears and now the billows are keyed to coordinates carried by the
   gas's own winds (`grain`), so they ride with it.
3. **The ion plume ends as a smooth pillar: accepted** (see cinematic 4).
4. **Lit from above turns over: not checked yet.** The cap no longer
   thins from its top first (no out-of-slice thinning before it spreads),
   but no measurement has been made. Open.
5. **The ion plume may pop at AFTER_S: accepted by construction.** The
   tears take all of it by the end of its break-up, which ends at AFTER_S.
   Not filmed frame by frame. Open to check.

## Cost

Measured with the fluid bench at 1x, 10 kt on the surface: rising
(3 to 20 s) 21.4 ms a frame (24.5 before the round); breaking up (24 to
70 s) 13.7 ms (7.5 before: the old cloud thinned out early); the ion plume
breaking up 6.8 ms (6.4).
