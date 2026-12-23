# The Dark Forest Theory

An idle game in which a drone swarm eats planets. The simulation core is the Rust crate at the
repo root (`dft-sim`), and the native Bevy game is `game/`. Read HANDOFF.md (how we work, where
things stand), then ROADMAP.md (what's built, what's next). The design docs are in
`docs/design/` (snapshots of the claude.ai docs; see its README for the live links).

## Working with Benjamin

- He isn't a programmer. Claude makes the technical decisions and writes all the code; he tests
  on this PC and reports what he sees.
- He runs things by double-clicking `.bat` files, never from a command line. Every test or run he
  needs gets its own `.bat` with no arguments and live progress, and it doesn't pop up over his
  other work.
- He wants honest numbers, short progress messages during long work, and plain words.

## Building and testing (this PC, Windows, Rust stable MSVC)

Claude Code runs on his PC in this folder, so build and test here directly. The old
cloud-workspace routine (stage files, copy them over, check md5) is gone.

- Sim crate: `cargo build --release`. Tests: `cargo test --release --no-fail-fast`, which takes
  about 25 minutes (39 measured on 14 Dec, less since), so run it in the background. `run-tests.bat`
  runs every test file (and the library's tests) one by one into `test-results.txt`.
- Game: `cd game && cargo build --release --ignore-rust-version`, or `run-game.bat`. Its
  cutters are the statistical ones ("slots", `units.slot_cutters` in data/economy.toml, the
  default since 14 Dec); `DFT_SLOT_CUTTERS=0` flies them one by
  one, and tests written on that model load `Economy::load_flown`.
- The cutters' levers (`[cutter_levers]` in data/economy.toml, `cutter_*` in data/tune.toml,
  economy.rs `CutterLevers`): speed, cut_speed, cargo, health, lifespan, reach, thrift, cost.
  Upgrades to cutters go through these.
- A generator change changes every body's fingerprint. Once the change is intended, re-lock with
  `BLESS=1 cargo test --release --test reference` (in PowerShell: `$env:BLESS=1; cargo test ...`).
- Release builds are incremental, with no LTO and 16 codegen units, so a rebuild after an edit
  takes about 20 s (the sim) or 12-26 s (the game). `--profile fullopt` is the old fat-LTO
  build, for timing the fastest code. Use `cargo check --release` for quick compile checks.
