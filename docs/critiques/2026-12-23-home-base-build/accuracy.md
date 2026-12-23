## Accuracy critic: the home base and the game loop (build)

**Verdict:** pass with changes. The stardate, light-years and days all agree, and the master swarm's book balances its own sums. But the haul it books is the sim's credited value, not kilograms, and the swarm's own grown body is left out of it. Fix both before the economy is tuned on these numbers.

**Grade:** fiction. So I rule on conservation (mass in versus mass out), on the kind's own consistency, and on the real numbers the screens show (dates, distances, masses, times). The pulse and the warp are the author's to invent.

What checks out: every card's days match LY × 365.25 / warp³ (0.579 LY shows 211 days, 0.128 shows 47, 0.219 shows 80). The outward pulse of 109 t matches 343 t × 0.2406 / 0.7594. The board and the bead move on the same eased value (travel.rs:214, 269), so the date and the distance agree in every frame. The aberration and Doppler formulas are correct (travel.rs:77, 87). The starter load of 343 t matches 300 t of seed + 6 t of cutters + 36.7 t of fuel.

### Findings
1. [blocking] **The book takes credited value home as matter.** The haul is `self.mass` (master.rs:596, exit.rs:260). That number grows by kg × the material's multiplier (swarm.rs:4614-4619, hauler.rs:567, far.rs:891). The sim's own ledger says the difference is "booked as bonus, never as matter" (ledger.rs:15-16). The multipliers are kamacite 1.4, taenite 2.2, pallasite 2.5 and braggite 6.0. Summed by weight and density, the metal-rich kind's rocks book about 1.54× their kilograms. The core is also off: the core's physical kg is taken out of a credited haul (master.rs:422-427), which leaves 0.5-1.2× the core's mass in the hold as phantom metal. The book test can't catch this, because its made-up report sets the haul equal to the sum of materials (tests/campaign.rs:19-23). The fix: carry home physical kg (the sum of `collected_mats`, less what was really used up, plus the hulls recovered). Keep `ledger.bonus` as a separate currency, not tonnes. Add a test from a real run: the hold should close to the sum of `report.elements`.

2. [major] **The mother swarm's grown body is lost at departure.** A share of every delivery leaves `mass` and goes into `mother.grown_kg` (hauler.rs:572-576). That share is 0.1 in tutorial-0. On these bodies the mother never closes its ring, so this runs all game. `exit_mother` draws the arc in without giving that mass back (exit.rs:276-288). Only a drop in radius returns it (swarm.rs:2172-2186). Yet the haul is `mass` alone, and the body that flies home is that same mother swarm. Also check the seed's unspent remainder: it is kept only in the stockpile ("never in the mass books", arrival.rs:191) and is not carried home either.

3. [major] **Every F, D and C grade is an extrapolation.** The fit rests on 15 runs with radii of 443-752 m and real times of 30.8-126 min (out/targets-calibration.csv). Offers are drawn from 380-760 m. `targets.exe --offers 4` gives model times of 17-20 min for 418-486 m bodies. survey-1.png shows a comet 1,110 m across at "12-30 MIN". The top of that band is under every comet measured (41-49 min) and under the shortest run on any body (30.8 min). The model has no fixed term (b = 1.0, no intercept), yet a run has a fixed arrival and a ramp up from 60 cutters. The smallest body calibrated (JU66, 443 m) already comes out 21% under. Three more problems:
   - The "holds four in five" claim is tested on the same 15 runs the fit was made on. 12 of 15 has a 95% interval of 52-96%.
   - The fit stops when the core is taken, but the card says TIME. A run goes on up to 250 s longer (recall 180 s + scrap 30 s + departure 40 s).
   - Brood's `strength = 0.12` is marked unmeasured in campaign.toml:77, yet every card's time is divided by it.

4. [minor] **The pulse's costs run against its own fiction.** The share grows with distance (∝ (ly / 0.1)^0.5, master.rs:402-406), while a higher warp costs no mass at all. A pulse followed by a coast pays for speed, not distance: for a photon rocket, M0/M1 = √((1+β)/(1−β)), which has no distance term. For the record, known physics says a 10% pulse turned wholly into light gives β = 0.105. Braking at home halves that, so 0.1 LY would take about 2 years, not 36.5 days. [defers to spectacle]

5. [minor] **The burn drawn is 2.2× the burn booked.** travel.rs:188 burns blocks where `h < pulse_share * 2.2`. A 10% pulse flashes about 22% of the arc. At the 40% cap, 88% of the arc burns while 60% of the mass arrives. The outward pulse (109 t of 452 t) isn't drawn at all (`&& t.home`). Draw the share that is booked.

6. [minor] **The seed's elements come from nowhere.** The seed arrives as Fe 60%, Al 12%, Cu 3% and so on (economy.toml:276, 420-428), while the hold gives up an even share of whatever it holds (master.rs:307-316). After a comet run, iron and copper appear out of ice and dust. Take the seed's elements from the hold's elements.

7. [minor] **The outer-cloud data claims more than it does.** campaign.toml:131-133 says far bodies are mostly ice. But at 0.4 LY the weights give comet nuclei 41% (per LY: comets 5.7, carbon-rich 4.65, metal-rich 3.6), and only 19% of all offers are icy. The real Oort cloud is about 1-4% rocky (Weissman & Levison 1997, ApJ 488, L133; Shannon et al. 2015, MNRAS 446, 2059). The kinds' `temperature_k` of 150-180 K is far off for bodies 3,800-22,000 AU out: T = 278 K / √(d in AU) gives 2-4.5 K, so under about 10 K. The cards' rare-metal reads are real readings of the bodies: Hg 13.8% marked sure on 2613 SY62, Pd 12-17% on comet 2613 CW79, steady from 48 to 768 samples. They come from the jackpot lodes in data/specialties.toml, which says its numbers are the game's. CI chondrite holds Hg ~0.3 ppm, Pd 0.56 ppm and Ag 0.2 ppm (Lodders 2003, ApJ 591, 1220), and a comet can't host cinnabar. Fix the comment, or the numbers. [defers to game flow on the lodes]

### Challenge
Make the book's unit **kilograms of elements**, taken from the sim's physical record (the stockpile and the ledger), not materials scaled to credited mass. Then:
- the hoard, the pulses, the seeds and the city are all one conserved quantity, testable to the kilogram against `ledger.mined`;
- seeds take real elements;
- the multiplier's reward lives on as its own currency, or turns into core value, instead of quietly making matter.

It also closes findings 1, 2 and 6 at once.

### What I'd need to see
- A real run's numbers at Gone: `ledger.mined_kg`, `ledger.bonus`, `mother.grown_kg`, `stock.total()`, `haul_kg`, and the sum of `report.materials`.
- Calibration runs on 380-450 m bodies and on comets under 550 m.
- Held-out bodies, to test the bands' coverage.
- A run with one level of Brood, to measure its strength.

### Confidence
High on 1, 2, 5 and 6: they rest on the code paths cited. Medium on 3: it rests on the calibration file and the targets.exe output. The size of the mother-swarm loss is not shown.
