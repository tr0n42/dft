Subject: the home base between runs, and the game loop around it (build)

How real it is: fiction. A game menu and a meta loop for a drone swarm that eats planets; the
pulse to light speed and the warp factor are fiction; the stardate, light-years, masses and times
the screens show are numbers the simulation and the master swarm's book keep.

What it is meant to do (quoted, not summarised): Benjamin's words of 23 Dec 2026, word for word,
at the top of docs/critiques/2026-12-23-home-base/proposal.md; his earlier words on the meta game
(15 Dec) in docs/design/upgrade-flow.md:1-41.

Art direction: docs/art-direction/2026-12-23-home-base/direction.md (the Section, H1-H10, trip
T1-T5, cards C1-C5, hoard M1-M2).

Code: commit 5a74c91 and the working tree after it; files:
- src/master.rs (the book, the stardate, warp, pulse, upgrades, the run's report, statistics);
- src/targets.rs, data/campaign.toml (the bodies offered, the survey, the estimate, grades);
- src/bin/targets.rs (calibration runs);
- game/src/campaign.rs (the loop's legs), game/src/travel.rs (the trip), game/src/home.rs (the
  city), game/src/homepages.rs (the pages);
- tests/campaign.rs.

Evidence (all in docs/critiques/2026-12-23-home-base-build/; the window was 960 x 540, so the city
and trip pictures are 2 screen px a block; the pages' block size is 2 px):
- city.png: the home base with a sample book of three made-up runs (5.10 MT held, 448 core
  value), nothing hovered. Top: the master swarm's band. Middle: the converter egg (Forge). Left:
  the trommel (Wheel) and, in the rock, the bunker (Hoard). Right of the egg, hanging from the
  band: a column of three drums (Archive). Far right on the ridge: one bowl (Survey array, level 0).
  The rock is the home body's own cells, darkened. The sky is the home galaxy panorama, darkened.
- survey-1.png: the Survey array page, survey level 0, no body picked.
- hoard.png, forge-1.png, archive-1.png: the other pages with the same sample book.
- trip-0, 2, 4, 6, 7.png (trip-sheet.png all eight, half size): the trip home, 1.1 s apart
  (real time), the first about 2 s into the 8 s trip, the last two in its final 1.2 s as the city
  comes in.
- out-8 .. out-12.png (out-sheet.png frames 4-15, half size): the trip out after a body was sent
  from the Survey array, 0.9 s apart; the last frames are the new body with its arrival starting
  (game clock 0:00 to 0:04).
- Frame cost, measured on this PC with the full test suite running at the same time: the trip's
  sky remap 1.49 ms a frame median, 1.77 ms p99 (rows over the game's threads); the city's
  picture 11.9 ms once when first drawn (it builds the home rock), a re-tint of the stored picture
  when the hovered work changes.
- The time estimate's fit: out/targets-calibration.csv; `cargo run --release --bin targets --
  --check --seed 777` prints each survey level's band and how often it holds the real time.
- tests/campaign.rs: 6 tests, all passing.

Scope: everything built: the loop's legs, the trip home and out, the city and its five works,
the five pages, the book and its numbers, the offers and their survey.
