#!/bin/sh
# Frame rate while a blast's clouds fill the screen (fireball, mushroom,
# condensation shell), corner window: TAG=name sh clouds.sh -> out/look/clouds-name.txt
S=$(cd "$(dirname "$0")" && pwd)
cd "$S/../../game"
run() { l=$1; q=$2; shift 2
  timeout $((q + 120)) ./target/release/dark-forest.exe --corner --no-fog --background --no-autosave --quit-after $q "$@" > /dev/null 2>&1
  python $S/summ.py "$l" 4 >> ../out/look/clouds-$TAG.txt
}
run "10kt surface close" 30 --body dev-planet --view 0,5130,0.6 --test-blast 10,0
run "10Mt surface" 45 --body dev-planet --radius-km 30 --view 0,30100,2.0 --test-blast 10000,0
run "10Mt air" 45 --body dev-planet --radius-km 30 --view 0,30100,2.0 --test-blast 10000,-800
run "1Gt surface far" 70 --body dev-planet --radius-km 30 --view 0,30100,10 --test-blast 1000000,0
run "1Gt conventional surface far" 50 --body dev-planet --radius-km 30 --view 0,30100,10 --test-blast 1000000,0,conventional
run "10Mt buried close" 80 --body dev-planet --view 0,5130,1.0 --test-blast 10000,793
run "100kt surface wide" 30 --body dev-planet --view 0,5500,4.0 --test-blast 100,0
run "10Mt air wide" 60 --body dev-planet --radius-km 30 --view 0,31500,6.0 --test-blast 10000,-1500
