## Accuracy critic: the home base and the game loop (proposal)

**Verdict:** pass with changes. The arithmetic on screen holds up, but the mass books don't close. As written, matter enters for free and can be spent twice. Separately, the sky would contradict the distances the cards show.

**Grade:** fiction (per the brief). I rule only on conservation, the loop's own consistency, and whether the numbers on screen (LY, days, mass) are right. The pulse and the warp are spectacle's.

### Findings
1. [major] **The sky moves 30,000 LY for a 0.3 LY trip.** `Spot::for_body` (game/src/galaxy.rs:105-109) puts each body at a seeded radius of 5.5-10.5 kpc and a random angle. Three targets 0.08-0.6 LY from home would each get a different part of the galaxy, typically kiloparsecs apart: a different bulge direction, band and nebulae. The proposal says targets are "too close to move the sky" (proposal.md:100), and it is right, because 0.6 LY is about 2e-4 kpc. The code does the opposite. Fix: give the playthrough one home position, shared by every body within a light-year. Only the view's frame (tilt and spin, lines 112-113) may differ from body to body.
2. [major] **The same matter is spent twice, and the books can't show where it went.**
   - The core's iron comes home inside `haul_kg` and also as `core_value` (prize.rs:48-49; master.rs:44-45). Spend core value at the Forge and the iron is still in the mass total. A 10% pulse burns 10% of that iron, but the core value stays full.
   - `Master` keeps a single scalar `mass_kg` (master.rs:13). The Hoard ("every material and element brought home") has nothing per-material to draw from.
   - The pulse takes "10% of its mass" without saying which materials.
   - The city "grows with the mass brought home" (proposal.md:63-64). That is a running total, so mass spent on upgrades and seed swarms would still make the city bigger.

   Fix: keep the core as its own item, either outside the pulse's base or losing value along with its matter. Keep per-material holdings in the master save. Burn the pulse in proportion to holdings. Draw the city from mass actually built into it.
3. [major] **The starter swarm brings matter from nowhere, and its trip out is free.** Only the 300 t seed is taken from the master (proposal.md:85). Other things the starter carries come from no one:
   - 60 cutters at 100 kg each = 6 t (tutorial-0.toml:66; swarm.rs:1527).
   - 36.7 t of starting fuel (tutorial-0.toml:37).
   - A 30,000 E energy store.

   At the exit, the surviving cutters and the leftover fuel are credited to the haul (exit.rs:180-181, 246). That is up to about 43 t created every run, about 14% on top of the seed. The proposal also says the pulse costs "all its energy and a share of its mass", but "only the return pulse costs" (proposal.md:58). The outbound swarm makes the same jump at no cost and arrives with a full energy store. Fix: debit the whole starter load, plus the outbound pulse's share (30 t at 10%), from the master.
4. [major] **The time estimate leaves out the term that sets the finish.** The proposal fits time against "the work of digging the whole body". The tutorial's own notes say the core's finale is peel-limited, about its radius times the time to cut one cell, whatever the swarm's size (docs/design/tutorial-0.md:38-39). They also say energy limits the first 15 minutes (:60). Targets vary the core's radius, and iron vs nickel changes how hard it is to cut. Fit on body work, core radius × cut time per cell, and opening power. Then check that the shown range covers a stated share of real headless runs, for example 80%.
5. [minor] **The element lists will be mostly the same, plus noise.** Chondrite is O, Fe, Si, Mg, S, then Ca 2.5%, Al 2.0%, Ni 1.5% (data/materials.toml:37). With the top five dropped, every rubble card reads Ca, Al, Ni. Boulders are 22 m (tutorial-0-1km.toml:31), so samples taken closer together than that are not independent. Mark an element "?" when its share, plus or minus one standard error, overlaps the next element's.
6. [minor] **[defers to spectacle] What a 10% pulse buys.** As a perfect photon rocket, a mass ratio of 1/0.9 gives β = (1.2346-1)/(1.2346+1) = 0.105c, not c, and stopping takes the same again. Also, 1 kg turned to energy is 9e16 J, or 2.25e10 E at E = 4 MJ (economy.toml:326). Never show the pulse's energy in E: the swarm's store is about 1e11 J, 14 orders of magnitude below what 180 kt of mass converts to.
7. [minor] **The light-year uses the Julian year.** 0.1 LY at c is 36.525 days. A 365-day stardate loses a day for every 4 LY travelled.
8. [minor] **Mass is per slice.** "Mass eaten" of about 1.9 Mt for a "1 km asteroid" is a 1 m slice (785,000 m² × about 2,400 kg/m³). A real one weighs about 1.3 Gt. Don't put a body's diameter next to its mass without saying it is a slice.
9. [minor] **[defers to science on the ground] What lives that far out.** 0.08-0.6 LY from a home star is 5,000-38,000 AU, the Oort cloud, where bodies are icy comet nuclei of about 0.5 g/cc. Carbon-rich bodies with metal cores contradict themselves: carbonaceous chondrites stay carbon-rich because they never melted. Either put home in interstellar space, or make the far targets icy.

### Challenge
Keep **one book**, and make every screen a view of it. The master save holds per-material accounts, and every movement is booked with its cause: haul in, pulse burnt, starter load out, Forge spent, built into the city, core held. Each run also keeps the identity eaten = brought home + pulsed + burnt as fuel + left on the body + lost. The Hoard, the city's size and the Archive's statistics then can't disagree. A test can assert that both identities close to within 1 kg over two loops, and findings 2 and 3 can't come back unnoticed.

### What I'd need to see
- Sky renders of home and the three targets.
- Estimate against actual time over about 30 generated targets, with how often the range covers the real time.
- master-swarm.toml after two full loops, with the identity summed by hand.

### Confidence
High on findings 1-3, 5, 7 and 8: they rest on the code and data cited. Medium on finding 4's size, because I have no runs across varied targets.
