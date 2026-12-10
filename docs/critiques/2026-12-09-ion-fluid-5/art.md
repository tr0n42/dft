## Art critic: the ion cannon's smoke, ejecta and beam light (7b079a1)

**Verdict:** pass with changes. The fluid plume stays (taste, 9 Dec: "fantastic"). But this commit adds two visible regressions that must be fixed: a fat second beam that pops on at switch-off, and a plume body flattened to two colours that no longer move. There is also a round disc at the 60 m beam's start.

**Grade:** real physics, never built. Art leads on how all of it is drawn (blocks, palettes, light, motion); spectacle and science lead on what is there.

### Findings
1. **[blocking] Switch-off draws a second, fatter beam that pops on.** In out/gif/r11-w6-end-frames, pale pixels (R>165, neutral) in x 500-760, y 150-450 count 224 at 20.2 s, 8987 at 20.3 s, 7260 at 20.4 s and 623 at 20.5 s. It arrives in one frame and is gone in 0.2 s. The shape is a straight-sided pale column, about 50 px (100 m) wide, around a 6 m beam, colour (186,180,174), which belongs to no palette (crop out/critic-tmp/art-ion5/w6-203-zoom.png). This is exactly the "two different width" look Benjamin ruled out (taste, 9 Dec), and it breaks "nothing pops" (explosion-rules §2.11). The cause is a row of near-white ION(0.1) emitters, radius 6w+60, at full strength from frame one (game/src/ion.rs:679-688). This commit tripled the smoke's catch of that light (plume.rs:721, `SMOKE_CAP/3` → `SMOKE_CAP`). The fix: ease that pulse in, and let it light only the smoke's own lit field, not a band of beam-shaped light. A similar one-frame pale wash, about 200×160 m, sits at the mouth at 14.4 s (out/gif/r11-w20-frames, 1260 pale px against about 250 in the frames either side).
2. **[blocking] At the 60 m beam's start the plume is a smooth disc.** In out/ionchaos/w60-frames/shot-004.00.png the plume is a near-perfect circle, 343 px (686 m) across. Its edge is a clean arc, ringed by an even lighter band (crop w60-4-edge.png). That is a smooth circle, an outline ring and the "weather balloon" (art-style §1; taste, 9 Dec). The 20 m beam at the same moment is ragged.
3. **[major] The "volume shading" made the body flat.** The interior of shot-022.00 (w20) holds exactly two colours, (114,104,90) and (130,120,103). Those are DUST[2] and DUST[1] ×0.8. The row means hold at 110±1 from y=100 to y=400. The cause: `over` sums four samples capped at 1.5 against a threshold of 3.5 (plume.rs:690-691), so it saturates within about 70 m of the top, and everything below gets one flat −0.2. This commit swapped out the density-slope shade, which followed the moving field, for this one. Benjamin chose the fluid plume for its "subtle changes in density" (taste, 9 Dec), and that variation is now gone. The shade should use thresholds scaled to the column's depth, or keep the slope term too.
4. **[major] The body's texture does not travel with the smoke.** Between 12.0 and 12.5 s, and between 13.0 and 13.5 s (r11-w20), 40×40 interior patches match best at zero shift, with 58-100% of pixels identical, even though the plume grows visibly in that time. The mottle comes from `patch(seed,i,j)` and the `gb` hash on world blocks (plume.rs:661, 675, 680), and the carried `lump` has averaged out to about 0.5. The lit speckle sits on the same fixed hash: 77% of blue pixels are unchanged after 1 s, against about 6% if the pattern were random. The smoke slides under a stationary stipple, which is the "pasted on top" look (taste, 4 Dec). It also runs against the 9 Dec lesson, "its texture travelling with it".
5. **[major] The light in the smoke still reads as a wider beam.** Measured 5-95% x extent of the blue cast: w6 18-92 m, w20 54-80 m, w60 170-390 m, so it does scale with beam width (good). But the smoke's density is nearly even, so the lit region is a column centred on the beam and tapering (see w60 at 18 s, and the cross-shaped arm in crop w20-14-mid.png). Each block is DUST or else flat ION[3]/ION[2] at single-block grain (plume.rs:709-714). That is two far-apart hues at one-block grain, not "dithered a step either way". The smoke's own shade is thrown away in lit blocks.
6. **[minor] Edge band.** The quarter-opacity edge plus the +0.2 top lift make a band 15-20 px wide, even all round the silhouette (w6 end frames at 25-26 s). It reads as an outline around a lozenge.

What works: the blocks are on the 2 m grid, the debris chunks have ragged edges, all light goes through `fx::emit`, and the beam's light fades smoothly after switch-off (blue pixels go 3374 → 226 over 0.6 s).

### Challenge
Let the smoke carry the light the way it carries its dust. The Plume already advects a `glow` field (plume.rs:219, 368). Pour the beam's light into the cells the beam crosses, weighted by their density, and let it advect and decay. The lit smoke then streams out along the lobes' own currents and takes the smoke's shape rather than the beam's: Benjamin's "flashlight through smoke", not a halo. Do the same with the mottle: seed `lump` with several octaves at injection and draw the DUST step from it, not from a world hash. Then everything the plume shows moves with it, which is what he praised.

### What I'd need to see
- A 0.1 s film of the 60 m beam from 1 to 8 s (how long the disc lasts and how it breaks).
- Single-frame captures (0.02 s) of 20.2-20.6 s and of the 14.4 s event, to see each one's rise.
- The same end film at 20 m and 60 m.

### Confidence
High on 1, 3 and 4 (pixel counts and code paths agree). Medium on 2 (one frame). Medium on 5 (a judgement against the 9 Dec ruling).

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-ion5\
