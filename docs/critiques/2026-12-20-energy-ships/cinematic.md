## Cinematic critic: energy storage ships, layered cell fluids, insect cosmetics

**Verdict:** pass with changes. The beetle reads as a beetle and the full tank looks good up close. But the five kinds show up as a rainbow stripe, the most energetic kinds do the least, and nothing in the store's life (a delivery, an empty store, a turn) makes a moment.

**Grade:** invented device, so I lead on what the device does and how it behaves. I defer to science on the store's numbers and to art on blocks and palettes.

### Findings
1. [major] **The candy stripe the director warned of is what ships, and the top kind is the dullest.** At 2 and 6 m a pixel (kits-2mpp.png, kits-6mpp.png) every ship carries a thin five-colour band, which is the "pride flag" in direction.md:7. At 0.5 m a pixel (my crop of kits-0.5mpp) each layer is 3-5 blocks thick, and most of those rows are its meniscus plus the 2 lit "under" rows (eships.rs:1210-1216). So there is hardly any dark body left, and the "no more than 3 lit rows" rule only holds because the layers are thin. Benjamin asked for the kinds to look "increasingly energetic up the density scale". Instead, combustible orange owns the eye, and singularity, the top kind, is 1-2 black blocks: in-game (game-layers-0.6mpp, t+0 and t+10) it reads as a white rim line. Extending the 17 Dec ruling ("a tier is a different machine, not a tint"): each kind up should take more of the eye through motion and through what it does to the hull, not through one more colour band.
2. [major] **The exotic layers never threaten the ship.** Benjamin, 18 Dec: exotic power is dramatic because it is "barely under control". The code has none of the director's choice 9: no keeper emitters, no scorch on the plates (grep finds no "keeper" or "scorch" in eships.rs). There is no fusion flare either; fusion only has the rolls (eships.rs:1238). The antimatter wall flash is 1 block for 0.4 s and leaves no 60 s scorch. The singularity jet is the rare beat, but it is a 1-block line for 0.6 s in 60% of 30 s slots (eships.rs:1143-1146). At 0.5 m a pixel that is a line 2 px wide on screen for about 36 frames, about once a minute: nobody will sit up for it.
3. [major] **The turn is a card flip.** The ship stops (|v| < 0.2), then for 8 s its width is scaled through ±0.12 (eships.rs ~868-878): a 200 m beetle goes flat like a playing card. Because it stops first, the slosh gets only the 0.04 kick. I measured slosh-t*.png at 0.3 m a pixel: the free surface tilts 6 px over 510 px at 0.5 s and 30 px at 3 s, so about 9 m over 153 m, at its peak 3 s after the turn. The director's "turn is the slosh showcase" works on paper but happens while the ship is drifting dead. Fly the turn as a moving arc that dips through the next lane, so the fluid gets a real push.
4. [major] **The power state doesn't read, and an empty store looks part full.** At game-wide-4mpp-t600 the store is at 30 of 50,000 E (0.06%), yet the ship still shows an orange band about 1-2 px of its ~6 px height. That is `min_share` in FluidNow::new forcing any kind present to at least one drawn cell. Apart from the honeypot, empty and full ships have the same outline (kits-empty vs kits-0.5mpp). Extending the 20 Dec creature ruling ("engorged when storage is full and anemic when empty"): give the whole beetle the state. Empty: vents dim, it rides lower in its lane, moves slowly. Full: lamps hot, and the oil-beetle drip on every kit.
5. [minor] **The ironclad hides the show at the worst moment.** In game-close-0.5mpp-t120, one of the swarm's only two ships is the ironclad, showing a zigzag of orange through its seam. Half the early fleet's spectacle is hidden. Keep the seam-window kits off the first ships.
6. [minor] **A delivery is not a beat.** The belly valve flickers at random (st_level_flow: 40% of each second), not when a courier actually arrives. The director's bloom of new fluid lifting the layers is not built. Arrivals are the loop's most repeated moment, so they should be its most satisfying one.
7. [minor] **The kits are mostly recolours at the zoom you play at.** At 2 m a pixel only hercules, stag and goliath have their own silhouette. Plain, honeypot, bombardier, trilobite and firefly read as the same capsule.
8. [minor, defers to art] **A dark dithered disk sits round each ship**, about 300 px across in game-layers-0.6mpp. It comes from the window light (fx::emit, radius 0.6 L) and reads as a checkered halo.

**Spectacle lever.** The ships have no parts on it yet (data/tune.toml). I propose these four:
- `spectacle_store_jet`: at 1, the singularity jet is 3 blocks wide, lasts 2 s, comes every ~15 s, and vents out of the back valve into space.
- `spectacle_slosh`: at 1, surface tilt up to 10% and 2x the turn kick.
- `spectacle_containment`: at 1, keeper emitters, antimatter flashes 3x as often with scorches kept, and fusion flares that dome into the layer above.
- `spectacle_store_bloom`: at 1, each delivery is a bloom 8 blocks wide that lifts every layer by 1 block.

### Challenge
Let the densest kind present own the creature, not the window. Ships today look the same at fission and at singularity, apart from one band. Instead, each unlock should change the beetle's outside: fission ships carry green keeper emitters, fusion ships show flares bulging their plates, antimatter ships spark and scorch, and singularity ships vent the jet out of the back into space and drag motes in. Then the tech level reads from orbit as a change in the herd's behaviour. That is the Accumulator rule of 17-18 Dec carried over, and it gives the fiftieth viewing something to look for, not a slightly taller stripe.

### What I'd need to see
- A tape of a real turn and a real segment growing, at 0.5 m a pixel and frame-locked.
- A courier arriving at the belly valve.
- The singularity jet caught on film.
- An empty-store ship at 4 m a pixel next to a full one.
- Note: game-layers-0.6mpp holds 40 frames half a second apart, not 30 a second apart as the brief says.

### Confidence
Medium. It rests on stills and code. I saw no motion besides the four slosh stills and the half-second frames.

### Questions for the director
1. How should the singularity layer read as the most energetic kind at 2-6 m a pixel without its lit rim turning it into one more white stripe?
2. What is the blocky way to show a 200 m beetle turning round, in a side view, without the card-flip squash?
