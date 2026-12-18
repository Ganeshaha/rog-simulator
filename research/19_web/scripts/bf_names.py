import glob,json,collections,sys
sys.stdout.reconfigure(encoding='utf8')
c=collections.Counter()
for p in glob.glob('bf_lists/bf[0-9]*.txt'):
    for l in open(p,encoding='utf8'):
        if l.startswith('#') or not l.strip(): continue
        c[l.strip().split(' ',1)[1]]+=1
json.dump(c,open('raw/bf_counts.json','w'))
# types
T=json.load(open('raw/scry_types.json',encoding='utf8'))
need=[n for n in c if n not in T]
print('untyped',len(need))
out=[]
for n,k in c.most_common():
    t=T.get(n,{}).get('t','?')
    if 'Land' in t and 'Creature' not in t: continue
    out.append(f"{n}[{k}]")
print('; '.join(out))
