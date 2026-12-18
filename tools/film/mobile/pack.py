"""The Accumulator test-planet page (artifact slug fcd1ecaf-70c5-4773-8334-0d41060899bc): pack a device's taped frames
(out/tape/mob<N>, from film.sh) into 100-frame JPEG sheets and manifest.json under out/mobile-viewer/.
Usage: python tools/film/mobile/pack.py <tier 0-4>; copy index.html beside them; publish the folder."""
import sys, glob, os, json
from PIL import Image
root=os.path.abspath(os.path.join(os.path.dirname(__file__), '../../..')).replace(os.sep, '/')
out=root+'/out/mobile-viewer'
tier=int(sys.argv[1])
FW,FH,COLS,PER=360,360,10,100
CROP=(360,10,920,570)
SEGS=[('Landing and wake',12.0,40.0,(360,160,920,720)),('Walking',95.0,215.0,(360,10,920,570))]
fs=sorted(glob.glob(f'{root}/out/tape/mob{tier}/t+*.png'), key=lambda f: float(os.path.basename(f)[2:-4]))
ts=[(float(os.path.basename(f)[2:-4]),f) for f in fs]
os.makedirs(f'{out}/t{tier}',exist_ok=True)
segs=[]
for si,(label,a,b,CROP) in enumerate(SEGS):
    sel=[(t,f) for t,f in ts if a<=t<=b]
    for k in range(0,len(sel),PER):
        chunk=sel[k:k+PER]
        rows=(len(chunk)+COLS-1)//COLS
        sh=Image.new('RGB',(FW*COLS,FH*rows))
        for q,(t,f) in enumerate(chunk):
            im=Image.open(f).convert('RGB').crop(CROP).resize((FW,FH),Image.LANCZOS)
            sh.paste(im,((q%COLS)*FW,(q//COLS)*FH))
        sh.save(f'{out}/t{tier}/s{si}_{k//PER}.jpg',quality=62,optimize=True)
    segs.append({'label':label,'t0':round(sel[0][0],3),'dt':0.1,'n':len(sel)})
mp=f'{out}/manifest.json'
m=json.load(open(mp)) if os.path.exists(mp) else {'fw':FW,'fh':FH,'cols':COLS,'per':PER,'devices':[[] for _ in range(5)]}
m['devices'][tier]=segs
json.dump(m,open(mp,'w'))
tot=sum(os.path.getsize(p) for p in glob.glob(f'{out}/t{tier}/*.jpg'))
print('tier',tier,segs,'%.1f MB'%(tot/1e6))
