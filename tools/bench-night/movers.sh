#!/bin/sh
# Earth movers: many cutters working in view, with and without a blast.
S=$(cd "$(dirname "$0")" && pwd)
cd /c/users/tron/Downloads/DFT/game
run() { l=$1; q=$2; shift 2
  timeout $((q + 150)) ./target/release/dark-forest.exe --no-fog --background --quit-after $q "$@" > /dev/null 2>&1
  python $S/summ.py "$l" ${SKIP:-25}
}
run "100k cutters, no blast" 90 --body dev-planet --view 0,5130,1.0 --bench-drones 100000
run "100k cutters + 10Mt nuke" 100 --body dev-planet --view 0,5130,1.0 --bench-drones 100000 --test-blast 10000,793,nuclear
run "100k cutters + 10Mt fissure" 100 --body dev-planet --view 0,5130,1.0 --bench-drones 100000 --test-blast 10000,793,fissure
run "300k cutters, no blast" 90 --body dev-planet --radius-km 20 --view 0,20100,1.5 --bench-drones 300000
run "300k cutters + 100Mt nuke" 130 --body dev-planet --radius-km 20 --view 0,20100,2.0 --bench-drones 300000 --test-blast 100000,1709,nuclear
