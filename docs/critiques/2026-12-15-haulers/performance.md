## Performance critic: haulers, round two (design proposal)

**Verdict:** pass with changes. Options A to D are all affordable only if the hauler's body is baked before it is drawn. As drawn today, B, C and A multiply a cost that every hauler in view pays every frame, and the proposal gives no milliseconds for any of them.

**Grade:** invented device. I lead on the frame budget and on whether the numbers mean what they claim. How the hauler looks belongs to the art and cinematic critics.

### Findings
1. [major] **The turns are not baked for haulers, and cost grows with cells times haulers in view.** The proposal says each turn step is "baked onto the grid". That is true of cutters (`bake`, game/src/machines.rs:625-660) but not haulers. Every frame, `draw_hauler` rotates, hashes for grime and converts to linear colour (`lin`: three powf calls) every design cell of every hauler in view (machines.rs:951, 963-982, `Raster::put` 451-456). Folding (`grid_m`, :41) cuts quads but not this per-cell work. Full detail runs out to the 8-pixel mark (game/src/drones.rs:525, 1763), about 3 m a pixel for a 25 m hauler.
   - Today: about 200 cells a hauler. I counted 187-221 per design in haulers-0.1mpp-now.png at 10 px a block.
   - B costs about 4x per hauler at every zoom, and C about 16x.
   - A has 4x the cells and moves the mark out to about 6 m a pixel, where the view covers 4x the area: up to about 16x at its worst zoom.
   - Rough estimate, not measured: about 60 ns a cell, so 250 haulers in view cost about 3 ms today and about 48 ms under C.
   - For scale: today's logs at 2 m a pixel, with 177-276 haulers in the game, show the drones part at 6.5-8.7 ms average and 9.2-11.3 ms max (logs/game-2026-12-15_14-04-38.jsonl, 14-08-00.jsonl). That part also holds cutters and blasts and I don't know the scene, so I can't split out the haulers. It does show the budget isn't empty.
2. [major] **Memory is allocated and recomputed per hauler per frame.**
   - machines.rs: the `filled` HashSet (:956); the Raster's list of 256 puts (:433), which A, B and C overflow, so it reallocates; the w×h grid at 20 B a cell, zeroed and scanned for holes (:477-503).
   - drones.rs: `mix` and `ore_cells` (:1772-1774) are rebuilt every frame, though they change only when a load comes in.
   - Under C at close zoom the grid is about (35×4)² cells, about 390 KB a hauler a frame. Today it is 24.5 KB.
3. [major] **The code assumes a design cell is a metre (B, C, D).** Places that do:
   - the mark test `d.w / mpp` (drones.rs:1763). Under C it would keep cell-by-cell haulers out to 12.5 m a pixel.
   - `Raster::new`'s `g = grid_m` (machines.rs:427), and `fu`/`fw` (:952-953).
   - arm lengths and `hauler_reach_down` (:899).
   - `HAULER_W = 24` (drones.rs:523, 1536).
   All of these need the cell size passed in.
4. [major] **A touches the simulation and the culling.** Growing `dock_gap_m` changes where the fleet places haulers (src/units/fleet.rs:202-251). Every recording made before the change then stops replaying, and fingerprints covering fleets must be re-blessed on purpose. Also, the cull margin `HAULER_W` = 24 m (drones.rs:1536) is too small for a 50-60 m hauler with swinging arms, so they would pop in and out at the screen edges.
5. [minor] **Lamp rows copied from the storage ships could crowd out other lights.** If each lamp becomes an `fx::emit` light:
   - 600 lit haulers (drones.rs:1800) at, say, 15 lamps each is 9,000 lights.
   - That is against a shared cap of 20,000 (game/src/fx.rs:125), and lights over the cap are silently dropped, which would include blasts' lights emitted later.
   - Each emit also takes a lock.
   Keep it to 4 or fewer real lights a hauler and draw the lamp rows as colour only. Whether that looks right is art's call.
6. [minor] **The profiler can't measure an option.** `DFT_DRAWPROF`'s "haulers" bucket (marks 1 to 2, drones.rs:1498-1807) also holds the stand-in and courier cutters and the mesh uploads of every drone list. Time only the loop at :1733-1806, and log haulers drawn, cells put and quads.
7. [minor] **"Folded as cutters fold" overdraws.** `draw_cutter` drops only consecutive duplicates within a row (machines.rs:713-720). Under C at 1 m a pixel that gives up to 4 quads per block. Use the Raster's grid fold instead.

### Challenge
**Bake the body into a shared texture, as storage.rs already does.** The storage ships Benjamin likes cost almost nothing whatever their detail. They are painted once into an image and drawn as one sprite (game/src/storage.rs:463-483, 840-852).
- **What to bake:** each hauler design's fixed body (hull, rim, head, tail, struts) at each of the 16 turns, into one shared texture. 12 designs × 16 turns is 192 images (facing the other way is a flip). At 0.25 m cells each rotated box is about 140×140 texels: about 78 KB each, about 15 MB in all.
- **How to draw it:** one textured quad per hauler in a single mesh. Not one sprite with its own image per ship as storage.rs does, which is a draw call each and fine for dozens but not for 500. Snap the quad to whole pixels and sample nearest. Pre-bake the zoomed-out levels with the Raster's own fold rule, so far zoom looks as it does now.
- **What stays live each frame:** the arms (about 50 blocks), the hold (34 cells; or re-bake only when its fill changes), the vent flames, and a lamp/eye mask tinted by the light colour (storage's `lamp_image` does this).
- **What it saves:** live work drops from about 200 cells to about 90 a hauler, whichever of A to D is chosen. Cell size becomes a texture-memory question, and D comes for free from the zoom levels.
- **Where it could be seen through:**
  - Grime becomes per design rather than per hauler: two haulers of the same design side by side at 0.1 m a pixel. A per-hauler tint or offset fixes it; art's call.
  - Seams where live arms meet the baked sockets.
  - A visible step when the zoom level switches.

### What I'd need to see
- A timer around the hauler loop alone, logging haulers in view, cells put and quads.
- Scenes: a crowd of docked haulers, and the mother swarm's idle haulers, at 0.1, 0.4, 1.5 and 3 m a pixel (and 6 for A).
- Run at real speed (`DFT_SHOTS_REALTIME=1`), 3 runs each, today against each option prototype. Report `frame_ms` max and p95 and `parts_max_ms` for drones.
- The most haulers in one view in a late game. The logs show up to 509 in a game, but not how many were on screen.

### Confidence
Medium. The code reading is firm: per-cell work every frame, the allocations, the metre assumptions, and the dock gap being part of the simulation. The millisecond figures are estimates, and none of the options has been measured.
