---
name: acc-feet-loose-ground
description: Queued after the 18 Dec smoke pass: Accumulator feet anchor under loose ground (rubble), sinking the chassis underground
metadata:
  type: project
---
Benjamin, 18 Dec 2026 (during the smoke pass): "The accumulator seems to be anchoring itself underneath loose ground and not stepping onto it. this will occasionally place the chassis of the accumulator underground." Do it after the smoke pass.

**Why:** `acc_ground` (src/units/accumulator.rs) skips loose cells (`loose_mat`, `self.loose`) and flora when finding the ground, so feet land on the bedrock under rubble piles; the body height follows the feet, so the chassis ends up inside the rubble.
**How to apply:** feet should stand on top of loose rubble (perhaps sinking a little), or kick it aside; the body's ride height should clear what's under it. The stomp rubble ([[acc-gait-next]]) makes more loose ground, so this matters more now.

**Done:** built 18 Dec (gait 9a22cf4, feet on rubble 6a566ae); refined on the other PC 20 Dec (1e67de2: feet on top of rubble, firm rock where they can; 8683a52: legs without shimmer, claw feet).
