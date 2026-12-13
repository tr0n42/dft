# Proposal: every swarm machine generated, each class keeping its identity (13 Dec 2026)

Benjamin, 13 Dec 2026: "I think we need to make sure that EVERY bot type can
be procedurally generated while maintaining identity based on our functional
and art vibes."

## What is there today

| Machine | How it is drawn now | Where |
| --- | --- | --- |
| Cutter | one of 10 hand-made 3 x 3 shapes (hull, one light, a cargo cell), a grey shade by id, a few warm or cold | game/src/drones.rs `CUTTERS`, `cutter` |
| Hauler | one fixed 12 x 9 shape (armour, a 6 x 5 hold that fills bottom row first, two lights, thrust vents), six tentacles under it | game/src/drones.rs `HAULER`, `TENTACLES` |
| Sapper, tunneler, heat sink, forester, abductor, spotter | one hand-made design each (block rows or code), from the mockup; legs, tentacles and drills animated | game/src/units.rs |
| Storage ship | generated per ship from its capacity and a seed (holds, armour, towers, pods, vents, telltales) | game/src/storage.rs `design` |
| Refinery, fabricator, replicator | generated in the mockup (mockups/swarm-foundry.html: parts library by matter class, grafts, weld); not in the game | mockup only |

## The proposal

1. **One generator for all machines** (a new `game/src/machines/`), with a
   **body plan** per class. A body plan has two parts:
   - **identity organs**: the parts that say what the machine does, each with
     a fixed place and a silhouette envelope that every variant keeps;
   - **free organs**: plates, ribs, spine processes, sinew loops, eye
     clusters, horn stacks and vanes. These are drawn from the shared parts
     library and placed by the seed within the envelope.
2. **Identity per class** (the organs every variant keeps):
   - **Cutter** (3-5 m): a forward pair of cutting mandibles, the teeth pale
     metal (the cutting heads: tungsten or titanium, else iron); one sensor
     eye in the swarm's light; a belly cargo cell that shows what it carries;
     two small lift vanes. The silhouette is a beetle or wedge, nose to the
     cut.
   - **Hauler** (12-16 m): the hold you can see into, filling bottom row
     first; a carapace rim of overlapping plates; squid tentacles under the
     belly (4-8, two long feeding arms); thrust vents; a head end with an eye
     cluster, and a segmented tail at the other.
   - **Sapper, tunneler, heat sink, forester, abductor, spotter**: today's
     designs become their body plans. The drill cone, radiator fins,
     tripod legs and charge stay where they are and as large. Proportions
     vary by up to 15%, plus plate patterns, ribs, eyes and horns.
   - **Storage ship, refinery, fabricator, replicator**: the game's storage
     generator and the mockup's generators move onto the same parts library,
     so they share palettes, bio helpers and weld.
3. **Variants are made once, then reused.** At planet load, each class gets
   a set of variants (cutter 32, hauler 12, the rest 8), each a block mask.
   Each unit picks one by its id's hash. Animated parts (legs, tentacles,
   jaws, drill) stay rigs, attached at sockets the generator places.
4. **The planet picks the parts.** As the mockup does: the parts library is
   classed by matter (metal, ore, fluid, gas, life), and the planet's make-up
   weights the free organs. Living worlds get more sinew, tendrils and eyes;
   metallic ones more plate. Body-horror grafts stay switchable.
5. **Upgrades show.** Tech level scales a class's size within its range and
   adds organs (more cutting heads give a bigger jaw; more hold modules give
   a longer hold).
6. **Rules checked by code:** blocks on the grid, joined edge to edge (weld,
   then a connectivity check); palettes armour/bone/sinew/dark (the
   mockup's); lights in the swarm's colour through `fx::emit`. A test
   shrinks every variant's silhouette to 4 px and checks it is closer to its
   own class's template than to any other class's. Under 8 px a class
   is drawn as one mark, the same for every variant.
7. **Cost:** generation once per planet (estimated a few ms). Drawing is
   the same blocks per unit as now, except a cutter goes from 7-9 blocks to
   about 12-20 when it is several pixels across. Zoomed out the cutters are
   already approximated by screen cells, so that cost doesn't change.
