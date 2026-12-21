## Cinematic critic: energy storage ships, the redesign (Isopod Tanker)

**Verdict:** pass with changes. The redesign answers "grey and flat". The livery, rust and brass now carry the ship. But the hull has taken the stage from the fluid, the insect read now hangs on belly parts that look like loose debris, and the ship turns into a see-through ribcage at the top of every turn.

**Grade:** invented device (fiction). I lead on what the device does and how it shows its state (growth, delivery, full and empty, the turn). How each block is drawn is the art critic's call.

### Findings
1. [major] **The fluid is no longer the one focus.** In n02a.png (0.2 m a pixel) the hull runs from y≈180 to 440 and the windows from 320 to 410, so the windows are about 35% of the ship's height. In before-05.png the fluid filled about 75% of the body. Benjamin's headline was cells that "look increasingly energetic up the density scale". Right now the loudest things on the ship are the grey chips and wear patches on the plate band (n05.png, every kit). The direction's own E6 rule says the livery stays under the fluid. Fix: windows over 55-60% of the shell, as the direction specified. Shrink the plate band to match, and keep big wear off the 4-6 blocks just above each frame.
2. [major] **The belly parts read as falling debris, not legs.** In n02a.png the globes and clamps hang 40-60 px (8-12 m) under the keel on 1-px filaments. At 2 m a pixel (n2x crop) the filaments are gone and the parts become loose specks. In game.png the white and blue globes float beside the tilted hull like stray balloons. With heads banned, this row is the main thing that makes the ship read as an insect. I also found no code for the 0.3-0.6 s trail that choice 11 asks for (no trail, sway or swing in game/src/eships.rs). That trail is the cheapest life the ship could have. Fix: tuck the parts up to 2-6 blocks under the keel on a 2-3 block strut, and make them lag and swing on accelerations and in the turn.
3. [major] **At the hang the ship becomes a skeleton.** In turn-4.25.png (my crop at out/critic-tmp/cinematic-shipredesign/t425.png) the hull's sides vanish and space shows between the rib arcs. For about 2 s of every 10 s turn, the heaviest object on screen looks the flimsiest. The ships in the viewer's columns overlap, so I can't separate them fully (medium confidence). Separately, a ~255 m tanker that pulls up into a vertical hammerhead works against the 15 Dec ruling that bigger means more unwieldy. Both ships in game.png are caught tilted, one nearly vertical.
4. [minor] **Growth can't be read on the default kit.** Replete's livery is PRIMER, so age-1.png and age-2.png are almost identical. The direction's "a new segment arrives in red-oxide primer" signal is lost on the first kit. Give Replete another livery, or give its primer stage a matte, unlit, seam-free look.
5. [minor] **The sawtooth underside is lost in the grime band.** In n05.png the underside points merge into the ragged belly band on most kits. Apart from Hercules and Trilobite, the eleven outlines are the same wedge, scallops and window strip, and at 2 m a pixel (n2.png) they differ only in colour. Make the points 1-2 blocks longer and keep the tide band above their roots.
6. [minor] **The ships upstage the swarm** (extending the 9 Dec "swarm owns orbit" ruling). In game.png at 0.6 m a pixel a ship is about 220 px of saturated red, while the swarm's arc is a faint speckle. Benjamin asked for ships above the swarm, so the fix is a lower value, not a smaller ship: drop their lit step one notch beyond 1 km of the camera.

### Spectacle lever
The four ship parts on the lever today (jet, slosh, containment, bloom) all sit in the fluid. None reaches the new body. I propose two new parts:
- **`store_strain`**: at 0, the crowns lift 0-3 blocks with fill. At 1, they lift 8 blocks, the sinew joints stretch, the spiracles vent on every fill step, and near antimatter or singularity bands a rivet pops loose every few seconds as a bright 1-block fleck.
- **`store_growth`**: at 0, a segment buds over 14 s (GROW_S). At 1, the director's full beat plays: the tail fan unlatches, couriers lay the shell, the shell goes from steel to primer, and every ship's level dips together.

Bloom should also go further toward 1: a delivery is the beat the player sees most.

### Challenge
**Make the overlap the gauge.** The plates' laps are the isopod's own feature. When the store fills, the shells should part at their laps, so each lip lifts off the next shell and shows a 1-3 block slit of the lit top layer along the back line. When the store empties, the plates should nest tight and dark. The 3-block crown lift can't be seen at 2 m a pixel, but lit slits survive even at 6 m a pixel (n6x shows the window band already shrunk to a dashed line). Benjamin's "engorged when full, anemic when empty" (20 Dec) would then read from orbit, in the silhouette itself, without a second gauge.

### What I'd need to see
- A tape of a whole turn in game at 0.6 m a pixel, with one ship alone (no overlap).
- One segment growing, filmed in Replete livery.
- A full-to-empty sweep at 2 m a pixel.
- The belly parts during an acceleration.

### Confidence
Medium. It rests on measurements from n02a, n05, n2, n6, age-* and turn-4.25, and on reading eships.rs. The turn finding is weakened by the overlapping ships in the viewer.

### Questions for the director
1. How should the belly parts hang so they read as legs without stick legs: struts tight under the keel, or a frame on the keel they clip into?
2. Should Replete's livery move off PRIMER, or should primer get a distinct "unfinished" look?

Files: C:\users\tron\Downloads\DFT\out\critic-tmp\cinematic-shipredesign\t425.png, g1.png, n6x.png, n2x.png, ages.png; C:\users\tron\Downloads\DFT\game\src\eships.rs (turn_at near line 1315, Show near line 1448).
