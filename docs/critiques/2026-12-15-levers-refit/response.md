# Response: machine levers, the hauler's unit sheet, refits in place (15 Dec)

Grade: invented device. Spectacle leads on the device, art on how it is
drawn, science on conservation and the kind agreeing with itself.

All four critics found the same fault in the proposal: eight couriers can't
hide a model swap. The art critic's challenge ("draw the refit as building,
not as a cocoon") and the cinematic critic's ("make the difference the show")
agree. I took them.

## Accuracy

1. **Agility cuts a share of the trip that doesn't exist** — accepted
   (eefd6d8). The trip is now t = d/v + v/a (else 2√(d/a)), with agility
   multiplying a. At tier 0 it is calibrated so an average trip takes as long
   as before. The drawn path uses the same trapezoid (`flight_share`).
   A full hold climbs slower: the hull counts as one base hold's mass, so a
   full hold gives ×0.75 and an empty one ×1.5.
2. **The refit adds matter from nowhere** — accepted in part (eefd6d8).
   - Done: a refit is paid from the swarm's stock, `part_share` 0.25 of a
     hauler's mass cost plus energy, and waits until the stock has it.
   - Not done: parts taken off are not credited back. A hauler that dies
     mid-refit loses the parts paid for; they are not spilled. Both are
     written down as open.
3. **Flight energy is free** — deferred to Benjamin: charge each trip
   (load × (g·h + v²)) or say on the record that propulsion is exempt. It
   changes the economy's balance, so it is his call.
4. **Tier-4 haulers overlap at their docks** — deferred, open. The dock gap
   should come from the widest design in use. Tier 4 is several purchases
   away (each costs 8× the last).
5. **Eight couriers can't hide the change** — accepted, by building block by
   block. One courier per changed block, up to 90, drawn as stand-ins; each
   block goes on in its own seeded turn. Commit: today's game-side commit.
6. **The queue can be outlived** — accepted (eefd6d8).
   - At once: at least 4, or one per 20 haulers.
   - New haulers are built at the current tiers.
   - Haulers with less than 300 s of life left are skipped.
   - A hauler that fills mid-refit lifts at once, the refit finished.
7. **Wrong claims in the data** — accepted.
   - levers.toml now reads the per-hauler numbers (cargo, flight speed and
     agility upgrades exist in economy.toml and act per hauler).
   - The game draws the hold from the base capacity and the cargo lever's
     tier multiplier.
   - unit-pipeline.md §4 now says tiers live in the simulation per unit.
8. **The parts show the wrong things** — accepted (spectacle agreed).
   - Speed is exhaust: longer flames, two blocks a tier, wider at the root
     from tier 2.
   - Agility is thrust: more belly vents, and finned side jets.

## Cinematic

1. **Eight couriers can't wrap a hauler** — accepted, as accuracy 5. The
   couriers perch on the blocks being changed rather than circle the hull.
2. **No reveal and no payoff beat** — accepted in part.
   - Done: each new block glows in the swarm's light and cools to its metal;
     the couriers leave one by one as their blocks finish.
   - Not done: a test beat after the refit (the first lift-off showing the
     lever). Deferred to Benjamin's eye test.
3. **The agility vanes are almost never visible** — accepted.
   - Fins stick out past the face-on outline.
   - Agility shows in motion: the launch and settle use the trapezoid with
     its acceleration.
   - Not done: a faster turn step per tier.
4. **Tiers disappear at the zoom you play at** — accepted in part. Flame
   length grows with speed and glows. The launch snap comes from agility.
   Hold pods widen the silhouette.
5. **High cargo tiers erase variety** — accepted, differently. The hold window
   keeps its seeded tier-0 layout. Capacity is added as rounded pods outside
   the flanks, so each variant keeps its own face.
6. **Overlap at the dock** — as accuracy 4: open.
7. **The purchase moment** — deferred: a pulse through the mother swarm and
   in-view haulers first. It needs its own pass.

## Art

1. **[blocking] The tier swap pops** — accepted, by the critic's challenge.
   - The generator keeps the layout across tiers. The head, eyes and tier-0
     hold never move; each tier only adds cells.
   - Each cell carries its model block's key, so a refit is the list of
     cells added and taken off (`refit_cells`).
   - Hold cells are coloured by their place in the fill order, so the load
     doesn't reshuffle.
   - Test `tiered_haulers_are_whole_and_refits_have_blocks_to_fit`: every
     tier set, all 112 pictures in one piece, every hold cell shown, each
     refit fits new blocks.
2. **Hold growth makes a cage** — accepted. The window stays at its tier-0
   size; capacity comes in rounded vessels, a pod a tier, each with a neck
   joint.
