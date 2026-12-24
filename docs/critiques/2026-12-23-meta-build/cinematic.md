## Cinematic critic: building the meta tree (currencies, prices, build order, pacing)

**Verdict:** pass with changes. The currencies work, but the pacing is planned around power alone: hours go by with nothing new to watch, the early game's centrepiece is taken out of the early game, and the payoff moments get no beat at all.

**Grade:** not a physical effect, so no toybox grade applies. I lead on what the player sees and when: how often something new appears, and how the payoff moments play. The balance of the prices is left to the game-flow critic, and how anything is drawn is left to art.

### Findings
1. [major] **The first four hours add nothing new to watch.** Every stage-1 meta node changes a number or a menu: EARLY LAUNCH, CONVERSION RATE, warp, pulse, the two surveys, MORE PATHS (data/meta-tree.toml, stage 1). The first five unlocks to be wired are all of that kind too (proposal.md:66-68). The first new sight is the sapper, "after about 4-5 runs (about 4 hours at 1x)" (proposal.md:76). Until then the player watches the same starter swarm on asteroids of 399-754 m, for 26-73 min a run (economy-summary.txt). The 9 Dec ion ruling says anything watched over and over needs variety. I am extending that ruling to the run itself, which is the thing he will watch most. Fix: put a second constraint into the price script (see Challenge). At the very least, make conversion visible at home, as barges in the Hoard carrying ore in and elements out, with the traffic set by the rate.
2. [major] **The Accumulator leaves the early game.** Today it lands in every run (data/economy.toml:276; `enabled` defaults to on, src/economy.rs:824), arriving as a strike of about 96 kt (economy.toml:300-302). The proposal has it bought "after about 8" runs. Benjamin, 17 Dec: it "should be a visual centerpiece in the early game". The director's staging also assumes it from the start: the Gateway's vessel is the Accumulator (home-base answers-2.md, Cinematic 3), and "the surface is first lit by the Accumulator landing" (answers.md T7). The order (sapper first, 23 Dec) is newer than the 17 Dec ruling and stands, but the gap between the two hulls is the author's choice. Make it 1-2 runs, not 3-4. Note also that the measured runs had the Accumulator on, so they overstate early power for the economy proposed here.
3. [major] **Game speed fast-forwards every blast.** The meta sells 2x, 4x, 6x and 10x (meta-tree.md:263). The proposal wires game speed among the first unlocks and leans on it for pacing ("less at game speed"). Slow motion applies only at `speed <= 2.0` (game/src/sim.rs:1090), so from 4x up every blast runs at full speed. That breaks the 10 Dec and 11 Dec rulings: motion in a big cloud must read slow and heavy, at one steady pace. Fix: drop to 1x for any blast of 1 kt or more in view, at every speed. It should be a show rule, not only the performance ease-back the node describes.
4. [major] **The prize has no beat.** The core pays the whole meta tree, yet it is "harvested" once its last solid cell is gone (src/units/prize.rs:68-77). It gets eaten like rock, and the moment is marked by a log line. The survey leaves the core's rung blurry ("at 8-block cells the core is ambiguous, which is the point", home-base direction.md:16), so uncovering it is the jackpot reveal of every run, and it goes unstaged. Step 1 of the build order should include the beat: the core freed whole and lifted by a loose stream of couriers (the swarm is cellular, 13 Dec), with its rung readable before the run ends.
5. [minor] **A rare core can pay less than a common one.** Samples = kt x rung, so WM19's Copper core (5.23 kt x 4) pays 20 and DS42's Iron core (21.8 kt x 1) pays 21 (economy-summary.txt #22, #6). The value of today's cores never overlaps between rungs (Iron 74-204, Copper 473-1243). A jackpot that pays like an ordinary run won't read as one. Each rung's least should be above the rung below's most, for example a base per rung plus a smaller mass term.
6. [minor] **Unlocks have no debut.** A purchase is a button (game/src/homepages.rs:513). Choice.md has the Forge star "forging out new drones and structures", and 18 Dec says nothing arrives finished. A bought hull should be forged at home, and its first use in the next run should be given its moment (see the lever).

### Challenge
**Price by how often something new appears, not only by power.** Tag every node that changes what is on screen during a run: hulls, weapons, devices, cell tiers (a new colour), elites (new machines). Then hold tools/meta_prices.py to a gap: at most about 1.5 runs between such sights in stages 1-2, and at most about 3 hours at 1x later. Under "each later hull roughly doubling" (proposal.md:77), the seventh hull lands somewhere around run 200. Hull doubling can stay as the power curve, with weapons, orbital and elites priced to fill the gaps between hulls. The proposal never paces those: ORBITAL, the most spectacular unlock for its price (meta-tree.md:231), gets no target at all. Benjamin's own rule is that repetition is the test (9 Dec). In an idler the scarce thing is novelty, not power.

### The lever
Existing part `slow_motion`: extend it to every game speed. New parts:
- **`prize_beat`:** at 1, the game eases to 1x and holds about 3 s as the last core cell comes free, with the rung's glint and the samples counted out as couriers.
- **`debut`:** at 1, the first shot of a newly unlocked weapon or hull plays at full slow motion whatever its yield.

At lever 0 neither part does anything.

### What I'd need to see
- A tape of a 1 kt blast at 4x and at 10x, to confirm finding 3.
- A frame of a body with a gold pod at play zoom: hunting a lode only excites if you can see the lode.
- An economy run with the Accumulator off, to show the early game as proposed.

### Confidence
Medium. It rests on the code paths cited, the 24 measured runs and the dated rulings. That the five body kinds look alike is not shown.

### Questions for the director
1. How do core samples look as objects, so that a run's count (5-56) can be read as a stream of couriers, and a purchase as samples flown into the Forge star? Should the rung show as each sample's colour?
2. What does the moment look like when the core comes free on the body, with its rung revealed, without any ring or formula shape?
3. What in the meta tree moves the Forge star from one stage (0-4) to the next, so that the home base shows how far the player has come?
