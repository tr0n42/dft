#!/bin/sh
# Film one of the units built before the rigs in a tier (dft-sim units/tiers.rs), from the game:
#   sh tools/film/unitfilm.sh <unit> <tier> [from_s] [len_s] [mpp] [extra game args...]
# unit: sapper (made free at game 30 s and followed by the camera), tunneler, heatsink, forester,
# abductor (the body's own first one watched: --watch; not with --summon, the two fought over the
# view, and a summoned heat sink found no work),
# cutter, hauler (the busiest flock, the view over the swarm's start), accumulator (the first).
# The clip is out/units/<unit>-<tier>.webp (and .png); the tape out/tape/unit-<unit>-<tier>/.
unit=$1; tier=$2; from=${3:-40}; len=${4:-12}; mpp=${5:-0.12}
shift 5 2>/dev/null || shift $#
body=${BODY:-dev-planet}
name=unit-$unit-$tier
case $unit in
  heatsink) watch="heat-sink bot"; follow="--watch";;
  sapper) watch=$unit; follow="--summon";;
  tunneler|forester|abductor) watch=$unit; follow="--watch";;
  cutter|hauler) watch=""; follow="--follow flock";;
  accumulator) watch=""; follow="--follow acc";;
  *) watch=""; follow="";;
esac
mkdir -p out/units
if [ -n "$watch" ]; then
  DFT_TOP_START=1 ZERO=$from TIMEOUT=${TIMEOUT:-500} KEEP_PNG=1 sh tools/film/tape.sh $name "${len}@1x/6" \
    --body $body --radius-km ${KM:-30} --tier $unit:$tier --view ${VIEW:-0,30020},$mpp --no-fog $follow "$watch" "$@" > /dev/null 2>&1
else
  DFT_TOP_START=1 ZERO=$from TIMEOUT=${TIMEOUT:-500} KEEP_PNG=1 sh tools/film/tape.sh $name "${len}@1x/6" \
    --body $body --radius-km ${KM:-30} --tier $unit:$tier --view ${VIEW:-0,30020},$mpp --no-fog $follow --rig-up ${RUP:-6} "$@" > /dev/null 2>&1
fi
python tools/film/rigclip.py out/tape/$name out/units/$unit-$tier.webp 0 $len --w ${W:-640} --h ${H:-400} --up ${UP:-0} --fps 10 --angle 1.5708
