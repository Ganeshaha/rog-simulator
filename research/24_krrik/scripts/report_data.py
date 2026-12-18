import json,re
F=json.load(open('freq.json')); T=json.load(open('types.json',encoding='utf8'))
rows=F['rows']; N=F['nlists']
out=[]
print("NONCREATURE not ours (n>=3):")
for c,n,t,o,k in rows:
    t=T[c]['t']
    if o or 'Creature' in t or n<3 or t.startswith('Basic') or 'Land' in t and 'Artifact' not in t and False: continue
    print(f"{n}|{c}|{t}|{T[c]['cmc']}|{k}|{T[c]['o'][:130].replace(chr(10),' ')}")
print("CREATURES >=20:")
print(', '.join(f"{c} {n}" for c,n,t,o,k in rows if 'Creature' in T[c]['t'] and n>=20))
print("OURS in lists:")
print(', '.join(f"{c} {n}" for c,n,t,o,k in rows if o))
