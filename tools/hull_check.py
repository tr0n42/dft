import tomllib, glob, os, re, sys, subprocess
# Checks every hull sheet (data/hulls/*.toml): keys known, meta prices, line order, every
# research key read by the code. The sheet checker agent wrote it (30 Dec). Run: python tools/hull_check.py .
root = sys.argv[1]
os.chdir(root)
HULL = {'title','does','enabled','elite','research','kg','e','build_s','keep','per_cutters','after_min','line','meta'}
LINE = {'name','after','level'}
LEVEL = {'name','kg','e','does','mult','upgrade'}
META = {'key','name','does','kg','cores','core_n','growth','max','economy','set','strength','after','branch','hull','order'}
eco = tomllib.load(open('data/economy.toml','rb'))
def merge(b,o):
    for k,v in o.items():
        if isinstance(v,dict) and isinstance(b.get(k),dict): merge(b[k],v)
        else: b[k]=v
sheets={}
for f in sorted(glob.glob('data/hulls/*.toml')):
    k=os.path.basename(f)[:-5]; d=tomllib.load(open(f,'rb')); sheets[k]=d
eco.setdefault('hulls',{})
for k,d in sheets.items():
    s={x:y for x,y in d.items() if x!='meta'}
    merge(s, eco['hulls'].get(k,{})); eco['hulls'][k]=s
for sc in ['pebble','tutorial-0']:
    p=f'data/scenarios/{sc}.toml'
    s=tomllib.load(open(p,'rb'))
    if 'economy' in s:
        e2={}; 
import copy
peb=copy.deepcopy(eco); merge(peb, tomllib.load(open('data/scenarios/pebble.toml','rb')).get('economy',{}))
camp=tomllib.load(open('data/campaign.toml','rb'))
keys={u['key'] for u in camp['upgrade']}
allmeta=[]
for k,d in sheets.items():
    for m in d.get('meta',[]):
        if m['key'] in keys: print('DUP meta key',m['key'])
        keys.add(m['key']); allmeta.append((k,m))
src=''.join(open(f,encoding='utf8').read() for f in glob.glob('src/**/*.rs',recursive=True))
def has(path, tree):
    t=tree
    for p in path.split('.'):
        if not isinstance(t,dict) or p not in t: return False
        t=t[p]
    return True
for k,d in sheets.items():
    for x in d:
        if x not in HULL: print(k,'unknown top key',x)
    names={l['name']:len(l['level']) for l in d.get('line',[])}
    for l in d.get('line',[]):
        for x in l:
            if x not in LINE: print(k,l['name'],'unknown line key',x)
        if 'after' in l:
            n,_,c=l['after'].partition(':')
            if n not in names: print(k,l['name'],'after unknown line',n)
            elif int(c or 1)>names[n]: print(k,l['name'],'after needs',c,'of',names[n])
        prev=0
        for lv in l['level']:
            for x in lv:
                if x not in LEVEL: print(k,l['name'],lv['name'],'unknown level key',x)
            if lv['kg']<prev: print(k,l['name'],lv['name'],'kg falls along line')
            prev=lv['kg']
            for mk in lv.get('mult',{}):
                if '"%s"'%mk not in src and not mk.startswith(('cutter.','hauler.','cargo.','furnace.','energy.')):
                    print(k,l['name'],lv['name'],'mult key not literal in src:',mk)
for k,m in allmeta:
    for x in m:
        if x not in META: print(k,m['key'],'unknown meta key',x)
    for a in m.get('after',[]):
        if a not in keys: print(k,m['key'],'after unknown',a)
    for tbl in ('set','economy'):
        for p in m.get(tbl,{}):
            if not has(p,peb): print(k,m['key'],tbl,'path not in economy toml:',p)
print('checked',len(sheets),'sheets',len(allmeta),'meta')
