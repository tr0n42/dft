import math, random, sys
from PIL import Image, ImageFilter
OUT='C:/users/tron/Downloads/DFT/out/critic-tmp/director-colony/'
FIRE=[(255,255,240),(255,237,158),(255,204,82),(255,143,41),(209,69,20),(115,38,20),(69,56,51),(97,92,89)]
SOOT=[(97,92,89),(92,87,82),(87,79,74),(79,71,66),(74,64,59),(69,56,51)]
BONE=(168,160,146); BONEL=(205,198,182); ARM=(92,96,104); ARMD=(62,64,72); SIN=(44,50,60); DARK=(22,22,26); LIGHT=(150,156,166)
SKY=(10,9,16)
def sac(img, cx, top, L, f, seed, ph=0.0):
    rnd=random.Random(seed)
    H=L*(1.0-0.2*f)            # tendon length fixed: full sacs squat
    W=L*(0.09+0.25*f)           # half width at the belly
    belly=0.80-0.18*f           # where the belly sits (0 top, 1 tip): low when empty
    nt=4+rnd.randint(0,2)
    phis=sorted([-math.pi/2+math.pi*(k+0.5+0.35*(rnd.random()-0.5))/nt for k in range(nt)])
    pts={}
    tipy=int(top+H)
    for y in range(int(top)+5, tipy):
        t=(y-top)/H
        # bottom-heavy profile: rises slowly from the top node, peaks at belly, closes at tip
        if t<belly: p=math.sin(0.5*math.pi*t/belly)**(1.6-0.9*f)
        else: p=math.cos(0.5*math.pi*(t-belly)/(1-belly))**(0.6)
        r=max(1.5,W*p)
        # drape wrinkles when slack
        r*=1.0+0.12*(1-f)*math.sin(y*0.37+seed)*math.sin(y*0.11)
        for x in range(int(cx-r), int(cx+r)+1):
            u=(x-cx)/r  # -1..1
            if abs(u)>1: continue
            phi=math.asin(max(-1,min(1,u)))
            # nearest tendon
            d=min(abs(phi-q) for q in phis)
            gap=math.pi/nt
            if d<0.07+0.05*(1-f)/(1+r/10) :
                c=BONEL if x<cx else BONE
                # plates along tendon: fixed 4-block scutes with gaps that open with fill
                seg=(y-top)%(5+int(4*f))
                if seg>=5: c=FIRE[4] if f>0.1 else FIRE[6]
                elif seg==0: c=LIGHT
            else:
                s=d/(gap*0.5)  # 0 at tendon, 1 mid-lobe
                lit = u<0
                if f<0.08:
                    c=FIRE[6] if s>0.5 else SOOT[5]
                    if t>0.86 and abs(u)<0.5: c=FIRE[5]
                else:
                    side=[q for q in phis if q<phi]
                    shadow_valley = side and (phi-max(side))<0.12
                    if u>0.15: c=FIRE[6] if (u>0.55 or shadow_valley) else FIRE[5]
                    elif shadow_valley: c=FIRE[5]
                    elif u<-0.45: c=FIRE[4] if (x+y)%2 else FIRE[3]
                    else: c=FIRE[4]
                    if t<0.22: c=ARM if u<0.3 else ARMD
                    if t<0.22 and int((y-top))%5==0: c=LIGHT
                    # core pool low
                    if t>belly-0.12 and t<belly+0.12 and (u+0.25)**2/0.08+((t-belly)/0.13)**2<1+0.3*math.sin(x*1.7+y*0.9) and f>0.2: c=FIRE[2]
            pts[(x,y)]=c
    for (x,y),c in pts.items():
        if 0<=x<img.width and 0<=y<img.height: img.putpixel((x,y),c)
    # top node 
    for y in range(int(top),int(top)+5):
        for x in range(int(cx)-4,int(cx)+5):
            img.putpixel((x,y), LIGHT if y==int(top) else (ARM if x<cx+3 else ARMD))
    img.putpixel((int(cx)+1,int(top)+2),FIRE[3] if f>0.05 else FIRE[5])
    # tip node, heavier
    for y in range(tipy, tipy+6):
        w=4 if y<tipy+4 else 2
        for x in range(int(cx)-w,int(cx)+w+1):
            c=ARM if x<cx else ARMD
            if y==tipy: c=BONE
            if y in (tipy+2,tipy+3) and abs(x-cx)<=1: c=FIRE[2] if f>0.1 else FIRE[5]
            img.putpixel((x,y),c)
    return tipy+6
