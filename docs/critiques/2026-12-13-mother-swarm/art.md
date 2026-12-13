## Art critic: the mother swarm redrawn (design proposal)

**Verdict:** pass with changes. The direction is right: drawing members as the swarm's own machines, using palette steps instead of alpha, and avoiding continuous fades fixes most of what is wrong today. But the proposal says nothing about the far zoom, the ghosted machines inside the band, light, or how members change between zooms. Those are where the current band breaks the style worst.

**Grade:** Invented device (docs/destructive-toybox.md:44). Spectacle leads on the device itself (behaviour, groups, hunger). I lead on how it is drawn at every grade: blocks, palette, painters, light, motion. Any count the band claims to show is science's to check.

### Findings
1. **[major] At whole-planet zoom the band is an outline circle, and the proposal doesn't address it.** In out/units/cover-now2/snap-2.png the band is a 1-2 px line of one colour (97,150,117) with soft edge values (35,50,43 / 57,89,70) at rows 300 and 420, x 358-360. That is a thin anti-aliased ring round the planet, which art-style.md:15-17 forbids ("no outline circles, no thin vector lines"). It also reads as an orbit line or UI. Fix: below a few blocks thick, the band must show as broken clumps of world-grain blocks: the murmuration groups visible as masses with gaps and a ragged edge. It should never be a constant-width stroke.
2. **[major] Machines inside the swarm are ghosted with alpha, and the proposal keeps the habit.** drones.rs:426, 435 and 441 draw cutters, haulers and their detail inside the band at 0.55-0.6 opacity. In out/units/zooms/snap-6.png (crop around 250-370, 530-600) the storage ships and haulers are see-through smudges under the specks. That is an alpha overlay (taste 10 Nov; art-style.md §1). The proposal's "depth by palette step, not by alpha" has to cover these too. Draw them opaque, a Metal step darker, and hidden block by block behind near-layer members.
3. **[major] Off-palette colour.** swarmview.rs:281-283 and 331-332 blend a hard-coded green-grey with the lights' colour, use any shade between 0.55 and 1.05, and use opacities of 0.55, 0.8 and 0.9 that pile up where specks overlap. The band area of zooms/snap-6 has 1,070 distinct greenish colours, and it reads saturated green ((90,140,109) at 8 m a pixel). The mockup's swarm is grey ([130,142,140]) with about 10% of members lit in the lamp colour (mockups/ground-units-v2.html:1045-1050). The proposal should name the colours: `Metal::Dark`, `Sinew`, `Armour` and `Strut` with grime (machines.rs:61-89), the lights' colour **only** in eyes (art-style.md:62), and no overall tint.
4. **[major] Off the grid.** swarmview.rs:324-334 places specks anywhere and sizes them at 0.65, 1.0 or 1.35 of 1.6 m. The proposal says "on the pixel grid". It must say the world grid at `look::block_m`, as machines.rs:41 does. The cutter exception (quarter-metre cells, 13 Dec) covers members drawn as cutters, not the marks.
5. **[major] No light.** The band neither takes nor gives light: swarmview.rs never touches `fx::emit` or the light map. A 10 Mt flash below should light the band's underside, and the lit eyes are the mockup's emitters. Members should be shaded from the shared light map (lit from above, and from below by blasts), and the eye pulse should feed `fx::emit` sparingly, perhaps one emitter per group.
6. **[major] Pop risk the proposal leaves open.**
   - (a) When the counts from the simulation change, members must not appear or vanish. Give each member a hashed threshold, show it only while the density is above that threshold, and have it fly in from the core rather than switch on.
   - (b) Changing from close-in cutter designs to far marks at some zoom will pop. A cutter should become its own mean Metal-step block once it is smaller than a block, with its block size fixed by zoom alone (explosion-rules.md:333-338).
   - (c) Feeding columns follow discrete drops, so they must ease in and out (explosion-rules.md:313-320).
7. **[minor] Too many painters.** Feeding columns are couriers and stand-ins under another name. Reuse `Ghost` and `Courier` (drones.rs) and the slot flight legs (ways, weave), so the band's members fly like the flocks below ("one painter per kind of thing", art-style.md:82).
8. **[minor] Loops read as spin.** Today's currents circle at 2.5 rad/s with a 3-7 m radius (swarmview.rs:390-391), which reads as a small fast spin. The 10 Dec ruling (slow, heavy motion in big masses) and the 13 Dec "elegance" point to long swept arcs and dives. I am extending a ruling here.

What works: tying the band's density and restlessness to the real pool counts, and drawing close-in members as the generated cutters.

### Challenge
Draw the band as **one density field at world grain**, not as a crowd of specks. The murmuration groups, currents and growth edges each add density along the arc. Each block's member count is drawn from that density by a per-block hash, cross-faded through time slots so nothing flickers. The count sets the Metal step (sparse = Dark/Sinew, packed = Strut/Light highlights), opacity is in quarters with `look::alpha_dither`, and the lit share gets eye blocks. Paint it with `look::paint_rows`. Only where a block is larger than a cutter do individuals resolve into generated cutters.

This is the statistical model Benjamin asked for. It also fixes findings 1, 3, 4 and 6b in one place. The band is ragged and clumped at any zoom, never a stroke. It is one body, not speckle shimmering in place (art-style.md:119-120). It costs a block per pixel, not a draw per member. A player could see through it at mid zoom if the per-block hash changes too fast and reads as static (taste 12 Dec, night); slots of a second or more, moving with the groups, prevent that.

### What I'd need to see
- A frame sequence (10 s, 60 fps) of the band at 1.5 m and 0.15 m a pixel. The given close and mid pictures show flocks, not the band.
- A whole-planet frame of the proposed band, to check finding 1.
- A sequence across the zoom where cutters become marks.
- A blast lighting the band.
- Scales for cover-now2/snap-2 and zooms/snap-6; I had to measure in pixels only.

### Confidence
Medium-high on the code and pixel findings (measured from the crops in out/critic-tmp/art-mother/). Medium on motion: I had no frame sequences of the band.