3. **Neither existing courier fits** — accepted for refits: one painter,
   `draw_courier`, in the Metal palette (carapace, bone plate, sinew legs,
   one eye in the swarm's light).
   - Its couriers come down in a winding strand and perch on their blocks.
   - Not done: the storage ships' and flocks' couriers still use their old
     painters. Moving them over is open.
4. **The vanes become bars** — accepted: squid fins. Sinew lobes with Bone
   ribs, a rib more per tier, not longer. Welded at all 112 pictures (by the
   test). Not done: rippling when it turns.
5. **Flames** — accepted in part.
   - Done: the colour runs by thirds of the flame's length (a longer flame
     no longer reads as one line), and the root widens from tier 2.
   - Not done: `VENT_FLAME` still copies FIRE's steps rather than using
     `look::FIRE`, the tip isn't dithered, and the flicker still switches a
     block at the tip.
6. **`shows` as multipliers, not blocks** — accepted for the hauler: the
   generator adds blocks (a pod, two flame blocks, a vent and a fin rib a
   tier). levers.toml's text for other units is still in multipliers, to be
   turned into block counts as each unit goes through the pipeline.
7. **The glints** — accepted in part. The glow is on the hull's own blocks,
   in the swarm's light colour, with no sprites. It is not routed through
   `fx::emit` yet.

## Performance

1. **A new tier set stalls a frame** — accepted.
   - `haulers_ready` cooks a tier set on its own thread, a design at a time.
   - Until then the hauler is drawn at its old tiers. Only the newest
     generation of numbers is kept.
   - Measured: the slowest design (every tier at its top) takes 26 ms, off
     the frame.
   - Not done: the cook doesn't use `job_pool`.
2. **The queue never finishes at scale** — accepted, as accuracy 6. With
   one per 20 haulers, 509 haulers refit 25 at a time.
3. **Upgrades move into the simulation's state** — accepted (eefd6d8).
   - Tiers, refits and the ramp are saved (sim save version 22) and mixed
     into the state hash.
   - Refits are timed in ticks, and the game draws to the published times.
   - Agility adds nothing at tier 0.
   - Tiers use `noise::powi`.
   - Any recording that buys a hauler upgrade before this change won't
     replay. Saves are rebuilt at the end of development (Benjamin, 15 Dec).
4. **A refit must never hold back a lift** — accepted: a hauler that fills
   lifts, and the refit is finished at once. (The drawing snaps to the new
   design then; an eye-test item.)
5. **Store capacity and speed on the hauler** — accepted: `cap`, `vmul` and
   `amul` per hauler, worked out when a refit ends.
6. **Drawing cost grows with the hold** — accepted in part. The design set is
   looked up once per tier set per frame, not per hauler. The `filled` set on
   the face-on path is still built.
7. **Design memory isn't counted** — deferred. A tier set's designs are
   kept for the session; at most a few sets are in use at once.

## Game flow (the fifth critic's first review, gameflow.md)

Its ideas went to docs/design/upgrade-ideas.md as "idea". Below are the
answers to its levers, hooks and combos.

- **Speed barely shortens trips** (lever 2): checked, and true.
  - At tier 0, a half-full hauler spends 30% of a trip speeding up and
    slowing down, so v²/a is about 0.43 of the way.
  - At speed tier 2 a hauler can no longer reach top speed on an average
    leg, and the trip becomes 2√(d/a), which speed doesn't touch.
  - A full hauler at speed 1 takes 1.06 of the base trip against 1.10 at
    tier 0. Higher speed tiers add nothing.
  - Left for Benjamin: let speed tiers raise thrust too; or put agility
    before speed in the Thrusters set; or have speed shorten only long
    trips (on purpose, as the critic suggests); or lower `accel_share`.
- **1. Tiers fixed at three slots** [major]: deferred, on record. This
  becomes a list per unit, indexed by its levers.toml rows, when a second
  unit's levers go live (the next unit through the pipeline).
- **2. One target for the whole swarm** [major]: deferred. A target per
  hauler comes with castes (meta), if Benjamin likes that idea.
- **3. Tier from one source, cap fixed**: deferred to when the meta tree
  and lottery exist (tier = run + meta + lottery). The cargo perk only
  reaching a hauler at its next refit is on record.
- **4. The buyer ignores the cap**: accepted, fixed. An upgrade whose lever
  is at its top tier is no longer for sale (src/swarm.rs `bot_buy`); swarm
  tests pass (17). Branch, set and order for upgrades, and a kind for
  levers, come with research by priority (docs/design/upgrade-flow.md).
- **5. No event when a refit starts or ends**: deferred, on record.
- **6. Refit numbers not in levers.toml**: deferred; they join the Swarm
  branch's levers when it is catalogued.
- **Agility hidden behind the pods** [defers to art]: on record for the
  art critic's next hauler round.
