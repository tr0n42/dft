# Response: the smoke module, second build round (12 Dec 2026)

Verdicts: accuracy pass with changes, cinematic pass with changes, art
rework, performance pass with changes. Films after the fixes:
out/crit12/r4-two-1kt.png, out/crit12/r4-sea.png (and r4.png, crops at 12
and 30 s with the sea strip). All changes uncommitted at the time of
writing (see HANDOFF).

## Accuracy

1. Shove energy (major): **accepted.** The lever now lengthens the front's
   wind at its real speed (energy as the lever, not its cube), capped at 10
   times; the anchor's movie end is 10 (was 30); data/tune.toml sets
   `spectacle_smoke_shove` 1.0, the same displacement Benjamin approved
   (about ten times real). At most a third of the blast's energy as wind by
   the critic's own figures (1-3% at real). Not yet in
   docs/spectacle-lever.md: deferred to the dev-log update.
2. Spray band over the sea (major): **accepted.** No dust or spray from a
   front over water or ice (ground_dust checked at each front source);
   `smoke_water_k` back to 1, so the fireball's cloud over water has its
   full mass. Filmed: r4-sea.png, no band.
3. Opacity and fall speed describe different grains (major): **accepted.**
   The x1.5 for powder removed; two sizes: fines (the DUST slot, a few µm,
   `smoke_dust_k`, falling a three-thousandth as fast) and grit (slot 37,
   20 m²/kg, falling at `smoke_settle`); `smoke_fines` 0.35 of a blast's
   dust. Filmed out/crit12/r6.png: clouds keep their dust aloft.
4. Plant soot 30 times too much (major): **accepted.** 0.0015 a plant cell,
   at most a twentieth.
