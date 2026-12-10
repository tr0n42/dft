# Response: the conventional charge's cloud as a fluid, round five (10 Dec)

All three asked for rework. Changes in 4ca7c44; films out/retro/r8-1kt.png, r8-100t.png, r8-fade.gif (frames in r8-fade-frames/).

## Accepted
- **The pops** (cinematic 1, art 1; both blocking): two causes, both fixed. (1) The fade capped opacity in quarter steps for the whole cloud at once; it is now folded into each block's opacity before the per-block dither, so it thins block by block. (2) Knots were handed to the gas all at once; a blast cloud's knot now hands itself over across its last 2 s as a body (`Knot::handed`, `HAND_S`). Measured on r8-fade-frames (x 380-1020, y 60-640, one colour mask, every quarter second from 20 to 56 s): the cloud never changes by more than 4% between frames; it peaks at 28 s and thins steadily to about 50 s.
- **The underside lit from below** (art 2) and **the art critic's challenge**: taken. Dust now picks the palette (DUST or SOOT, dithered where they mix) and the sky light picks the step, from that palette's lit end; dust starts two steps down DUST's ladder. The underside is now darker than the lit top (r8-1kt-frames/shot-022.00.png).
- **Wake and second thermal with no heat** (accuracy 3): on the lever as a new part, `smoke_wake`, read through `unreal` (none at the real end, today's at 0.35, twice at the movie end). At lever 0 the stem is no longer drawn into the cap after the inflow dies, as Hill's own flow gives.

- **Sky light snaps to a grid axis; ignores rock** (art 5): fixed in the next commit. The light is carried along the true up, cells taken in order from the top, each lit between the already-lit cells one step up; rock cells stop it. Filmed 45 degrees round the planet (out/retro/r9-45deg.png): lit along its own up.

- **Two smooth balloons, no billows** (cinematic 2, art 3): fixed in bf26b90. The cap is 150 smaller knots that grow less (from 90), and each block is shaded by the knot it is deepest inside: lighter on that knot's top, darker under it, over SOOT's whole ladder (one step either way didn't show: SOOT spans about 28 levels). It reads as a cauliflower cap (out/retro/r12-1kt.png; before and after at 14 s: out/retro/billows-before-after.png). Knots cost about 1 ms a frame more at 10 kt.

## Deferred
- **The cloud's life and its mass at lever 0** (accuracy 1 and 2, both blocking, and its challenge: conserve the fluid's mass, settle the rock dust at its fall speed onto the ground, draw opacity from column density, with no timed fades): this is the design for the cloud's ending. It makes every cloud last minutes at the real end and changes `smoke_life` from a timer into a rate. That is Benjamin's call; it also costs the fluid's work for minutes, not one, which needs the painter on the GPU first. Written in HANDOFF.md. Note for him: knots dropping their rock in mid-air (`load` decaying) runs against his 9 Dec mass ruling.
- **Same picture at every yield** (cinematic 2): next round, with the debris challenge below.
- **No beats after 5 s; side throws unseen at 1 kt** (cinematic 3): next round.
- **Lever 1 heads towards a nuclear look** (cinematic 4) and its parts (`cloud_fire`, `cloud_black`, `cloud_shred`, `side_throw`, `smoke_lean`'s anchor at 4): with the lever pass for the cloud.
- **Cost** (cinematic 5): re-measured on 233b009 while three critics ran on the same machine: 25.9 ms against 10.3 painted; not a clean figure. The move of the painter to the GPU is the fix.
- **20 Hz steps** (cinematic 6), **life barely grows with yield** (cinematic 7, defers to science), **stem foot reads as a hill** (cinematic 8), **glass-cone stem** (art 4): next round.
- **Red rash at lever 1** (art 6), **crater-dust slab** (art 7), **two shading models** (art 8: the ion's is signed off; to be unified when the ion's is next touched).
- **Debris tearing the cloud** (cinematic challenge): wanted. A blast's thrown rock lives in the sim's moving cells; nothing hands the screen a list of it yet (the ion's chunks are its own). Written in HANDOFF.md.
- **THERMAL_SHARE and afterburn** (accuracy 4): Halifax 2.9 kt reached 3.6 km against the model's 2.8; a share near 1 gives 3.8 km. It changes every conventional cloud's height (painted too), so it goes to Benjamin with the source.
- **The rise and the fade-out assume different air** (accuracy 5): inside his ruling; noted.

## Rejected
- None.
