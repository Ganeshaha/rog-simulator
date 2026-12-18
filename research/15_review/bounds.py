"""Upper bounds, from a trace, for two lines the engine does not play:   python research/15_review/bounds.py <trace>
  1. hard-casting Griselbrand ({4}{B}{B}{B}{B}, eight mana)
  2. a "natural" Underworld Breach + Lion's Eye Diamond + Brain Freeze win without Griselbrand
Both are counted generously: no colours, no protection, a tutor finds any missing piece for its cost."""
import re, sys, collections
tr = sys.argv[1]
games, g = [], None
for line in open(tr, encoding='utf-8', errors='replace'):
    line = line.rstrip('\n')
    m = re.match(r'--- game \d+: (win attempt on turn (\d)|no attempt)', line)
    if m: g = {'turn': int(m.group(2) or 0), 'lines': []}; games.append(g); continue
    if g is not None: g['lines'].append(line)
N = len(games)
c = collections.Counter()
TUT = ('Demonic Tutor', 'Vampiric Tutor', 'Imperial Seal', 'Scheming Symmetry', 'Mystical Tutor', 'Diabolic Intent', 'Wishclaw Talisman',
       'Beseech the Mirror', 'Tainted Pact', 'Demonic Consultation', 'Gamble', 'Personal Tutor')
for g in games:
    text = '\n'.join(g['lines'])
    keep = next((l for l in g['lines'] if l.strip().startswith('keep ')), '')
    seen = keep.split(':', 1)[1] if ':' in keep else ''
    seen += ',' + ','.join(re.findall(r'drew (.*)', '\n'.join(l for l in g['lines'] if not l.strip().startswith('T3'))))   # by turn 2's draws
    # lumped kinds are written "A or B": count a piece as seen only if its own name is there
    has = lambda n: n in seen
    pieces = sum(has(p) for p in ('Underworld Breach', "Lion's Eye Diamond", 'Brain Freeze'))
    tutors = sum(has(t) for t in TUT)
    if pieces == 3: c['natural: all three pieces seen by turn 2'] += 1
    if pieces + min(tutors, 3 - pieces) >= 3: c['natural: all three seen or tutorable (one tutor per piece) by turn 2'] += 1
    if g['turn'] == 0:
        c['no attempt by turn 3'] += 1
        if pieces + min(tutors, 3 - pieces) >= 3: c['  of which: three pieces seen or tutorable by turn 2'] += 1
    if 'Griselbrand' in keep: c['Griselbrand in the kept hand'] += 1
    if re.search(r'drew Griselbrand', text): c['Griselbrand drawn by turn 3'] += 1
    if g['turn'] == 0 and ('drew Griselbrand' in text or 'Griselbrand' in keep): c['  no attempt and Griselbrand in hand'] += 1
    st = next((l.strip() for l in g['lines'] if l.strip().startswith('state:')), None)
    if st:
        mana = int(re.search(r'mana=(\d+)', st).group(1))
        c['attempts'] += 1
        if mana >= 8: c['attempt made with 8+ mana available (before paying for it)'] += 1
print('%s: %d games' % (tr, N))
for k, v in c.items(): print('  %-72s %6d  %5.2f%%' % (k, v, 100 * v / N))
