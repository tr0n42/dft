# Big-blast benchmarks (night of 28 to 29 Nov 2026)

Run from Git Bash after building the game (`cd game && cargo build --release`).
Each run starts the game in the background, lets it play, and prints one line
from its log (logs/game-*.jsonl): lowest and median fps, seconds under 55 fps,
worst frame, seconds the simulation fell behind real time, worst step.

- `matrix.sh`: every built charge kind at 10 Mt, 100 Mt and 1 Gt in view
  (KINDS="nuclear fissure" to pick; NO10=1, NO100=1, NO1G=1 to skip a size).
- `movers.sh`: 100k and 300k cutters, with and without a blast.
- `summ.py [label] [seconds to skip]`: the one line, for the newest log (or LOG=path).
- `fps.py [every]`: the log second by second.
- `trace_sum.py trace.json a-b c-d`: sums a Bevy trace_chrome trace's spans per
  window of seconds, biggest growth first (build the game with
  `--features bevy/trace_chrome` into its own target folder to get one).
