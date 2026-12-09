## Cinematic critic: the ion cannon's smoke, ejecta and the beam's light in its smoke

**Verdict:** pass with changes. The 10 s frames now throw material out sideways and fork the plume. But the "chaos" is mostly speckle: by 18 to 22 s the silhouette has closed back into one oval, the debris reads as confetti, and the switch-off has no beat of its own.

**Grade:** real physics, never built. Physics settles energy, depth and buoyant rise. I lead on what it leaves open: how the plume and debris behave and read, the light in the smoke, and the end sequence. How it is drawn is art's call.

### Findings
1. [major] **Chaos is in the texture, not the shapes.** At w20 18 s the cloud is a single ellipse about 460 px (920 m) wide and 350 px tall, centred on the beam (w20-frames/shot-018). At 22 s it is a vertical oval about 440 × 450 px. The disorder sits block by block: grey-brown noise with no dark/light structure. It reads as TV static at the 4 m/px sheets. That breaks art-style §7 "one body... not speckle" (docs/art-style.md:107) and "blockout first" (:102). The cause is that many thermals with small random wander (ion.rs:318, `0.45*(r+0.25 rise)`) average out into a ball. Benjamin asked for material going "in all kinds of directions" (taste, 9 Dec). The fix is fewer, bigger, distinct bodies: 3 to 5 sub-plumes per burst, each with its own direction, sheared and leaning, with clear sky gaps between them and darker undersides, so the outline itself is ragged. The w60 10 s fork shows that this works. Keep it past 15 s instead of letting it merge.
2. [major] **The light doesn't follow the beam's width.** I measured the blue-lit patch at 18 s (b>170, g>150, b−r>25, x 450 to 850). It is about 60 px (120 m) wide at w6, 83 px (166 m) at w20 and 180 px (360 m) at w60. That is 20×, 8× and 6× the beam's width, so it tracks the cloud's size (`reach = rr + 2*bw`, ion.rs:329), not the beam's. Benjamin: "scale it with the actual beam width" (brief). At w6 and w20 it shows as one soft round knot at mid-height (crops w6-18-glow, w20-18-glow), not a flashlight cutting through the smoke. At w6 10 s nothing is lit at all. Make the lit reach about 3 to 5× the beam's width. Light every knot the beam crosses, ragged, so you see a shaft broken into bright cut-throughs.
3. [major] **The switch-off is a snap, not a sequence.** At 22 s the beam is gone. The 7 s shaft afterglow (ion.rs:531) is invisible: the w20 slot is dark with a few orange specks, and the w6 shaft is a black line (crops w6-22-shaft, w20-22-shaft), because light emitted into an empty shaft has almost nothing to light. The big=2 exhale can't be told apart from the cloud. Taste 26 Nov says an end is a sequence. Draw the glass lining cells themselves glowing white, then orange, then dark over 7 s. Add a visible last flare at the face, then the exhale as one distinct ring of smoke.
4. [major] **The debris is confetti.** Orange blobs of 2 to 4 blocks are spread evenly through the whole cloud (w20 18 s, w60 18 s). They all look alike, with no visible arcs, and their trail puffs read as more grey squares (w20 30 s, right side). They also compete with the beam's face for focus (§7 "one focus", art-style.md:105). Give them a size hierarchy: 3 to 6 hero chunks per burst with long ember trails arcing far out, and the rest small and darker.
5. [minor] **The widest beam leaves the weakest scar.** w60 at 22 s leaves only a shallow dimple pooled with lava and no shaft (crop w60-022-mouth). w20 leaves a slot about 20 × 110 m, w6 a hairline more than 500 m deep. The depth is physics' call [defers to science]. But the "thicker" lever's payoff is a fat glass-lined bowl, and today the lining doesn't show (spectacle part `ion_lining`).
6. [minor] **10 kt surface blast, before against after.** At 20 s and 40 s the frames are the same. At 5 s the core is a duller red with more holes in "now" (crops smoke-before-5, smoke-now-5). The painter gates light to cooled smoke (look.rs `cool`), so this may be a timing difference and not a regression. Confidence low.

### On the lever
- Push toward 1: `ion_plume` (wider spread and sideways speed at 1, not just size), and the light's strength in smoke (SMOKE_CAP).
- New parts:
  - `ion_chaos`: wander and shear of the sub-plumes. Real 0.5, movie 2.0; at 1, sub-plumes tear apart into separate jets.
  - `ion_hero_debris`: big trailed chunks per burst. 0 at real, 8 at movie.
  - `ion_finale`: the switch-off overload flare plus the cooling glow of the glass lining. Faint at real, a half-second white-out and a vapour ring at movie.
  - `ion_arcs` (see Challenge): 0 at real, frequent at movie.

### Challenge
**Lightning in the plume.** Volcanic ash plumes make their own lightning as dust grains collide and charge ("dirty thunderstorms", e.g. Eyjafjallajökull 2010, Sakurajima). A charged-particle beam driving a plume of rock dust is the perfect case for it. Short jagged bolts, stepped in blocks of ION blue, would jump between the knots of smoke and down to the sheath, a few per pulse. That ties the ordered beam to the chaotic cloud, gives the weapon an identity no other kind in the toybox has, and stays fresh at the hundredth viewing because every bolt is different. How it is drawn is art's call.

### What I'd need to see
- A 10 fps strip from 18 to 26 s at w20, to judge the pulse rhythm and the switch-off frame by frame.
- Frames at 12 to 16 s, to see when the fork merges into the oval.
- Two different shots at the same settings, to check variety across repeats.
- A 10 kt before/after at 3 to 6 s, every 0.5 s.

### Confidence
Medium. It rests on five stills per width, pixel measurements and the code. Motion and pulse rhythm aren't shown.

Crops: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion\
