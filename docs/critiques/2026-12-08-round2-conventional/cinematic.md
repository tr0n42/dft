## Cinematic critic: Conventional charges, buried and on the ground (build as it stands)

**Verdict:** rework. The aftermath is a pointed peak where the crater should be. The cloud looks like the nuclear one. At the movie end of the lever, the buried shot hardly changes, and the surface shot's extra damage looks like rendering glitches.

**Grade:** Real. At lever 0 science leads, and I don't argue with it there. My ground is the lever above 0: entertainment, readability, identity and payoff. How things are drawn is art's call, and I flag those findings as such.

### Findings
1. [blocking] **The scar is a peak, not a crater.** In the full frames (0.5 m/px), the hill's crest is at y≈85 before the blast. In the buried lever-0 film at 20 s, the blast site is a sharp cone at y≈135, with no bowl and no lip. In the 0.35 tail at 160 s, the site is a peak at y≈88, about level with the old crest and sharper than it. The surface lever-0 film at 20 s has a peak at y≈82. The ground layers do bend down into a bowl underneath (the brown band dips in a V in tail-160), but rubble heaped into a cone covers it. A player looking afterwards sees that the bomb built a mountain. It should end as an open bowl with a raised lip, its floor lower than the ground around it, readable at a glance. My crops are in out/critic-tmp/cinematic-conventional/profiles.png.
2. [major] **No identity: its "brown fumes" are the nuclear blast's dust.** FUME (look.rs:88) is DUST (look.rs:85) under another name: the first step is (0.70,0.66,0.58) against (0.70,0.65,0.57). The cloud's main colour at 5 s is (179,168,148) for conventional and (161,148,128) for nuclear 10 kt: the same flat beige oval over the hill. The black smoke (the FIRE palette's smoke) shows only around 0.3 s, then rises out of frame. The "charge recipe (RDX or slurry)" upgrade (destructive-toybox.md:60) has no code at all: a grep of *.rs for slurry, RDX or ANFO finds nothing relevant.
3. [major] **The buried shot, the sapper's main delivery, hardly moves on the lever.** At 0.3 s and 0.8 s the c2-0 and c2-1 frames look the same. The buried recipe (cine.rs:99-136) ties nothing to the lever except shake. Its only new event in the first second at lever 1 is `shock_ring` at 3.5x. At 0.02 s that is a dotted outline circle 93 m across and 2 to 4 blocks thick (b1-ring.png), which is exactly what spectacle-lever.md:52 and the rule against outline circles in explosion-rules.md §2.1 exist to stop. Don't push it further. [Its drawing defers to art.]
4. [major] **The lever-1 surface shot looks broken, not bigger.** At 0.8 s there is a row of white sawtooth teeth 15 to 30 m tall across the crater. At 2 s, picket-fence rows of vertical slivers stand to the left (the scour). At 2 to 5 s the lava slope sprouts 30 to 60 m cones shaped like fir trees (x 1000-1250). The buried lever-1 film at 5 s has a free-standing speckled pillar 95 m tall (x=690). The sim-side parts (scour 1.5x, ejecta_speed 1.8x, crater 1.3x) make regular shapes where they should make chaos, and they make finding 1 worse.
5. [major] **The dome, the best anticipation beat, looks like a hologram.** At 0.8 s the lifted strata are see-through, with lilac sky between the slabs and vertical smears (b0-000.80.png). The gas promised under the dome (§3 `Cavity`) isn't seen in those gaps, so the dome looks weightless.
6. [minor] **The surface aftermath stalls.** From 5 s to 10 s the beige cloud hangs flat in the same place, with no stem and no surge in frame. The hit lasts 0.3 s, then nothing happens for 20 s.
7. [minor] **Sparks.** At 0.8 s the flecks are 1 to 2 px streaks (thin lines), and some are lime green (drones.rs:1149, [150,255,90]), which has no basis in chemistry. [defers to art]

**Lever: parts to wire or add, and what each does at 1** (all drawn in blocks):
- `fume_colour` (new): at 0, the recipe's real fume: RDX grey-white, slurry/ANFO a light yellow-orange. At 1, the deep orange-red NOx plume (level 4-5 on the AEISG fume colour scale), carried in the vent cloud, the surge and the cap. `smoke_life` would then pay off.
- `vent_fire` (new, buried): at 1, the vent jets are `hot` 0.35 in FIRE for 0.3 s, and orange blocks show through the dome's cracks as it splits. At 0, none.
- `buried_glow` (listed, #8): wire it for conventional, so the cracks glow at 1.
- `hang_time` and `plume_height` (#6 and #7): at 1, the rock curtain hangs where it can be read.
- `frame` (new, camera only): at 1, the view eases out to fit the fireball and the top of the cloud for the first 2 s, then back in to the crater by 8 s. At 0, no move. Today the lever-1 fireball is cut off by the top of the frame.
- `scorch` (new): at 1, a soot-darkened bowl and a ring of charred, flattened trees out to the air blast's reach. That makes "where and how big" readable after the dust clears.
- Hold `scour` and `big_pieces` back until findings 1 and 4 are fixed.

### Challenge
Make NOx colour this weapon's signature. Orange-brown blast fume is real: the AEISG Code of Practice, *Prevention and Management of Blast Generated NOx Gases in Surface Blasting* (2011), grades it on a colour scale from 0 to 5. It is also one of the most recognisable looks of quarry and mine blasting. It would give conventional a colour no other kind uses, at every lever position. It would also turn the dead recipe upgrade into a choice the player can see (clean grey RDX against rusty slurry), and give the 50th viewing something to check.

### What I'd need to see
- Wider films, at 1 to 2 m/px with the cloud tops in frame.
- A film taken on the wall clock, for `slow_motion` and shake.
- The buried shot at half and double depth (to see whether depth gives really different looks) and at 0.1 and 1 kt.
- Lever-1 tails to 160 s.
- One film each with only `scour`, `ejecta_speed` or `crater` at 1, to find what makes the teeth and cones.

### Confidence
Medium-high on the payoff, the identity and the lever findings, which rest on measured frames, sampled colours and the code. Low on how anything moves, because stills can't show it.

Crops of mine: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-conventional\ (profiles.png, b1-ring.png, b0-000.80.png).
