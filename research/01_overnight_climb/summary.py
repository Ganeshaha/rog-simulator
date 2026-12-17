import json, sys, os, glob, re
D = sys.argv[1]
def names(f): return sorted(m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in open(f, encoding='utf-8')) if m)
lists = {}
for f in sorted(glob.glob(D + '/start_*.txt') + glob.glob(D + '/c?_*.txt')) + ['decks/custom/poly_rog_protected_light.txt']:
    lists[os.path.basename(f)[:-4]] = names(f)
def st(n, tag):
    try: return json.load(open(f'{D}/final/{n}__{tag}.json'))['base']
    except Exception: return None
def line(n, tag):
    try: return open(f'{D}/final/{n}__{tag}.txt', encoding='utf-8').read().split('\n')[1].strip()
    except Exception: return '(missing)'
print('Final check: 300,000 games per list on a seed no search used. Score = 1.25 x turn 1 + 1 x turn 2 + 0.25 x turn 3,')
print('with an attempt that has no protection counted at the stated fraction.\n')
same = {}
for n, l in lists.items(): same.setdefault(tuple(l), []).append(n)
for grp in same.values():
    if len(grp) > 1: print('identical lists:', ', '.join(grp))
print()
for tag, title in (('nb0.5', 'unprotected attempt counts 0.5 (the main measure)'), ('nb0.75', 'unprotected counts 0.75'), ('nb0.33', 'unprotected counts 0.33'), ('hold', 'unprotected counts 0.5, mulligans hold protection (--keepProt 1000)')):
    print('== ' + title)
    rows = [(st(n, tag), n) for n in lists]
    rows = [(s['score'], n) for s, n in rows if s]
    for sc, n in sorted(rows, reverse=True): print(f'  {100*sc:6.2f}  {n:22}  {line(n, tag)}')
    print()
rows = [(st(n, 'nb0.5')['score'], n) for n in lists if st(n, 'nb0.5') and n != 'poly_rog_protected_light']
if rows:
    best = max(rows)[1]
    open(D + '/best.txt', 'w').write(best)
    base = lists.get('start_light', [])
    print(f'Best on the main measure: {best}')
    print('  out vs start_light:', ', '.join(x for x in base if x not in lists[best]) or '-')
    print('  in  vs start_light:', ', '.join(x for x in lists[best] if x not in base) or '-')
    print('\nThe list:\n' + '\n'.join(lists[best]))
