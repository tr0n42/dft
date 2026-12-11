# Response to the build-stage critics (smoke module, 11 Dec)

All four said rework. Every finding is answered below. Fixes are in commit df32794 unless noted. Grades: the nuclear, conventional, buried and kinetic charges' smoke is real (accuracy leads at lever 0, the rest on the lever); the ion's is fiction for its smoke's look (cinematic leads); art decides how all of it is drawn.

Where it stands after this round: the module is behind `smoke_v2`, off by default. It is not yet ready to replace the old smoke: the cloud still rises to about half of Glasstone's heights, the 1 kt chemical cloud is faint, and the card's time is not measured. Those are the next round.

## Where they agreed

**Smoke over rock, square holes, the staircase** (art 1 blocking; cinematic 7; accuracy 4). **Accepted.** The smoke is now drawn behind the ground's tiles (depth -200; their air is clear, the sky at -500), so the ground hides it at its own blocks and its current shape every frame. Smoke the ground's mask finds in rock is let go (counted as lost: deferred, accuracy 4) and is never drawn over rock. Drones, thrown rock and the fireball now show in front of it (art 7).

**Discs** (art 2 blocking; cinematic 3; accuracy 6). **Accepted.** Every source's edge is torn by a noise a third of its size. A nuclear burst over bare ground now pours soil dust, not soot, at a fifth of the amount, over a ball sized by its heat (below). The ion's 2 s disc was its first-contact dust poured at once; its amount is halved (`smoke_plume_k` 0.001). Not yet filmed again at 2 s.

