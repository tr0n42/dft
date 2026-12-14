## Art critic: Flock flow v2 (design proposal)

**Verdict:** pass with changes. Layers 1 and 2 are right, but Layer 4 as written trades teleporting for static, and Layer 3 leaves the wide zooms uncovered.

**Grade:** Invented device, so I lead on how the swarm is drawn and moves (blocks, palette, painters, light, nothing popping). I defer on what the flow does (spectacle) and on outcomes and cost (accuracy, performance). Nothing is built and there is no film: this is judged from the proposal, the code and 11 stills.

What works: streamlines that never touch rock fix a fault visible now (`slots/snap-6.png`, x 670-690, y 385-590: a 200 m dotted line of marks straight through solid rock).

### Findings

1. [blocking] **The dither is nailed to the grid and the swarm flows through it.** Layer 4 lights a block when coverage passes "a per-block threshold (ordered dither from a hash of the block)".
   - At 1 m a pixel a block is 2 m (4 m²) and a cutter (about 1 m²) at presence 2 covers 0.5. A lone cutter shows on half the blocks and crosses one every 0.1 s at 20 m/s, so it flickers about 5 times a second.
   - At 3 m a pixel one cutter is 0.056 of a block. A stream at a third coverage is a fixed third of its blocks, twinkling as bands pass.
   - That is "speckle shimmering in place" (`docs/art-style.md` §7) and the 12 Dec ruling ("looks like static"; steps in patches that move with the body), which I am extending from smoke to the swarm.
   - The game already solves this: the mother swarm's blocks are keyed to (s - flow x t), "the texture travels with the flow" (`game/src/swarmview.rs:422-427`).
   - Instead: key the threshold to the slot or the stream's own frame, and show part coverage as opacity in quarters, in patches (`look::patch`, `alpha_dither`).
   - The audit cannot see this fault: it notes places, not pixels (`game/src/flowaudit.rs:4-12`).

2. [major] **Tracers stop where the faults are.** "When a cutter is under 2 pixels d is not simulated", which is everything wider than 0.5 m a pixel.
   - 6,005 of the slots' 6,507 jumps by zoom were at 0.6 m a pixel and wider (`out/flow-audit/base-slots.txt`, last line).
   - Crossing the 2-pixel line with d not zero snaps the cutter by d.
   - The container rule fires on "starts being drawn". A slot entering the nested sample on a zoom in would fly out of the nearest hauler: the 14 Dec "re-initialize" fault rebuilt.
   - Instead: keep d for every drawn slot at every zoom and drop only the neighbour forces. Make the blast push a function of time, as the band's is (`swarmview.rs:484`). Key containers to the simulation's births, not the sample.

3. [major] **The planet view empties.** A full flock is 300 cutters (`data/economy.toml:83`), about 300 m².
   - At presence 2 that is four 2-pixel blocks at 6 m a pixel and one at 12. Today's flock square is 10-12 px across (measured runs, `old/snap-10.png`).
   - The squares should go: flat (132,138,136), lighter than the Metal palette's lightest (about (117,122,121)), and ten times the ground's grain.
   - But "a beat that doesn't read as a shape at the viewing zoom isn't there" (§7). Give a flock a floor as the band has (`min_half`, `swarmview.rs:312-314`) and let presence rise with metres a pixel.
   - R4's "amount of machine kept" is already untrue at presence 2.
   - Far sectors keeping their marks leaves two looks side by side at 5 m a pixel and over.

4. [major] **A second statistical painter, coarser than the ground.**
   - 2-pixel blocks are twice the ground's grain zoomed out (`look::grid_m`, `game/src/look.rs:134`). The same was fixed for the band (`swarmview.rs:308-311`).
   - "Machine palette" names no step. The band maps density to Dark, Sinew, Armour, Strut, Bone, so dense is pale (`swarmview.rs:507-514`); the proposal says "dark ribbon" and "dark knots".
   - Armour (about 69-87) is lighter than the sky (8,9,15) and the same value as the rock (80,69,72, `old/snap-6.png`).
   - Light is not mentioned. Eyes should go through `fx::emit`, capped, and blocks be lit from the light field, as the band's are.

5. [major] **R6 puts the show on game time.** Speeds run to 300x (`game/src/sim.rs:14`), and the stills were taken at 10x.
   - At 10x the 9 s inner orbit takes 0.9 s, three bites a second become 30 (every other frame), and the 0.2 s pounce is one frame.
   - Today `swirl` runs these on real time (`game/src/drones.rs:3141-3162`).
   - Extending 10 Dec ("way too fast within the cloud", a game rule over physics): book flight on game time, and run meander, bands, orbit and bite on a rate-capped show clock.
   - The audit ran at 1x only.

6. [minor] **Turning.** Cutters have 16 baked turns and `draw_cutter` has no hysteresis (`game/src/machines.rs:667-668`). Today they never turn in flight and wait facing (1,0) (`drones.rs:1271`).
   - On the inner orbit each would re-bake every 0.56 s: "sprites that rotate by small amounts" (4 Dec).
   - At 7 m meander a cutter flying against the wave slides sideways at up to 17 m/s (41 degrees, two turn steps). It either crabs or re-bakes every wave.
   - The proposal should say what a waiting cutter faces.

7. [minor] [defers to spectacle] Counter-turning Kepler shells are an orrery: tidy, with no competing for space in `place()` (13 Dec: "neither a tidy queue nor random noise").

### Challenge
Make one statistical painter for swarm matter. Under 2 pixels a cutter, the mother swarm, feeding streams, flock streams, waiting clouds and far sectors are the same stuff.

Lift the band painter out of `swarmview.rs` into `look`: density in the body's own frame (s, w), texture carried at the flow's speed, density to Metal steps, capped eyes through `fx::emit`, the ground's grain. Feed it `place()`'s own terms analytically: lanes, bands and meander already are a density in (s, w), and a far sector is a count per kilometre.

Then there is no per-cutter work under 2 pixels, no sample f, no budget, and nothing to alias at 300x. Streams, sectors and the mother swarm become one look (13 Dec: "use those statistical mechanics the flocks themselves use").

It could be seen through at the hand-over to single cutters: a thin stream at 0.4-0.6 m a pixel, zooming slowly. Key the fill to slots there.

### What I'd need to see
- Film at 1 and 3 m a pixel, held and panning, at 1x and 10x, of a thin stream and a waiting cloud, with block toggles counted. Target: no lit block lasting under 0.25 s.
- A zoom glide from 0.2 to 12 m a pixel with one cutter marked, to check it is in the same place either side of the 5 px and 2 px lines.
- Stills at 6 and 12 m a pixel of a 300-cutter and a 30-cutter flock at presence 1, 2 and 6.
- A cutter through all 16 turns at 5 px, and the cloud at 0.2 m a pixel.
- A blast crossing a stream at 3 m a pixel.

### Confidence
Medium. The flicker and ink figures are arithmetic from the proposal's own numbers and the code, not measurements. I did not run the machine viewer, since I was told not to launch anything.

Files (all under `C:\Users\bkonen\Downloads\DarkForestTheory-source\`):
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\docs\critiques\2026-12-14-flock-flow-v2\proposal.md`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\swarmview.rs`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\drones.rs`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\machines.rs`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\look.rs`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\game\src\flowaudit.rs`
- `C:\Users\bkonen\Downloads\DarkForestTheory-source\out\flow-audit\base-slots.txt`
- The stills cited as `old/...` and `slots/...` are in `C:\Users\bkonen\Downloads\DarkForestTheory-source\out\flow-audit\`
- My crops are in `C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-flock-flow-v2\`