def line(img,a,b,c,w=1):
    n=int(max(abs(b[0]-a[0]),abs(b[1]-a[1])))+1
    for i in range(n+1):
        t=i/n; x=a[0]+(b[0]-a[0])*t; y=a[1]+(b[1]-a[1])*t+ 6*math.sin(math.pi*t)*(abs(b[0]-a[0])>40)
        for k in range(w):
            img.putpixel((int(x),int(y)+k),c)
def scene(f, name):
    img=Image.new('RGB',(420,300),SKY)
    # centre yoke
    cx,cy=200,40
    for y in range(cy-9,cy+4):
        for x in range(cx-16,cx+14):
            hump = (y> cy-9+ (0 if x<cx-2 else 3)) 
            if hump: img.putpixel((x,y), LIGHT if y==cy-8 or (x>=cx-2 and y==cy-5) else (ARM if y<cy else SIN))
    for x0 in (cx-12,cx-3,cx+10):
        for y in range(cy+4,cy+7):
            for x in range(x0-1,x0+2): img.putpixel((x,y),BONE)
    for y in range(cy-5,cy-1):
        for x in range(cx-1,cx+2): img.putpixel((x,y),FIRE[2] if f>0.05 else FIRE[5])
    line(img,(cx-16,cy-2),(0,cy+20),SIN,3); line(img,(cx+13,cy),(419,cy+30),SIN,3)
    # sacs
    line(img,(cx-12,cy+7),(cx-40,cy+30),SIN,2)
    sac(img,cx-40,cy+30,110,min(1,f*2),3)
    line(img,(cx+10,cy+7),(cx+46,cy+18),SIN,2)
    sac(img,cx+46,cy+18,100,max(0,min(1,f*2-1)),8)
    img.save(OUT+name+'-1m.png')
    big=img.resize((img.width*5//4*2, img.height*5//4*2), Image.NEAREST); big.save(OUT+name+'-08mpp-x2.png')
    far=img.resize((img.width//3,img.height//3),Image.BOX); far.resize((far.width*4,far.height*4),Image.NEAREST).save(OUT+name+'-3mpp-x4.png')
    sil=img.point(lambda v: 0 if v>30 else 255).convert('L'); sil.save(OUT+name+'-sil.png')
    img.filter(ImageFilter.GaussianBlur(4)).save(OUT+name+'-blur.png')
    img.quantize(3).convert('RGB').save(OUT+name+'-3col.png')
    # saturation share
    import colorsys
    px=[p for p in img.getdata() if p!=SKY]
    sat=sum(1 for p in px if colorsys.rgb_to_hsv(*[v/255 for v in p])[1]>0.5)/len(px)
    lum=sorted(0.299*p[0]+0.587*p[1]+0.114*p[2] for p in px)
    print(name,'sat>0.5 share %.2f'%sat,'median lum %.0f'%lum[len(lum)//2])
for f,n in ((0.0,'f00'),(0.25,'f025'),(0.6,'f06'),(1.0,'f10')):
    scene(f,n)
# sheet
ims=[Image.open(OUT+n+'-1m.png') for n in ('f00','f025','f06','f10')]
sh=Image.new('RGB',(840,600)); [sh.paste(im,((i%2)*420,(i//2)*300)) for i,im in enumerate(ims)]; sh.save(OUT+'sheet-1m.png')
ims=[Image.open(OUT+n+'-3mpp-x4.png') for n in ('f00','f10')]
sh=Image.new('RGB',(1120,400)); [sh.paste(im,(i*560,0)) for i,im in enumerate(ims)]; sh.save(OUT+'sheet-3mpp.png')
ims=[Image.open(OUT+n+s) for n in ('f00','f10') for s in ('-sil.png','-3col.png')]
sh=Image.new('RGB',(840,600)); [sh.paste(im.convert('RGB'),((i%2)*420,(i//2)*300)) for i,im in enumerate(ims)]; sh.save(OUT+'sheet-tests.png')
