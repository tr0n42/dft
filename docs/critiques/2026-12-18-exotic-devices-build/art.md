## Art critic: the Accumulator's exotic devices and the five startups (build, round 1)

**Verdict:** rework. Three things fail rules I hold to. Keepers jump across the screen in one frame. Several effects pop on or off at full strength. The antimatter stars and the flashes are flat discs drawn by the devices' own painters, not the shared ones. Most of the trails Benjamin chose ("Leash + trails") were not built.

**Grade:** Invented device. Spectacle leads on what each device is; art decides how all of it is drawn. Every finding below is about how it is drawn, so I lead on all of them.

What works: the fusion star's granules and limb hairs read as a ragged star at 1 m/px. Fission's Cherenkov blue reuses ION and changes over block by block. All the lights go through `fx::emit`.

### Findings
1. [blocking] **Keepers teleport.** `keeper_at` adds `da*pull*0.6` to each keeper's angle, and `pull` is switched instantly.
   - **Fusion:** `crowd` steps 0 → 0.5 → 1 at each flare start and end, every 3-6 s (acc_devices.rs:1135, 1302). A keeper on the far side moves up to 0.94 rad at 18-24 m, so about 20 m in one frame.
   - **Antimatter:** `away` flips by π each time the edge-on stars cross, every 3 s (:1519), so about 0.75 rad at 11-15 m. `slack` and `scare` jump the radius and the pull (:1523).
   - **Every startup:** at the end of the drop, keepers jump the last 50% or 40% of the way (:1304, 1526, 1782).
   - This breaks "nothing pops" (art-style.md §4) and the 14 Dec ruling against teleports. The side and the pull should ease over about 0.5-1 s.
2. [blocking] **Pops.**
   - The lash's outer part steps to HALO 3 and then vanishes (:1267-1274).
   - A burned keeper disappears from fall 4.5 s to lash age 6 s, then reappears in its orbit (:1287, 1323-1328).
   - The fallen-keeper specks appear when the lash fires, 20 m along the lash line rather than where the keeper fell, and are gone at 6 s instead of 60 s, because `burn_set` empties (:1367).
   - The black hole's collapse flash, a solid 28 m ION 1 disc, vanishes in one frame (:1765-1775).
   - The meal jets switch on and off at full length (:1837, 1972).
   - All of these break explosion-rules.md §2.11.
3. [blocking] **Flat discs drawn by the devices' own painters.**
   - The antimatter stars are two flat colours: a PLASMA 1 fill inside a 1-block PLASMA 2 outline (out/critic-tmp/art-exotic/am1z.png). That is an outline circle, and they read as spectacles.
   - `flash_sphere` draws the strike as radial bands, a bullseye.
   - The collapse flash and the neutron star are plain filled circles.
   - The toybox's antimatter burst goes through `look::Cloud` with PLASMA (drones.rs:2745), so these break §2.1 and §2.7 (one painter per kind of thing).
4. [major] **The trails were not built.** None of E7, E13 (ground scorch, cutters ageing, reddened lamps), E14, E15, E18's dark glass pocks, E22's groove or E26's star lensing is in the code (grep). The strike glints stop at 12 s (:1458). Fusion's only harm is the lash, about every 90 s walking, so a minute of film can show it harming nothing. That fails the style choice "within a minute ... visibly harms something".
5. [major] **The flare loop reads as a mug handle** (k2_seq.png, frames 4-29): a closed pink outline, which is the director's own New 26 warning. During the startup, the loop is 6-16 m on a 3 m star (su_f33.png), because its height ignores `r_star` (:1229).
6. [major] **Things change all at once, on a beat.**
   - Every keeper's push re-rolls at the same instant, every 1.3 s (fusion) or 1.1 s (antimatter) (:1300, 1515).
   - The ground spikes all re-roll every 0.7 s (:2005).
   - The Einstein arc's 14 evenly spaced points re-roll every 0.3 s (:2124).
   - E8 says nothing periodic to the eye; each of these needs its own phase.
7. [major] **The bristles don't read as bristles.** There are 9-15 of them under a 16-18 m cradle (`half` 8 or 9), so they stand 1.1-2 blocks apart, not E4's 2-3. Their bodies (luminance 30, against space at 11) merge into one dark strip with a dashed pink line under it (pixel dump, designs-1mpp rows 857-859). `base = 2 + k%2` makes a regular comb of 2s and 3s (:1075).
8. [major] **The antimatter stack's plume is a flat white mass** about 60-80 m across. Its 99th-percentile luminance is 239, against the stars' 232 (mv3_260.png). This breaks E6, and repeats the director's New 25 diagnosis. Tier 3 vents `steam=true` (energy_art.rs:1488).
9. [major] **The black hole's specks form a dotted ring** (k4_late.png). Cells eaten at similar distances spiral in together, so they draw a circle, which is the dotted-rim lens glyph the director rejected. The ground spikes are DUST, not the colours of the cells they stand on (:2008). I extend the 9 Dec ruling (a ground mark is the ground itself) to them.
10. [major] **The orbital beam is painted over the hull.** It runs across the maw and the hull (bh_su0.png, panel 3) and looks identical to the meal jets. The neutron star's beams spin at 2 turns a second (:1757), which breaks "slow churn, never spin".
11. [minor] **Small rule breaks.**
    - E6: fusion's core bead is HALO 0 (:1399), as bright as the star's top.
    - Keepers can sit closer than 3 m and weld into one 6×2 slab (am1z.png).
    - "Pressed" keepers are only recoloured; they have no quarter-metre cells.
    - Push lines stop short of keepers that orbit far out (:1336).
    - The edge-on binary counts as "close" about 62% of each orbit, so the bridge flare no longer means the stars are closing in.
    - The module header (:22-32) still describes the torus and the gimbal.

E10 approves HALO 0 across the star at all times, while art-style.md §1 says pure white only for the hottest instant. I hold to E10 because it is newer and Benjamin approved it.

### Challenge
Draw every exotic energy with the toybox's own painters:
- the antimatter stars and the strike with `look::Cloud` and PLASMA, as the antimatter weapon is drawn;
- the collapse with the same cloud in ION;
- the flares and the lash with the ion beam's continuous-body rule.

Benjamin said these themes return on later units. If each one is a shared painter with the device's own numbers, the next unit gets churn, light from above, the fades and the dither for free, and fixes 2, 3 and 5 land once. A device with its own painters will drift away from the weapons it is meant to echo.

### What I'd need to see
- Taped PNG frames, not GIF. GIF quantising flattens the star's granules into one pink (w2_f40s.png). Film at 0.3 m/px and 0.25× speed across a fusion flare start, a lash with cutters near, and an antimatter crossing, to confirm finding 1 on screen.
- Stills at 8 m/px to check E9.
- How the cutters a lash burns are drawn: nothing in the drawing code shows them.

### Confidence
High on findings 1-3, 6 and 7: they come from code paths with arithmetic, plus pixel dumps. Medium on 9 and 10, because the films are JPEG and downscaled.

### Questions for the director
1. A small flare reads as a closed handle at 0.7 m/px. What shape should it take: an open hook, a two-strand rope like the lash, or a hairy spray off the limb?
2. The antimatter stars are flat coins. What should their surface be: PLASMA cloud churn, granules like fusion's, or the rim sparks alone? And should the orbit tilt so the gap stays readable, rather than eclipsing every 3 s?
3. Where should the orbital beam come in: down through the V of sky, slanting past the lobes, or striking the hull and passed down the core? How should it differ from the meal jets?
4. What should the black hole's spikes and speck streams take from the ground's own cells, so they stop forming a dotted ring?
