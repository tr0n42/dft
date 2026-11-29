#!/bin/sh
# The physics under the designs' load, in the game: every built charge kind
# at 10 Mt, 100 Mt and 1 Gt, in view; and earth movers (many cutters).
S=$(cd "$(dirname "$0")" && pwd)
cd /c/users/tron/Downloads/DFT/game
run() { # label, quit-after, args...
  l=$1; q=$2; shift 2
  timeout $((q + 120)) ./target/release/dark-forest.exe --no-fog --background --quit-after $q "$@" > /dev/null 2>&1
  python $S/summ.py "$l"
}
for k in ${KINDS:-nuclear conventional antimatter fissure}; do
  [ -z "$NO10" ] && run "10Mt $k" 75 --body dev-planet --view 0,5130,1.0 --test-blast 10000,793,$k
  [ -z "$NO100" ] && run "100Mt $k" 110 --body dev-planet --radius-km 20 --view 0,20100,2.0 --test-blast 100000,1709,$k
  [ -z "$NO1G" ] && run "1Gt $k" 140 --body dev-planet --radius-km 30 --view 0,30100,2.0 --test-blast 1000000,3680,$k
done
