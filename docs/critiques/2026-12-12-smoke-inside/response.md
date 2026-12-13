# Response: the smoke drawn inside, frame to frame; lightning and its light (12 Dec 2026)

Verdicts: accuracy pass with changes, cinematic pass with changes, performance
pass with changes, art rework. All four found the pulsing gone (measured
independently). Changes after the round in the commit following d6c682b;
films out/seq/r4-*, out/quiet/tau-compare.png (top shade range 40, bottom 150;
80 kept).

## Art
1. Beam light a fatter copy of the beam (blocking): **accepted**, by the
   challenge. The segment-glow uniform is gone. Lights are sources of kind 3
   in the step: the `light` pass lights each cell by distance and by the
   smoke's own optical depth on the way (12 looks), into slot 36 (the dead
   NEAR slot). Thick smoke is lit only on the faces that see the light. The
   drawing tints toward the ion colour by that amount, at most 0.85, never
   past it. Filmed out/seq/r4-ion: no tube.
2. Lightning light a straight white bar, outliving the bolt (blocking):
   **accepted**. Along up to ten stretches of the bolt's own path, only while
   it is drawn, tinted, never clipped to white. out/seq/r4-look.png (top
   left): the lit face of the cloud nearest the bolt.
3. Soft discs (major): **accepted**. A rim's opacity is broken by the
   carried grain, in blocks and holes (alpha × (1 + 1.6·rim·g)).
4. Flat silhouettes (major): **accepted** with cinematic 1. Shading is by
   the optical depth above each point on a logarithm over `smoke_shade_tau`
   (80), not 1 − light^0.35, which was flat wherever light was about 0.
   r4-3mt shows a lit top over a darker body. The ion cannon's sooty cloud is
   still nearly one dark tone inside (tau-compare.png). **Open.**
5. Terraces inside (major): **partly**. The lit rind's hard inner edge came
   from the light's thin skin; it is gone with 4. The 3 Mt's terraces are
   not separately traced. **Open:** the critic's per-grid test.
6. Two drawing styles at the hand-over (major): **partly**. Smoke hotter than
   about 800 K now glows in fire's dull steps by its own heat
   (`smoke_heat_glow`). In r4-early the fluid's gas under the fireball is
   already cooler than that, so the hand-over still reads as the fireball
   breaking up over a grey ball. **Open**, with cinematic 2.
7. Light per pixel, not through the shared engine (minor): **accepted** in
   part. It is now worked out per cell in the step. Not through fx::emit:
   the bolts still call fx::emit for the world.
8. Uneven pacing in the 3 Mt (minor): **noted**. Capture timing; the bench
   frames are even.

## Cinematic
1. The 3 Mt cap a flat cut-out (major): **accepted**, see art 4.
2. Weather-balloon hand-over (major): **partly**, see art 6. The challenge
   (draw the fluid cloud from its first frame, coloured by its own heat) is
   taken as the next step. The fluid's gas is cooler than the drawn
   fireball, so it needs the hold source's heat first.
3. Bolt light a ruler line that blows out (major): **accepted**, see art 2.
   Its reach is 120 m (was 35).
4. Beam lights the smoke grey, not ion blue (major): **accepted**. A tint
   toward ION's 0.3 step, not an added light clipped near white.
5. Opacity rule in docs/art-style.md (minor): **accepted**. The taste entry
   (12 Dec, "striation") rules. The written rule still needs the smoke
   exception added to art-style.md. **Open** (Benjamin's own words to quote).
6. Colour hint gone (minor): **deferred** to Benjamin (`smoke_colour` 0.12,
   his ruling; F1 > tuning).
Lever ideas smoke_relief, smoke_heat_glow, arc_glow, ion_smoke_tint:
`smoke_shade_tau`, `smoke_heat_glow`, `smoke_lit` are tunes now; not yet
anchored on the lever.

## Accuracy
1. Bolt glow off its channel (major): **accepted**, see art 2.
2. Colour by mass, opacity by extinction (major): **accepted**. Each kind's
   share is its extinction (8700·soot, kd·dust + 20·grit, 1500·steam).
3. thick_at by mass at one figure (major): **accepted**. The coarse map holds
   the extinction a metre, each kind's own; thick_at takes it through
   `smoke_thick_m`.
4. Thin layers missed by the two-cell light march (minor): **deferred**:
   box filtering doubles the pass's cost back.
5. One light figure for every kind; units (minor): **accepted**. Soot counts
   three times over in the light that gets through. Comment fixed (no units).
6. Light comment claims density (minor): **accepted**. The lights now pass
   through the smoke.
7. Steam's 1500 m²/kg (minor): **deferred**, a tune once Benjamin judges
   steam.
8. Nuclear cloud's brown at spectacle 0 (minor): **left for Benjamin**: his
   "grayscale" ruling (12 Dec) is the art call.

## Performance
1. Fine-mask upload 9× bigger, copied float by float (major): **accepted** in
   part. It is uploaded from the floats' own bytes, with no copy. The sparse
   table and staggered jobs are **deferred**. The challenge (the tiles' own
   coverage) is **noted** for the same step.
2. No evidence under load (major): **accepted**. Stress scenes tag
   v4-inside: salvo 8x1kt 59.9 fps low (one 23 ms frame); salvo 8x1kt movie,
   3x1Mt, 10x100kt in 1s, 3 ion 5s apart: 0 missed, worst 17.4-17.6 ms.
   salvo 6x10kt buried: one 509 ms frame. Main and render threads were both
   under 4 ms that second, so the stall was outside the game's work. Two
   reruns (v4-inside-b): 0 missed, worst 17.4-17.6. Every scene still had
   one grid. **Open:** a scene with grids far apart.
3. Drawing cost per pixel (minor): **noted**. Lights are no longer per pixel.
   A full-screen cloud is not yet timed.
4. coarse_map every frame; dead NEAR slot (minor): **accepted**. The map is
   made only on read frames, and slot 36 holds the lights.
5. thick_at in loops (minor): **deferred** (a per-frame snapshot).
6. Ion films no longer repeatable (minor): **noted**. Drawing only; replays
   unaffected.
7. Pop metric loose (minor): **accepted**. The numbers are treated as
   indicative; the spikes traced were ground tiles and debris.
8. Failed read blocks a grid for good (minor): **accepted**. Done is set
   either way.