5. Drawn depth against dilution (major): **deferred** to the cloud-height
   ledger (the entrainment α 0.1 was set toward Glasstone's rise; using 0.25
   needs the missing rise found first, the critic's own condition).
6. Pressure convergence (major): **accepted as found; the cause measured,
   the fix deferred.** New switch DFT_SMOKERESID: the divergence left after
   the projection, read back as RMS and max over the finest level, 1 kt at
   8 s. RMS (1/s over dt): before the solve 0.77-0.91; after it, 1 V-cycle
   0.81-0.91, 2: 0.79-0.91, 4: 0.78-0.89, 2 with the old separate bottom
   levels 0.82-0.91. The max (47-98) is the same before and after. So the
   projection removes almost nothing, at any cycle count, with the new
   bottom or the old: not convergence but mismatched operators. The
   divergence and the gradient are central differences over two cells (a
   collocated grid), the Laplacian solved is the compact five-point one, so
   the solve settles its own sum and the velocity keeps its divergence.
   **Fixed the same afternoon:** the divergence on faces, and the smoke's
   fluxes carried by face speeds less the pressure difference across each
   face (smoke.wgsl `face_star`, `face_proj`, `facediv`). RMS after the
   solve, same scene: 1 V-cycle 0.011-0.015, 2: 0.003-0.006, 4:
   0.002-0.005 (from 0.77-0.89 before the solve): about 200 times at 2,
   which stays. The bottom dispatch is shown to run: its results matched
   the separate levels. Filmed: out/crit12/r5.png.
7. Steam by substring (minor): **accepted.** Exact names water, ice, steam.
8. Clouds at 40-47% of Glasstone (minor): **carried over**, the ledger's
   open item.
Challenge (reaction from the second fireball's inflow at spectacle 0):
**deferred** to Benjamin: he approved the reaction as it is (12 Dec, "the
interactions are pretty much exactly what I'd envisioned"); the shove stays
on the lever, real at 0 and 0.35.

## Cinematic

1. Opaque clouds lost their inner life (major): **accepted** (with art 3).
   Sky light now dims through the smoke by the same optical depth the
   drawing uses, so tops are lit and undersides dark; rims step down through
   the quarter opacities under `smoke_rim_c`. Filmed r4.
2. 60 s cuts the 1 Mt short (major): **left for Benjamin** (his rule, given
   on 1 kt clouds). The lever's `smoke_life` does nothing here because his
   rule caps life at 60 s; that stays until he says otherwise.
3. Forest burst should read as burning (major): **rejected at the real
   end** (accuracy 4: about 1% soot is real), **deferred** as a lever part
   `smoke_material` above 0.35.
4. Fade static on black (minor): **accepted** with art 4 (rolls carried with
   the smoke).
5. Interaction film unreadable (minor): **deferred**; a 2 m/px film of a
   1 kt cloud with a 100 kt 1-2 km off is next.
Lever ideas `smoke_underlight`, `smoke_stem`: **deferred**, written down.

## Art

1. Colours the screen never shows (blocking): **accepted.** Dust takes the
   ground's colour as drawn (`dft_sim::render::colour_at`, the body's
   palette and depth shading), greyed halfway toward its own brightness and
   a fifth toward pale grey (`smoke_dust_grey`), snapped to a ramp of at
   most 8 ground colours per run, picked per patch (second nearest in
   ragged patches where it is a mix); no per-channel rounding. Filmed r4:
   tan, grey and slate.
2. Fireball and cloud two effects (blocking): **accepted.** Filmed every
   0.5 s from 12 s on the 100 kt (out/crit12/r6-100kt-handover.png): the
   module's cloud was a smaller pale dome near the ground while the drawn
   fireball broke up high over it. Now, while the fireball is drawn, the
   air is dragged along with it (its place, size and rise:
   `fireball_now`, `smoke_hold_take` 0.15), so at 12 s the cloud stands
   where the fireball was, as big, and grows into a stem and cap by 30 s
   (r8-100kt-handover.png). (Holding heat there too blew the smoke into a
   shell round it: r7, not kept.) The nuclear source also carries a little
   soot. Also found: dust off lava pools was fire orange; molten ground now
   gives dark rock's dust.
3. Flat cut-outs, no light (major): **accepted** (see cinematic 1).
4. Dither fixed to the world (major): **accepted.** Both rolls are keyed to
   blocks of the carried grain.
5. Lavender seam at the ground (minor): **deferred.** Thinned this morning
   (1-2 cells); what is left is the haze over the half drawn behind the
   tiles.
6. Steam near-white for 45 s (minor): **accepted.** A step down once cool.
7. Rope-like curl (minor): **noted**, watching with the shove at 1.
Challenge (a stepped ground-dust ramp per body): **accepted** in the form of
1 above (built from the colours dust actually comes off).

## Performance

1. Light every fourth frame broken with several grids (major): **accepted.**
   Each grid counts its own frames.
2. Drawing doubled and untimed (major): **accepted, measured.** The
   palette's mean is a uniform now. DFT_GPUDIAG (Bevy's render diagnostics,
   the card's time per pass) with and without DFT_SMOKENODRAW, two 1 kt
   clouds at 20 s, 1280 x 720: the 2D transparent pass 0.053-0.055 ms with
   the smoke drawn, 0.033-0.055 without: the smoke's two halves about 0.02
   ms. The challenge (colour per screen block) **deferred**: at four times
   the pixels it would still be under 0.1 ms.
3. No "after" on the bench (major): **accepted.** Run as tag v2g (the ten
   "Mt" scenes, smoke on, after every change of this round): all 59.6-59.9
   fps at their worst second, 0 refreshes missed, worst frame 17.4-17.6 ms
   in every scene ("10Mt close" 31.1 -> 17.6). Main-thread p95 6.9-13.5 ms.
4. Grids without limit (major): **accepted.** At most 6 (`GRIDS_MOST`); past
   that the two with the smallest joint box merge. Unit test extended.
5. Second V-cycle buys little (major): **it did, at any count** (the
   operators, accuracy 6). With the face projection the second cycle cuts
   the leftover divergence three times more than one; kept at 2.
6. Main-thread costs (minor): **deferred** (cluster pair search, ground_dust
   walks under the mirror lock: cache per cell and claim).
7. Bottom's 0.00 ms (minor): **checked**: with it on and off the residuals
   match (accuracy 6) and the films match, so it runs.
