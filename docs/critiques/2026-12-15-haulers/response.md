# Haulers, round two: response to the design-stage critics (15 Dec 2026)

The grade (invented device) puts how the hauler is drawn with the art
critic. It rejected B and D, advised against B and C (they reopen
Benjamin's cutters-only exception) and allowed A only at 1.2-1.4x. Its
Option E (same grain, about the same size, the storage ships' light and
dark, fewer and bigger organs) is built, with the cinematic critic's
three-blocks-an-organ, the accuracy critic's hold rules and the performance
critic's baking. Three options are offered to Benjamin, all as machine
numbers (`hauler.style`, `hauler.scale`), side by side in
out/hauler-options.png (hauler-options.bat):

- **1:** today's shape, the storage ships' light and dark (`style = 1`);
- **2:** the redesign (`style = 2`, the game's default now);
- **3:** the redesign with every organ but the hold 1.3x (`scale = 1.3`).

## Art

1. [blocking] Breaks apart when turned: **accepted.** The body (every style)
   is baked at the 16 turns and both facings and welded, the cutters' way
   (`bake_hauler`); arms and flames drawn after at the same step. Test
   `every_hauler_is_one_piece_at_every_turn_in_every_style` (styles 0-2, both
   sizes, three seeds, three hold sizes, all 32 turns): passes.
2. [major] The proposal misread the cause: **accepted**; B, C, D not built.
3. [major] Light and dark the wrong way round: **accepted**, through which
   palette steps the hauler uses, not the shared numbers (`lit_from_above`;
   style 1 near-black like the storage ships; style 2 a step lighter: in the
   game, with no haze since this morning, a near-black shell vanished against
   black space, filmed).
4. [major] Tentacles are speckle: **accepted** in style 2: four arms (from
   six), two blocks wide over their first third, sinew, bone only at the
   socket, no tip lights.
5. [minor] No face: **accepted** in style 2: one 2 x 2 eye cluster in a dark
   socket, one lamp.
6. [minor] Tail reads as a drill bit: **accepted** in style 2: vertebrae
   shorter than the hold, dark joints two blocks shorter, a pale process on
   each, faster taper.
7. [minor] Empty hold a black screen: **accepted** in style 2: bays with
   pale ribs between them.
8. [minor] Vent flame off-palette: **accepted**: `VENT_FLAME` is FIRE's steps
   4, 3, 2 (all styles).
9. [minor] Don't copy storage.rs's colours: **accepted**: only `Metal` steps.

## Cinematic

1. [major] Brightness order: **accepted** (art 3).
2. [major] One-block features: **accepted**: eyes 2 x 2, ribs the hold's
   height and up through the back, arms two wide, head 4-5 long with a jaw.
3. [major] Fine cells shrink it: **accepted** (B, C not built), with art.
4. [major] D changes on zoom: **accepted** (not built).
5. [minor] Drill-bit tail, CRT hold: **accepted** (art 6, 7).
6. [minor] Variants alike: **deferred**: free organs (forked tail, dorsal
   tower, pods) for the build round, once Benjamin picks an option.
- Lever parts (`hauler_fill`, `hauler_laden`, `hauler_vents`, `hauler_wake`):
  **deferred** to the build round.
- Challenge (light and dark on today's shape first): **accepted**: it is
  option 1.

## Accuracy

1. [major] Hold area at every cell size: **accepted** as a rule; no option
   changes the cell size, so `hauler_hold_cells` is unchanged (hold counts
   tested).
2. [major] No cage over ore: **accepted**: style 2's ribs are extra columns
   between bays, the hold cells all ore (test: hold count equals the load's
   cells). storage.rs's own painter drawing struts over ore: **deferred**,
   noted for the storage ships' next pass.
3. [major] A clashes with the sim's spacing: **accepted**: A not built;
   option 3 grows organs 1.3x (the art critic's limit), not the hold;
   `dock_gap_m`, `HAULER_GAP_M`, `HAULER_W` and the hover clearance are not
   yet derived from the design's size: **open** for the build round.
4. [minor] D's fill levels: moot (D not built).
5. [minor] Vents dark at hover: **deferred** to spectacle (the cinematic
   critic's `hauler_vents`), build round.
- Challenge (C at 0.25 m, one cell a cutter's load): **not built**, against
  the art critic's lead and Benjamin's 13 Dec exception; put to Benjamin as
  a question.

## Performance

1. [major] Turns not baked: **accepted** (body baked per turn and facing;
   the per-frame rotation and weld are gone; per-cell colour and grime still
   per frame).
2. [major] Allocations per frame: **partly**: the baked list is borrowed,
   not cloned; the `filled` set, the raster's list and `ore_cells` per frame
   remain: **open**.
3. [major] Metre assumptions: moot while the cell stays 1 m.
4. [major] A touches the sim: **accepted** (A not built).
5. [minor] Lamp rows: style 2 has one lamp.
6. [minor] Profiler: **open**.
7. [minor] Fold overdraw: moot (no finer cells).
- Challenge (bake into a shared texture): **deferred** to the build round,
  after Benjamin picks; the per-turn cell bake is the first half of it.
