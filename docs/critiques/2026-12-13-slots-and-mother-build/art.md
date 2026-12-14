## Art critic: cutters as slots (stages 2-5) and the mother swarm's second pass

**Verdict:** rework. The mother swarm's band, the main new drawing here, has anti-aliased blocks that sit off the grid at every zoom past 0.25 m a pixel. Several of the new beats also break written rules: rigid arms, spinning wreck sprites, and a private flash light.

**Grade:** invented device. Spectacle leads on the machines and how they behave, and science leads on the ground. How everything is drawn is mine to judge: blocks, palettes, light and motion.

What works: slot cutters at 0.1 m/px are crisp quarter-metre cells (crit-slots/work-frames/shot-002.00 at 830,358: pure flat values, no blending). The band takes its colours from the Metal steps, and its eyes give light through `fx::emit`, capped at 48.

### Findings
1. [blocking] **The band's blocks are anti-aliased and off the grid.** In flinch-frames/shot-025.00 (eye at 804,362) the eye has a 2x2 core of (78,226,131), edge pixels of (85,174,125) and (87,138,121), and corners partway to the sky colour: partial coverage, so soft edges. The ground in the same frame is hard-edged. The cause is in swarmview.rs:531-534. The comment says "Snapped to the world's grain", but `p` comes from the arc position without rounding, and `half_px` is a fraction (4 m blocks are 2.67 px at 1.5 m/px). Bevy's default 4x MSAA then blends the edges. **Fix:** snap each block to the world grid in world x,y (floor to `g`) and give it a whole number of pixels.
2. [major] **The blast flash on the band is a second, private light.** swarmview.rs:437 and 493 push the band's metal step up to Bone using their own falloff (3x reach, 0.4 s decay), and line 522 adds the light pass's light on top. Result: at 0.4 s after the 10 kt blast the band is cream (229,231,210). That is twice as bright as the palette's lightest step (about 0.46, or 117) and competes with the fireball core (§7 "One focus"). **Fix:** take the flash out of the step and let the light field alone light the band.
3. [major] **The hand-over arms reach out as rigid rods.** machines.rs:1003 blends toward a straight line from root to cutter and multiplies the sway by (1−g). In work-frames 1.5, 4 and 10 s the long arms are 8-10 straight blocks ending in a lamp, which breaks §3 "no long straight rigid bars" (10 Nov ruling). **Fix:** keep at least half the sway and add a sag of 1-2 blocks at mid-length, so the arm reads as sinew.
4. [major] **Storage wreck pieces tumble as rotated sprites.** storage.rs:661 gives them a spin of up to ±1.5 rad/s, ten times the F9 drop's. Rotated blocks are off the grid (immolate-frames/shot-025.00 at 410,400), and both "never spin" and the 4 Dec "sprites that rotate" ruling apply. **Fix:** at most about 0.15 rad/s, or break the pieces into grid cells as they fall.
5. [major] **The band is drawn over the smoke.** At immolate 25 s and 45 s the re-formed band crosses the grey cloud with every block opaque and the eyes bright. The smoke neither hides nor dims it, so it reads as pasted on top (§4). **Fix:** dim or hide band blocks by the smoke's density at that spot.
6. [major] **The flinch dissolves the band into speckle instead of fragments.** The per-cell jitter `j1*0.3*push` (swarmview.rs:481) scatters each cell on its own. At flinch 1.6 s and 4 s the band is an even spray with no gaps; a gap shows only at 8 s. That breaks §7 "One body" and Benjamin's "break apart". **Fix:** jitter at most 0.05 of the push, so fragments stay solid with clear gaps between them.
7. [major] **The band is twice as coarse as the ground.** swarmview.rs:309 sets a floor of 2x the grid for anything past 0.5 m/px. At 1.5 m/px that is 4 m blocks (2.67 px) next to ground resolved at 1 px. **Fix:** keep the floor only at whole-planet zoom.
8. [minor] **Hard-coded colours and a one-frame light.** The hot eye blends smoothly toward a fixed (1, 0.35, 0.1) (drones.rs:1339). The death beat uses fixed colours (1305), and its `emit` fires for one frame only (1300-1307: `retain` returns false), which breaks rule 11. `darker()` at 0.4 (472) and the 0.4 tint on haulers behind the swarm replace palette steps. **Fix:** use FIRE steps, `Metal::Dark` and `look::envelope`.
9. [minor] **Unexplained square tiles.** In the immolation, squares of mixed stockpile colours, about 20 px (30 m), hard-edged, appear by 3 s and are still in place at 90 s (frame 12 at 460,240 and 555,55). If they are the fallen stockpile, they read as crates, not a spill.
10. [minor, shared with cinematic] **Cutters queue at the face.** work2/snap-2 shows them in one evenly spaced row along the face, against the 13 Dec "neither a tidy queue". The same picture has 1,265 pure-white pixels at the face with no blast going off.

### Challenge
Paint the band the other way round. Walk the world-grid cells on screen, and for each cell work back to the band's coordinates (along it, across it), subtract the flinch push there, and read the density. Every block then sits on the grid with whole pixels, so findings 1 and 7 go away. The push becomes a moving field, so fragments stay solid with real gaps (finding 6). The same per-cell pass can read the smoke's density, so the band sits inside its smoke (finding 5). The cost is capped by the cells on screen, not by the band's length.

### What I'd need to see
- Every frame (60 fps, 3 s) of the flinch and of a slot death at 0.1 m/px: pops, and whether the cutter vanishes before its sparks.
- A feeding stream at 0.2-0.5 m/px (not shown in any film).
- The band at 0.2 m/px with members drawn as cutters, and the change-over at 0.25 m/px.
- Flown cutters at the work2 place, to compare the white at the face.
- What the square tiles are.

### Confidence
High on 1-4 and 7, which rest on pixel values and code lines. Medium on 5-6, which rest on stills, not motion. Low on 9-10.
