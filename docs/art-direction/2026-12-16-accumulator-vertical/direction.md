## Art director: the Accumulator made vertical (body, collar, legs, heart)

**The obvious version:** a vertical walker drawn by default is a single smooth egg or pod on four thin spider legs, with a ball hanging under it: a lunar lander or a water tower on stilts. The current build (out/director-accumulator-v3/) isn't that, but it is still the long, low "box on legs" (habit 1):
- Its envelope is about 250 m wide by 194 m tall, with a hull 170 × 50 m.
- In acc-sheet row 3, column 1, the heart's lowest lit block is about 25 m above the ground, so 20 m at the drop.
- In game-0.4mpp.png it hangs 10-30 m off the surface. That is the "dragging" he means.

My own first mock fell halfway into the obvious version. Its outer legs read as a spider (A-0.5mpp.png), and the cap plus crane read as a beak (C-tests.png). Both are fixed in the recommendation below.

**Defaults spotted:**
- Habit 1, a box on legs, is the whole current massing.
- **New, 11: the heart on the floor.** Anything hung lower than about a third of its carrier's height reads as dragging, not hanging. Do instead: keep at least 38 m of open air under the heart at the deepest drop.
- **New, 12: the egg on spider legs.** One smooth ovoid on thin straight legs. Do instead: two lobes with a lit cleft, legs that spring from a heavy collar, curved and tapered, with hard plates at hip, knee and foot.
- **New, 13: the root flare.** Legs bent low that end up crawling along the ground drag as badly as the heart did. Variant E in DE-0.5mpp.png shows it.

