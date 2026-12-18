# Fidelity for speed: the ledger

Benjamin, 18 Dec 2026: "If you find that something will reduce fidelity by 5 to 10%, but increase performance by 50%,
or something like that, make a note of it." Each row: what it is, what it costs in fidelity, what it saves, how to try
it, and where it stands. Defaults are not switched without him.

| What | Fidelity cost | Speed gain | Try it | Status |
|---|---|---|---|---|
| Smoke pressure solve: 1 V-cycle instead of 2 (with today's bilinear hand-back) | the air's leftover divergence about 4x today's (7.1e-4 against 1.7e-4 rms, 1 kt bench); motion near the ground changes a little | the smoke step about 20% cheaper (whole step 5.04 to 4.06 ms, blob bench, 18 Dec) | `smoke_vcycles` in data/tune.toml (2 to undo) | **taken, 18 Dec** (Benjamin: "worth it ... a player looking for a pretty design") |
| Fine smoke grids no finer than a screen pixel (built as: a new fine grid's cells at least one pixel, at most 2 m; the performance critic's idea in another form) | half-metre detail at a metre a pixel, finer than the screen shows; no visible difference on the soak | a quarter of the cells for the same smoke; default game zoomed and panning: 2 grids built in 5 minutes against 39, whole smoke step median 1.74 ms against 2.17 with the box alone (separate runs) | `smoke_cell_px` (0.25 to undo) | **taken, 18 Dec** |
| Camera without 4x MSAA (code review, 14 Dec) | ropes, lines and dots that aren't pixel-snapped lose edge smoothing | estimated 0.5-2 ms of card time at 1440p | not wired (one line in main.rs) | idea, unmeasured |
| Smoke's sky light worked out every other frame (`smoke_light_every`) | its shade updates at 30 a second; every fourth frame it pulsed (12 Dec) | about 0.1-0.2 ms a frame a grid | `smoke_light_every=2` | known; small gain |
