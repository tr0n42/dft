#!/bin/sh
# Skeptical pass films at the wooded hill on the 30 km Dev planet.
#   sh tools/film/review.sh <outdir> [quick|tail|all] [name...]
# quick (default): every kind, shots to 20 s after the blast (the blast
#   itself: flash, fireball, dome, crater, settling).
# tail: the residual effects (clouds fading, specks, slopes settling, scars)
#   on three kinds only, shots 30 to 160 s; the game runs fast between them.
# Names limit the run to those films (e.g. nuc-surface-10kt kin-rod-shallow).
# BODY=dev-planet-earth-g films the same hill at Earth's pull (flying rock).
cd "$(dirname "$0")/../.."
out=$1; mode=${2:-quick}; shift; [ $# -gt 0 ] && shift; only="$*"
mkdir -p "$out"
f() {
  name=$1; mpp=$2; shots=$3; shift 3
  if [ -n "$only" ] && ! echo " $only " | grep -q " $name "; then return; fi
  t0=$(date +%s)
  COLS=4 sh tools/film/film.sh "$out/$name.png" "$shots" --body "${BODY:-dev-planet}" --radius-km 30 --view -2500,30330,$mpp --units sapper "$@" >/dev/null 2>&1
  # (Its recording, to replay in a test: see tests/replay.rs.)
  cp logs/film.dftrec "$out/$name.dftrec" 2>/dev/null
  echo "$name done in $(( $(date +%s) - t0 )) s"
}
Q="${QS:-0.02,0.1,0.3,0.8,2,5,10,20}"
T="30,60,110,160"
if [ "$mode" = quick ] || [ "$mode" = all ]; then
  f nuc-surface-10kt 0.6 "$Q" --test-blast 10,0
  f nuc-surface-1mt 3.0 "$Q" --test-blast 1000,0
  f nuc-air-100kt 1.5 "$Q" --test-blast 100,-300
  f nuc-air-10mt 6.0 "$Q" --test-blast 10000,-2000
  f conv-buried-10kt 0.5 "$Q" --test-blast 10,,conv
  f conv-surface-10kt 0.5 "$Q" --test-blast 10,0,conv
  f anti-buried-10kt 0.6 "$Q" --test-blast 10,,anti
  f anti-surface-100kt 2.0 "$Q" --test-blast 100,0,anti
  f anti-air-100kt 2.0 "$Q" --test-blast 100,-200,anti
  f fissure-100kt 1.0 "$Q" --test-blast 100,,fissure
  f kin-slug-steep 1.0 "$Q" --test-blast 100,0,kinetic
  f kin-rod-shallow 1.5 "$Q" --test-blast 100,0,kinetic,2000000000,15,20,25
fi
if [ "$mode" = tail ] || [ "$mode" = all ]; then
  f tail-nuc-surface-1mt 3.0 "$T" --test-blast 1000,0
  f tail-conv-buried-10kt 0.5 "$T" --test-blast 10,,conv
  f tail-kin-rod-shallow 1.5 "$T" --test-blast 100,0,kinetic,2000000000,15,20,25
fi
