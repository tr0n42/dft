#!/bin/sh
# Films a test sapper of <kt> (sent under the middle of the view, the game
# fast until it arms) and prints the frame rate second by second from its
# blast.   sh sapper.sh <kt> <mpp> "<t1,t2,...>" [game args...]
S=$(cd "$(dirname "$0")" && pwd)
kt=$1; mpp=$2; shots=$3; shift 3
cd "$S/../../game"
rm -f ../logs/shot-*.png
timeout 900 ${DFT_EXE:-./target/release/dark-forest.exe} --corner --size 1280x720 --background --no-fog --no-autosave --body dev-planet --radius-km 30 --view ${VX:--2500},${VY:-30330},$mpp --units sapper --test-sapper $kt --shots "$shots" "$@" 2> ../out/sap/err-$kt.txt > /dev/null
mkdir -p ../out/sap
python "$S/sheet.py" ../out/sap/s$kt.png ${COLS:-4} ${W:-640}
grep "test sapper" ../out/sap/err-$kt.txt
log=$(ls -t ../logs/game-*.jsonl | head -1)
b=$(grep "blast at game" ../out/sap/err-$kt.txt | sed 's/.*game //')
python - "$log" "${b:-0}" <<'PY'
import sys, json
b = float(sys.argv[2])
for l in open(sys.argv[1]):
    d = json.loads(l)
    if d.get('kind') != 'sample': continue
    g = d['sim']['game_s'] - b
    if g < -2: continue
    print(f"t{g:+6.1f}  fps {d['fps']:5.1f}  p95 {d['frame_ms']['p95']:5.1f} ms  max {d['frame_ms']['max']:6.1f} ms  sim {d['sim']['speed']:>4} achieved {d['sim']['achieved']:.2f}")
PY
