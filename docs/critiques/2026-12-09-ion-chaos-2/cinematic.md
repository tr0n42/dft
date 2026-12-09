## Cinematic critic: ion cannon smoke, ejecta, beam light in smoke (build 55291c6)

**Verdict:** rework. The headline ask, blue light shining through the smoke like a flashlight, is not visible at any beam width, and the "chaos" shows only in the plume's outline.

**Grade:** real physics, never built. Physics sets how much vapour and rock come out and where the energy goes. I lead on what physics leaves open: how the plume, the debris and the beam's light read on screen, and the switch-off. Art decides how it is drawn.

### Findings
1. [blocking] **No beam light in the smoke at 6, 20 or 60 m.** I counted pixel colours.
   - **20 m, 18 s:** a box ±70 px (±140 m) round the beam inside the plume is 96% the two unlit dust tones (107,97,87) and (125,115,99). There is no blue step.
   - **60 m, 10 s:** smoke 40 to 120 m either side of the beam is the same two tones.
   - **6 m, 18 s:** the only lit patch sits at the mouth and is grey-white (182,177,172), not blue. It reads as fog, not a flashlight.
   - **Cause (ion.rs:535-545):** the lights have a radius of 3×beam width, which mostly falls under the sheath, itself a puff of 3×beam width (ion.rs:678). They are also capped at 0.32 linear and cut to quarter steps (ion.rs:404). They never escape the beam's own drawing, which is the "fatter beam" Benjamin ruled out.
   - **Fix:** lit smoke should reach about 4 to 6 beam widths, at least 60 m, in visibly blue ION steps.
2. [major] **The plume is one flat cut-out, so the chaos doesn't read.** The 3 to 5 jets are meant to leave "distinct leaning bodies with sky between them" (ion.rs:249-251). Every frame at every width shows one mass plus at most one low side lobe.
   - The shared field's opacity steps fuse anything that overlaps (ion.rs:411).
   - Inside, two tones cover about 96% of the cells. Light from above changes only a 2-cell rim (ion.rs:396-397), so there is no billow volume.
   - The inside barely moves: 5% of pixels change per 0.1 s and 22% per second (w6 field frames, 12.0 to 13.0 s). The noise pattern just slides upward (ion.rs:333, 389).
   - The 9 Dec ruling ("far more chaotic... all kinds of directions") is met by the outline only.
   - **Fix:** paint each jet's body apart once it is far enough from the column, and add rolling shapes 2 to 3 times faster than the drift.
3. [major] **Debris and smoke don't touch.** At 10 s (w6) about 25 streaks fly out, which is good sideways throw. But they are 1-2 px dotted lines that cross clear sky like fireworks. The hero chunks' smoke trails have a radius of about 0.06×r0, a few metres (ion.rs:245), so they fall mostly under the field's 0.3 threshold and show as dots. The plume's edge shows no fingers where chunks leave it. Extending the 9 Dec rulings (material out sideways; material caught up in the smoke), each hero chunk should drag a fat smoke finger, 3 to 5 grid cells wide, out of the plume. Real eruptions' rooster-tail jets are the principle.
4. [minor] **The switch-off has beats but no blackout.** The flare, exhale fireball, white-to-orange lining and late sideways spray are all there (end frames 21.0 to 25.0 s) and are good. But the smoke was never lit, so the strongest possible beat, the plume going dark when the beam cuts, can't happen. Nothing builds anticipation before the cut either (ruling 26 Nov: an end is a sequence).
5. [minor] **The width control barely changes the smoke.** At 22 s the dust area is 0.28 km² at 6 m, 0.34 at 20 m and 0.37 at 60 m. The 6 m and 20 m plumes are nearly the same shape. Only 60 m sits lower and broader. Ruling 9 Dec (levers): each control should visibly change the show.
6. [minor] **The 10 kt fireball's hot heart is gone at 5 s.** In smokecheck 5 s, crop x540-720 y260-440: 321 hot pixels before, 8 now, and 25 bright-yellow pixels before, 0 now. The frames at 20 s and 40 s are identical (0.05% of pixels differ). The look.rs diff only adds light, so capture timing may explain it: the matter readout shows 6.3 kt before and 6.2 kt now. Refilm before blaming the painter.
7. [minor, defers to art] **The lightning is a 1-block line,** 1 px at 2 m a pixel: a thin line. It is lit in about 23% of field frames (14 of 61), which is a good rate.

### Lever
- Push `ion_plume` toward 1, and `ion_arcs` too. `ion_arcs` exists in src/spectacle.rs:120 but is missing from the docs/spectacle-lever.md table.
- New parts to add:
  - **`ion_smoke_glow`:** at 0, a faint lit sleeve about 1 width past the sheath. At 1, the plume lit 6 widths out (at least 80 m), with the cap raised to 0.6, four ION steps.
  - **`ion_churn`:** at 0, today's drift. At 1, wander ×2.5, rolls 3× faster, jets torn off into separate bodies.
  - **`ion_blackout`:** at 0, the lit smoke fades over 1.2 s. At 1, three 0.1 s stutters of beam and smoke light, then the plume goes dark from top to bottom in step with PINCH_S.
  - **`ion_fingers`:** at 0, none. At 1, every hero chunk drags a smoke finger 5 cells wide.

### Challenge
Make the beam the plume's key light instead of "lit from above". For each field cell, add up the smoke density between it and the beam axis, then light it in ION steps by distance and that shadowing. Faces toward the beam go blue. Thick knots throw dark shadow fingers outward. The lit shape becomes the smoke's ragged shape, never a fatter beam, and it widens with the beam. This one change fixes findings 1, 2 and 4:
- it answers the flashlight ask;
- it gives every lump a lit side and a dark side, so its turmoil becomes readable;
- it makes the blackout at switch-off possible.

### What I'd need to see
- A 20 m film at lever 1 next to 0.35.
- The 10 kt check refilmed twice, at exactly the same game time.
- A field GIF at 20 m, to judge whether the jets separate.

### Confidence
Medium-high for findings 1 to 3: pixel counts plus the code paths. Low for finding 6: it could be a timing artefact.

Crops are in C:\Users\bkonen\Downloads\DarkForestTheory-source\out\critic-tmp\cinematic-ion2\:
- w6_18_base.png
- w60_10_base.png
- field_sheet.png
- end_sheet.png
- kt5.png
