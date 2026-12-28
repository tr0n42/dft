#!/bin/sh
# Film one rig (dft-sim units/rigs.rs) at work in one tier, from the game, and cut its clip:
#   sh tools/film/rigfilm.sh <kind> <tier> [from_s] [len_s] [mpp] [extra game args...]
# The swarm lands at the top of the map (DFT_TOP_START=1) so the ground is level on screen; the
# rig comes down at game 20 s over the busiest flock and the view follows it. The tape is
# out/tape/rig-<kind>-<tier>/, the clip out/units/<kind>-<tier>.webp (and .png, its middle
# frame). BODY= picks the body (dev-planet, 30 km), W/H the clip's size, UP the crop's lift,
# FOG=1 keeps the fog of war on (the dowser's sounding lifts it).
kind=$1; tier=$2; from=${3:-45}; len=${4:-14}; mpp=${5:-0.07}
shift 5 2>/dev/null || shift $#
body=${BODY:-dev-planet}
name=rig-$kind-$tier
nofog=--no-fog; [ "${FOG:-0}" = 1 ] && nofog=
mkdir -p out/units
DFT_TOP_START=1 DFT_RIGDBG=1 ZERO=$from TIMEOUT=${TIMEOUT:-400} KEEP_PNG=1 sh tools/film/tape.sh $name "${len}@1x/6" \
  --body $body --radius-km ${KM:-30} --rig $kind:$tier --rig-at 20 --view 0,30000,$mpp $nofog "$@" > /dev/null 2>&1
python tools/film/rigclip.py out/tape/$name out/units/$kind-$tier.webp 0 $len --w ${W:-640} --h ${H:-400} --up ${UP:-40} --fps 10
