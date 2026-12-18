cd "$(dirname "$0")/../../.."
for t in 0 1 2 3 4; do
  rm -rf out/tape/mob$t
  DFT_EXE=./target/claude/release/dark-forest.exe DFT_ACC_TIER=$t DFT_TOP_START=1 DFT_LOOK_ACC=0.7 DFT_NO_RECORD=1 KEEP_PNG=1 TIMEOUT=3000 sh tools/film/tape.sh mob$t "6@1x/0,40@1x/6,95@4x/0,215@1x/6" --body dev-planet --radius-km 25 2>&1 | tail -2
done
echo ALLDONE
