import json,re,sys,collections
d=json.load(open('data/cards.json',encoding='utf-8'))
keys=collections.Counter()
for v in d.values(): keys.update(v.keys())
print('fields:',dict(keys))
main=[];cmd=[];sec=None
for l in open(sys.argv[1],encoding='utf-8'):
    l=l.rstrip('\n').rstrip('\r')
    if l.startswith('~~'): sec='c' if 'Command' in l else 'm'; continue
    m=re.match(r'^(\d+)\s+(.+?)\s*$',l)
    if not m: continue
    (cmd if sec=='c' else main).extend([m.group(2)]*int(m.group(1)))
print('commanders',cmd,'main',len(main),'unique',len(set(main)))
dup=[k for k,v in collections.Counter(main+cmd).items() if v>1]; print('dups',dup)
ALLOWED=set('UBR')
for n in main+cmd:
    if n not in d: print('MISSING in cards.json',n); continue
    c=d[n]
    ci=c.get('color_identity')
    syms=set(re.findall(r'\{([^}]+)\}',(c.get('mana_cost') or '')+' '+(c.get('oracle_text') or '')))
    cols=set()
    for s in syms:
        for ch in re.findall(r'[WUBRG]',s): cols.add(ch)
    cols|=set(c.get('colors') or [])
    tl=c.get('type_line','')
    for t,cc in (('Plains','W'),('Island','U'),('Swamp','B'),('Mountain','R'),('Forest','G')):
        if t in tl: cols.add(cc)
    if ci is not None and set(ci)-ALLOWED: print('CI FIELD VIOLATION',n,ci)
    if cols-ALLOWED: print('derived identity outside UBR:',n,sorted(cols),'|',c.get('mana_cost'),'|',tl)
    if 'Creature' in tl and n not in cmd: print('CREATURE:',n,tl)
    if n in main:
        print(f"{n:32s} {c.get('mana_cost') or '':12s} {tl:40s} ci={ci}")
