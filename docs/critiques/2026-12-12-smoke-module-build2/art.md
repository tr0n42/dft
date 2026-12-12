## Art critic: the smoke module, second build round

**Verdict:** rework. The dust colours come from the materials' natural colours instead of the colours the ground is drawn in, so clouds show olive and lava-orange hues that are in no palette. The opacity change turned the clouds into flat, hard-edged cut-outs. The fireball hands over to a cloud of a different colour and size.

**Grade:** Real, so science says what is in the cloud (dust, soot, steam, and how much light each stops). I lead on how it is drawn: palettes, blocks, light, motion. I don't judge cloud sizes or rise rates.

### Findings
1. [blocking] **The dust is tinted with colours the screen never shows.** `ground_dust` takes `mat.colour` (game/src/smoke/mod.rs:404-406). That is the natural colour, but the ground is drawn from `p.palette.colours` (src/texture.rs:254, src/render.rs:17, the glamour palette, art-style.md §5). Peridotite's natural colour is olive [96,112,72] (data/materials.toml:59). On screen that stratum is dark slate (52,62,65). Magma's natural colour is [235,80,20] (materials.toml:112).
   - Measured in two-1kt-frames/shot-045: olive (102,102,85) on 308 of 900 pixels, in bands beside tan (119,102,85) and mauve (102,85,85).
   - In 1kt-then-100kt-frames/shot-020, smoke along the ground is brick orange (186,102,68). That reads as a second fire, which the shader's own comment forbids (smoke_draw.wgsl:208).
   - The draw also rounds each colour channel to sixteenths on its own (smoke_draw.wgsl:222). This shifts the hue of near-grey tints into olive or mauve steps with hard borders (shot-012, crop t12orange).
   - **Fix:** take the tint from the body's palette (`palette.colours[m]`), darkened the way the ground darkens underground. Snap it to a stepped ramp built per body, the same way DUST is stepped, not per channel. Extending the 12 Dec ruling ("a cloud tells you where it came from"): it has to tell you by the colours the player can actually see.
2. [blocking] **The fireball and the cloud read as two separate effects.**
   - 1kt-then-100kt at 12 s: the fireball, with FIRE's dark grey smoke rim, is about 210 px across (1.26 km at 6 m/px). At 20 s a cream cloud about 120 px across (0.72 km) stands in its place, in another colour.
   - 1mt at 20 s: dark grey shreds of the fireball's smoke scatter above a separate pale cloud (crop m12_20).
   - This breaks "One explosion, not parts" (explosion-rules.md §2.10). The fireball's cooled smoke and the cloud it turns into must share one colour family where they meet. Either the module's cloud starts in SOOT and is tinted toward the ground's colour as dust mixes in, or the fireball's smoke takes the tint.
3. [major] **The clouds are flat cut-outs with no light from above.**
   - The depth looked through is now a cloud's own width (hundreds of metres, smoke_draw.wgsl:181-182), so opacity saturates. The 100 kt cloud at 40 s is just two colours, (186,169,153) and (211,192,173), over about 7,800 pixels. Its edge goes straight from fully opaque to sky with no quarter-opacity rim (crop t45edge).
   - The sky light still dims at `smoke_light_k` 0.08 per kg/m² (mod.rs:843, smoke.wgsl:1036-1038). The drawing stops light at 800 m²/kg, about 10,000 times more. So a cloud you cannot see through is lit evenly all the way through.
   - This breaks rule 6 (lit from above) and the 9 Dec ruling that density variation is what makes smoke read as volume. The 12 Dec "solid bodies" ruling doesn't conflict with that: he wanted solid, not flat.
   - **Fix:** use one optical depth for both drawing and light, so a cloud's top is a step lighter and its underside a step or two darker. Let the outer few blocks step down through the quarter opacities.
4. [major] **The dither is fixed to the world, not carried with the smoke.**
   - The header says every dither "rides with the smoke" (smoke_draw.wgsl:4-5). It doesn't: 40% of `g` (line 172) and the whole fade roll (line 198) are `hash(blk)`, keyed to fixed world blocks.
   - The fade shows this as single-block static: two-1kt shot-058 and 1mt shot-055 (crops t58, m55) look like TV snow.
   - In a drifting cloud that pattern stays still while the smoke slides through it. That is speckle shimmering in place (art-style §7, "One body"). Static frames can't show the shimmer, so how bad it looks in motion is my inference from the code.
   - **Fix:** key both rolls to the carried coordinates `ga`/`gb`, with patches a few blocks across.
5. [minor] **A lavender seam where the cloud meets the ground.** The blocks drawn behind the ground's tiles take the haze, so there is a band about 5-8 px (10-16 m) of lavender between the ground and an opaque cloud. The cloud looks like it floats (two-1kt shot-045, crop base45).
6. [minor] **Steam stays near-white for 45 seconds.** In sea-1kt shot-045, 640 pixels are (247,247,252) and 3,692 are (224,224,230). These are STEAM's own steps, but they are the brightest values on screen long after the core has gone, against "one focus" (art-style §7). Start steam one step down for cooled clouds.
7. [minor] **A rope-like curl.** two-1kt at 20 s has a curl of even width and even tone, like a drawn brushstroke. It comes from the fluid, so the 10 Dec ruling allows it, but it reads as a simple regular shape (extending the 9 Dec "weather balloon" ruling). Watch `smoke_shove`.

What works: the 12 s curls (crop t12curl) have real density variation inside them, the blocks match the ground's grain, and nothing is drawn over rock.

### Challenge
Give each body one stepped "ground dust" ramp, built once from its own glamoured surface and stratum colours the way DUST is stepped. Index it by the same tone as the other palettes and choose it per patch with `blot`. That gives a named, stepped palette per body that matches what's on screen. It removes the per-channel rounding and the natural-colour leak, and lets the fireball's SOOT blend into it smoothly.

### What I'd need to see
- A 2-second real-speed film at 60 fps of a drifting cloud during its fade, to confirm the world-fixed shimmer.
- The same scene at glamour 0, to separate the tint mismatch from the channel rounding.
- Frames every 0.5 s from 12 to 20 s on the 100 kt shot, to see how the fireball hands over to the cloud.

### Confidence
Medium-high. The colour mismatch, the light/opacity mismatch and the world-fixed dither are read from code and confirmed by pixel counts. The handover finding rests on two frames 8 s apart.
