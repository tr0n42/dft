#!/bin/sh
# The Accumulator herd bench (Benjamin, 18 Dec: many Accumulators as scenery): 8 landing side by
# side, devices in turn, timed at real speed for 150 s, zoomed out (2 m a pixel) and close (0.7),
# before (one by one, legs at 0.6 m whatever the zoom) and after. Results in out/perf-herd/.
cd "$(dirname "$0")/../../game"
EXE=${DFT_EXE:-./target/claude/release/dark-forest.exe}
for mpp in ${MPPS:-2 0.7}; do
  for mode in ${MODES:-before after}; do
    # (DFT_ACC_SERIAL is a flag: set at all, it is on; so only for "before".)
    if [ "${mode%%[0-9]*}" = before ]; then export DFT_ACC_SERIAL=1; L=0; else unset DFT_ACC_SERIAL; L=1; fi
    DFT_ACC_LEGLOD=$L DFT_DRAWPROF=1 DFT_ACC_HERD=8 DFT_TOP_START=1 DFT_LOOK_ACC=$mpp DFT_NO_RECORD=1 \
      timeout 400 $EXE --corner --background --no-autosave --quit-after 150 --body dev-planet --radius-km 25 2> ../out/perf-herd/$mode-$mpp.txt > /dev/null
    cp "$(ls -t ../logs/game-*.jsonl | head -1)" ../out/perf-herd/$mode-$mpp.jsonl
    echo "$mode $mpp done"
  done
done
echo ALLDONE
