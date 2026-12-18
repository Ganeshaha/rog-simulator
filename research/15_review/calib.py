"""How often a "stuck" Griselbrand wins on the next turn if nobody interferes:   python research/15_review/calib.py <trace>
A stuck position (pieces there, no mana this turn) is worth 0.55 by judgment (13_win_rate). If it wins next turn nearly
always when unopposed, 0.55 is mostly the chance of getting through the opponents' turns, and the same discount belongs
on a resolved Necropotence, which also has to pass a whole turn cycle (necro_model.py assumes nobody interferes).
Next turn: every land and mana rock untaps (as necro_model.py counts them), one card is drawn, the land drop is used;
Griselbrand draws no more (life was spent this turn). Rules: convert_review.py with GRASP=1."""
import sys, os, random, collections
os.environ.update({'EXTRA': 'Burnt Offering;Sacrifice', 'STRICT': '1', 'NO_INTENT': '1', 'OPAL': '1', 'GRASP': '1'})
TRACE = sys.argv[1]
src = open('research/15_review/convert_review.py', encoding='utf-8').read().split('\npos = [p for p in map(position, games) if p]')[0]
sys.argv = ['x', '3', TRACE, 'none']
ns = {'__name__': 'calib', '__file__': 'research/15_review/convert_review.py'}
exec(src, ns)
random.seed(1)
PERM = {'Sol Ring': 2, 'Chrome Mox': 1, 'Mox Diamond': 1, 'Mox Amber': 1, 'Mox Opal': 1, 'Ancient Tomb': 2, 'City of Traitors': 2}
c = collections.Counter()
pos = [p for p in map(ns['position'], ns['games']) if p]
for p in pos:
    for _ in range(3):
        st = random.getstate()
        w, pc, acts = ns['sample'](p, 5, True)
        if w >= 1 or not pc: continue
        # replay the same sample to get its cards (sample() draws from the global random stream in a fixed order)
        random.setstate(st)
        left = {k: list(v) for k, v in ns['KIND'].items()}
        for v in left.values(): random.shuffle(v)
        take = lambda ks: [left[k].pop() for k in ks if left.get(k)]
        lib = take(p['lib']); hand = take(p['hand'])
        out = [left[k].pop() if left.get(k) else '' for k in p['bf']]
        random.shuffle(lib)
        pool = set(hand) | set(lib[:7 * acts]) | set(lib[7 * acts:7 * acts + 1])
        rest = set(lib[7 * acts + 1:])
        perm = sum(PERM.get(x, 1 if x in ns['LAND_NAMES'] else 0) for x in out)
        lands_out = sum(1 for x in out if x in ns['LAND_NAMES'])
        nxt, _ = ns['wins'](pool, pool, rest, True, lands_out, 0, True, perm)
        c['stuck samples'] += 1; c['wins next turn, unopposed'] += nxt
print('%s: %d stuck samples, wins next turn if unopposed %.1f%%' % (TRACE, c['stuck samples'], 100 * c['wins next turn, unopposed'] / max(1, c['stuck samples'])))
