## Cinematic critic: the energy creature (design)

**Verdict:** pass with changes. The creature is the right idea and has a good 50th viewing in it. But as proposed, its gauge would barely move in the two cases on record, its ring and its "mix" fall into habits Benjamin has already ruled out, and its runners have nothing in the simulation to answer to.

**Grade:** invented device. I lead on what the device does and on its beats. Science keeps the books (one delta and one store, which the proposal already respects), and art decides how it is drawn.

### Findings
1. [major] **The gauge stays the same for whole sessions.** The proposal's own numbers (proposal.md:46-48): on the tutorial body the reserve sits within 1% of its cap for 1,200 s, and on the 25 km dev planet it is at 9 of 50,000 E at 600 s. So the creature would sit engorged for 20 minutes in one case and anemic for 10 in the other. With E1-E4's hysteresis (accumulator answers.md:119-123), the girth never changes in either. A gauge that doesn't move gives the player nothing to watch. The Accumulator burns "as far as it has room", so waste at the cap is about zero. The signal that does vary is the throughput: the grid publishes `made_rate` per source, `spent_rate` per use and `stall` every second (src/energy.rs:90-95). Give the creature three readings:
   - girth from the fill;
   - heartbeat and peristalsis speed from the throughput (made plus spent);
   - the direction of flow along its umbilicals from the delta's sign.

   Then a full creature that is working hard looks different from a full creature that is idle.
2. [major] **The ring round the planet is a drawn circle.** "The colony closes into a ring round it" (proposal.md:34). A closed ring concentric with the planet is the readable formula ruled out on 14 Dec (lobes, rings). It also competes with the swarm, which owns the orbital view (9 Dec). I'm extending both rulings: the colony should never close. Let it sag between relays by different amounts, leave gaps where no Accumulator sits, and fork where the swarm forks.
3. [major] **Umbilicals with pulses of light are thin glowing lines.** At 6 m a pixel, a sinew tube spanning kilometres is 1 px wide. That breaks art-style §1 and the no-clip-art rule, and a pulse travelling along it is a smooth glow. The pulse should be a shape instead: a bolus that swells the cable 2-3 blocks as it passes, so it still reads as a shape at far zoom (§7 "one body"). Its spacing and speed should come from the delta. See the Challenge.
4. [major] **"The mother holds the mix."** Five origin colours mixed in one membrane average to mud. Store each density in its own organ or band inside the mother instead, with the denser ones nearer the core, so that an upgrade adds a visible new organ. 18 Dec: "a tier is a different machine, not a tint". Fission's colour is also at risk: green is the swarm's light colour, and at 6 m a pixel a body-lit sac disappears in the band (luminance about 105, answers.md:23).
5. [major] **Runners have no trigger.** The simulation's spending has no place: it is upkeep, builds and refits (energy.rs:48-60). Tie runners to refits in place (15 Dec: couriers descend and wrap the unit) and to ground-unit builds. Then each runner announces something that is about to happen (9 Dec, the spotter) instead of drifting about at random.
6. [minor] **The bud is where the drama is, and it's left unstaged.** A ship is built after 30 s at full (build_when_full_s). That 30 s is a free anticipation beat:
   - the membrane over-stretches and its plates part;
   - the body strains;
   - a new zooid tears off and swells (18 Dec: nothing arrives finished).

   It happens about every 44 s on the tutorial (27 buds in 1,200 s), so vary where on the body the bud forms and how hard it tears.
7. [minor] **Exotic density should be barely held** (18 Dec). Antimatter-density organs should spit the odd spark. Black-hole density should draw nearby smoke in a little. If drones are hurt, it costs real mass **[defers to science]**.

### Spectacle lever (new parts)
- `creature_swell`: the girth range from anemic to engorged. At 0 it is ±10%; at 1 it is ±45%, with the plates becoming islands.
- `power_bolus`: the size and brightness of the bolus. At 0, 1 block; at 1, 4 blocks, with FIRE/ION light thrown onto the band below.
- `bud_tear`: at 1, the bud throws shards and couriers out sideways (extending the 9 Dec "sideways, not a tame column" ruling).
- `hatch_burst`: couriers per hatching. At 1 they come out in a winding funnel (14 Dec whirlpool ruling).
- `density_leak`: how often exotic organs misbehave. At 0 never; at 1 every few seconds.

### Challenge
Make the umbilicals mostly machines rather than tube: a dark sinew spine with vertebrae, 2 blocks wide, sagging between relays, with power couriers flowing round it in a sentinel rope (14 Dec, the Matrix reference). The rope's density and speed would come from each relay's `made_rate`, and the bolus from rope bunching. This gains three things:
- It keeps the colony cellular (13 Dec: "groups of couriers or other machines?"), so the director's caution is answered rather than set aside.
- It reads at far zoom by density, not line width.
- It uses the motion Benjamin likes best, which a tube can't give.

### What I'd need to see
- A Python mock of the mother at 6 m a pixel over ships-wide-600s.jpg (band about 820 x 40 px), engorged and anemic: does it win focus over the swarm?
- A whole-planet mock of a 25 km body with 16 relays.
- How `made_rate` and `stall` behave over a 1,200 s tutorial run.

### Confidence
Medium. It rests on the proposal's numbers, energy.rs, the director's documents and the two stills. Nothing of the creature exists to film.

### Questions for the director
1. When the creature is engorged, how does it keep the brightest value (one focus) without outshining the mother swarm below it? Core only, or the whole body?
2. Five densities: which organ layout and colours keep all five apart from the swarm's green, from FIRE and from ION?
3. What is the signature motion of a bud tearing free, in blocks: a split, a pinch, or a peel?
