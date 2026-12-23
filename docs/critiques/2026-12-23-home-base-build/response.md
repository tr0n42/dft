# Response: the home base, build round (23 Dec 2026)

Four reviews (accuracy, cinematic, art, performance) and the art director's answers to their
questions (docs/art-direction/2026-12-23-home-base/answers.md). What I did with each finding.
"Built" means it is in commit d00d014 or later.

## Accuracy (pass with changes)

1. **[blocking] Credited value booked as matter.** Accepted, built.
   - The report's haul is the credited haul less the ledger's bonus share (`bonus / credited`), so
     the hold is kilograms. The bonus is kept as `bonus_kg`, a statistic, not matter.
   - tests/tutorial.rs checks a real run: haul + bonus = credited, and the haul is no more than
     what was gathered plus the starter load.
   - The check allows 1%: on the test run the haul comes out 0.12% over. The bonus share is taken
     over everything mined, not load by load.
2. **The mother swarm's grown body lost at departure.** Accepted, built. At Gone it is recovered
   into the haul (exit.rs). The test checks it is zero afterwards.
3. **F, D and C grades are extrapolations.** Accepted, built.
   - 14 more headless runs: ten bodies of 389-490 m and four comets of 400-550 m.
   - The estimate now has a fixed term (450 s: the arrival and the ramp-up). Refitted on all 29.
   - Tested by leaving each body out in turn: median miss 11%, four in five within 23%, worst 40%.
   - The bands are set to hold the real time in 25-28 of the 29 runs in sample, about four in five
     out of sample.
   - Cards say "TO CORE", not "TIME".
   - Brood's strength was measured, not guessed (see Game flow below).
4. **The pulse's cost runs against its own fiction.** Deferred to spectacle. Distance costs mass by
   design, so a far card asks more. Recorded here.
5. **The burn drawn is 2.2x the burn booked; the outward pulse isn't drawn.** Accepted, built. The
   drawn share equals the booked share, and both trips draw their pulse and its ring.
6. **The seed's elements come from nowhere.** Deferred. The seed's element mix is the economy's,
   not the hold's. Taking it from the hold needs the arrival to accept a mix; written in
   docs/design/home-base.md.
7. **The outer-cloud claims.** Accepted as a correction to the data's comment: the game's mix is
   rockier than the real cloud, and its temperatures warmer than ~10 K, and the comment now says
   both are the game's. The lodes' rare-metal reads are the game's jackpots (data/specialties.toml),
   left to game flow.

## Cinematic (rework)

1. **[blocking] The swarm never joins the master swarm; no starter swarm buds off.** Partly
   accepted.
   - Built: at the end of the trip home the arc climbs into the band while the city comes in from
     the knot. Then the haul pours from the band down the hoard's shaft. The newest stratum, drum
     and growth appear only after the pour.
   - Not built: the director's rope and bulge (A1), and the budding on the way out. Written in
     docs/design/home-base.md.
2. **The pulse is hidden.** Accepted, built.
   - The pulse now goes off at 0.15 s, white for one frame.
   - Its PLASMA ring leads the wipe that takes the world away.
   - The burnt share falls with trails.
   - Not built: the director's fan and scrap (A2), and the in-world pulse over the scar. The
     in-world pulse is the critic's challenge and is left for Benjamin.
3. **The hold is a still picture; the board crawls.** Board accepted, built: it counts steadily and
   slows only over its last stretch. Trip drift is deferred to the spectacle lever, since a still
   sky is right at a constant speed.
4. **Every trip looks the same.** Accepted, built: the heading comes from the body's seed, the
   arc's size from the log of the haul, and the arc wears the haul's colours on a share of its
   blocks.
5. **The band is static.** Accepted, built: 260 drones drift along it in lanes at their own speeds,
   with no shared period. The edges thin out.
6. **The landing breaks continuity.** Partly accepted.
   - Built: the body grows to about 70% of the height, is drawn afresh at block size, and darkens
     to the unlit body. The world then comes in from the knot.
   - Not built: matching the exact camera centre (T6) and the silhouette with a rim (T7).
7. **Couriers move like lifts.** Accepted, built: they run from the band to a work along a sagging
   line, each at its own pace.
8. **Smoke puffs.** Partly built. The puffs grow and then thin to nothing in SOOT steps, so they no
   longer pop. Fluid smoke here needs the world renderer.
