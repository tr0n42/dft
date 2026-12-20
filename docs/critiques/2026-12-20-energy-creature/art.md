## Art critic: the energy creature (design)

**Verdict:** pass with changes. The creature fits the machine style and Benjamin's 20 Dec words. But the proposal never says how it is drawn: no painter, no palette, no light, no grain. Two of its pictures break written rules as described: a ring round the planet, and a "mix" of colours.

**Grade:** invented device. Spectacle leads on the device and on the distribution, which is picture only. Science has almost nothing here to settle. I lead on how it is drawn: blocks, palettes, painters, light and motion.

### Findings
1. [blocking] **"The colony closes into a ring round it."** At planet zoom an umbilical round a 25 km body is a 1-block closed curve. That is an outline circle (docs/art-style.md:23), and a ring is the programmatic geometry he ruled out (taste 14 Dec). Instead: the colony stays open and uneven. Umbilicals sag between relays (cableSag, art-style §3), spans differ by at least 30%, and there is always a gap where no relay has budded yet.
2. [blocking] **"The mother holds the mix."** Blending FIRE orange with CRIT green and HALO pink gives a muddy colour that belongs to no palette (look.rs:61-117). Instead: each zooid or sac holds one source's palette, and the mix is shown by how many sacs each source has. No RGB average anywhere.
3. [major] **Black-hole power has no colour of its own.** `tier_glow` gives tier 4 `FIRE.at(q*0.6)` (game/src/energy_art.rs:2626), which is Furnace power a step darker. With five densities, two would read the same. It needs a named palette (see Q2).
4. [major] **No painter or light named.** Today's ships use the swarm lamp colour scaled by hand: `lc*lamp*dith` with a per-block 0.8/1.0 hash (energy_art.rs:2811-2812), and `lc*1.5` vents (2815), which are colours in no palette. They emit no light: `draw_ships` has no `lights` output (2771), unlike `draw` (1081). Crop of ship-anim.png x 3460-3700: blocks are on the 4 px grid (1 m), but the membrane alternates two greens, (43,147,78) and (54,184,98), block by block. That is the static he rejected (12 Dec). The creature must:
   - be a baked Vox, like the Accumulator;
   - colour its membrane with the REPLETE plan (answers.md M1-M4), with R0/R1/R2 taken as steps of the source's palette, not `lc`;
   - light the band under it through `fx::emit`, so the drones' own blocks brighten (9 Dec, light shown by the medium).
5. [major] **The gauge will shimmer at the cap.** The tutorial body sits within 1% of its cap (proposal). A body whose outline follows the reserve will gain and lose edge blocks every few frames, which reads as "blinking" (4 Dec) and colours reshuffling (20 Dec). Instead:
   - drive the girth from the reserve smoothed over 3 s or more, with the E1-E4 hysteresis (answers.md);
   - grow a whole block row at a time, by plates parting, never by scaling the picture.
6. [major] **Umbilicals pass through the band.** The mother floats above the band and the relays hang over Accumulators on the ground. The band is 18-50 px at 6 m a pixel, about 110-300 m (my measurement of ships-wide-600s.jpg, columns 300-1000, luminance over 60). Every umbilical then crosses the cellular band as one continuous limb, which is the director's caution (choice.md) and the 13 Dec ruling. Instead: relays sit above the band too, at the Accumulator's longitude, and the Accumulator's existing courier thread (the dotted line at x≈568) carries power up through the band to the relay.
7. [minor] **The pixel shape of umbilicals and pulses.**
   - Umbilicals are at least 2 blocks thick close up, joined edge to edge (art-style §1: "no diagonal-only bits"). A diagonal staircase that touches only at corners breaks the one-piece rule.
   - Pulses move a whole block per step and ease in and out (§4, rule 11); no sprite slides along the rope.
8. [minor] **Runners "fold back" into a relay.** A body shrinking to a point reads as a glitch (14 Dec). Instead: they dock at a hatchery port, and the port's plates close over them.
9. [minor] **Lamps against energy.** Art-style §3 says "lights stay the swarm's colour"; the 20 Dec lesson says energy takes its source's colour. These differ, and I am not choosing silently. My reading: the machine's eyes and lamps stay in the swarm's colour, and the energy carried takes its source's palette. Answers.md keeps one telltale block, and choice.md keeps "no head or eyes".

### Challenge
**No continuous umbilical: the stem is a string of beads.** Make every umbilical a sagging chain of small separate zooids, each 3-6 blocks, joined by short sinew, after Praya's stem (direction.md, Direction 3).
- A pulse is each bead lighting a palette step and passing it on, so nothing moves over the rope. That is light shown by the medium itself (9 Dec).
- It stays cellular, so the 13 Dec ruling holds with no exceptions.
- It reads as one thread at far zoom, which he approved on 14 Dec ("beads on threads").
- It can never close into an outline.
- It shows growth by budding beads, so nothing arrives finished (18 Dec).

It costs the same as a rope, and it removes findings 1, 6 and 7 together.

### What I'd need to see
- A Python or machine-viewer mock of the mother at 6 m a pixel over the band in ships-wide-600s.jpg, engorged and anemic: does the anemic one read at least 40 over the sky (V3)?
- A taped 60 s with the reserve hovering at its cap, to check for shimmer.
- A planet-zoom mock with 16 relays.

### Confidence
Medium. It rests on:
- the code read (energy_art.rs:2620-2850, look.rs:55-117);
- pixel crops of ship-anim.png and ships-wide-600s.jpg (out/critic-tmp/art-energy-creature/);
- the written rules and the taste file.

Nothing of the creature is drawn yet, so every finding is on the plan, not on a picture.

### Questions for the director
1. Which named palette does black-hole power take, so it is apart from FIRE? E9's orange crescent says FIRE, but Furnace already owns it. Its own steps, a dark core with an ION rim, or something else?
2. How does the mother show the mix of sources: sacs per source, bands along the stem, or one source dominant with the others as accents? And where on the body?
3. Is the stem a string of beads (my challenge) or one sinew rope? If a rope, how thick at 6 m a pixel, and how do pulses travel without sliding?
4. Where do the relays sit: above the band beside the mother, or under it over each Accumulator? Where does the Accumulator's courier thread end?
5. How does density show beyond colour? For example, a higher tier's sac smaller and brighter (R0 core bigger), so a late creature reads denser rather than only differently tinted.
