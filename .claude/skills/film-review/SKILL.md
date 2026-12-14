---
name: film-review
description: Film test blasts in the game and review them for visual faults (the skeptical pass). Use when checking how explosions, craters, settling, clouds or any ground effect look, after changing blast, landing, settling or drawing code, or when Benjamin reports something looking wrong in a blast.
---

# Film review: blasts in the game, looked at skeptically

The game films itself: it runs a test blast in the corner window, takes
screenshots at set game seconds after it goes off, and lays them out on a
contact sheet. Read the sheet, find what looks wrong, find which part draws
it and why, fix it, film again. Benjamin's rule: iterate fast. Never sit
through a fading cloud unless the fault is in the fading.

## 1. Build

- Game: `cd game && cargo build --release --ignore-rust-version` (the sim
  crate is built with it). Check with `cargo check --release` first if unsure.

## 2. Film

All films are of the wooded hill on the 30 km dev planet
(`--body dev-planet --radius-km 30 --view -2500,30330,<m a pixel>`).
To compare with real footage, film the same hill at Earth's pull:
`--body dev-planet-earth-g` (or `BODY=dev-planet-earth-g sh tools/film/review.sh ...`).
For "more spectacular", see the spectacle lever (docs/spectacle-lever.md).

- **The tape, for anything that moves or changes over time** (Benjamin, 14
  Dec: "if you're only taking one shot every few seconds you're not going
  to catch the details ... tie your screen recording to the frame timings
  so you can slow-mo, pause, and fast forward in any increment you want").
  `sh tools/film/tape.sh <name> "<plan>" <game args...>` films the game
  frame-locked (game/src/tape.rs: each frame an exact step of game time,
  the simulation waited for, so a take shows the same thing however busy
  the machine is). The plan is stretches from time zero,
  `<until s>@<speed>x[/<keep every nth frame>]`: e.g.
  `"2@0.25x/2,20@1x/3,290@1x/15"` is slow motion (120 frames kept a game
  second) for 2 s, 20 a second to 20 s, 4 a second to 290 s. Time zero is
  a test sapper's blast, a test blast's moment, or `ZERO=<game s>`.
  Frames and index.csv land in out/tape/<name>/. Then
  `python tools/film/tape.py`: `activity <dir>` (how much the picture
  changes, moment by moment, with its jumps marked: read this first),
  `sheet <dir> <out.png> <from> <to> --n 12`, `frame <dir> <t> --crop ..
  --zoom 3 <out.png>`, `gif <dir> <out.gif> <from> <to> --speed 0.25`,
  `colour <dir> <r,g,b>` (when a colour is on screen). Tape the same plan
  before and after a fix. When Benjamin reports something from his own
  game, read his run's log first (logs/game-*.jsonl, the newest without
  `--corner`: the body, the view over time, when each blast went off) and
  tape that, not a guess at it.
- `sh tools/film/review.sh <outdir> quick [name...]`: every kind (or the
  ones named), shots at 0.02 to 20 s. About 30 s a kind. The game runs
  fast between shots far apart (main.rs `shots`), 1x near each.
- `sh tools/film/review.sh <outdir> tail [name...]`: the residual effects
  (clouds fading, specks, slopes settling, scars) on three kinds, shots at
  30 to 160 s. About 60 s each. Run this only when the fault is in the tail.
- The kinds: nuc-surface-10kt, nuc-surface-1mt, nuc-air-100kt, nuc-air-10mt,
  conv-buried-10kt, conv-surface-10kt, anti-buried-10kt, anti-surface-100kt,
  anti-air-100kt, fissure-100kt, kin-slug-steep, kin-rod-shallow (their
  arguments are in review.sh).
- One film with your own shots and arguments:
  `sh tools/film/film.sh <sheet.png> "<t1,t2,...>" <game args...>`.
- Full-size frames of the last film are in `logs/shot-<t>.png` (1280 x 720).
  Crop them with PIL to look closely. Sheets are downscaled by half.
- Run films one after another, not in parallel (one window, one `logs/`).

## 3. Find what draws it

Environment switches, set before `sh tools/film/film.sh`:

- `DFT_HIDE=<letters>` leaves parts out. `l` lights, `g` glowing ground's
  light, `c` blasts' beats (cine.rs), `k` living lava, `s` sparks, `f` an
  open blast's flung fire, `a` rock in the air (air.rs), `u` dust an air
  blast lifts, `r` big falling columns zoomed out (runs.rs), `b` a crater's
  base surge, `e` a crater's vented gas and dust, `x` an open blast's
  fireball; the beats:
  `v` cavity gas, `j` jets, `w` skirts, `m` mushrooms. `DFT_HIDE=uacfm`
  clears the clouds and flying rock to show the ground alone.
