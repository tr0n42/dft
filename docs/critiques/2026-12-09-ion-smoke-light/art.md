## Art critic: the ion cannon's light through its own smoke (build)

**Verdict:** rework. The light no longer looks like a second beam drawn on top. It still reads as a fatter, constant-width blue column at 20 and 60 m. It does not scale with the beam at 3 to 6 m. And it lights the smoke through a second lighting path with colours from no palette.

**Grade:** real physics, never built. Physics settles that smoke scatters the beam's light near its path. I lead on how that is drawn (blocks, palette, grain, light pass, motion) at every grade. What is there defers to science.

### Findings
1. [blocking] **Still a fatter column.** The light fades only with distance from the beam's axis (game/src/look.rs:461-462). It ignores how thick the smoke is, so the lit part's edge runs parallel to the beam all the way up. I measured the lit width (pixels with b−r>25 and g−r>12, rows y=140-420 of shot-018.00.png, 2 m a pixel): about 110 m steady at w20 and about 220 m at w60. The w60 sheath (3w = 180 m, ion.rs:298) and the lit smoke run together into one blue column, with grey smoke only as a rim (crop out/critic-tmp/art-ionlit/w60-018.png). At w20 there is a plain pale-blue stripe of steady width round the core (w20-018.png). That is the "two widths" Benjamin rejected, in smoke texture. Fix: tie the light's strength to the smoke itself. Use the cloud's own churn (`n`, `fine`, look.rs:424-431), so the lit part lumps with the billows and dies where the smoke is thin. Cut it to about 1-1.5 w past the beam's edge, so most of the brightness sits in the beam's own path.
2. [blocking] **It doesn't scale with the beam at small widths.** The fade length is `max(3w, 4m)` (look.rs:462), and the smoke's block `m` is 10-12 m here. So the 4m floor (40-48 m) wins for every beam under about 16 m. The measurements agree: w3 lit band 40-84 m, w6 40-70 m, the same thing. The lit band is 13-27 beam widths at w3, 4 at w60. Benjamin asked for it to "scale with the actual beam width." Fix: drop the block-size floor, and let a beam narrower than a smoke block light only the blocks it passes through.
3. [major] **Colours from no palette.** Each lit block is mixed toward `sh.c * lum * 1.6`, with `sh.c = [0.55, 0.75, 1.0]` written into ion.rs:172. That colour is not an `ION` step (the nearest, ION[2], is [0.6, 0.82, 1.0]). `lum` is continuous, so the result takes any value between smoke grey and that blue. On screen, 131,154,185 dominates both w3 and w60 (about [0.51, 0.60, 0.73]), which is no step of ION or FIRE. The light level is clamped at 0.85 (look.rs:463), a level that is not a quarter. Fix: step down `ION` by the light level, dithered a step, as `cloud` does with `pal.at`.
4. [major] **A second lighting engine.** The smoke is lit by a tint inside the painter (look.rs:459-472), not through `fx::emit` and the light map (docs/art-style.md:31-34). The beam's own emitters already run along the shaft (ion.rs:305-313) and light the ground, but the smoke ignores them. So fireballs, lava and every other kind's lights can't light smoke the same way.
5. [major] **The lit smoke is drawn at 5-6 times the ground's grain.** Measured smoke blocks are 5-6 px (10-12 m) against 1 px ground and 1-3 px beam blocks (shot-018 rows 220 and 300). The thermals' `grain_r` uses their 40-second size, and the 8,000-block cap (ion.rs:205-206) makes them coarse. The light inherits this, so at w3 the lit part is a few fat tiles beside a one-pixel beam: two grains side by side (docs/explosion-rules.md:241-252).
6. [major] **Pops off when the beam ends.** `shafts` keeps only beams with no `ended` entry (ion.rs:168). On the frame the beam ends, all lit smoke goes grey at once, while the beam itself takes 0.3 s to pinch off (`PINCH_S`). That breaks "nothing pops" (explosion-rules.md:313-320). Fade the light's `k` over the pinch, or longer.
7. [minor] **The yes/no gate can blink blocks.** A thermal is lit only while within `rr + 6w` of the axis (ion.rs:214). With dithering, blocks there can still reach light level 0.25 (fall ≈ 0.16k), so in a sweep, edge blocks switch on and off as a thermal crosses the gate. Use the falloff alone and drop the gate.

What works: the light is now the smoke's own blocks, with its ragged edge and holes kept, and it eases with the pulses (ion.rs:130-138).

### Challenge
Let the cloud painter read the shared light map. `look::cloud` would sample the `fx::emit` light grid at each block and raise that block a palette step per band of light, dithered like everything else. The ion beam's existing shaft emitters would light its smoke with no `Shaft` type and no hard-coded blue. The amount of light would follow the emitters' radius, which already scales with w (`3w+12`, ion.rs:312). Every fireball, lava pool and flash would light nearby smoke the same way, so it is one engine, not two. Ion smoke would then look like every other kind's lit smoke.

### What I'd need to see
- A frame sequence over 20.5-22 s, every frame, to confirm the pop at switch-off.
- Frames at 30 fps over two pulses (about 1.6 s) at w3 and w60, to see whether the edges of the lit band shimmer.
- A sweep, to see blocks blink at the gate.
- The smoke's colours before the light pass, or a debug dump of the `cloud` output, to separate the palette from the light pass's effect on screen.

### Confidence
Medium-high. The code findings (2, 3, 4, 6) are read directly from the code. The widths and grain are measured from the 18 s frames, but the colour classifier is rough (screen colours include the light pass and blending with the sky). Motion is not shown.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ionlit\ (w3/w6/w20/w60 at 010 and 018).