**Readability at game size** (Python: tests.py on the mock, out/critic-tmp/director-vertical/rec-tests.png; the same test on the current build is in current-tests.png):
- **Silhouette at 2 m a pixel:** two crowns with a V of sky between them, a hanging lantern framed by an inverted U of inner legs, and four feet. It fills 30% of its box, against 24% for the current build. The bi-lobe only showed once the V was open sky. In version D (D-tests.png) the maw and the stack base filled the V and the two lobes merged into one blob.
- **Shrunk to 8 m a pixel:** a dark horned mass over a vertical pair of warm lights (the core's mouth and the heart). That is the orbit read. At 20 m a pixel it is one warm pixel under a dark smudge.
- **Three colours:**
  - top class: only the heart and the core's lit mouth;
  - bottom class: the roofs, the cap and the core slot;
  - middle class: the lobes and the legs.

  The value plan holds. Body median luminance is 76 against 63 for the current build; heart peak is 235 against 191.

### Three directions
1. **Twin Stoves on a Bustle Ring.** The body is a blast furnace. Fuel goes in at the top (a maw in the cleft between two domes), burns down a recessed core that glows at its base, and the hearth (the heart) hangs below. The legs drop from a faceted ring at the waist, the way a furnace's bustle pipe feeds its tuyeres. References:
   - https://en.wikipedia.org/wiki/Blast_furnace (diagram Blast_furnace_NT.PNG; copy in out/art-refs/accumulator-vertical/). Take the shaft charged at the top, the ring round its waist, the glowing hearth below, and the twin round-topped hot-blast stoves as the bi-lobe.
   - https://en.wikipedia.org/wiki/Goetheanum. Take sculpted organic concrete cut by hard facets: organic against angular, done as architecture.
   - https://en.wikipedia.org/wiki/Opiliones. Take the leg principle only: every leg springs from one small ring, with the knees above it.
2. **The Hourglass.** The two lobes are stacked (mechanisms above, bays below), the collar clamps the pinched waist at mid-height, and the legs spring from the middle. References:
   - https://en.wikipedia.org/wiki/Kuwait_Towers: rounded masses threaded on a rigid shaft.
   - https://en.wikipedia.org/wiki/Einstein_Tower: a curved mass with hard openings.

   What it changes: the core becomes the waist. In silhouette it reads as an ant (directions-silhouettes-2mpp.png, panel 2), which goes against "more mechanical than biological" (15 Dec).
3. **The Bell Frame** (the strange one). The four legs rise from the feet and meet in a crown 250 m up. The bi-lobe body hangs from that crown like a censer, and the heart hangs below the body, so the whole machine swings. References:
   - https://en.wikipedia.org/wiki/Botafumeiro: a load hung from a frame.
   - https://en.wikipedia.org/wiki/Shear_legs: legs meeting at an apex to carry a load.
   - https://en.wikipedia.org/wiki/Col%C3%B2nia_G%C3%BCell: Gaudí's hanging-chain catenaries.

   It is unforgettable, but the legs become the tallest thing and it reads as a gantry (panel 3). It also turns his "collar" into a crown.

### Recommendation
**Direction 1.** It is the only one that keeps the tower as the tallest, heaviest thing and puts the legs in a central collar, as he asked. It also gives his three earlier wishes (receiving bay, stacks by device, the heart slung beneath) a single logic: fuel in at the top, fire down the core, heart at the bottom. For the stance, I recommend the narrow one, feet at ±90/±30 (GH-0.5mpp.png, right panel). That makes even the whole envelope taller than wide: 197 × 235 m. It needs `splay` in data/economy.toml [accumulator] to go from 0.6 to 0.45. That is a simulation number, so it is your call. At 0.6 (left panel) the design still works, with the outer legs reaching 120 m. The mock-up and its scripts are in out/critic-tmp/director-vertical/:
- rec-0.5mpp.png, rec-2mpp.png and rec-2mpp-x4.png;
- mock.py, run with the arguments printed in the style choices below.

### Style choices
Heights are above the ground, standing; x is along the walk from the middle. The [accumulator] numbers implied are given in each choice.

1. **Draw it face on.** `yaw = 0`. The body is round in plan, and vox_turn (machines.rs:1662) turns a model by dropping whole columns and adding a flank, so at 30° a round lobe would sprout a twin, the same fault as the "fish". Depth comes from the legs (far legs two steps darker), the collar's facets and the lobes' shading.
2. **Collar.**
   - Underside at `ride = 96` (was 64), `collar_h = 12`, `collar_r = 32`.
   - An octagon seen from the side: facet seams at ±13 and ±26, the centre face lit, the side facets in shadow, the ends Sinew, top and bottom corners chamfered at 45°.
   - A lit slot 8 m wide through its middle (`collar_open = 4`, the half-width), where the core's light falls to the heart.
3. **Hips.** Hips at 45° round the ring (`hip_ring = 45`), so x = ±23. Near legs are 0 and 2, far legs 1 and 3, as the sim's order already has them. Each hip is a faceted, angular cowl about 10 m across over the collar's lower edge. No round joint housings anywhere (drop `joint_r`).
4. **Lobes.** Two lobes either side of a core 12 m wide (`core_w = 12`).
   - Size: each lobe is 32-36 m at its widest (`lobe_w_min/max`), at 0.4 of its height (`lobe_widest`), 0.68 of that width at the collar (`lobe_waist`) and 0.78 at its top (`lobe_top`). Round in plan (`lobe_depth = 0.9`).
   - Height: front 88-96 m (`lobe_h_min/max`), rear 0.84 of that (`rear_lobe`).
   - Outer edges are stepped curves, with no straight run longer than 8 m. Inner edges are straight verticals: the rigid edge against the organic curve.
   - Plates: overlapping horizontal bands 7-12 m apart, uneven (`band_min/max`). Each band is a Dark seam row with a Light lip row above it, and stops 3 m short of the core.
   - Values: roof rows Dark, the third toward the upper rear Armour lit, the outer front edge in shadow, a 1-block Light rim on the rear flank.
5. **Core.** Recessed 6 m (`core_recess`), Dark, crossed by bone vertebrae every 6 m (`rib_every`).
   - The mouth: its bottom 18 m (`mouth_h`) widens by 7 m on each side (`mouth = 7`) into a lit recess in the device's palette, brightest at the bottom, dithered up.
   - The cleft: from 0.62 of the front lobe's height (`cleft_from`), the lobes' inner edges part by 10 m more (`cleft = 10`). Above the maw, the V must be open sky.
6. **Maw.** At the bottom of the V, about 165 m up: 12-16 m wide (`maw_w`), 10-12 m tall, with bone teeth (`teeth = 6`). No crane arm (it read as a beak).
7. **Front lobe: the angular crown.** A stepped cap of 3 steps (`cap_steps`), 6 m each (`cap_step`), inset 2 m on each side per step (`cap_inset`), each step chamfered at 45°. It is the darkest value, with a band of swarm-colour lamps every 4 m on its first step (`cap_lamps_every`). A mast of 14-22 m stands on it, tipped with a lamp. A cluster of eyes sits low on the outer face, 7-11 m above the collar, under a bone brow.
8. **Rear lobe.**
   - A rounded dome over its last 20%.
   - Stacks on its outer shoulder at 0.8 of its height (`stack_at`), never in the V.
     - device 0: two or three tapered chimneys of 30-44 m;
     - device 1: one waisted cooling tower of radius 11 that grows out of the dome;
     - device 2: a bone ring round a vent;
     - device 3: horns sweeping outward;
     - device 4: a dark crown.
   - Export pods (4-6, radius 4) on bone stalks down its outer flank, 0.14-0.56 of its height, lit with the charge from the bottom up.
9. **Legs: heavy but stylised.** Each segment is a curve, not a bar: thigh bow 0.06, shin bow 0.07 of the length (`thigh_bow`, `shin_bow`). They taper continuously:
   - outer legs: 14 m at the hip, 10 m at the knee, 6 m at the ankle (`thigh_w`, `knee_w`, `shin_w`);
   - inner legs: 0.85 of those widths (`in_w`).

   Plates and joints:
   - No swellings (`swell = 0`). Instead, plate seams every 11 m (`plate_every`) with a lit lip.
   - An angular bone knee plate 6 m long (`knee_plate`), pointing up and out.
   - A pier (`pier_out = 16`, `pier_in = 12`, `pier_w = 5`) on a faceted trapezoid plinth, 16 m wide and 4 m tall (`foot_w`, `foot_h`).

   Lengths (new): `thigh_out = 46`, `shin_out = 104`, `thigh_in = 48`, `shin_in = 54`. Measured:
   - The outer knees land about 117 m up, 20 m above the collar and below the lobes' widest.
   - The inner knees bow out to ±41 m at heart height, the brackets round the lantern.
   - The inner legs need a reach of at least 92 m over a full stride. The mock's 44/48 is too short; use 48/54.

   Legs are one value step darker than the lobes, far legs two.
10. **Heart.**
    - Size and hang: `heart_r = 18` (36 m across), `heart_hang = 12` from the collar's underside to the cradle.
    - Suspension: a vertebra stalk 5 m wide (`stalk_w`) plus 4 sagging Sinew tendons.
    - Clearance: its lowest block at least 38 m up at the deepest drop (`heart_clear = 38`, worth a test). The mock gives 43.8 m standing.
    - The device shapes and dither from the last round stand.
    - `heart_period = 12` (a 34 m pendulum).
11. **Value check at 2 m a pixel.** In a three-colour cut, the heart and the core's mouth alone are the top class, and the cap, the roofs and the core slot are the bottom class.
12. **Size.** Total height at most 240 m. At 0.4 m a pixel it overflows a 540-pixel screen (588 px), which is intended: at 0.5 m a pixel it fills one.

### Ideas for the cinematic critic
- **Feeding as a fall of light:** couriers dive into the maw. A pulse drops down the core one vertebra at a time (about 0.15 s each), through the collar's slot and down the stalk, and the heart flares. That is a 120 m fall, readable at 2 m a pixel.
- **Landfall:** it comes down with the legs folded up against the collar like a shut umbrella and the heart dark. The legs open one at a time, the tower settles 6 m, then the core lights from the top down and the heart catches last.
- **Footfall:** the tower rocks (roll 0.03 is about 3.5 m at the cap), the heart swings late, and the pool of its light slides along the ground.
- **The moult's held beat:** the lobes part 2-4 m at the cleft like a seed pod, showing the core white. Moving lobes need the body in parts; I defer that to the art critic.

### Confidence
Medium. It rests on block mock-ups drawn at the game's scale with silhouette, shrink and three-colour tests (out/critic-tmp/director-vertical/), his words of 16 Dec, and reading energy_art.rs and vox_turn. Nothing has been built in the game's code yet. The narrow stance needs the sim's `splay` change, and the light falling from the core's mouth onto the lobes depends on the light pass treating machine blocks as solid, which is still open from the last round.
