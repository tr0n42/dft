## Art critic: fluid fire, stage 1 (build)

**Verdict:** rework, of the drawing only. Carrying the flame in the fluid is the right base. It ends the painted fire next to the smoke that Benjamin ruled out on 14 Dec. But the burning state is drawn as a flat black sticker with 1-px marbling inside the grey smoke, and a steady flame shows pure white.

**Grade:** an invented device, with a real kinetic landing. Science says what burns. Art decides how it is drawn: steps, blocks, the body, the light. I judge against art-style.md, explosion-rules §2 and the director's direction.md choices 1-29. Benjamin has not picked (there is no choice.md), so I hold the direction as direction. style-choices.md has no entries.

### Findings
1. **[blocking] The burning gas is a flat, hard-edged black blob pasted into the smoke.** smoke_draw.wgsl multiplies the smoke's colour by 0.55 once `fuel > 2e-4`, with nothing in between. A row across the wake at y=150 of t+14.217 steps from smoke at 61-64 to body at 32-33 within one pixel, then holds flat. The body is 82% of the fire's area at 14.217, in one value give or take 2. At t+15.017, the black lens at x 565-700, y 90-130 (about 120 x 36 m) floats in the grey cloud with a hard edge and 1-px red specks (crop: lens.png). The colour (33,32,32) is in no palette: SOOT's darkest is (69,56,51). This breaks three rulings: 12 Dec "smooth inside" and "invisible box", 10 Dec "sprites drawn over the fluid", and choices 10 and 15 (soot lit warm within 1-3 blocks of burn, which shows nowhere). The fix: darken by the cell's fuel and soot load through the existing smooth alpha and shade, using SOOT steps, warm toward FIRE 6 near seams.
2. **[blocking] Seams are 1-px lines.** Horizontal runs of FIRE 0-4 that are 1 px long are the most common width in the wake at 14.217 (281 of 1,165), and common at 15.017 (121). The seam test `abs(seam_n) < 0.03..0.08` is set in noise space, so the width on screen follows the noise gradient. At t+14.483 the white band (crop band.png) is 1-px dashes that read as static. This breaks art-style §1 (no thin lines), choices 6-7 (2-4 px) and 12 Dec (static).
3. **[blocking] There is pure white in a steady furnace flame.** At t+88.983 to 94.983 (x 560-680, y 60-180), FIRE 0 is 5.6-10.4% of the flame's area, in its top seams about 46 m above the stack mouths. Choice 1 allows 2% or less after 0.2 s, and art-style §1 keeps white for "the hottest instant". The step is `tt = t_k(1+0.16g)` against 2,900 K, so these cells read well past the 2,250 K hold. Find out what is heating them.
4. **[major] The kinetic fireball is drawn as a chemical fire.** energy_art.rs labels it "hot (not burning: kinetic heat, drawn as plates)", but it pours `fuel: 0.015`, so it draws as Lit Seam. At 15.017 it is a seamed dark dome, with no plates and no FIRE 0. Choice 21 asks for white plates for 0.1-0.3 s, then DUST. The Ember Plates state does not appear anywhere in the evidence, so it is untested.
5. **[major] The wake is a pipe.** Its dark body is 67 px (60 m) wide and holds within ±4 px over 370 px of height (left edge at x 596-603). The direction's answer 2 asks for 3-6 px at the start, FIRE 2 to 5 within 2-3 package lengths, uneven, then smoke. Instead the whole column glows FIRE 2-3 to the top, then dims together: GIF 14.22 to 14.35 goes yellow to dull red in about 3 frames. A simple straight form is the 9 Dec "weather balloon" lesson.
6. **[major] The fire casts no light of its own.** The diff adds no light for the fluid's hot cells. Only the impact light (energy_art.rs:1778, 160 m for 0.6 s) remains. The dome burns for about 2 s, but the smoke beside it stays neutral (85,84,83) at 15.017. This breaks choices 15 and 17.
7. **[minor] The furnace flame is a lump, not a tongue.** It is a 40-50 m dark blob on 2-3.5 m sources that holds its shape for 1.6 s (stack_seq.png). That goes against choice 26 and the 15 Dec "size to what makes it".

What works: no bullseye, a hot pocket low in the dome at 15.017, exact FIRE steps, and budgets inside limits at 14-15 s (FIRE 0 at 1.3% or less of the fire).

### Challenge
Draw the seam from the fluid's own burn, not from contours of a noise. The shader already knows where fuel is consumed: pass `burned` (or fuel × available air) as a slot and light the cells where it is high. Widen that to at least 2 px on screen. The Lit Seam then sits where fuel meets air, its folds come from the fluid's real churn, and the body darkens with the soot actually made. As built, the noise contours lay one even "lava-lamp" marbling over any fuel-filled shape, wake, dome or stack. That is texture on a blob, the 10 Dec failure in a new form.

### What I'd need to see
- The test bench at 0.5, 2 and 8 m a pixel, in air and in vacuum (the director's ask). Ember Plates have not been filmed at all.
- A tape at 0.25x from 13.8 to 14.6 s, to check the wake's dimming frame by frame.
- Per-cell temperatures at the furnace flame's white blocks.

### Confidence
Medium-high. It rests on pixel counts of the full-size PNGs and the shader diff. The GIF's colour quantising makes my timing claims (finding 5) approximate.

### Questions for the director
1. The burning body: which SOOT steps, and how should it blend into the smoke round it (over how many blocks, driven by soot load)? It should stop reading as a black lens (t+15.017, x 565-700, y 90-130).
2. The landing fireball: should the shield's char make it burn at all? Or plates for 0.3 s, then seams only where char is left?
3. The wake at 0.9 m a pixel: your 3-6 px, or something closer to the package's width? If wide, how should its edge break so it isn't a pipe?
4. Below 2 px at far zoom: drop seams entirely and let the pocket carry the fire, or thicken them to 2 px?

Files: /c/Users/bkonen/Downloads/DarkForestTheory-source/game/src/shaders/smoke_draw.wgsl (fire block), /c/Users/bkonen/Downloads/DarkForestTheory-source/game/src/energy_art.rs (FirePuff pours), crops in /c/Users/bkonen/Downloads/DarkForestTheory-source/out/critic-tmp/art-fluid-fire-build/ (lens.png, band.png, wake_mid.png, stack.png, stack_seq.png).
