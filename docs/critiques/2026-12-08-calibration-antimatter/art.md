## Art critic: Antimatter charge, buried (build)

**Verdict:** rework. At both ends of the lever, the buried antimatter blast is drawn entirely in fire colours. Apart from one lilac tint, nothing on screen marks it as antimatter.

### Findings
1. [blocking] **Fire's palette, not plasma's.** The rules say antimatter is "violet and white, never orange" (game/src/antimatter.rs:3-4), and PLASMA is "Never fire's colours" (game/src/look.rs:72-73; explosion-rules.md §2.3). On the sheets, the cavity is flat orange at 0.1 s, orange again at 0.8 s and still orange at 20 s. The dome's flanks at 2 s are FIRE yellow/orange/red sheets (cal-0 and cal-1, frames 2-8). The cause is in the code: the buried path treats antimatter as nuclear. game/src/cine.rs:113 sets `hot = 1` for Antimatter, and the cavity gas then takes `look::FIRE` (cine.rs:641). The burst jets do the same (cine.rs:133 → :479). Its light is orange too: `[255,190,110]` (cine.rs:488) and `[255,160,80]` (cine.rs:933). None of antimatter.rs is drawn for a buried shot, because drones.rs:1446 `continue`s before :1464. **Fix:** a `pal` on Cavity and Jets: PLASMA while hot, cooling into DUST, never FIRE, with violet light. As it stands, this sheet could be swapped for a buried nuclear one and nobody would notice.
2. [major] **The shock ring reads as a dotted outline circle at lever 1** (cal-1, 0.02 s). It is a loop about 90 px (about 54 m) across, whose line is 2-3 px (about 1.5 m) wide, with half its blocks missing. That is exactly the "outline circle" rule 1 forbids. The 0.12·r band the code promises (drones.rs:1414) doesn't show at this size. Its colours are also hard-coded, in no named palette: `[1.0,0.94,0.82]`, `[0.85,0.6,0.35]` (drones.rs:1418). It should be a band at least 4-5 blocks deep in DUST, or crumbling rock (the cells themselves shifting) rather than paint. It is absent at lever 0, which is correct.
3. [major] **Off-style drawing left in antimatter.rs.** This film doesn't exercise it, but it is in the changed file.
   - The NO₂ haze is `paint::disc`, a smooth triangulated soft disc with a `1-f²` falloff, in a rust colour `[0.55,0.34,0.22]` that belongs to no palette (antimatter.rs:241-246).
   - The trap prelude has a 48-segment smooth `line` rim: an outline circle of thin vector lines, plus a `disc` (:301-318).
   - The flung plasma streaks use `paint::line`, which is a rotated quad with a gradient from 0 to full alpha (drones.rs:1574, paint.rs:38-52).
   - `violet()` is a continuous lerp, not PLASMA's steps (antimatter.rs:42-52).
   - The camera speckles are pure white at alpha 0.85 for 0.6 s, as screen-pixel dots off the world grid (:251-264).
   - The skin dust, sparks and needles use continuous alpha, not quarters (:189-190, :207, :230).
   - The lightning goes "dark for a frame now and then" (:110-113), which breaks "nothing blinks".
4. [major] **A blast in parts at 2 s** (cal-0 and cal-1, frame 5). It reads as several separate pieces: two orange "wings" on the flanks, each with a dark-red stroke along its outer edge (crop l0_f4_rim); a speckled fan in the middle; a separate dark-red blob on top; and the orange pocket at the charge. It does not read as one dome bursting.
5. [minor] **The sky shows as a lilac rim round the ground under the dust** (10 s, both levers). The dust cloud stops one to three blocks short of the ground's top, so the heaps are outlined in lilac sky pixels. Gas should fill every open gap (art-style.md §4).
6. [minor] **Vertical seams in the lifting hill** (cal-0, 0.3 s and 0.8 s). Pale vertical lines run through several strata above the charge, and there are straight-edged grey slabs at 0.8 s. If these are real open cracks, they should be full of the blast's gas, not pale. If they are column seams from live.rs, they break "no visible seams". Confidence is medium.
7. [minor] **The core's colour runs backwards** (cal-0). It is orange at 0.1 s, pale peach-white with a lilac rim at 0.3 s, then orange at 0.8 s. The peach (about 240,176,160) is FIRE lit by violet light, a colour in neither palette. At lever 1 the same frame is plain orange.

What works: the late dust cloud is grained and stepped in DUST, and it sits well against the ground's grain.

### Challenge
Make the buried shot's identity the gas itself, not effects added on top. Give Cavity and Jets the charge's palette and light colour from one table keyed on `Charge`. Then a white-violet cavity and a lilac-to-dusky boil out of the crater come free from the shared painter, and so does every future kind. Today each kind's identity lives in its open-air path (antimatter.rs), which a buried shot never reaches. That is why this blast lost its look completely rather than partly.

### What I'd need to see
- Each film at full resolution, not the downscaled sheet. The sheet's resampling softens edges, so I couldn't check block edges or dither at the pixel level.
- A frame-by-frame strip from 0 to 0.5 s, to check the colour reversal and any pops.
- The same shot in the open, to judge items 3's haze, prelude and streaks on screen.
- A buried nuclear 10 kt sheet beside this one, to confirm they match.

### Confidence
High on finding 1: the code path and the pictures agree. Medium on 2, 4 and 5, which are visual judgements on a resampled sheet. Medium-low on 6 and 7.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-antimatter\.
