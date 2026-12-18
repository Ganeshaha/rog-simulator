import json,glob,os,re,collections,sys
import os; R=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..') + '/'
types={}
for f in ['data/cards.json','data/cards_dack.json','research/10_opponents/cards_extra.json','data/grixis_noncreature_detail.json']:
    try:
        d=json.load(open(R+f,encoding='utf8'))
        if isinstance(d,dict):
            for k,v in d.items():
                if isinstance(v,dict) and 'type_line' in v: types[k]=v['type_line']
        else:
            for v in d:
                if 'type_line' in v: types[v['name']]=v['type_line']
    except Exception as e: print('skip',f,e)
def load(p):
    s=[];src=''
    for l in open(p,encoding='utf8'):
        if l.startswith('# source'): src=l.split(':',1)[1].strip()
        if l.startswith('#') or not l.strip() or l.startswith('~~'): continue
        n,c=l.strip().split(' ',1); s.append(c)
    return s,src
ours=set()
for l in open(R+'research/15_review/recommended.txt',encoding='utf8'):
    if l.startswith('#') or l.startswith('~~') or not l.strip(): continue
    ours.add(l.strip().split(' ',1)[1])
groups={'rs':'Rog+Silas','rt':'Rog+Tymna','rv':'Rog+Tevesh','rh':'Rog+Thrasios','ri':'Rog+Ishai','ry':'Rog+Reyhan'}
data={}
for g in groups:
    data[g]=[set(load(f)[0]) for f in sorted(glob.glob(R+f'research/19_web/lists/{g}[0-9]*.txt'))]
def tab(gs):
    L=[s for g in gs for s in data[g]];return L
json.dump({k:[sorted(s) for s in v] for k,v in data.items()},open(R+'research/19_web/raw/all_lists.json','w'))
miss=set()
def isc(c):
    t=types.get(c)
    if t is None: miss.add(c); return None
    return 'Creature' in t
for name,gs in [('Silas',['rs']),('Silas+Tymna+Tevesh (B/x + R)',['rs','rt','rv']),('all',list(groups))]:
    L=tab(gs); n=len(L); cnt=collections.Counter(c for s in L for c in s)
    print('==',name,n)
    out=[(c,k) for c,k in cnt.most_common() if c not in ours]
    print('NOT OURS:',[(c,k) for c,k in out if k>=n*0.15][:120])
    print('OURS NOBODY:',sorted(c for c in ours if cnt[c]==0))
    print('OURS freq<10%:',sorted((c,cnt[c]) for c in ours if 0<cnt[c]<n*0.1))
print(len(miss))
