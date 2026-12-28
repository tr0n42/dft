#!/bin/sh
# Film one of the units built before the rigs in a tier (dft-sim units/tiers.rs), from the game:
#   sh tools/film/unitfilm.sh <unit> <tier> [extra game args...]
# unit: cutter hauler sapper accumulator tunneler heatsink forester abductor; tier: normal elite oc.
# Each unit has its own take below (body, camera, when, how long, zoom), found by scouting where
# and when each one works (DFT_UNITDBG=1: the game logs every specialist, hauler, flock and
# Accumulator every 5 game s, and the LEECH's steam):
#   the specialists are made free (--summon, DFT_SUMMON_AT) and followed: the bodies build none of
#   their own in the first minutes, so --watch found nothing. A summoned heat sink finds magma only
#   on the 30 km dev planet; a summoned forester or abductor flies far on it (to the thickest life),
#   so those two are on the dev planet at its own 5 km; the tunneler on the tunneler testbed (on
#   the dev planet it hung at its mouth, or flew for minutes). Away from the top the clip is turned
#   level by the unit's own angle (see below).
#   cutters: --follow cuts (the view eased onto where the busiest flock is cutting; until they cut,
#   over that flock); haulers: --follow hauler (over the busiest flock, then up with the first to
#   lift off); the Accumulator: --follow acc, the whole walker.
# The game runs at 30x to the take's start (--speed 5), then frame-locked (tools/film/tape.sh).
# Any of the take's numbers can be set in the environment: BODY KM FROM LEN MPP SPEED UP RUP
# SUMMON_AT PLAN (the tape's plan) CAM (the camera flags).
# (UP: the crop shifted up the screen, px; between 40 and 90 it leaves out the Watch panel at the
# bottom left and the stats at the top right.)
# The clip is out/units/<unit>-<tier>.webp (and .png); the tape out/tape/unit-<unit>-<tier>/.
unit=$1; tier=$2
shift 2
b=dev-planet; k=30; at=30; from=60; len=12; mpp=0.15; sp=1; up=50; rup=6; cam=""
case $unit in
  cutter)      cam="--follow cuts"; from=100; len=16; mpp=0.09; rup=0; sp=1.3;;
  hauler)      cam="--follow hauler"; from=110; len=110; mpp=0.28; rup=15; sp=2;;
  accumulator) cam="--follow acc"; from=60; len=30; mpp=0.8; rup=50; sp=2.5; up=70;;
  sapper)      cam="--summon sapper"; from=68; len=40; mpp=0.25; sp=3;;
  tunneler)    b=test-tunnelers; k=""; cam="--summon tunneler"; from=150; len=60; mpp=0.12; sp=4;;
  heatsink)    cam="--summon heatsink"; from=72; len=16; mpp=0.12; sp=1.5;;
  forester)    k=""; cam="--summon forester"; from=244; len=24; mpp=0.2; sp=2;;
  abductor)    k=""; cam="--summon abductor"; from=70; len=24; mpp=0.32; sp=2; up=40;;
  *) echo "no unit called $unit"; exit 1;;
esac
# (The Overclocked hauler's BLOAT hold takes twice the load: the first lifts off near game 295.)
[ $unit$tier = hauleroc ] && { from=270; len=70; }
# (The Overclocked heat sink's LEECH bursts are a 15% chance a second at work: a longer take.)
[ $unit$tier = heatsinkoc ] && { len=20; sp=2; }
body=${BODY:-$b}; km=${KM-$k}; from=${FROM:-$from}; len=${LEN:-$len}; mpp=${MPP:-$mpp}
sp=${SPEED:-$sp}; up=${UP:-$up}; rup=${RUP:-$rup}; cam=${CAM:-$cam}
# The view starts over the top of the map, where DFT_TOP_START=1 lands the swarm.
if [ -n "$km" ]; then r=$((km * 1000)); size="--radius-km $km"; else
  r=$(grep -m1 '^radius_m' data/bodies/$body.toml | tr -dc '0-9'); size=""; fi
name=unit-$unit-$tier
mkdir -p out/units
rm -rf out/tape/$name
case $cam in *--follow*) cam="$cam --rig-up $rup";; esac
DFT_UNITDBG=1 DFT_SUMMON_AT=${SUMMON_AT:-$at} DFT_TOP_START=1 ZERO=$from TIMEOUT=${TIMEOUT:-900} KEEP_PNG=1 \
  sh tools/film/tape.sh $name "${PLAN:-${len}@1x/6}" --body $body $size --speed 5 --tier $unit:$tier \
  --view ${VIEW:-0,$((r + 20))},$mpp --no-fog $cam "$@" > /dev/null 2>&1
# The ground's up: the followed specialist's direction round the body over the take (the median of
# its DFT_UNITDBG lines), so the clip is turned level when it works away from the top; else the top.
kind=$(echo "$cam" | sed -n 's/.*--summon \([a-z]*\).*/\1/p' | sed 's/heatsink/heat-sink_bot/')
ang=$(awk -v k="$kind" -v t0=$from -v t1=$((from + len)) '$1 == "unit" && $4 == k && $8 != 9 && $3 >= t0 && $3 <= t1 { print $12 }' out/tape/$name/err.txt | sort -g | awk '{ v[NR] = $1 } END { if (NR) print v[int((NR + 1) / 2)]; else print 1.5708 }')
# The clip's stretch of the take: all of it, but for the hauler, from 14 s before the first hauler
# lifts off full (--follow hauler: the view over the busiest flock, where its haulers hang filling,
# then up with the first to lift off; the game logs "follow hauler <id> at game <s>") to 5 s after:
# an Elite or Overclocked hold fills at its own pace, so the take is long and the clip found in it.
c0=0; c1=$len
if [ $unit = hauler ]; then
  lift=$(sed -n 's/^follow hauler [0-9]* at game \([0-9]*\).*/\1/p' out/tape/$name/err.txt | head -1)
  [ -n "$lift" ] && { c0=$((lift - from - 14)); c1=$((lift - from + 5)); }
fi
python tools/film/rigclip.py out/tape/$name out/units/$unit-$tier.webp $c0 $c1 --w ${W:-640} --h ${H:-400} --up $up --fps 10 --speed $sp --angle ${ANGLE:-$ang}
