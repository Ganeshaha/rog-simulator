"""Fewer lands, more interaction: what does it do to the quick wins? Starting from a list, ten times over: the weakest
land that may be cut (measured, 40,000 games) goes out, and the protection card worth most in its place comes in. No
step is refused, so the path shows the cost of each land. Then every list of the path is played on the same 200,000
games nothing else used.
Usage: lands.py <start list> <threads>      -> research/05_land_count/report.txt, research/05_land_count/lands_<n>.txt"""
import json, sys, os, re, subprocess, ctypes, shutil
try: ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)   # keep Windows awake while this runs
except Exception: pass
START, T = sys.argv[1], sys.argv[2]
O = os.path.abspath('research/02_best_list_search/optimize_shoal.exe')
D = 'research/02_best_list_search/lands'
os.makedirs(D, exist_ok=True)
W = ['--weights', '1.25,1,0.25', '--threads', T]
db = json.load(open('data/cards.json', encoding='utf-8'))
core = [l.strip() for l in open('tools/poly_core.txt', encoding='utf-8') if l.strip() and not l.startswith('#')]
POOL = ['Dispel', 'Spell Pierce', 'Miscast', 'Mystical Dispute', 'Ricochet Trap', 'Commandeer', 'Force of Negation',
        'Vexing Bauble', "Conqueror's Flail", 'Mindbreak Trap', 'Flusterstorm', 'Swan Song', "An Offer You Can't Refuse", 'Defense Grid', 'Daze',
        'Misdirection', 'Force of Will', 'Pyroblast', 'Red Elemental Blast', 'Redirect Lightning']
STEPS = 10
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
def is_land(c): return 'Land' in db[c]['type_line']
def rows(j): return {r['name']: r['x'] for r in json.load(open(j))['rows']}
def write_list(path, src, swaps, title):
    t = open(src, encoding='utf-8').read().replace('\r', '').rstrip('\n') + '\n'
    for a, b in swaps:
        assert f'\n1 {a}\n' in t, a
        t = t.replace(f'\n1 {a}\n', f'\n1 {b}\n')
    head, body = t.split('~~Mainboard~~\n')
    head = re.sub(r'^#.*\n', f'# {title}\n', head, count=1)
    open(path, 'w', encoding='utf-8', newline='\n').write(head + '~~Mainboard~~\n' + ''.join(sorted(body.splitlines(True))))

n0 = sum(is_land(c) for c in cards_of(START))
paths = [f'{D}/lands_{n0}.txt']
write_list(paths[0], START, [], f'Poly Rog - {n0} lands (the list the land test started from)')
say(f'Start: {START} ({n0} lands)\n\nThe path (each step measured on 40,000 games):')
for k in range(1, STEPS + 1):
    F = paths[-1]
    cards = cards_of(F)
    lands = [c for c in cards if is_land(c) and c not in core]
    kf = f'{D}/s{k}_keep.txt'
    open(kf, 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in cards if c not in lands) + '\n')
    cj = f'{D}/s{k}_cuts.json'
    if not os.path.exists(cj): run(['cuts', '--deck', F, *W, '--noBackup', '0.5', '--seed', str(440000 + k), '--games', '40000', '--keep', kf, '--json', cj], cj[:-5] + '.txt')
    cuts = rows(cj)
    land = min(cuts, key=lambda c: cuts[c]['d'])
    cf = f'{D}/s{k}_cands.txt'
    open(cf, 'w', encoding='utf-8', newline='\n').write('\n'.join(c for c in POOL if c not in cards) + '\n')
    aj = f'{D}/s{k}_adds.json'
    if not os.path.exists(aj): run(['adds', '--deck', F, '--slot', land, '--cands', cf, *W, '--noBackup', '0.5', '--seed', str(440000 + k), '--games', '40000', '--json', aj], aj[:-5] + '.txt')
    adds = rows(aj)
    if not adds:
        say('  (no protection card is left to add: the path stops here)')
        break
    card = max(adds, key=lambda a: adds[a]['d'])
    paths.append(f'{D}/lands_{n0 - k}.txt')
    write_list(paths[-1], F, [(land, card)], f'Poly Rog - {n0 - k} lands (land test: lands cut for protection)')
    say(f"  {n0 - k} lands: out {land} (worth {P(cuts[land]['d'])}, by T2 {P(cuts[land]['by'][1])})   in {card} (worth {P(adds[card]['d'])})   expected {P(adds[card]['d'] - cuts[land]['d'])}")

say('\nEvery list on the same 200,000 games. Score: 1.25 x turn 1 + by turn 2 + 0.25 x turn 3, an attempt without protection counting')
say('half (main), 0.75 or 0.33. "vs start" is paired (same shuffles). "hold" = protection is kept when a mulligan bottoms cards.\n')
say('lands   T1  by T2  by T3  backup T2 (free)   score  vs start   +/-   by T2 vs start   +/-   score .75  score .33   hold: score  backup T2')
base = {}
for i, F in enumerate(paths):
    n = n0 - i
    st = {}
    for nb, extra, tag in [('0.5', [], 'main'), ('0.75', [], 'n75'), ('0.33', [], 'n33'), ('0.5', ['--keepProt', '1000'], 'hold')]:
        j = f'{D}/e{n}_{tag}.json'
        if not os.path.exists(j):
            if tag == 'main' and i > 0: run(['cmp', '--deck', paths[0], '--with', F, *W, '--noBackup', nb, '--seed', '990010', '--games', '200000', '--json', j], j[:-5] + '.txt')
            else: run(['stats', '--deck', F, *W, '--noBackup', nb, *extra, '--seed', '990010', '--games', '200000', '--json', j], j[:-5] + '.txt')
        r = json.load(open(j))
        st[tag] = r['other'] if 'other' in r else r['base']
        st[tag]['any'] = [0, float(re.findall(r'any backup T1\s+[\d.]+ by T2\s+([\d.]+)', open(j[:-5] + '.txt', encoding='utf-8').read())[-1]) / 100]
        if tag == 'main': dd = r.get('diff')
    m = st['main']
    pc = lambda v: f'{100*v:5.1f}'
    vs = f"{P(dd['d']):>8} {100*dd['se']:5.2f}   {P(dd['by'][1]):>8}       {100*dd['seBy'][1]:5.2f}" if dd else '       -     -          -           -'
    say(f"{n:5} {pc(m['by'][0])} {pc(m['by'][1])}  {pc(m['by'][2])}  {pc(m['any'][1])}     ({pc(m['free'][1])})   {pc(m['score'])} {vs}   {pc(st['n75']['score'])}      {pc(st['n33']['score'])}        {pc(st['hold']['score'])}     {pc(st['hold']['any'][1])}")
say('\ndone')
open(f'{D}/DONE', 'w').write('done\n')
