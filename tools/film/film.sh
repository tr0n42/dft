#!/bin/sh
# Films a test blast in the game, in the corner window: pictures at the given
# game seconds after it is set off, laid out on a contact sheet.
# (DFT_EXE: another build to film, e.g. one built into target-b while the
# game itself is open and its exe locked.)
#   sh film.sh <sheet.png> "<t1,t2,...>" <game args...>
# e.g. sh film.sh out/fissure.png "0,1,2,3,4,5,5.5,6,7,8,10,14" --body dev-planet --view 0,5130,0.6 --test-blast 10000,0,fissure
S=$(cd "$(dirname "$0")" && pwd)
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); shots=$2; shift 2
cd "$S/../../game"
rm -f ../logs/shot-*.png
timeout 400 ${DFT_EXE:-./target/release/dark-forest.exe} --corner --size 1280x720 --background --no-fog --no-autosave --shots "$shots" "$@" > /dev/null 2>&1
python "$S/sheet.py" "$out" ${COLS:-4} ${W:-640}
# The full-size frames too (1280 wide: the sheet's are W wide, so at
# 1280/W times the view's metres a pixel), for looking at pixel edges.
fr="${out%.png}-frames"; rm -rf "$fr"; mkdir -p "$fr"; cp ../logs/shot-*.png "$fr"/ 2>/dev/null
