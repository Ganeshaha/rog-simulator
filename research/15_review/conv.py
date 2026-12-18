"""After-Griselbrand and Necropotence outcomes of one trace, as raw tallies (so several traces can be pooled exactly).
  python research/15_review/conv.py <trace> <out.json> [samples]       (from the repository root)

Runs the rules of research/14_card_scan/convert_test.py (EXTRA="Burnt Offering;Sacrifice" STRICT=1 NO_INTENT=1 OPAL=1,
the settings every list of 14_card_scan was measured with) and research/14_card_scan/necro_model.py on the same trace.
Nothing in those two files is changed: their text is executed here. Two differences from running them by hand:
  - necro_model.py asks for 5 samples per game but convert_test.py, which it executes, resets N to 1; here the
    Necropotence games get the same number of samples as the Griselbrand positions.
  - the rules are read from research/15_review/convert_review.py, the copy with the GRASP switch (GRASP=1 or 2 in the
    environment; see that file). Without GRASP it is convert_test.py exactly.
Output: per turn, positions, sum of 'wins', sum of 'stuck'; for Necropotence, games x samples and the outcome counts."""
import sys, os, json, random, collections
TRACE, OUT = sys.argv[1], sys.argv[2]
NS = int(sys.argv[3]) if len(sys.argv) > 3 else 5
os.environ.update({'EXTRA': 'Burnt Offering;Sacrifice', 'STRICT': '1', 'NO_INTENT': '1', 'OPAL': '1'})
SRC = open('research/15_review/convert_review.py', encoding='utf-8').read()     # convert_test.py plus the GRASP switch (off unless GRASP is set)
head = SRC.split('\npos = [p for p in map(position, games) if p]')[0]

# --- Griselbrand: the loop of convert_test.py, tallied per turn
ns = {'__name__': 'conv', '__file__': 'research/14_card_scan/convert_test.py'}
sys.argv = ['x', str(NS), TRACE, 'none']
exec(head, ns)
random.seed(20261217)
pos = [p for p in map(ns['position'], ns['games']) if p]
tal = collections.defaultdict(lambda: [0, 0.0, 0.0])          # turn -> [samples, wins, stuck]
reanim = [0, 0.0]
for p in pos:
    for _ in range(NS):
        w, pc, a = ns['sample'](p, 5, True)
        for key in ('T%d' % p['turn'], 'all'):
            t = tal[key]; t[0] += 1; t[1] += w; t[2] += (1 - w) * pc
        if p['reanimate']: reanim[0] += 1; reanim[1] += w
attempts = collections.Counter(g['turn'] for g in ns['games'])

# --- Necropotence: necro_model.py as written, with NS samples
nsrc = open('research/14_card_scan/necro_model.py', encoding='utf-8').read()
nsrc = nsrc.replace("sys.argv = ['x', '1', trace, 'none']", "sys.argv = ['x', str(N), trace, 'none']")
nsrc = nsrc.replace("exec(src)", "_N = N; exec(src); N = _N").replace('research/14_card_scan/convert_test.py', 'research/15_review/convert_review.py')
nn = {'__name__': 'necro', '__file__': 'research/14_card_scan/necro_model.py'}
sys.argv = ['x', TRACE, str(NS)]
import io, contextlib
with contextlib.redirect_stdout(io.StringIO()):
    exec(nsrc, nn)
out = {'trace_games': len(ns['games']), 'samples': NS, 'attempt_turns': dict(attempts), 'positions': len(pos),
       'gris': {k: {'n': v[0], 'wins': v[1], 'stuck': v[2]} for k, v in tal.items()},
       'reanimate': {'n': reanim[0], 'wins': reanim[1]},
       'necro': {'n': nn['n'], **{k: v for k, v in nn['tot'].items()}}}
json.dump(out, open(OUT, 'w'), indent=1)
print('%s: %d games, %d positions, wins %.3f stuck %.3f; necro %d samples, wins %.3f' % (TRACE, len(ns['games']), len(pos), tal['all'][1] / max(1, tal['all'][0]),
      tal['all'][2] / max(1, tal['all'][0]), nn['n'], nn['tot']['wins'] / max(1, nn['n'])))
