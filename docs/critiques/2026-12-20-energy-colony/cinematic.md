## Cinematic critic: the energy colony (first build)

**Verdict:** rework. The full colony is striking, but the player will mostly see it empty, and empty it is dead grey. Its pulses also teleport, and its sacs grow and swell in pops.

**Grade:** invented device. Science only asks that the picture follow the one store and its delta. I lead on what the creature does. How it is drawn is art's call.

### Findings
1. [blocking] **Pulses teleport along the umbilical.** colony.rs:693-696 sets `phase = (dir*now*pace).rem_euclid(gap)`. `pace` and `gap` change every second with `made`/`spent` (drones.rs:2029), and `now` is about 600 s, so any change in pace jumps every bead by hundreds of metres. I tracked the one bead across 600s-frames 2-8 (crop out/critic-tmp/cinematic-colony/beads.png). Its x positions on screen: 955, 935, off-line, 735, 900, 665, 1015. It jumps back and forth; it doesn't travel. This breaks the 14 Dec ruling ("no group teleporting") and the 3 Dec one (judged frame by frame). Fix: add up the phase over time (phase += pace·dt) and let the gap change only for beads that haven't left yet.
2. [major] **The common state is the dullest one.** The store stood at 37 of 50,000 E at 10:00 and 3,558 at 2:30, so early play is empty. Empty, the sacs are flat grey wedges that read as pine trees or drill bits, not drained bags (crop empty.png). They have no starving motion: `beat` scales by `f` (line 532), so at f=0 they don't move at all, and only the 0.05 rad sway is left. The director's choice 5 (gasping at 0.1-0.2 Hz, hatcheries closing up) isn't built. The 20 Dec lesson asks that the power state read from far off as "fat and glowing, or starved". Starved has to be something you can watch: gasps, lamps guttering, wedges of uneven length.
3. [major] **Growth and swelling pop in steps.** A new sac is drawn at full size the moment its filament passes half length (line 541). The swell is chosen from 9 baked pictures (line 545), so the 6% heartbeat flips a full sac between two of them every ~3.7 s. Each step is about 7% of girth, about 5 px on a 92 m sac at 0.8 m a pixel. A relay's sac count jumps 1↔2 when `burn` crosses 0.5 (line 639). The 9 Dec ruling (blend the beats) and the 18 Dec one (no body jumps) both forbid this. Budding is the colony's milestone moment, and it should unfold: a knot splits, a closed sac opens out, then it swells.
4. [major] **Too small to be "the creature over the swarm".** In wide-fill06 (3 m a pixel) the mother cluster is about 40 px, about 120 m, beside a swarm about 150 px across. The director asks for at least 300 m at start (choice 7). It reads as a gadget hanging under the swarm, and at planet zoom it will vanish. Not shown: whether it ever grows past 2 sacs in the tutorial. After 10 minutes it still had 2.
5. [minor] **Full is too saturated.** In fill1, 68% of the sacs' pixels have saturation over 0.5 (Python, crop 500-750 × 360-530), against the director's 45% bunting limit. The regular 7×5 plate lattice also makes it read as an Easter egg or a pineapple, a formula you can read off the screen (extending 14 Dec). [defers to art]
6. [minor] **The light makes a box.** The `fx::emit` glow shows as a dithered rectangle round the full sacs: luminance 13.7 against 9.9 for open sky, and 21 in the brown patch between them (fill1). [defers to art]
7. [minor] **The umbilical's wave is two plain sines.** Its 1-2 visible periods read as a formula, a smooth pipe swaying, not a strained filament (600s frames).

### Spectacle lever
None of its parts are on the lever. Proposed parts, each with what it does at 1:
- `spectacle_colony_pulse`: beads 2× wider and brighter, each lighting its stretch of filament; a big spend sends a burst of 5-8 beads.
- `spectacle_colony_gasp`: anemic sacs collapse and refill by 25% of their depth, unevenly; nest lamps gutter; the umbilicals pull taut toward the relays.
- `spectacle_colony_glow`: the mother's light on the swarm's top surface rises to about 3× today's 0.45·f, so the swarm visibly darkens in a brownout.
- `spectacle_colony_drip`: Furnace sacs shed a fire drop every 3-6 s instead of the director's 5-20 s (choice 9's table; not built), and the drop breaks up on the swarm as sparks.

### Challenge
**Make starvation the show, not the absence of one.** Empty is the default state early, so build the hunger: sacs suck flat, umbilicals pull tight between centres, nests close up one by one, and the mother's light leaves the swarm. When the delta turns positive, the first bolus arrives as an event: it crosses the filament, the lowest sac kicks and fills, and the light comes back. This extends the 9 Dec menace-and-anticipation ruling: the player watches the creature wait and then get fed, which plays fresh on every swing of the economy. A full creature sitting still gets old by the fiftieth look.

### What I'd need to see
- A tape at full fill (DFT_COLONY_FILL=1) at 0.1 s steps over 8 s, to measure the swell popping.
- One sac budding, frame by frame.
- Fill moving from 0 to 0.5 over 30 s.
- A spend spike, such as a sapper ordered.
- The planet seen whole.
- Any tier other than Furnace.

### Confidence
Medium-high on findings 1 and 3: the code and the frame tracking agree. Medium on 4, since the growth late in a run isn't filmed.

### Questions for the director
1. With only 2 sacs, how should "starved" read in silhouette at 3 m a pixel, so it doesn't look like grey machinery?
2. What should budding's signature motion be, so that growth is a moment worth watching and not a sac appearing?
