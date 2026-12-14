#!/bin/sh
# Films the game frame by frame on its own clock (game/src/tape.rs), so a
# take can be gone through at any speed and step afterwards with tape.py.
#   sh tools/film/tape.sh <name> "<plan>" <game args...>
# The plan: stretches "<until s>@<speed>x[/<keep every nth frame>]" from
# time zero (a test sapper's blast, a test blast's moment, or ZERO=<game s>):
#   "3@0.25x/1,30@1x/6,300@1x/30"   slow motion (240 frames a game second,
#   all kept) for 3 s, then ten frames a second to 30 s, then two a second.
# Frames and index.csv land in out/tape/<name>/ (packed to JPEG unless
# KEEP_PNG=1); then: python tools/film/tape.py activity out/tape/<name>
# Other settings go in the environment as usual (DFT_SLOT_CUTTERS=0 for the old cutters,
# DFT_SAPPER_AT=<game s> to send a test sapper later, DFT_TUNE=...).
S=$(cd "$(dirname "$0")" && pwd)
name=$1; plan=$2; shift 2
cd "$S/../../game"
d=../out/tape/$name; mkdir -p "$d"
env DFT_TAPE="$plan" DFT_TAPE_DIR="$d" ${ZERO:+DFT_TAPE_ZERO=$ZERO} timeout ${TIMEOUT:-2400} ${DFT_EXE:-./target/release/dark-forest.exe} --corner --size 1280x720 --background --no-autosave "$@" 2> "$d/err.txt" > /dev/null
grep "^tape\|test sapper" "$d/err.txt"
[ -n "$KEEP_PNG" ] || python "$S/tape.py" pack "$d"
python "$S/tape.py" info "$d"
