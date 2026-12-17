"""Held-out comparison of every list the search produced. Writes <out>/best.txt (path of the best list on the main measure)."""
import json, sys, os, glob, re
D = sys.argv[1]
def names(f): return sorted(m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in open(f, encoding='utf-8')) if m)
files = sorted(glob.glob('research/02_best_list_search/start_*.txt')) + sorted(glob.glob(D + '/a?_*.txt')) + sorted(glob.glob(D + '/b?_*.txt'))
files = [f.replace('\\', '/') for f in files]
lists = {os.path.basename(f)[:-4]: (f, names(f)) for f in files}
def js(n, tag):
    try: return json.load(open(f'{D}/hold/{n}__{tag}.json'))
    except Exception: return None
base = lists['start_light'][1]
print('Every list on the same 200,000 games, which no search used. Score = 1.25 x turn 1 + 1 x by turn 2 share + 0.25 x turn 3,')
print('an attempt without protection counting half (main measure), 0.75 or 0.33. "vs light" is paired: same shuffles.\n')
same = {}
for n, (f, l) in lists.items(): same.setdefault(tuple(l), []).append(n)
for grp in same.values():
    if len(grp) > 1: print('identical lists:', ', '.join(grp))
rows = []
for n, (f, l) in lists.items():
    c = js(n, 'cmp')
    if not c: continue
    o, d = c['other'], c['diff']
    s75, s33 = js(n, 'nb0.75'), js(n, 'nb0.33')
    rows.append((o['score'], n, o, d, s75['base']['score'] if s75 else float('nan'), s33['base']['score'] if s33 else float('nan')))
rows.sort(reverse=True)
print(f"\n{'list':16} {'score':>7} {'vs light':>9} {'+/-':>5}   {'T1':>5} {'by T2':>6} {'by T3':>6} {'free bk T2':>10}   {'score .75':>9} {'score .33':>9}   changed cards")
for sc, n, o, d, s75, s33 in rows:
    ch = len([x for x in lists[n][1] if x not in base])
    print(f"{n:16} {100*sc:7.2f} {100*d['d']:+9.2f} {100*d['se']:5.2f}   {100*o['by'][0]:5.1f} {100*o['by'][1]:6.1f} {100*o['by'][2]:6.1f} {100*o['free'][1]:10.1f}   {100*s75:9.2f} {100*s33:9.2f}   {ch}")
best = rows[0][1]
open(D + '/best.txt', 'w').write(lists[best][0])
print(f'\nBest on the main measure: {best}')
for n, (f, l) in lists.items():
    if n == 'start_light': continue
    print(f'\n{n} vs start_light')
    print('  out:', ', '.join(x for x in base if x not in l) or '-')
    print('  in: ', ', '.join(x for x in l if x not in base) or '-')
# cards every explored list agrees on / disagrees on
fin = [set(l) for n, (f, l) in lists.items() if not n.startswith('start_')]
if fin:
    allc, anyc = set.intersection(*fin), set.union(*fin)
    print(f'\nIn all {len(fin)} searched lists: {len(allc)} cards. In some but not all: {len(anyc - allc)}:')
    for c in sorted(anyc - allc): print(f"  {c:34} in {', '.join(n for n, (f, l) in lists.items() if not n.startswith('start_') and c in l)}")
