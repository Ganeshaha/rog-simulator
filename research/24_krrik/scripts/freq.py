import json,glob,re,collections,sys
root='../../'
L=[]
for f in sorted(glob.glob('lists/k*.txt')):
    s=set()
    for ln in open(f,encoding='utf8'):
        m=re.match(r'(\d+) (.+)',ln)
        if m and not ln.startswith('#'): s.add(m[2].strip())
    s.discard("K'rrik, Son of Yawgmoth"); L.append(s)
ours=set()
for ln in open(root+'decks/custom/poly_rog_final.txt',encoding='utf8'):
    m=re.match(r'1 (.+)',ln)
    if m: ours.add(m[1].strip())
C=json.load(open(root+'data/cards.json',encoding='utf8'))
src=open(root+'src/sim/tables.rs',encoding='utf8').read()
n2k=dict(re.findall(r'\("([^"]+)", "([A-Z0-9_]+)"\)',src[src.index('NAME2KEY'):].split(';')[0]))
cnt=collections.Counter(c for s in L for c in s)
rows=[]
for c,n in cnt.most_common():
    t=C.get(c,{}).get('type_line') if c in C else None
    rows.append((c,n,t,c in ours,n2k.get(c)))
json.dump(dict(nlists=len(L),rows=rows),open('freq.json','w'))
print(len(L))
print('NOT OURS, noncreature or unknown:')
for c,n,t,o,k in rows:
    if o or n<3: continue
    if t and 'Creature' in t: continue
    print(f"{n}\t{c}\t{t}\t{k}")
