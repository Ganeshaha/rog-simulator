"""The summary tables of README.md:   python research/15_review/final.py <label> [<label> ...]   -> printed, and results.json
Central: rate.py's values (judgments of 13_win_rate, Necropotence = necro_model.py for this list, Praetor's Grasp rule).
Range (main pod only, lists run with pipe.py ... full): low = the pod table where opponents more often keep mana open
(qhigh) with every judgment at its low value and Necropotence x 0.6; high = qlow, high values, Necropotence x 1."""
import sys, json
sys.path.insert(0, 'research/15_review')
import rate as R
LOW = dict(after=0.90, stuck=0.40, short=0.25, late=0.04, necro_factor=0.6)
HIGH = dict(after=0.97, stuck=0.70, short=0.45, late=0.12, necro_factor=1.0)
out = {}
print('%-16s %7s %7s %7s %7s %7s %6s %6s | %-14s %-14s %-14s | %-13s | %s' % ('list', 'T1', 'byT2', 'byT3', 'res2', 'res3', 'spot', 'Nmod', '3 Farm+removal', '2 Farm+removal', '3 Farm', 'range (main)', 'main pod, necro x 0.8 / x 0.6'))
for l in sys.argv[1:]:
    d = R.load(l)
    r = {p: R.rate(l, p, d) for p in ('3farm_removal', '2farm_removal', '3farm')}
    a = r['3farm_removal']
    lo = R.rate(l, '3farm_removal_qhigh', d, **LOW)['win'] if '3farm_removal_qhigh' in d[0] else None
    hi = R.rate(l, '3farm_removal_qlow', d, **HIGH)['win'] if '3farm_removal_qlow' in d[0] else None
    n8, n6 = (R.rate(l, '3farm_removal', d, necro_factor=f)['win'] for f in (0.8, 0.6))
    out[l] = {'pods': r, 'range_main': [lo, hi], 'necro_x0.8': n8, 'necro_x0.6': n6}
    P = lambda x: 100 * x
    print('%-16s %7.2f %7.2f %7.2f %7.2f %7.2f %6.1f %6s | %s | %-13s | %.2f / %.2f' % (l, P(a['by'][0]), P(a['by'][1]), P(a['by'][2]), P(a['resolves'][1]), P(a['resolves'][2]), P(a['onspot']),
          '%.1f' % P(a['necro_model']) if a['necro_model'] else '-', ' | '.join('%5.2f +/- %.2f' % (P(x['win']), P(x['se'])) for x in r.values()),
          '%.1f to %.1f' % (P(lo), P(hi)) if lo is not None else '', P(n8), P(n6)))
json.dump(out, open('research/15_review/results.json', 'w'), indent=1)
