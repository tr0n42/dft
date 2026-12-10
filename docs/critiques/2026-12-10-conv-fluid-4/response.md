# Response: the conventional charge's cloud as a fluid, round four (10 Dec)

Accuracy rework, cinematic pass with changes, art rework. All three found the same first fault: the cloud held opaque, then went in about 8 s. Changes in the commit after 646715a; films out/retro/r5-1kt-e.png and r5-100t-e.png.

## Accepted
- **The ending** (accuracy 1, cinematic 1, art 3): a blast's cloud no longer multiplies its fade into a density that sat past opaque in its cores. The fade now caps its opacity (whole, three quarters, half) and cuts holes from its thin parts in (density normalised, so edges go first and cores last, broken by its carried texture). The envelope's tail is longer (0.75 of the life plus 15 s, from 0.45), so it thins from about 20 s. At 1 kt it now goes over 32 to 50 s instead of 45 to 53 s; at 100 t over 32 to 45 s.
- **Fine dust weightless** (accuracy 2): the cloud's gas carries no grit weight (`feed`'s settle 0). Dirt rain still falls as laden knots.
- **The stem's drive** (accuracy 2, cinematic 2 and 4, art 1 and 6): the forced updraft along the whole axis is gone. It is now the blast's inflow dying over about 10 s, plus the thermal's wake: air drawn up behind the cap at 1.6 times its speed, dying over three cap radii below it. A starting plume's head moves at about 0.6 of the flow behind it (Turner 1962), and Hill's vortex is closed underneath, so at the cap's own speed the stem never reached it. Dust leaves the crater, as gas and as knots, only while the inflow lasts (12 s), so no lump piles up on the crater. At 100 t the stem now joins the cap through 14 s.
- **Shading** (art 1, blocking): at most one step lighter and two darker than its tone, so the texture always moves the index; it looks over itself by the cloud's own size (grid extent / 1500 m, at least 1) rather than fixed metres.
- **One ladder** (art 2): soot and dust on DUST's light steps then SOOT's, the dust's share moving the index up to four steps; no more block-by-block choice between palettes 70 to 90 levels apart.
- **`smoke_lean` on the body** (cinematic 3, art 5): the vortex's centre moves to its strong side by 0.15 of its radius times the lean, its axis leans 0.06 rad times the lean, and its starting knots spread further on that side. At the real end (0.1) that is barely there; today (1) a visible list; at the movie end (2) a cap that rolls over.
- **Hot knots** (art 7): no FIRE multiplier in a blast's cloud; its fire stays on FIRE's own steps.
- **Documents** (accuracy 4): explosion-rules.md now says the ~30 s cloud is the game's choice and cites the real one. spectacle-lever.md already says today's life is not the real anchor; that stays until Benjamin sets one.

- **Second bubble** (cinematic challenge): taken. A smaller thermal rises up the stem at a per-shot time (8 to 15 s), off the axis to a per-shot side, its knots riding an updraft that travels with it at twice the cap's speed. At 1 kt it keeps the stem drawn up into the cap through about 30 s (out/retro/r5-1kt-f.png); at 100 t it is a smaller ball climbing the stem at 22 to 28 s (r5-100t-f.png). It does not yet visibly break through the crown.

## Rejected
- None.

## Deferred
- **How long it lasts at the real end** (accuracy 1 and its challenge; cinematic's `smoke_life` 1.8): a real cloud stands for minutes. The challenge (freeze an aged cloud once its rise slows, then Richardson spreading, Stokes settling, no timer; the grid following the cap; no 60 s drop) is the right design and is written in HANDOFF.md. It changes how long every blast's cloud stays, painted ones too at lever 0, so it is Benjamin's call.
- **The rig's air** (accuracy 3): his 9 Dec ruling, and his call.
- **20 Hz picture** (art 4): the cloud is painted when the fluid steps (20 a second), shifted by whole blocks between. Painting every frame roughly doubles its cost (paint ~5 ms a frame at 10 kt); the art critic also asked for a 60 fps capture to confirm it in play. With the bench at 28 fps at 10 kt, deferred to the move of the painter onto the GPU.
- **Same arc at every yield** (cinematic 5), **round early ball** (cinematic 6), **value contrast** (cinematic 7), **clutter at the foot** (cinematic 9), **possible pop at the fireball hand-off** (art 8): next round.
- **A light pass from above** (art challenge): worth building; written in HANDOFF.md.
- **Lever parts** (`smoke_black`, `smoke_throw`, `smoke_roll`, `dirt_rain`): with the lever pass for the cloud.
- **Speed** (cinematic 8): 28 fps at its worst second at 10 kt close in; written as the trial's open cost.
