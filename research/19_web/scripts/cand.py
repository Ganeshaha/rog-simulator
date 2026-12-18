import json,collections,sys
sys.stdout.reconfigure(encoding='utf8')
D=json.load(open('raw/all_lists.json',encoding='utf8')); T=json.load(open('raw/scry_types.json',encoding='utf8'))
ours=set()
for l in open('../15_review/recommended.txt',encoding='utf8'):
    if l.startswith('#') or l.startswith('~~') or not l.strip(): continue
    ours.add(l.strip().split(' ',1)[1])
G=['rs','rv','rt','ri','ry']; 
C={g:collections.Counter(c for s in D[g] for c in s) for g in D}
N={g:len(D[g]) for g in D}
rows=[]
for c in set().union(*[C[g] for g in G]):
    if c in ours: continue
    t=T.get(c,{}); tl=t.get('t','?'); ci=t.get('ci','?')
    if 'Basic' in tl: continue
    if 'Creature' in tl and c!='Griselbrand': continue
    if ci!='?' and set(ci)-set('UBR'): continue
    tot=sum(C[g][c] for g in G)
    rows.append((c,tl,t.get('cmc'),[C[g][c] for g in G],tot))
rows.sort(key=lambda r:-r[4])
print('N',[N[g] for g in G],sum(N[g] for g in G))
for r in rows[:110]: print(r[0],'|',r[1],'|',r[2],'|',r[3],'|',r[4])
print('---ours not played')
tot=collections.Counter()
for g in G+['rh']:
    for c in ours: tot[c]+=C[g][c]
print([ (c,[C[g][c] for g in G+['rh']]) for c in sorted(ours) if sum(C[g][c] for g in G)<=3])
