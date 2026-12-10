## Cinematic critic: buried charge and fissure dust as fluid smoke

**Verdict:** rework. The fluid gives both kinds their best aftermath frames so far. But on the buried charge it loses the first two seconds, and it sets a dead pillow of dust beside the living column. On the fissure it removes the one point the eye should go to.

**Grade:** The buried charge is **real**, so physics rules at lever 0 and my spectacle only goes on the lever. The fissure is an **invented device**, so I lead on what the device does: how its cracks fire and its dart's breath. The ground's dust follows science. Where the fluid changes the show at the same lever (0.35), that is a regression, not a physics question.

What works: from 12 to 20 s the buried column curls over like a breaking wave and tears into streaks (bur-1-gif-frames 012.00 to 020.00). At 14 s the fissure's bank breaks into ragged rising wisps (fis-1 14 s). Both are alive in the way Benjamin praised on 9 Dec.

### Findings
1. [blocking] **The buried blast's first second falls flat.** I measured full frames at 1.5 m a pixel, crop x 480-880.
   - At 1 s the painted column is about 86 px (130 m) tall and the fluid column about 46 px (70 m).
   - At 2 s the painted column is about 127 px (190 m) and the fluid one about 53 px (80 m).
   - In the fluid version the dome's burst reads as a flat grey bar about 160 m by 60 m (bur-fluid-frames 001.00, 002.00).
   - The column only reaches its full height (about 150 m) at around 10-12 s (bur-1-gif-frames 010.00).
   - This breaks "fast in, slow out: full size quickly" (docs/explosion-rules.md:261). The cracking dome's `Jets` can't be seen at all: they are poured at their foot (cine.rs, the `Jets` change) and swallowed by the fluid.
   - Fix: the burst's boil and the jets should leave the mouth at the speed the painted version showed, so the column is at least 150 m tall by 2 s. The fluid's `drag: 0.9` (dustplume.rs:106) is my first suspect for what kills the pour's speed.
2. [major] **Two bodies, one of them dead.**
   - At 0.75-1.25 s, pale rounded rectangles with straight vertical sides flank the column (out/critic-tmp/cinematic-buried-fissure/zoomlobe.png). They are drawn in coarse steps about 5-6 px (about 8 m) across, beside the column's 1-pixel texture.
   - From 2 to 16 s the right lobe is a single-tone oval that barely changes shape while the column churns beside it (zoom1.png).
   - At 22-30 s it erodes into flat, hard-edged patches like felt cut-outs.
   - It floats over the slope; it never runs down it.
   - By its look this is flow.rs's surge under `fluid`: one tone at `pal.at(0.45+…)`, a hard cut at dv<0.14, opacity in three steps (flow.rs, the fluid branch in `draw`).
   - Benjamin, 10 Dec: nothing may read as a separate body over the fluid. This is a second fluid that doesn't match the first. It also breaks "one body" (docs/art-style.md:109).
3. [major] **The fissure has no focus and no identity.**
   - At 6 s its dust is one even bank about 480 m long and 39 m tall (12:1), with a top that varies by only about ±6 m.
   - It reads as a generic air-blast dust wall, not "a fan of fissures fired from the dart outward" (docs/destructive-toybox.md:63).
   - The hot gas from the dart's hole is poured in (fissure.rs, `pour_hot` at the mouth) but can't be seen. At 5.5-7 s the bank over the hole (x≈640) stands no higher than anywhere else.
   - The painted version at least had the ember column as a point to look at; the fluid bank buries it. This breaks "one focus" (art-style.md:107).
4. [major] **The fissure's aftermath is cut short.** At 14 s there is a dense cloud about 500 m wide; at 20 s nothing is in the air (fis-1 14 s and 20 s). The fissure's slump and scar last, but its smoke doesn't stay with them. This breaks follow-through and consequence (art-style.md:111-115).
5. [minor] **Variety is not shown.** There is one yield and one depth per kind, so I can't judge whether a deeper charge or a longer fissure looks different or just bigger.

### Spectacle lever
- **Push `smoke_life` toward 1 for these kinds.** At 0.35 the fissure's cloud is gone by about 18 s; at 1 it should hang about 1.8x as long, until the slump has settled.
- **Wire `surge_reach`** (item 4, spectacle-lever.md:78). At 1 the surge rolls 1.5x as far, hugging and running down the slope, with each side reaching its own distance.
- **New, `burst_punch`** (buried): the speed of the boil out of the burst crater. At 1 it is 2x, so the column punches to full height inside 1.5 s, with three or four hot jets out-running it.
- **New, `fissure_spouts`** (the device): each stretch of crack spouts its own jet as the detonation passes, with gaps between. At 0 they are even; at 1 their heights run from 0.5x to 2.5x, out of step, so the bank becomes a row of geysers running outward.
- **New, `dart_breath`:** the height of the hot jet out of the dart's hole. At 0.35 it should clear the bank by 2x; at 1 by 5x, as a tall column at the fan's root.

### Challenge
Fold the surge into the one dust fluid as heavy dust: pour it with `load` > 0 (the `Source` field exists and is set to 0 in dustplume.rs:97), so dust-laden gas sinks while hot gas rises. One fluid then does both jobs. The boil rises and curls, the surge slumps and runs downhill along the ground, and they mix where they meet. That removes the two-body seam for good and gives the base surge a real gravity current, a more striking look than a drifting pillow. It also means each new kind's surge comes free with the fluid.

### What I'd need to see
- Still frames of the buried fluid shot from 4 s on: bur-fluid-frames 004.00 to 040.00 are 1×1 black images, so I judged the late beats from the GIF run.
- The fissure from 5.0 to 6.0 s at 0.05 s, to see whether the dust follows the detonation front.
- The fissure from 14 to 20 s at 0.5 s, to see how it ends.
- Each kind at two depths or reaches.

### Confidence
Medium-high on the buried charge: the measurements come from full frames, and the GIF and the stills agree. Medium on the fissure: its frames are 0.3-6 s apart, and which code draws the lobes is my reading of the diff.

Files: C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-buried-fissure\ (zoom0.png, zoom1.png, zoomlobe.png, cmp.png, fis-1-a.png, fis-1-b.png)
