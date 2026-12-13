## Cinematic critic: smoke drawn inside the cloud, frame to frame; lightning and beam light in the smoke

**Verdict:** pass with changes. The pulses are gone (the cloud-region mean drifts at most 0.11/255 a frame and the bolt-free frames show no texture pops), but the fix went too far: big clouds are now flat grey cut-outs, and the new lights read as a neon tube and a grey torch, not as lightning and an ion beam.

**Grade:** blast smoke is **real** (science at 0, my spectacle only on the lever). The ion cannon is **real physics, never built**, so I lead on how its light and arcs look. Art owns blocks and steps.

### Findings
1. [major] **The 3 Mt cap is a flat cut-out.** s-3mt/shot-060.00.png: brightness down the cap's middle stays at 112-124 from crown to underside, and its interior std is about 3-5/255 apart from the rim. There's no dark underside, no lit crown and no fold shadow. At 20 m a pixel it reads as a cotton ball the size of the 1 kt cloud. The 1 kt cap arc (s-nuke/shot-025.00, 600-690 x 420-440) has std 3.2/255. On 12 Dec Benjamin said "I like the variation in density and color", and on 9 Dec he liked "subtle changes in density... alive". Where the light does vary, the same drawing gives a real roll (s-two/shot-020.00, the white cap's shaded curl). Cause: tone = 0.8·(1−light^0.35) is flat wherever light is about 0, which is all of a thick cloud's inside (smoke_draw.wgsl, tone line). Fix: shade by column density *within* the cloud, not just depth from the skin, so the underside sits two palette steps below the crown and lumps cast stepped shadow on their neighbours.
2. [major] **The fireball hands over to a weather balloon.** s-nuke-early, 3.0-4.8 s (my crop: out/critic-tmp/cinematic-smoke/early.png). The chunky, fiery, blocky ball breaks into speckle, and a smooth, soft-edged grey sphere on a stalk shows through it. The most exciting picture dissolves into the dullest one, which is the 9 Dec "weather balloon" complaint again. The handover also accounts for most of this film's 5.06% jump rate. `heat` is sampled and then thrown away (`let _h = heat;`): the fluid already knows where it is hot.
3. [major] **The bolt's light is a ruler line and blows out.** s-ion/shot-014.53 (my crop ion-b16.png): the glow is a 4-chord polyline 10-15 px off the drawn bolt, a thin smooth white core clipped to 255 (it reads 255,255,255 at 580,400 in ion2/shot-014.53). Its reach is 35 m against a cloud about 1 km wide. The ground under the bolt brightens by only 1.2/255, and the frame mean by 3.3. Lightning inside ash lights the cloud *body* from within. Here it lights a tube. The flash's rhythm is good: peak, dip, restrike over 5 frames.
4. [major] **The beam lights the smoke grey, not ion blue.** s-ion/shot-014.00, beside the beam: (128,133,138), so blue beats red by only 10. On 9 Dec the plume was "lit blue by the beam", and that blue was its identity. Now it's a white torch. ION.at(0.3) times k added onto grey and clamped comes out near-neutral. The pulse swell in the column is smooth (ion2, 74→97→81 over about 1.3 s), which is right, but it's only about 10% deep.
5. [minor, defers to art] **The new opacity steps conflict with a written rule.** Opacity now comes in sixteenths and the palette blends between its steps, but docs/art-style.md:25 says "Opacity comes in quarters", and the edges in early.png are soft gradients. Benjamin's 12 Dec words asked for blending, so art should rule on this explicitly rather than let it pass silently.
6. [minor] **The colour hint is gone.** Measured saturation in the clouds is 2-3/255 (3 Mt mean 121/120/119). He asked for "the smallest hint", and this is none. Try smoke_colour 0.2-0.25.

### Spectacle lever (named parts)
- **smoke_relief** (real 1.0, movie 2.0): how many palette steps lie between a cloud's lit crown and its self-shadowed underside. At 1 the folds go near-black.
- **smoke_heat_glow** (real 1.0, movie 3.0): the cloud's own `heat` field drawn in FIRE's dull steps. At 0 that's the few seconds a nuclear cap really glows. At 1 the glow lingers 10-15 s in pockets that ride the churn. It comes out of the fluid, so it isn't a sprite (10 Dec ruling).
- **arc_glow** (real 1.0, movie 3.0): a bolt's reach in the smoke. At 1 it's about 300 m, in stepped bands, lighting the whole lobe and the ground through fx::emit (art §2: one lighting engine).
- **ion_smoke_tint** (real 1.0, movie 2.5): how saturated the beam's light is on the smoke, with the pulse depth riding along.

### Challenge
Make the fluid's heat the hand-over. Drop the cross-dissolve from look::cloud's speckle to a grey ball. Draw the fluid cloud from its first frame, coloured by its own temperature: white-yellow, then orange, then dull red, then soot, in palette steps. The fireball would then *become* the cloud as it cools instead of being swapped for it. That gives one body (§7), no pop, and a beat that carries the energy into the aftermath instead of dropping it. Every blast would repeat it, so it pays off on the fiftieth viewing, and the field is already on the card.

### What I'd need to see
- 3 Mt at 20-40 s and at 120 s, to check whether any internal relief appears while the cap is still forming.
- s-ion with two bolts in one pulse.
- s-nuke-early at spectacle 1.
- A pop map for 4.0-6.0 s alone, to separate the handover from the smoke.

### Confidence
Medium-high. The measurements come from the given frames, and my crops are in C:\users\tron\Downloads\DFT\out\critic-tmp\cinematic-smoke\. The cause in finding 1 comes from reading the shader, and I haven't tested it.
