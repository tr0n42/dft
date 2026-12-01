#!/bin/sh
# How late each blast's crater and kicked-up ground go (DFT_BLAST_LOG), with
# frame rate: CASES="10m 100m 1g 1gc 10g 1gs fis" TAG=name sh late.sh -> out/late-name.txt
# (DFT_NO_PRIME=1: without working ahead during the countdown).
S=$(cd "$(dirname "$0")" && pwd)
cd "$S/../../game"
run() {
  l=$1; q=$2; shift 2
  echo "== $l" >> ../out/late-$TAG.txt
  DFT_BLAST_LOG=1 timeout $((q + 120)) ./target/release/dark-forest.exe --corner --no-fog --background --quit-after $q "$@" 2>&1 | grep "blast log" >> ../out/late-$TAG.txt
  python $S/summ.py "$l" >> ../out/late-$TAG.txt
}
for c in $CASES; do
case $c in
10m) run "10Mt nuclear close" 50 --body dev-planet --view 0,5130,1.0 --test-blast 10000,793 ;;
100m) run "100Mt nuclear close" 60 --body dev-planet --radius-km 20 --view 0,19700,2.0 --test-blast 100000 ;;
1g) run "1Gt nuclear far" 70 --body dev-planet --radius-km 30 --view 0,29000,10.0 --test-blast 1000000 ;;
1gc) run "1Gt nuclear close" 90 --body dev-planet --radius-km 30 --view 0,30100,2.0 --test-blast 1000000,3680,nuclear ;;
10g) run "10Gt nuclear far" 90 --body dev-planet --radius-km 60 --view 0,57000,24.0 --test-blast 10000000,6000,nuclear ;;
1gs) run "1Gt surface far" 60 --body dev-planet --radius-km 30 --view 0,29500,10.0 --test-blast 1000000,0,nuclear ;;
fis) run "100Mt fissure" 80 --body dev-planet --radius-km 20 --view 0,20100,2.0 --test-blast 100000,1709,fissure ;;
esac
done
true
