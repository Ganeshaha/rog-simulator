"""Checks on the final list (<out>/final/list.txt), all on games no search used:
  1. what every candidate is worth in the weakest slot (adds), with coloured blanks as a yardstick for "a card that only pitches"
  2. the single swaps that the card values predict to be best, each played out against the list
  3. pairs: two candidates in for the two weakest cards (and for Entomb + Reanimate), to catch cards that are only good together
Usage: certify.py <out dir> <threads> <scale>"""
import json, sys, os, re, subprocess, itertools
D, T, SCALE = sys.argv[1], sys.argv[2], float(sys.argv[3])
def n(x): return str(max(400, int(x * SCALE) // 200 * 200))
O = os.path.abspath('research/02_best_list_search/optimize.exe')
W = ['--weights', '1.25,1,0.25', '--threads', T, '--noBackup', '0.5']
F = f'{D}/final/list.txt'
os.makedirs(f'{D}/final/swaps', exist_ok=True)
txt = open(F, encoding='utf-8').read().replace('\r', '').rstrip('\n') + '\n'
cards = [m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in txt.split('\n')) if m]
keep = [l.strip() for l in open('tools/poly_core.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
pool = [l.strip() for l in open('research/02_best_list_search/cands.txt', encoding='utf-8') if l.strip() and not l.startswith('#') and l.strip() not in cards]
def run(args, out):
    with open(out, 'w', encoding='utf-8') as f: subprocess.run([O] + args, stdout=f, stderr=subprocess.STDOUT)
def variant(name, swaps):
    t = txt
    for a, b in swaps:
        assert f'\n1 {a}\n' in t, a
        t = t.replace(f'\n1 {a}\n', f'\n1 {b}\n')
    p = f'{D}/final/swaps/{name}.txt'
    open(p, 'w', encoding='utf-8', newline='\n').write(t)
    return p
def cmp(name, swaps, games, seed):
    j = f'{D}/final/swaps/{name}.json'
    if not os.path.exists(j): run(['cmp', '--deck', F, '--with', variant(name, swaps), *W, '--seed', str(seed), '--games', n(games), '--json', j], j[:-5] + '.log')
    return json.load(open(j))['diff']
P = lambda v: f'{100*v:+.2f}'

cuts = {r['name']: r['x'] for r in json.load(open(f'{D}/final/cuts.json'))['rows']}
free = sorted((c for c in cuts if c not in keep and c != 'Griselbrand'), key=lambda c: cuts[c]['d'])
print('Weakest cards that may be cut (what the list loses when the card becomes a blank; score points, by turn 2):')
for c in free[:12]: print(f"  {c:32} {P(cuts[c]['d'])} +/- {100*cuts[c]['se']:.2f}   by T2 {P(cuts[c]['by'][1])}")
w1, w2 = free[0], free[1]

# 1. every candidate in the weakest slot
cf = f'{D}/final/cands_plus.txt'
open(cf, 'w', encoding='utf-8', newline='\n').write('\n'.join(pool + ['#BLANK_1', '#BLANK_2', '#BLANK_4']) + '\n')
aj = f'{D}/final/adds.json'
if not os.path.exists(aj): run(['adds', '--deck', F, '--slot', w1, '--cands', cf, *W, '--seed', '990003', '--games', n(60000), '--stop', '--json', aj], f'{D}/final/adds.txt')
adds = {r['name']: r['x'] for r in json.load(open(aj))['rows']}
best = sorted(adds, key=lambda a: -adds[a]['d'])
print(f"\nBest candidates in the slot of {w1} (worth {P(cuts[w1]['d'])} there):")
for a in best[:15]: print(f"  {a:32} {P(adds[a]['d'])} +/- {100*adds[a]['se']:.2f}   by T2 {P(adds[a]['by'][1])}")
print('  (#BLANK_1 / _2 / _4: a blue / black / red card that does nothing but be pitched or imprinted)')

# 2. single swaps predicted to be best, played out on other games
real = [a for a in best if not a.startswith('#')]
pred = [(adds[a]['d'] - cuts[w1]['d'], w1, a) for a in real[:9]] + [(adds[a]['d'] - cuts[w2]['d'], w2, a) for a in real[:3]]  # nine candidates for the weakest card, three for the next
print('\nSingle swaps the card values predict to be best, each against the list on 200,000 other games (second minus first):')
found = []
for i, (g, c, a) in enumerate(pred):
    d = cmp(f's{i:02d}', [(c, a)], 200000, 990004)
    z = d['d'] / d['se'] if d['se'] > 0 else 0
    if z > 2: found.append((c, a, d))
    print(f"  {c:28} -> {a:28} predicted {P(g)}   measured {P(d['d'])} +/- {100*d['se']:.2f}   by T2 {P(d['by'][1])} +/- {100*d['seBy'][1]:.2f}   z {z:+.1f}")
print('  => ' + ('NO single swap beats the list by more than two standard errors.' if not found else 'swaps that look better: ' + '; '.join(f'{c} -> {a}' for c, a, d in found)))

# 3. pairs
print('\nPairs (two in for two out), 40,000 games each; "extra" is what the pair gains beyond the two single swaps added up:')
outs = [(w1, w2)]
if 'Entomb' in free and 'Reanimate' in free and {'Entomb', 'Reanimate'} != {w1, w2}: outs.append(('Entomb', 'Reanimate'))
top = real[:8]
flagged = []
for oi, (o1, o2) in enumerate(outs):
    one1 = {a: cmp(f'p{oi}_a{top.index(a)}', [(o1, a)], 40000, 990005) for a in top}
    one2 = {a: cmp(f'p{oi}_b{top.index(a)}', [(o2, a)], 40000, 990005) for a in top}
    rows = []
    for a, b in itertools.permutations(top, 2):
        if top.index(a) > top.index(b) and (o1, o2) == (w1, w2): continue  # the two weakest slots are near enough the same: one order
        d = cmp(f'p{oi}_{top.index(a)}_{top.index(b)}', [(o1, a), (o2, b)], 40000, 990005)
        rows.append((d['d'], d['d'] - one1[a]['d'] - one2[b]['d'], a, b, d))
    rows.sort(key=lambda r: -r[0])
    print(f"  out: {o1} + {o2}")
    for tot, extra, a, b, d in rows[:8]: print(f"    {a:26} + {b:26} {P(tot)} +/- {100*d['se']:.2f}   extra {P(extra)}")
    for tot, extra, a, b, d in rows:
        if tot > 2 * d['se'] and tot > 0: flagged.append((o1, o2, a, b))
if flagged:
    print('\nPairs that looked better than the list, played again on 200,000 other games:')
    for i, (o1, o2, a, b) in enumerate(flagged[:8]):
        d = cmp(f'v{i:02d}', [(o1, a), (o2, b)], 200000, 990006)
        print(f"  {o1} + {o2} -> {a} + {b}:  {P(d['d'])} +/- {100*d['se']:.2f}   by T2 {P(d['by'][1])}   z {d['d']/d['se'] if d['se'] > 0 else 0:+.1f}")
else:
    print('  => NO pair beats the list by more than two standard errors.')
