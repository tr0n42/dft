---
name: cores-and-hearts
description: 23 Dec: common cores (samples + element payload, early unlocks) vs rare exotic Hearts (advanced research); both in the Hoard's CORES compendium tab
metadata:
  type: project
---

Benjamin, 23 Dec 2026 (meta-tree open question 2), on cores and Hearts:

- **Cores:** mundane planets and planetoids, made of basic elements (iron, copper and the like). Common. A harvest pays a number of core samples on top of a payload of the core's element. They add to the Hoard and pay for the early meta unlocks.
- **Hearts:** a single tile at the centre of the more valuable planets, made of exotic, sci-fi materials (the existing material list may be borrowed from). A Heart's material is spent in advanced meta research. "It's even acceptable to surround a heart with common core materials to offer more of a bonus", so a rich world can pay both.
- **Compendium:** a CORES tab on the Hoard page holds every core and Heart taken. It's the main "pokemon" collection layer. The 500+ minable materials are the easier layer ("the common cards"); cores range "from common to superbly rare".

- **Early launch** (question 8): one of the first meta unlocks. Leave any body before its core to prevent soft locks, at the cost of a lower share of material and no core. CORE SALVAGE upgrades return growing fractions of the core on early departure, but never a Heart.

**Why:** two layers of collecting, and two currencies for early and advanced meta.

**How to apply:** today data/cores.toml pays one currency figure (mass x rung x purity). When this is built, change that to samples plus the element payload, put Hearts at the centre of richer bodies, and make the exotic rungs (strange matter, neutronium) Hearts. Related: [[home-base-loop]], [[elite-variants]].
