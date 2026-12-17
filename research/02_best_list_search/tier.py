"""Bottom-tier check of the final list, on games nothing else used. For each play setting (default, and "hold protection
when a mulligan puts cards on the bottom"):
  1. every weak card of the list against a blank, a fixed 200,000 games each (no early stopping, so no bias towards
     cards that happened to look weak)
  2. the best candidates in one slot, 200,000 games each
  3. the ten swaps those values predict to be best, each played out against the list on 300,000 other games;
     any that wins by two standard errors is played again on a third set
  4. (hold-protection only) the other searched lists against the final list
Usage: tier.py <threads>      -> research/02_best_list_search/tier/<setting>/report.txt"""
import json, sys, os, re, subprocess, ctypes
try: ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)   # keep Windows awake while this runs
except Exception: pass
T = sys.argv[1]
O = os.path.abspath('research/02_best_list_search/optimize.exe')
F = 'research/02_best_list_search/final/list.txt'
txt = open(F, encoding='utf-8').read().replace('\r', '').rstrip('\n') + '\n'
core = [l.strip() for l in open('tools/poly_core.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
old = {r['name']: r['x'] for r in json.load(open('research/02_best_list_search/final/cuts.json'))['rows']}
tier = [c for c in old if (c not in core and old[c]['d'] < 0.0062) or c == 'Chaos Mutation']
CANDS = ['Jeweled Amulet', 'Morphic Pool', 'Arcane Signet', 'Curse of Opulence', 'Proteus Staff', 'Steam Vents', 'Saprazzan Skerry',
         'Dispel', 'Talisman of Indulgence', 'Svyelunite Temple', "Lim-Dûl's Vault", 'Demonic Consultation', 'Gamble',
         'Hidden Strings', 'Infernal Plunge']
SLOT = "An Offer You Can't Refuse"
P = lambda v: f'{100*v:+.2f}'

def go(name, extra):
    D = f'research/02_best_list_search/tier/{name}'
    os.makedirs(D, exist_ok=True)
    W = ['--weights', '1.25,1,0.25', '--threads', T, '--noBackup', '0.5'] + extra
    def run(args, out):
        with open(out, 'w', encoding='utf-8') as f: subprocess.run([O] + args, stdout=f, stderr=subprocess.STDOUT)
    def variant(n, swaps):
        t = txt
        for a, b in swaps:
            assert f'\n1 {a}\n' in t, a
            t = t.replace(f'\n1 {a}\n', f'\n1 {b}\n')
        p = f'{D}/{n}.txt'
        open(p, 'w', encoding='utf-8', newline='\n').write(t)
        return p
    def cmp(n, other, games, seed):
        j = f'{D}/{n}.json'
        if not os.path.exists(j): run(['cmp', '--deck', F, '--with', other, *W, '--seed', str(seed), '--games', str(games), '--json', j], j[:-5] + '.log')
        return json.load(open(j))['diff']
    out = []
    def say(s=''):
        out.append(s); print(s, flush=True)
        open(f'{D}/report.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    say(f'setting: {name}  {" ".join(extra)}')
    kf = f'{D}/keep.txt'
    open(kf, 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in old if c not in tier) + '\n')
    cj = f'{D}/cuts.json'
    if not os.path.exists(cj): run(['cuts', '--deck', F, *W, '--seed', '770001', '--games', '200000', '--keep', kf, '--json', cj], f'{D}/cuts.txt')
    cuts = {r['name']: r['x'] for r in json.load(open(cj))['rows']}
    say('\nWeak cards against a blank (score, +/-, by turn 2):')
    for c in sorted(cuts, key=lambda c: cuts[c]['d']): say(f"  {c:32} {P(cuts[c]['d'])} +/- {100*cuts[c]['se']:.2f}   by T2 {P(cuts[c]['by'][1])}")
    cf = f'{D}/cands.txt'
    open(cf, 'w', encoding='utf-8', newline='\n').write('\n'.join(CANDS) + '\n')
    aj = f'{D}/adds.json'
    if not os.path.exists(aj): run(['adds', '--deck', F, '--slot', SLOT, '--cands', cf, *W, '--seed', '770001', '--games', '200000', '--json', aj], f'{D}/adds.txt')
    adds = {r['name']: r['x'] for r in json.load(open(aj))['rows']}
    say(f'\nCandidates against a blank, in the slot of {SLOT}:')
    for a in sorted(adds, key=lambda a: -adds[a]['d']): say(f"  {a:32} {P(adds[a]['d'])} +/- {100*adds[a]['se']:.2f}   by T2 {P(adds[a]['by'][1])}")
    pred = sorted(((adds[a]['d'] - cuts[c]['d'], c, a) for c in cuts for a in adds), reverse=True)
    say('\nThe ten swaps predicted best, each played out on 300,000 other games (second minus first):')
    found = []
    for i, (g, c, a) in enumerate(pred[:10]):
        d = cmp(f's{i:02d}', variant(f's{i:02d}', [(c, a)]), 300000, 770002)
        z = d['d'] / d['se'] if d['se'] > 0 else 0
        line = f"  {c:28} -> {a:22} predicted {P(g)}   measured {P(d['d'])} +/- {100*d['se']:.2f}   by T2 {P(d['by'][1])}   z {z:+.1f}"
        if z > 2 and c not in core:
            d2 = cmp(f'r{i:02d}', f'{D}/s{i:02d}.txt', 300000, 770003)
            z2 = d2['d'] / d2['se'] if d2['se'] > 0 else 0
            line += f"   | again: {P(d2['d'])} +/- {100*d2['se']:.2f}  z {z2:+.1f}"
            if z2 > 2: found.append((c, a))
        say(line)
    say('  => ' + ('no swap of a cuttable card beats the list twice.' if not found else 'beats the list twice: ' + '; '.join(f'{c} -> {a}' for c, a in found)))
    if extra:
        say('\nOther lists against the final list under this setting, 300,000 games (second minus first):')
        for x in ['start_light', 'a3_fast', 'a2_protected', 'b2_backup', 'b1_speed']:
            d = cmp(f'vs_{x}', f'research/02_best_list_search/{x}.txt', 300000, 770004)
            say(f"  {x:16} {P(d['d'])} +/- {100*d['se']:.2f}   T1 {P(d['by'][0])}   by T2 {P(d['by'][1])}")
    say('done')

go('default', [])
go('hold_protection', ['--keepProt', '1000'])
open('research/02_best_list_search/tier/DONE', 'w').write('done\n')
