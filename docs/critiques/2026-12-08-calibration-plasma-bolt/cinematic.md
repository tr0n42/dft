## Cinematic critic: Plasma bolt (design proposal)

**Verdict:** rework. As written it is a 0.3 s blue-tinted conventional flash followed by a hole. It never shows the one thing it is meant to be, a ring of plasma, and it deletes its own aftermath.

### Findings
1. [blocking] **No rhythm: the whole event lasts 0.3 s and leaves no cloud.** The proposal says "the whole event lasts 0.3 s… There is no cloud" (proposal.md:33-35). That contradicts its own melt, which "glows and cools over a minute" (proposal.md:15), and its own air blast, whose front moves at sound speed and takes seconds to cross its reach. Every other open-air kind has three beats: hit, fireball, cloud. A 10 kt surface burst keeps its fireball to about 3.5 s and its cloud to about 30 s (explosion-rules.md:403), which scales to roughly 1.6 s and 14 s at 1 kt. The toybox promises it "hits like a ball of fire" (destructive-toybox.md:59). It needs an anticipation beat, a hit, a fireball phase of at least that length, then an aftermath.
2. [blocking] **No identity of its own.** It "reuses the conventional surface blast's painter with a blue tint" (proposal.md:36). That is a recolour. Its flash plus lightning repeats antimatter, which already has a white flash and lightning bolts from the ground (game/src/antimatter.rs:98-134). Nothing in the look is toroidal, so the fiction's "ring of plasma" (destructive-toybox.md:59) never appears on screen. See the Challenge.
3. [blocking] **The payoff is deleted, and it pops.** Once the melt has cooled, its cells are "set to air" (proposal.md:22-24). A pool 200 m by 10 m vanishes in one frame and leaves an unexplained 15 m hole. That breaks "nothing pops" (art-style.md:68) and wipes out the glazed floor, which is the best part of the scar. The engine already cools melt to glass (src/units/sapper.rs:363-368; the MELT and GLASS looks at :4433). Keep the glass, and freeze a splash crown at the rim.
4. [blocking] **The look breaks the art rules.** It asks for a smooth white disc, a radial gradient, a thin outline ring, 1-pixel anti-aliased lines and #00FFFF (proposal.md:28-32). All of these are banned (art-style.md:15-17), and #00FFFF is in no named palette (game/src/look.rs:61-91). The blocky way:
   - the flash through `fx::emit` in stepped bands;
   - the shock front as the existing `Wilson` beat (cine.rs:72);
   - the arcs as wandering chains of 1 m blocks over the ground's real top;
   - a new named palette in look.rs (`ARC`: white, pale cyan, cyan, steel blue, deep indigo, grey-blue), distinct from antimatter's violet `PLASMA`.
5. [major] **No anticipation, though it comes from orbit.** "The bolt coming in isn't drawn" (proposal.md:34). Orbital shots have a lead time, and the screen is meant to show them coming (destructive-toybox.md:33-35). Kinetic already gives a 6 s mark and a streak (game/src/kinetic.rs:1-18). The approach should be the ring itself, in blocks, coming down, with its light brightening the ground under it.
6. [major] **You can't see the machines being wrecked.** Machines are wrecked "within the air blast's reach that are caught by the bolt's field" (proposal.md:19-21), but nothing shows which ones. The arcs only "crawl over the ground" as decoration (proposal.md:30-32). The arcs should jump from the ring to each machine they wreck. A wrecked machine should spark (fx::spark), go dark and drop, at every lever position.
7. [major] **The lever is thin and clashes with an existing part.**
   - `spectacle_flash` is already the override for the shared `flash` part, which runs from 1.0 (real) to 1.6 (movie) (spectacle-lever.md:39).
   - It gives no value for 0.35, today's look.
   - It leaves out the parts every new weapon must name: glow size and life, flung matter, shake (spectacle-lever.md:85).

   Proposed parts (real / movie, as multiples of the value at 0.35):

   | Part | What it moves | Real | Movie |
   |---|---|---|---|
   | `ring` | reach and height of the rolling ring | 0.6 | 2.0 |
   | `ring_life` | how long the ring lasts | 0.5 | 3.0 |
   | `arcs` | count and reach of the arcs to machines | 0.3 | 4.0 |
   | `melt_spray` (sim) | molten blocks flung from the splash | 0.3 | 3.0 |
   | `melt_glow` | how long the pool glows | 1.0 | 2.5 |
   | `approach` | how long and how brightly the descent shows | 1.0 | 3.0 |
   | `smoke_ring` | size and life of the rising vortex ring | 0.7 | 2.5 |

   It should also take the existing `shake`, `light`, `slow_motion`, `scour` and `condensation`.
8. [major] **The spread setting has no look.** "Focused or wide" (proposal.md:45) is only a setting. Make the two options look different:
   - Focused: a tight ring, a deep glassy pit and a tall plasma spurt back up.
   - Wide: a ring that rolls far and low, glazing a broad plain.

   Yield alone only gives the same thing bigger.
9. [minor] **The scar may not read at large yields.** A bowl 300 m wide and 5 m deep is 60 to 1. At 1 Mt it is 3 km by 50 m, so at a zoom that shows the air blast's reach it is a few pixels deep. The scar has to read by colour: a glass floor, a scorched halo past the rim, a crown of frozen splash. Not shown; a film would settle it.

### Challenge
**Make the toroid the whole effect: a ring that lands, rolls out and rises.** A plasma toroid hitting ground should not turn into a ball. It should spread as a vortex ring rolling outward along the ground. That ring can be the shared `look::wall` painter in an `ARC` palette, which already rolls over the ground's real top, column by column (explosion-rules.md:329-332). Behind it:
- the ground is scorched and glazed as the front passes, so the scar is drawn as it is made rather than appearing at the end;
- arcs leap from the ring's crest to machines in its path;
- the centre is left as a glowing pool that skins over to glass from the edge in.

Its aftermath is a rising smoke ring, not a mushroom. That is an image no other kind in the toybox has: readable in one glance, worth watching the fiftieth time, and built from the painters the engine already has. The lever's movie end grows the ring and lengthens its life. The real end keeps it brief.

### What I'd need to see
- Once built: films at 1 kt and 1 Mt, focused and wide, at lever 0, 0.35 and 1.
- Frames at the hit, at about 1 s, at the cloud's peak and at the final scar.
- Drones in reach, to judge whether the wrecking reads.
- The cross-section zoom and metres a pixel at 1 Mt, to settle finding 9.

### Confidence
High on findings 1 to 5 and 7: they rest on contradictions inside the proposal and on rules quoted by line. Medium on the anchor numbers I propose, which are judgement and need films to tune.