- `DFT_FLOWDBG=1 DFT_FLOWCOL=<m>` prints a surge's dust up a column that
  many metres along from its middle (S solid, digits density), to tell
  whether dust really floats or is only hidden behind ground.
- `DFT_LOOKS=1` paints each kind of ground in a loud colour: cracked
  magenta, held green, rubble blue, baked yellow, molten cyan, glass red,
  scorched orange.
- `DFT_NO_LIVE=1` turns off the live ground display (live.rs: moved cells
  sliding, squares repainted at once). If a fault survives this, it is in
  the simulation's ground, not the display.
- `DFT_COLUMN=x,y` prints, at each shot, the ground straight up from (x, y)
  (material/look, L for loose) and how settling stands at its top
  (`Sim::settle_report`: loose, could settle, queued, shown, the cells
  round it, with `h` for cells held by pouring ground and `p` for kept
  pores). Run the game directly to see it:
  `cd game && DFT_COLUMN=-2505,30330 ./target/release/dark-forest.exe --corner --size 1280x720 --background --no-fog --no-autosave --shots "0.8,20" --body dev-planet --radius-km 30 --view -2500,30330,1.5 --test-blast <...> 2>&1 | grep -A8 "column at"`

Probes in the simulation alone (fast, no window): `tests/sapper_blast.rs`
`rim_probe` (RIM_S=seconds) and `rod_probe` (ROD_S=seconds), built on
`film_sim()`, the body exactly as the game builds it. Run with
`cargo test --release --test sapper_blast -- --ignored --nocapture rim_probe`.
Give a probe the game's view: `set_attention` takes `[x0, x1, y0, y1]`
(not x0, y0, ...), and `set_view(Some((rect, m_per_pixel)))` too, or it
runs a different level of detail than the game.

Replays (better than probes: exactly what the film did, no window):
every film saves `logs/film.dftrec`, and review.sh keeps
`<outdir>/<kind>.dftrec`. `cargo test --release --test replay -- --ignored
--nocapture replay --exact` replays it (REPLAY=path, REPLAY_S=seconds to
stop at, REPLAY_COLUMN=x,y for the column report at the end) and says
whether it matched the game at every hash. A mismatch means something
machine-dependent crept into the sim: film with `DFT_RECORD_PARTS=1` and
the replay names the first tick and part (ground, rock in the air, units,
animals, settling) that parted.

Trying numbers: put them in data/tune.toml (see CLAUDE.md) and move the
F1 > tuning sliders in the running game, or edit the file between films.

## 4. Things to know before calling something a bug

- The 30 km dev planet's pull is about 0.028 m/s2 (a 30 km body has
  asteroid gravity, about 1/400 of Earth's, and the game's gravity is the
  body's own mass). Things thrown up at a few m/s stay up for minutes, and
  falling ground pours in slow motion. That is physics, not a hang. Ask
  whether the same thing would be wrong at that gravity.
- The dev planet has faults (`[faults]` in data/bodies/dev-planet.toml):
  beds offset along a line can be geology.
- Look rules (docs/design and the memory notes): everything in 1 m blocks,
  no round shapes or smooth circles, nothing pops in or out, light stops
  3 m into rock, every effect fades.

## 5. Checklist of faults seen before (check each sheet for these)

- A white screen flash or a round ring for a buried charge (fixed 8 Dec).
- Crater rims in teeth or rows of cones (fixed 8 Dec: clumps slide on
  landing, `bodies::pile_spread`; charred rubble settles, `rubbly`).
- Spires or pillars of rubble that never settle (the rod's pillar, 8 Dec,
  was a second strike: films called kinetic strikes twice; fixed).
- Anything that only happens in films: replay the film's recording
  (below) and probe it in the sim alone before blaming the physics.
- A straight seam through the beds (open 8 Dec: the rod's cracked side
  against its rubble side, along a line through the strike).
- Ground hanging over open air, arches, overhangs.
- Clouds or fire cut by a straight edge, rectangles, round grey blobs.
- Twin floating puffs over a crater (fixed 8 Dec: flying rock was the
  surge's walls). Smooth shiny crescents (fixed 8 Dec: Wilson front).
- A buried charge's dome bursting into a sharp "tent" (open 8 Dec).
- Anything popping in or out between two frames.

## 6. After a round

- Show Benjamin the sheets that matter (before and after), in plain words.
- Run the touched tests in the background (`cargo test --release
  --no-fail-fast --test sapper_blast --test bodies ...`).
- Add the round to the dev log (the `devlog-update` skill) and HANDOFF.md.
- Commit only when Benjamin asks.

## Show Benjamin as you go (9 Dec)

While reviewing films, send him what you are looking at in the chat
(SendUserFile): the contact sheets or crops that show a finding, and an
animated GIF where motion matters (`tools/film/gif.sh`: frames every 1/FPS
game seconds, cropped and scaled, one shared palette so blocks stay hard).
A caption of one line says what it is and when.