**Clouds don't rise; 1 Mt at a third of Glasstone** (cinematic 1 blocking; accuracy 1 blocking; cinematic 4). **Partly accepted.**
- Mixing is now on the cloud's own rise (not the whole wind), its width from the virtual origin (its first radius plus a quarter of the height risen), and it adds volume (+2α|w|/R) rather than making the cloud contract.
- The heat put in is a share of the yield (a third nuclear, a quarter chemical) over a ball sized to hold it at 3,000 / 2,000 K.
- With α 0.25 the 1 Mt cloud still thinned away by 90 s. **α is set to 0.1**, tuned toward the measurement, not derived: 1 Mt then reaches about 2.5 km at 66 s and 5 km at 120 s (out/smoke/1mt-e01.png), against Glasstone's 9.7 and about 13. Still about half. **Open:** the accuracy critic's ledger (heat as density deficit, R from each cloud's own spread, a Table 2.12 test that passes or fails) is the next round.

## Accuracy

1. 1 Mt height: partly accepted (above); open.
2. Sources lost on frames with no step: **accepted**. They wait for the next step.
3. Unstable air on weak-gravity bodies: **accepted**. Lapse 0.0065·g/9.81, tropopause 11 km·9.81/g, dust's fall speed times g/9.81.
4. Matter not kept: **accepted in part**. No smoke flows in from the grid's edges (nothing outside); the carry is held under a cell a step; dust settles out onto the ground (removed from the air; its count: deferred). Smoke the mask finds in rock is still dropped: deferred. The "same to five figures" readback was with mixing off (said so in the dev log).
5. Energy made when hot gas mixes: **deferred** to the ledger round (carry the density deficit).
6. 26,000 t of soot: **accepted** (soil dust, a fifth, ragged edge).
7. Drag of no physical size: **accepted**. The rate is rescaled to the grid's cell volume.
8. Fronts on airless bodies: **accepted**. Gated on the body's atmosphere.
9. Conventional heat 0.5% of yield: **accepted** (a quarter of the yield). The 1 kt cloud is still faint at lever 0.35 (out/smoke/two-r2.png): open.
10. One cooling rate for every yield: **deferred** with the ledger.
11. Concentrations inflated for a 30 m line of sight: **deferred to art** with the ledger.

## Art

1. and 7.: accepted (above).
2. Discs and fire bands: accepted. No fire's colours in the smoke at all now: the fireball is drawn once, by look::cloud (art 5).
3. Palette lottery: **accepted**. One palette for patches several blocks across, chosen by the carried grain.
4. The beam's light and the shared light map: **partly**. Drawn behind the light pass now, the smoke takes the world's light over it. The beam's own light carried through the smoke: **deferred**.
5. Two fireballs: accepted (above).
6. Flat silhouettes, marbled bands: **partly**. The dither now mixes each block's own roll with the grain; tone follows light from above more strongly and thin smoke a step lighter. Saturation at 30 m depth: deferred with accuracy 11.
8. 1 kt at lever 0 almost no smoke: see accuracy 9.

Challenge (draw from the world's ground, the fx light, look's rules): ground and light **accepted** through the depth change; palette rules from look.rs already. A shared `look` rule for light from above: deferred.

## Cinematic

1. Clouds don't rise: see above.
2. The shock doesn't read at 0.35: **accepted the challenge**. A front crossing a cloud now pushes light hot gas harder than the denser air round it, in the wind itself, so its edges curl and keep churning (`shock_curl`, real 1, movie 5). `smoke_shove`'s movie end lowered from 6 to 3. Not yet filmed with a standing plume: open.
3. Discs: accepted (above).
4. 1 Mt identity: depends on the rise; open.
5. Flat inside: see art 6.
6. Steady pace: steps stay whole 1/60 s on a 60 Hz screen. Between steps at a faster screen: **deferred**. Time dropped past 1 s behind is now logged (`smoke.lag_s`).
7. Staircase: accepted (above).
8. The ion's sheet: its amount halved; open until filmed.
9. Fallout static: deferred.
Lever: `shock_curl` added; `suck_back`, `smoke_heft`, `cloud_glow`: deferred until the rise is right.

## Performance

1. Grids never freed: **accepted**. A grid nothing has been put into for four minutes (times `smoke_life`) is let go; its ground mask is refreshed every 2 s only while fed, else every 15 s.
2. Fronts never end: **accepted**. A front ends under 7 kPa; at most 16; no table copied each frame.
3. Card time unmeasured: **deferred** (timestamp queries per pass). Grids, fronts, lag and steps are now in the log each second.
4. The bench wasn't this build: **accepted**. A full bench with the module on (tag v2e) runs on df32794.
5. Scaling scenes not run: in v2e (all scenes; one run each: three runs deferred for time).
6. Lag never logged; swarm film not at real speed: lag logged; the swarm film's later frames were at fast speed (said so).
7. Floating-point step count: **accepted** (a 1e-9 tolerance).
8. Spikes when blasts start: the front table now stops at 7 kPa (a few hundred steps, not 30,000). Not measured.

Challenge (a fixed pool of grids, distant ones stepped less often): **deferred**; retiring grids bounds it for now.

## The bench after this round (tag v2e, commit df32794, smoke_v2 on, one run a scene)

All 21 scenes: refreshes missed 0 to 1 (the module off, tag list: 0 to 2); worst frames 17.4 to 23.1 ms; the game's own work in its slowest frames lower in 17 of 21 scenes (the old fluids no longer run). 3x1Mt, 10x100kt in 1s, salvo 8x1kt and the pan included. Three runs a scene: still owed.

## Next round, started the same evening (the ledger, first part)

- Heat now carried as the density deficit δ = 1 − T_air/T (accuracy 5, accepted): mixing keeps the energy; sources, adiabatic cooling and radiation convert through temperature; expansion is dδ/(1 − δ).
- The core's rise was checked against theory with a lone hot blob: it rose as a constant-density slice predicts (a cylinder dragging its own volume of air, gδ/2). A real round cloud of light gas accelerates at gδ/(1.5 − δ), about 2.9 times as fast at the start, which is the gap to Glasstone. Buoyancy is now 2gδ/(1.5 − δ) (physical, not tuned).
- A cloud-top readback (SMOKETOP under DFT_SMOKEDBG) makes Table 2.12 a test. 1 Mt on earth-g, real speed: with α 0.25, 1.1 km at 18 s, 2.1 at 42, 3.6 at 66, 5 at 95, then thinned below sight by 100 s; with α 0.1 (kept, tuned), 1.1, 2.4, 3.4, 4.6 at 90, 6.1 at 120, 7.7 at 150. Glasstone: 3.2, 6.4, 9.7, 16 at 150. Between a third and a half. Still open: the first ten seconds hardly rise (the fireball's start), and R from each cloud's own spread.
