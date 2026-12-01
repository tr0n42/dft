#!/bin/sh
# The same as matrix.sh, watched from far out, where ground moves in blocks
# (levels of detail, 1 Dec): every built charge kind at 100 Mt (5 m a pixel)
# and 1 Gt (10 m a pixel), and 10 Gt (24 m a pixel, 6 km down: deeper is past cratering for it) on a bigger body, buried
# at its own depth, on the ground (,0,) and in the air (,-600,).
S=$(cd "$(dirname "$0")" && pwd)
cd "$S/../../game"
run() { # label, quit-after, args...
  l=$1; q=$2; shift 2
  timeout $((q + 120)) ./target/release/dark-forest.exe --corner --no-fog --background --quit-after $q "$@" > /dev/null 2>&1
  python $S/summ.py "$l"
}
for k in ${KINDS:-nuclear conventional antimatter fissure}; do
  [ -z "$NO100" ] && run "100Mt $k far" 110 --body dev-planet --radius-km 20 --view 0,19500,5.0 --test-blast 100000,1709,$k
  [ -z "$NO1G" ] && run "1Gt $k far" 180 --body dev-planet --radius-km 30 --view 0,29000,10.0 --test-blast 1000000,3680,$k
done
[ -z "$NO10G" ] && run "10Gt nuclear far" 240 --body dev-planet --radius-km 60 --view 0,57000,24.0 --test-blast 10000000,6000,nuclear
[ -z "$NOSURF" ] && run "1Gt nuclear surface far" 150 --body dev-planet --radius-km 30 --view 0,29500,10.0 --test-blast 1000000,0,nuclear