- Record/replay: every game run is recorded (inputs, the clock's answers, state hashes). F8
  saves `logs/recording-<time>.dftrec`; a film saves `logs/film.dftrec` (review.sh keeps one
  per kind). `cargo test --release --test replay -- --ignored --nocapture replay` replays it
  in the sim alone and says whether it matches the game at every hash (REPLAY=path,
  REPLAY_S=seconds, REPLAY_COLUMN=x,y). DFT_RECORD_PARTS=1 records per-tick part hashes to
  find where a replay parts. Anything machine-dependent in the sim (the clock, the core count)
  must go through `Sim::paced` or be fixed, or replays break.
- The tape (game/src/tape.rs, tools/film/tape.sh, tools/film/tape.py): the game filmed
  frame-locked, each frame an exact step of game time, in slow motion or fast, any frames kept
  (`DFT_TAPE="2@0.25x/2,20@1x/3,290@1x/15"`). Use it to look at anything that moves; see the
  film-review skill.
- Live tuning: `data/tune.toml` names numbers to try out; the game rereads it within half a
  second of a save, and F1 > tuning has a slider for each. In code: `world.tune.get("name",
  default)` (sim, `sim = true`) or `crate::tune::screen("name", default)` (game). A .bat can force a
  screen number at launch with `set DFT_TUNE=name=value,...` (over the file and its sliders).
- Culling (game/src/cull.rs, 21 Dec): one rule for every craft. A group is culled by a box
  holding everything it draws (its couriers' lanes, trips, legs), never its middle plus a
  guessed reach; the view's margin is `EDGE_PX` screen pixels at any zoom; flocks are found
  through `Regions` (a grid); zoom detail switches go through `Band` (with a buffer). A new
  craft or effect that draws away from its middle gives its honest box. `tools/film/vanish.py`
  finds anything vanishing in a panned tape (`--view x,y,mpp --pan amp,period`, KEEP_PNG=1).
- Claude's test windows stay off screen (`--corner`); DFT_TEST_ON_SCREEN=1 only with his OK.
- The arrival (src/units/arrival.rs, `[arrival]` in data/economy.toml, 21 Dec): every new game
  starts with the Accumulator landing, the swarm streaming in, the first cargo ship built and
  loaded with the 100 kt seed material, then the first energy ship (empty; the swarm holds 50k
  itself), first hauler and flock. Off in economy.toml so the sim's tests keep the instant start;
  the game switches it on (an economy change, recorded for replays); DFT_ARRIVAL=0 the old start.
  DFT_ARRIVALDBG=1 logs its phases. Nothing comes from nowhere: see docs/claude-memory.
- Tutorial 0 (docs/design/tutorial-0.md, 22 Dec): the 1 km asteroid `tutorial-0-1km`, won by
  harvesting its iron core (src/cores.rs ladder, units/prize.rs), powered by a furnace ship
  (units/furnace.rs), cargo ships as real storage (units/cargo.rs), the run tree driven by
  weights only (units/research.rs, the game's Run tree panel). Its economy, stored lever options
  and weight plans: data/scenarios/tutorial-0.toml (`Economy::load_scenario`; a body names its
  scenario, the game takes DFT_SCENARIO / DFT_OPTIONS). `cargo run --release --bin tutorial --
  --all` plays every scenario in about a second each; `--search` tries every weighting. The
  upgrade tree page (game/src/treepage.rs, Tab), the exit after the core (units/exit.rs) and the
  master swarm's ledger (src/master.rs, saves/master-swarm.toml) came the same day.
- The game loop (docs/design/home-base.md, 23 Dec): `play.bat` (`--campaign`) plays tutorial 0,
  then for ever: the pulse and the 8 s trip home (game/src/travel.rs), the home base (a swarm drawn
  in the world from the game's own machine painters: homeworld.rs; its overlay home.rs; pages
  homepages.rs; `home-base.bat` / `--home` opens it), the Gateway's 3D star map of the
  three bodies on offer (game/src/starmap.rs; dft-sim src/targets.rs, data/campaign.toml), the trip out and the next run. The master
  swarm's book is dft-sim src/master.rs (saves/master-swarm.toml; one account per material,
  tests/campaign.rs checks it closes). Meta upgrades reach the sim as the recorded economy change
  "meta". `cargo run --release --bin targets -- --calibrate/--fit/--check` refits the time
  estimate. DFT_BOOK=path keeps tests off the player's book; DFT_AUTOPLAY=1 sends for a body.
- Text on screen is the game's own font, DFT Block (data/blockfont.txt; `python
  tools/blockfont_ttf.py` rebuilds the TTFs), set in its soft cut (corners cut) and sized to the
  window (Benjamin, 23 Dec: "it's way too blocky right now"; blockfont.rs `fit`, `text`), and its
  voice is terse status lines, details on hover (Benjamin, 22 Dec: "I don't want it to look like AI
  wrote this").
- The spectacle lever (`spectacle` in data/tune.toml, src/spectacle.rs, docs/spectacle-lever.md):
  0 a real blast, 1 a movie's, 0.35 today's look. When Benjamin asks for "more spectacular",
  move it (or one `spectacle_<part>`) and say the numbers. New weapons name their parts on it.
- `dev-planet-earth-g`: the dev planet with Earth's pull for flying rock (`real_gravity_m_s2`),
  for comparing blasts with real footage. `BODY=dev-planet-earth-g sh tools/film/review.sh ...`.
- Data lives in `data/*.toml`. Some tables are generated (`tools/catalogue.py`,
  `tools/recipes.py`, `tools/tune_scarcity.py`), so edit the script, not its output.

## A new PC

Benjamin works on more than one PC. At the start of a session on a PC, pull first (keeping any
unpushed local work), then merge `docs/claude-memory/` into this PC's memory folder: add what is
missing, and where both hold a note on the same thing keep the newer decision. Copy anything this
PC's memory has that the folder lacks back into `docs/claude-memory/` and commit it, so every PC
ends up with the same notes.

## Git

GitHub remote `origin` = https://github.com/tr0n42/dft, branch `main`. Commit every finished stretch of work without
asking (8 Dec: "commit everything from here on out"); push only after 4pm Eastern time,
that day's commits together (`[TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow,
'Eastern Standard Time')` in PowerShell). Build output, logs, saves, `out/` and run reports
are ignored (`.gitignore`).

## Handoff digestion

When Benjamin asks for a "handoff digestion", repeat the "Last session's report" section of
HANDOFF.md to him as it stands.
