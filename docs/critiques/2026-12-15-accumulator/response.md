# Response: the Accumulator and the energy storage ships (15 Dec, design stage)

Five critics reviewed the proposal. Where they agreed (one body with one heart, its size, and how it walks) I took what they said. Below is what was built, answered critic by critic.

## Built
- **One body, one heart** (art's and cinematic's challenges).
  - The furnace is a belly glowing through the gaps between pale ribs. The glow rises with its buffer, so the body is the gauge.
  - Horn-like stacks at its rear pour fluid smoke while it burns.
  - A heart socket in its back is closed at tier 0. At higher tiers the device grown there shows through its window: fission a dull red-orange heat, fusion fire no brighter than step 1, antimatter plasma flashes, a black hole a dark cavity with a steady edge-on band. No rings, nothing spinning.
- **200 m long** (cinematic 2), drawn at its true size, which is about 4 pixels from orbit. No marker (art 3). It reads from orbit by the glow it throws on the ground.
- **Strides, not slides** (performance's challenge).
  - The simulation moves one foot at a time, the body a quarter stride, and samples solid ground (not plants or loose rubble) once, where the foot lands.
  - A step up may be no steeper than 30°, a step down no further than 25 m.
  - The feet under it are checked again after each stride, so it settles as the ground is dug away.
  - The drawing eases the body between strides. Feet lift slowly and plant fast (cinematic 6).
- **Arrival** (cinematic 1, blocking). It is lowered from the mother swarm at landfall, folded, over 15 s, then unfolds onto the ground.
- **Fuel by real chemistry** (accuracy 1, 2, 4).
  - The furnace's yield for each element comes from the element table: its oxide's formation energy, on the game's scale (0.25 E per MJ).
  - Each load carries the oxygen it burns in. What it burns leaves as exhaust, booked (`acc_exhaust_kg`) and drawn as its smoke.
  - Uranium and thorium are never burnt.
- **Antimatter is the cell, not a source** (accuracy 3). The antimatter tier packs charge 20 times denser and makes no energy of its own. Black hole yields stay under nature's ceiling, in order.
- **Throughput per device** (game flow 1): `burn_mul` and `cell_mul`.
- **The third ship could never be built** (accuracy 5): fixed. A ship is built when there is no room for another cell. Loading a save with the Accumulator off no longer zeroes the cap. The hash now holds every field.
- **Energy first** (found in the game: the factory spends every kilogram as it arrives).
  - A share of each delivery (`fuel_share` 0.25) is set aside in a fuel bunker, up to 200 t, paid for in mass.
  - It lands with 20 t of carbon and its oxygen, as the ships land charged.
- **Energy storage ships** (art 7, cinematic 10). Biomechanical hulls in the machine palette, a bank of cells behind a cage. Each ship's cells light from the bottom with its own share of the reserve, the first full before the next. A new ship is set block by block.
- **Stack smoke only in view** (performance 2), with small sources, not held for good.
- **Its fuel kept out of the mass storage ships' courier stream** (performance 4).

## Deferred
- **Accuracy:**
  - The stockpile's elements are refined for nothing, so burning them gives energy that was never paid for (2). Physics says refining should cost what burning returns. That is for Benjamin, so the furnace still nets energy for now.
  - Helium and fission products going back to the stockpile; tests of mass in = stock + exhaust and of fuser against fission (4).
  - The heat sink's numbers, and how far a body falls in low gravity.
- **Cinematic:**
  - The far view's two-way rope (3).
  - Stacks going cold when starved, and debt drawn on the ships (4).
  - The device beats past tier 0 and couriers wrapping it for a refit (5).
  - Footfall dust (6); lever parts (7); wandering with a reason (8); flame colour by fuel and slag (9).
- **Art:**
  - A three-quarter view (6). It is drawn side on, its head turned only by the picture; the face-on ruling is to be checked by Benjamin's eye.
  - Cells glimmering one by one (7).
- **Performance:** the stress scenes and timings it asked for. The body is one sprite and the legs, glow and couriers a few hundred blocks, but nothing is measured yet.
- **Game flow:** ideas to upgrade-ideas.md. Hooks: an Accumulator branch, devices fitted in parallel, signatures per device.

## Numbers
- In the game (the dev planet), carbon goes down from 15 s.
- The swarm's delta turns positive at about 70 s: +330 E/s, the reserve climbing from 21k to 36k by 82 s.
- Test `the_accumulator_feeds_the_swarm`, flown cutters, 20 min:
  - 611,000 E brought up;
  - a third ship at about 6 min;
  - walked 237 m;
  - mass and energy books balanced.
