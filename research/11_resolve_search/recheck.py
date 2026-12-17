"""Fixed-size check of the list the climbs found, scored by the chance that the attempt resolves (--resist; same method as
research/04_recheck/recheck.py). Repeats until no swap survives:
  1. survey: every card of the list against a blank, every candidate in the weakest slot (early stopping, 60,000 games)
  2. the weak cards and the best candidates again on a fixed 120,000 games each (no early stopping, so no bias)
  3. the ten swaps those values predict to be best, each against the list on 300,000 other games; one that wins by two
     standard errors is played again on a third set
  4. the best swap that won twice is made, and it starts over
Then the final list's own numbers, and against the list it started from.
Usage (from the repository root): python research/11_resolve_search/recheck.py <start list> <threads>
  -> research/11_resolve_search/recheck/report.txt and final.txt"""
import json, sys, os, re, subprocess, ctypes, shutil
try: ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)   # keep Windows awake while this runs
except Exception: pass
START, T = sys.argv[1], sys.argv[2]
O = os.path.abspath(os.environ.get('RC_EXE', 'research/11_resolve_search/optimize.exe'))
D = os.environ.get('RC_DIR', 'research/11_resolve_search/recheck')
os.makedirs(D, exist_ok=True)
W = ['--weights', '1.5,1,0.1', '--threads', T, '--keepProt', '1000', '--resist', os.environ.get('RC_RESIST', 'research/10_opponents/resist.json')]
core = [l.strip() for l in open('tools/poly_core.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
# always measured, whatever the survey says: every kind of protection, and the nearest misses of the earlier searches
EXTRA = ['Vexing Bauble', 'Defense Grid', "Conqueror's Flail", 'Force of Will', 'Pact of Negation', 'Fierce Guardianship', 'Deflecting Swat', 'Force of Negation', 'Misdirection', 'Commandeer',
         'Daze', 'Mental Misstep', 'Swan Song', 'Flusterstorm', "An Offer You Can't Refuse", 'Pyroblast', 'Red Elemental Blast', 'Ricochet Trap',
         'Mox Opal', 'Jeweled Amulet', 'Morphic Pool', 'Dwarven Ruins', 'Strike It Rich', 'Crystal Vein']
pool_all = [l.strip() for l in open('research/11_resolve_search/cands.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
for e in EXTRA:
    if e not in pool_all: pool_all.append(e)
P = lambda v: f'{100*v:+.2f}'
out = []
def say(s=''):
    out.append(s); print(s, flush=True)
    open(f'{D}/report.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
def run(args, log):
    with open(log, 'w', encoding='utf-8') as f: subprocess.run([O] + args, stdout=f, stderr=subprocess.STDOUT)
def cards_of(path):
    txt = open(path, encoding='utf-8').read().replace('\r', '')
    return [m.group(1) for m in (re.match(r'^1 (.+?)\s*$', l) for l in txt.split('\n')) if m][2:]
def rows(j): return {r['name']: r['x'] for r in json.load(open(j))['rows']}
def write_list(path, src, swaps, title):
    t = open(src, encoding='utf-8').read().replace('\r', '').rstrip('\n') + '\n'
    for a, b in swaps:
        assert f'\n1 {a}\n' in t, a
        t = t.replace(f'\n1 {a}\n', f'\n1 {b}\n')
    head, body = t.split('~~Mainboard~~\n')
    body = ''.join(sorted(body.splitlines(True)))
    if title: head = re.sub(r'^#.*\n', f'# {title}\n', head, count=1)
    open(path, 'w', encoding='utf-8', newline='\n').write(head + '~~Mainboard~~\n' + body)
def cmp(a, b, games, seed, name, extra=()):
    j = f'{D}/{name}.json'
    if not os.path.exists(j): run(['cmp', '--deck', a, '--with', b, *W, *extra, '--seed', str(seed), '--games', str(games), '--json', j], j[:-5] + '.log')
    return json.load(open(j))

cur = f'{D}/list0.txt'
shutil.copyfile(START, cur)
made = []
for it in range(8):
    F = cur
    cards = cards_of(F)
    pool = [c for c in pool_all if c not in cards]
    say(f'=== round {it + 1}: {F}')
    # 1. survey
    cj = f'{D}/r{it}_survey_cuts.json'
    if not os.path.exists(cj): run(['cuts', '--deck', F, *W, '--seed', str(550001 + it), '--games', '60000', '--stop', '--json', cj], cj[:-5] + '.txt')
    sc = rows(cj)
    free = sorted((c for c in sc if c not in core and c != 'Griselbrand'), key=lambda c: sc[c]['d'])
    slot = free[0]
    cf = f'{D}/r{it}_pool.txt'
    open(cf, 'w', encoding='utf-8', newline='\n').write('\n'.join(pool) + '\n')
    aj = f'{D}/r{it}_survey_adds.json'
    if not os.path.exists(aj): run(['adds', '--deck', F, '--slot', slot, '--cands', cf, *W, '--seed', str(550001 + it), '--games', '60000', '--stop', '--json', aj], aj[:-5] + '.txt')
    sa = rows(aj)
    top = sorted(sa, key=lambda a: -sa[a]['d'])[:12]
    cands = top + [e for e in EXTRA if e in pool and e not in top]
    tier = [c for c in free if sc[c]['d'] < sc[slot]['d'] + 0.0022][:30]
    # 2. fixed-size measurement
    kf = f'{D}/r{it}_keep.txt'
    open(kf, 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in sc if c not in tier and c != 'Chaos Mutation') + '\n')
    cj = f'{D}/r{it}_cuts.json'
    if not os.path.exists(cj): run(['cuts', '--deck', F, *W, '--seed', str(550101 + it), '--games', '120000', '--keep', kf, '--json', cj], cj[:-5] + '.txt')
    cuts = rows(cj)
    cf = f'{D}/r{it}_cands.txt'
    open(cf, 'w', encoding='utf-8', newline='\n').write('\n'.join(cands) + '\n')
    aj = f'{D}/r{it}_adds.json'
    if not os.path.exists(aj): run(['adds', '--deck', F, '--slot', slot, '--cands', cf, *W, '--seed', str(550101 + it), '--games', '120000', '--json', aj], aj[:-5] + '.txt')
    adds = rows(aj)
    say('Weak cards against a blank, 120,000 games each (score, +/-, by turn 2):')
    for c in sorted(cuts, key=lambda c: cuts[c]['d'])[:14]: say(f"  {c:32} {P(cuts[c]['d'])} +/- {100*cuts[c]['se']:.2f}   by T2 {P(cuts[c]['by'][1])}" + ('   (never cut)' if c in core else ''))
    say(f'Candidates against a blank in the slot of {slot}, 120,000 games each:')
    for a in sorted(adds, key=lambda a: -adds[a]['d']): say(f"  {a:32} {P(adds[a]['d'])} +/- {100*adds[a]['se']:.2f}   by T2 {P(adds[a]['by'][1])}")
    # 3. swaps played out
    pred = sorted(((adds[a]['d'] - cuts[c]['d'], c, a) for c in cuts if c not in core for a in adds), reverse=True)[:10]
    say('The ten swaps predicted best, each on 300,000 other games (second minus first):')
    won = []
    for i, (g, c, a) in enumerate(pred):
        v = f'{D}/r{it}_s{i:02d}.txt'
        write_list(v, F, [(c, a)], None)
        d = cmp(F, v, 300000, 550201 + it, f'r{it}_s{i:02d}')['diff']
        z = d['d'] / d['se'] if d['se'] > 0 else 0
        line = f"  {c:28} -> {a:22} predicted {P(g)}   measured {P(d['d'])} +/- {100*d['se']:.2f}   by T2 {P(d['by'][1])}   z {z:+.1f}"
        if z > 2:
            d2 = cmp(F, v, 300000, 550301 + it, f'r{it}_t{i:02d}')['diff']
            z2 = d2['d'] / d2['se'] if d2['se'] > 0 else 0
            line += f"   | again: {P(d2['d'])} +/- {100*d2['se']:.2f}  z {z2:+.1f}"
            if z2 > 2: won.append(((d['d'] + d2['d']) / 2, c, a))
        say(line)
    if not won:
        say('  => no swap beats the list twice: finished.\n')
        break
    g, c, a = max(won)
    made.append((c, a, g))
    cur = f'{D}/list{it + 1}.txt'
    write_list(cur, F, [(c, a)], None)
    say(f'  => made: {c} -> {a} ({P(g)})\n')

write_list(f'{D}/final.txt', cur, [], 'Poly Rog - best list against three Blue Farm decks (2026-12-17: turn 1 counts 1.5, turn 2 1, turn 3 0.1, each attempt for its chance to resolve)')
say('Swaps made: ' + ('none' if not made else '; '.join(f'{c} -> {a} ({P(g)})' for c, a, g in made)))
F = f'{D}/final.txt'
run(['stats', '--deck', F, *W, '--seed', '990001', '--games', '500000', '--json', f'{D}/final_stats.json'], f'{D}/final_stats.txt')
say('\nFinal list, 500,000 games:\n' + open(f'{D}/final_stats.txt', encoding='utf-8').read().split('\n')[1])
if made:
    for name, extra in [('main', [])]:
        d = cmp(START, F, 300000, 990002, f'final_vs_start_{name}', extra)['diff']
        say(f"Final list against the list it started from ({name}), 300,000 games: {P(d['d'])} +/- {100*d['se']:.2f}   T1 {P(d['by'][0])}   by T2 {P(d['by'][1])}")
say('done')
open(f'{D}/DONE', 'w').write('done\n')
