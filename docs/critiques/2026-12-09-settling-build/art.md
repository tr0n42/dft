## Art critic: settling of loose rubble (talus slides, grain stop rule, slide dust)

**Verdict:** rework. The slide dust is drawn with the old one-square particle path (`fx::dust_sized`), not the shared puff and flow painters. In the films it shows as coarse, flat, see-through tiles lying over solid rock.

**Grade:** this is shared by every kind; for the real kinds slumping is real and measurable. Science says what is there (rubble slides, dust is raised). I lead on how it is drawn: blocks, palette steps, painters, motion, and the §7 readability rules. The slide angles and speeds belong to the accuracy critic.

### Findings
1. [blocking] **Slide dust bypasses the shared painter.** game/src/fx.rs:358-377 makes each puff a `Kind::Dust` Bit. fx.rs:492-498 draws that Bit as one square, growing to 5 times its size. `look::puff` (look.rs:282-319) is the painter for "a small puff of dust" (explosion-rules.md:269-272). Its own comment says it replaced exactly this: "(Each puff was one block as big as itself.)" (look.rs:285-286). So the slide dust goes without everything `look::puff` gives: ragged edges, lit from above, a step lighter on top and darker under, colour dithered by `patch`, opacity dithered per block, and being cut off by the ground. Fix: call `look::puff` with blocks from `fine_m`, a `DUST` step, the body's `up`, and the ground test as `under`.
2. [blocking] **Blocks far coarser than the ground and off its grid.**
   - The start size is `block = (2.0 * view.mpp).max(1.0)` (fx.rs:365), and a Bit grows to `max = 5.0 * size` (fx.rs:204).
   - At 1.5 m a pixel the ground's cell is `grid_m = ceil(1.5) = 2 m` (look.rs:116-118). The dust starts at 3 m (not a whole number of 2 m cells) and grows to 15 m.
   - In the crop of out/settle/after/kin-rod-shallow-frames/shot-010.00.png (x 120-420, y 330-560, enlarged 3 times), the tiles measure about 10-11 px, about 15 m, against ground cells of 1-2 px. The same spot at 7c870a4 (before/…/shot-010.00.png) has none.
   - Each Bit snaps to its own grid of size `p.size.round()` (fx.rs:495-498). That grid changes size as the Bit grows, which breaks rule 13 (a block size fixed for life, explosion-rules.md:333-336). Blocks should be `grid_m`, or `fine_m` capped at a puff's width.
3. [blocking] **Dust is drawn over solid rock.** The Bits sit at z 13.8 and nothing tests them against the ground (fx.rs:441-471: only sparks check `in_rock`).
   - out/settle/after/slide-close-frames/shot-006.30.png, crop x 440-800, y 420-620: 5-6 m translucent grey-brown squares lie on layered bedrock 20-60 m under the surface.
   - spire-close-frames/shot-030.00 to 031.00 (crop x 540-780, y 0-340): a wash of overlapping squares over the spire's rock face. The same frames with `DFT_NO_TALUS` (spire-close-off-frames) have none.
   - This breaks "effects take the ground's real shape" (art-style.md:57-58) and rule 8 (explosion-rules.md:278-282). Pass `under` (the mirror's material is not vacuum), as `puff` does.
4. [major] **One colour, no dither, wrong opacity steps, pops in.**
   - Every puff is exactly `DUST.at(0.35)` (fx.rs:366), with no dither a step either way (art-style.md:22-24).
   - Opacity is `0.4 * ceil(4f)/4`, which gives 0.4, 0.3, 0.2, 0.1 (fx.rs:496-497): not quarters, and the whole square steps at once, with no `alpha_dither`.
   - A puff appears at full strength in its first frame, with no `envelope` fade-in, and vanishes from 0.1 (rule 11, explosion-rules.md:313-320).
   - Where overlapping translucent squares stack, they read as a soft smudge, which is effectively a gradient (spire-seq crop).
5. [major] **The dust doesn't flow and doesn't read as one body with the slide.** It goes up from one toe point, spreading sideways both ways (fx.rs:201-204, rise up to 11 m/s), so it doesn't roll down and out along the slope. Rule 14 (explosion-rules.md:339-341) says dust on the ground flows (flow.rs), and §7 "One body" asks for the same (art-style.md:107-108). In rod-20-40.png, 20 to 40 s, I can find no slide that reads as a moving mass: the twin spires on the left keep their outline. What change there is shows as speckle plus a fog of tiles.
6. [minor] **Spawn offset assumes +y is up.** `y + 1.0` (fx.rs:375) is wrong away from the top of the body. Use `up_of(x, y)`.
7. [minor] **Rectangular dropouts of the ground blink in and out.** In slide-close at 6.4, 6.6 and 7.0 s, hard-edged rectangles of flat sky colour (about 40 m) replace the summit. At 8.0 s the summit comes back intact (crop x 600-800, y 140-400). spire-close shows a 42 m square at 31.0 s; colour count: 262 colours, mostly (169-171, 158, 140), and no ground in it. Stepped notches also appear in spire-close-off at 30.2 s, so this predates the change. Whether talus makes them more frequent is not shown. They break "nothing pops" and make the slides impossible to judge.

What works: the colour is at least a named `DUST` step, the lever part is named (`slide_dust`), and §7 is a sound addition to the style.

### Challenge
Don't draw slide dust as particles at all. Inject each slide into flow.rs, the base-surge fluid that already floods over and round terrain, as a dense dust source at the toe, moving with the slide's velocity down the slope. It would then:
- hug the ground, fill gaps and stop at rock by construction;
- use the same painter, palette, grain and dithering as the conventional and nuclear base surges, so a slide reads as the blast's own follow-through rather than a separate effect;
- turn a "slope letting go" into one rolling grey tongue, which is exactly what §7's "One body" and "Follow-through" ask for.

### What I'd need to see
- A 60 fps close-up (0.5 m a pixel) of a heap's surface at rest after the pour.rs stop-rule change, to check that grains stepping a cell sideways don't shimmer in place.
- slide-close at 7c870a4, so the rectangular dropouts can be told apart from this change.
- rod-20-40 with `DFT_HIDE` keeping only the slide dust, to see the slide dust on its own.

### Confidence
High on findings 1-4: they come straight from fx.rs/look.rs and are confirmed in crops under C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\art-settling\ (slide-006.30.png, kin-after-10-crop.png vs kin-before-10-crop.png, spire-seq.png vs spire-off-seq.png). Medium on finding 5. Low on whether finding 7 is caused by this change.