9. **Text overlaps.** Accepted, built: the survey blurb is clipped to its card, the hoard's labels
   moved, and the archive's last line split.
- **Spectacle lever parts.** Deferred: none of the trip's parts are on the lever yet. The names
  are kept in the review.

## Art (rework)

1. **[blocking] The works are not biomechanical.** Built to the director's W1-W8 where they fit a
   CPU picture:
   - ribbed kilns with off-centre vent stacks, root claws, a valve wheel on one side and a sinew loop;
   - ribbed sacs hung on necks;
   - plates by palette step, steel bodies in STEEL 2 only, and oil streaks under the windows.
   - Not built: drips (W5) and a wider choice of library parts (W6).
   - The forge has F1-F3: the mouth off the axis, a gear rack, a blast pipe into a wind box,
     riveted bands, a TEMPER heat tint and slag runs. Its piers taper from 4 to 6 blocks.
2. **[blocking] The smoke is painted squares that pop.** Partly built: no pop. Fluid smoke needs the
   world renderer (H1, Benjamin's).
3. **No light pass.** Deferred to H1. The city is a CPU picture; whether to rebuild it with the
   world renderer is Benjamin's decision.
4. **The band is static, and its glints compete with the forge.** Accepted, built.
   - Glints are kept under 110, from VERDI and BRASS steps.
   - The edges thin over the outer quarter.
   - A live crowd drifts along it.
   - Not built: the director's clumps of 4-8 and the 3:1 thickness variation.
5. **The rock has no grain.** Accepted, built: a step of grain on every block.
6. **The survey dish is on a mast.** Accepted, built (B1-B4): a stepped concrete trapezoid with its
   foot buried, a dish cut into its upper front, and a pickup pole with a blue glint.
7. **Split-flap bars over every digit.** Accepted, built: only the characters that changed fall.
8. **The trip's blocks are 2.5 px, the city's 2.** Accepted, built: one 480 x 270 grid at a whole
   number of pixels for both, so the reveal maps 1:1.
9. **The trip out ends with a grain jump and a cut.** Accepted, built: see Cinematic 6.
10. **The arc shrinks to a point.** Accepted, built: it climbs into the band instead.
11. **Off-palette colours.** Partly built.
    - Built: `to_lum` is gone from the works, which now use palette steps as they are.
    - Left: the drill core's element colours and the window teal.
12. **The bunker frame, salt-and-pepper strata and static reveals.** Accepted, built: a ragged cut
    with no frame, strata in streaks, and reveals that wipe out from the knot.
13. **Pages.** Accepted, built: labels fixed, and the hoard's links sag in PRIMER sinew.
- The director's C4r was also built: grades run on FIRE steps from cold iron to white heat, with no
  blue or purple.

## Performance (pass with changes)

1. **The pages re-read 84 KB of TOML every frame.** Accepted, built: the starter's weight is worked
   out once per set of upgrade levels.
2. **One-off spikes inside the cinematic.**
   - (a) Accepted, built: the home rock is made on the sky's thread. The city's first draw went
     from 11.9 to 6.65 ms (DFT_TRIPDBG).
   - (b) Deferred: the body switch.
   - (c) Not re-measured.
3. **The world is drawn under the cover.** Deferred. Turning off the only camera would stop egui as
   well; skipping the world's systems instead is a larger change. About 2.5 ms.
4. **The sky remapped every frame though unchanged.** Accepted, built: it is cached on its
   parameters, and remade and uploaded only when they change. Lookup tables are not built.
5. **A fixed 8 s trip against build times that grow.** Accepted, built: the trip out holds short of
   its landing until the body is built.
6. **Cache key collision.** Accepted, built: the key is hashed.
7. **Growth with run count.** Partly built.
   - Built: thumbnails are let go when the offer changes.
   - Left: each survey purchase redraws the offer, and the hoard clones the book each frame.

## Game flow (from the measurements)

- **Brood seed** was my own pick as the fifth upgrade. As first built (+60 cutters, +150 t seed),
  one level made runs 6% slower on average over five bodies: the start is held back by power, and
  more cutters only draw more.
- It now also gives a hotter furnace (+40 kg/s) and faster research (+90 kg/s, +28 E/s). One level
  ran 1.14x as fast (geometric mean of the same five bodies; from 0.91x to 1.74x). That is its
  `strength`, and the cards and grades divide by it.
