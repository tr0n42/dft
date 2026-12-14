#!/bin/sh
# The motion audit's standard run: grow a swarm, then watch one flock while
# the camera glides through every zoom step at 1x. Prints the audit's totals
# shot by shot.  sh audit.sh <tag> [env assignments...]
cd "$(dirname "$0")/../../game"; mkdir -p ../out/flow-audit
tag=$1; shift
PLAN="grow:35,speed1:0.3,zoom0.3:8,glide1.5:5,zoom1.5:6,glide0.3:5,glide3:5,zoom3:6,glide0.3:5,glide4.6:5,zoom4.6:5,glide8:5,zoom8:5,glide0.3:8,zoom0.3:6"
env DFT_FLOWAUDIT=1 "$@" timeout 400 ./target/release/dark-forest.exe --corner --size 1280x720 --background --no-autosave --no-fog --speed 4 --camera "$PLAN" 2>&1 | grep "flowaudit" > ../out/flow-audit/$tag.txt
python - "$tag" <<'PY'
import re,sys
tag=sys.argv[1]
L=open(f'../out/flow-audit/{tag}.txt').read().splitlines()
prev=None; name='start'
def parse(l):
    m=re.search(r'watched (\d+) \| jumps: steady (\d+) zooming (\d+) at a method change (\d+) \| pops: steady (\d+) zooming (\d+) at a method change (\d+) in clouds (\d+)(?: through haulers (\d+))? \| worst jump (\d+)',l)
    return [int(x or 0) for x in m.groups()] if m else None
print(f"{'shot':<12}{'watched':>9}{'jumps':>7}{'pops':>7}{'at-step':>8}{'cloud':>7}{'hauler':>7}")
i=0
while i<len(L):
    l=L[i]
    m=re.match(r'flowaudit shot \d+ (\S+) begins',l)
    if m and i+1<len(L):
        v=parse(L[i+1])
        if v and prev:
            d=[a-b for a,b in zip(v,prev)]
            print(f"{name:<12}{d[0]:>9}{d[1]+d[2]:>7}{d[4]+d[5]:>7}{d[3]+d[6]:>8}{d[7]:>7}{d[8]:>7}")
        if v: prev=v
        name=m.group(1); i+=2; continue
    i+=1
v=parse(L[-1])
if v and prev:
    d=[a-b for a,b in zip(v,prev)]
    print(f"{name:<12}{d[0]:>9}{d[1]+d[2]:>7}{d[4]+d[5]:>7}{d[3]+d[6]:>8}{d[7]:>7}{d[8]:>7}")
    print(f"{'TOTAL':<12}{v[0]:>9}{v[1]+v[2]:>7}{v[4]+v[5]:>7}{v[3]+v[6]:>8}{v[7]:>7}{v[8]:>7}   worst jump {v[9]} m")
PY
