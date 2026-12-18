import json
F=json.load(open('freq.json'))['rows']; T=json.load(open('types.json',encoding='utf8'))
print("| Lists | Card | Type | Engine key |\n|---|---|---|---|")
for c,n,t,o,k in F:
    ty=T[c]['t']
    if o or 'Creature' in ty or n<5 or c in('Swamp','Island','Mountain'): continue
    print(f"| {n} | {c} | {ty.replace(chr(0xfffd),'-')} | {k or ''} |")
print("\nNot in cards.json (type from Scryfall):",', '.join(c for c,n,t,o,k in F if t is None and not o and 'Creature' not in T[c]['t'] and n>=5))
