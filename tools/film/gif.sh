#!/bin/sh
# Films a test blast in the game as an animated GIF: frames every 1/FPS game
# seconds from <from> to <to>, cropped (CROP=x0,y0,x1,y1 of the 1280x720
# frame) and scaled to W wide (default 640), for the chat and the dev log.
#   sh gif.sh <out.gif> <from_s> <to_s> <game args...>
# e.g. FPS=10 CROP=380,40,980,520 sh gif.sh out/ion.gif 3 9 --body dev-planet-earth-g --radius-km 30 --view -2300,30600,2.0 --test-blast 1,0,ion,20000,6,20,90
S=$(cd "$(dirname "$0")" && pwd)
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); from=$2; to=$3; shift 3
fps=${FPS:-10}
shots=$(python -c "import sys; f,t,r=float(sys.argv[1]),float(sys.argv[2]),float(sys.argv[3]); n=int(round((t-f)*r)); print(','.join('%.2f'%(f+k/r) for k in range(n+1)))" "$from" "$to" "$fps")
cd "$S/../../game"
rm -f ../logs/shot-*.png
timeout 900 ${DFT_EXE:-./target/release/dark-forest.exe} --corner --size 1280x720 --background --no-fog --no-autosave --shots "$shots" "$@" > /dev/null 2>&1
python "$S/gif.py" "$out" "$fps" "${CROP:-}" "${W:-640}" ../logs/shot-*.png
# The full-size frames too, for looking at frame by frame.
fr="${out%.gif}-frames"; rm -rf "$fr"; mkdir -p "$fr"; cp ../logs/shot-*.png "$fr"/ 2>/dev/null
