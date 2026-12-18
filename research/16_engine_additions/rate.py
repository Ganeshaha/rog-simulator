"""Win rate of a list from what pipe.py wrote, with standard errors; and paired differences between lists.
  python research/16_engine_additions/rate.py <quick|full> <label> [<label> ...]          one row per list
  python research/16_engine_additions/rate.py <quick|full> --diff A B [C D ...]           A minus B, C minus D, ...
  python research/16_engine_additions/rate.py <quick|full> --dd A B C D                    (A minus B) minus (C minus D)

The sum of research/15_review/rate.py, with the natural Breach win added:
  win = sum over turns t of  (Griselbrand resolves on t) x G_t  +  (Necropotence resolves on t) x necro
                           + (natural Breach resolves on t) x after
        + (1 - resolves by turn 3) x late
  G_t = wins x after + stuck x stuck_value + short x short_value   (convg_*.json, pooled over the trace seeds; written by
        rogsim-after convert --with-necro, or conv.py with CONV=py)
  necro = the share of Necropotence games that necro_model.py wins for this list (its own traces)
A resolved natural Breach wins on the spot: it counts `after` (0.95), as a Griselbrand that wins on the spot does.
It is written per game: a game whose attempt resolves with chance r (optimize --dump) is worth r x value + (1 - r) x late,
and late if there is no attempt by turn 3 (or a polymorph that cannot find Griselbrand).
Standard error: games (the spread of the per-game worth, from the dump) and conversion (the spread over the trace seeds),
combined. For a difference the same is done on the per-game differences (same seed, same game number: the same shuffle)
and on the per-trace-seed differences."""
import json, os, sys, glob, statistics as stt
import numpy as np
R = 'research/16_engine_additions/runs/'
J = dict(after=0.95, stuck=0.55, short=0.35, late=0.08)
NF = float(os.environ.get('NECRO_FACTOR', '1'))     # the Necropotence model times this (research/15_review: 1 central, 0.65 to 0.7 a consistent discount)
PODS = ('3farm_removal', '2farm_removal', '3farm')

def load(mode, label):
    D = R + mode + '/' + label + '/'
    st, dumps = {}, {}
    for f in glob.glob(D + 'stats_*.json'):
        pod, seed = os.path.basename(f)[6:-5].rsplit('_', 1)
        st.setdefault(pod, {})[int(seed)] = json.load(open(f))['base']
        raw = np.fromfile(D + 'dump_%s_%s.bin' % (pod, seed), dtype=np.uint8).reshape(-1, 8)
        dumps.setdefault(pod, {})[int(seed)] = (raw[:, :4].copy().view('<u4').ravel(), raw[:, 4:].copy().view('<f4').ravel().astype(np.float64))
    cv = {int(os.path.basename(f)[6:-5]): json.load(open(f)) for f in glob.glob(D + 'convg_*.json')}
    return st, dumps, cv

def pooled(cvs):
    g = {}
    for t in ('T1', 'T2', 'T3', 'all'):
        n = sum(c['gris'].get(t, {}).get('n', 0) for c in cvs); w = sum(c['gris'].get(t, {}).get('wins', 0) for c in cvs); s = sum(c['gris'].get(t, {}).get('stuck', 0) for c in cvs)
        g[t] = (w / n, s / n, 1 - (w + s) / n) if n else None
    nn = sum(c['necro']['n'] for c in cvs); nw = sum(c['necro'].get('wins', 0) for c in cvs)
    return g, (nw / nn if nn else 0.0) * NF

def worth(word, r, g, nv):
    """per-game worth: r x value + (1 - r) x late; late without an attempt (or a polymorph that finds no Griselbrand)"""
    t = word & 3
    stuck = (word & 8) != 0
    necro = (word & 4) != 0
    breach = ((word >> 16) & 1) != 0
    G = {k: (o[0] * J['after'] + o[1] * J['stuck'] + o[2] * J['short']) for k, o in g.items() if o}
    gt = np.array([0.0] + [G.get('T%d' % k, G['all']) for k in (1, 2, 3)])
    val = np.where(breach, J['after'], np.where(necro, nv, gt[t]))
    att = (t > 0) & ~stuck
    return np.where(att, r * val + (1 - r) * J['late'], J['late'])

def games_of(dumps, pod):
    seeds = sorted(dumps[pod])
    return np.concatenate([dumps[pod][s][0] for s in seeds]), np.concatenate([dumps[pod][s][1] for s in seeds])

def rate(d, pod):
    st, dumps, cv = d
    g, nv = pooled(list(cv.values()))
    w, r = games_of(dumps, pod)
    per = worth(w, r, g, nv)
    se_games = per.std() / len(per) ** 0.5
    per_trace = [worth(w, r, *pooled([c])).mean() for c in cv.values()]
    se_conv = stt.stdev(per_trace) / len(per_trace) ** 0.5 if len(per_trace) > 1 else 0.0
    bavg = {k: [stt.mean(b[k][i] for b in st[pod].values()) for i in range(3)] for k in ('by', 'resolves', 'resolvesNecro', 'resolvesBreach', 'breach', 'necro')}
    return {'win': per.mean(), 'se': (se_games ** 2 + se_conv ** 2) ** 0.5, 'se_games': se_games, 'se_conv': se_conv, **bavg,
            'onspot': g['all'][0], 'stuck': g['all'][1], 'necro_model': nv, 'games': len(per), 'trace_seeds': len(cv)}

def combo(terms, pod):
    """sum of coefficient x win rate over [(coefficient, data)], with its paired standard error"""
    x, per_seed = 0.0, {}
    for c, (s, u, cv) in terms:
        g, nv = pooled(list(cv.values()))
        w, r = games_of(u, pod)
        x = x + c * worth(w, r, g, nv)
        for sd, conv in cv.items(): per_seed.setdefault(sd, []).append(c * worth(w, r, *pooled([conv])).mean())
    se_games = x.std() / len(x) ** 0.5
    pt = [sum(v) for v in per_seed.values() if len(v) == len(terms)]
    se_conv = stt.stdev(pt) / len(pt) ** 0.5 if len(pt) > 1 else 0.0
    return x.mean(), (se_games ** 2 + se_conv ** 2) ** 0.5
def diff(da, db, pod): return combo([(1, da), (-1, db)], pod)

if __name__ == '__main__':
    mode = sys.argv[1]
    P = lambda x: 100 * x
    if sys.argv[2] == '--dd':      # (A - B) - (C - D)
        a = sys.argv[3:]
        d = [load(mode, x) for x in a]
        print('(%s - %s) - (%s - %s): %s' % (*a, '   '.join('%s %+6.2f +/- %.2f' % (p, *(P(v) for v in combo([(1, d[0]), (-1, d[1]), (-1, d[2]), (1, d[3])], p))) for p in PODS)))
    elif sys.argv[2] == '--diff':
        a = sys.argv[3:]
        print('%-44s %s' % ('difference (win rate, points)', '   '.join('%-17s' % p for p in PODS)))
        for i in range(0, len(a), 2):
            da, db = load(mode, a[i]), load(mode, a[i + 1])
            print('%-44s %s' % (a[i] + ' - ' + a[i + 1], '   '.join('%+6.2f +/- %.2f   ' % tuple(P(v) for v in diff(da, db, p)) for p in PODS)))
    else:
        print('%-16s %5s %5s %5s | %5s %5s %5s %6s | %5s %5s %5s | %s' % ('list', 'T1', 'byT2', 'byT3', 'res3', 'Nres', 'Bres', 'Breach', 'spot', 'stuck', 'Nmod',
              '   '.join('%-15s' % p for p in PODS)))
        for label in sys.argv[2:]:
            d = load(mode, label); r = {p: rate(d, p) for p in PODS if p in d[0]}
            a = r['3farm_removal']
            print('%-16s %5.1f %5.1f %5.1f | %5.2f %5.2f %5.2f %6.2f | %5.1f %5.1f %5.1f | %s' % (label, P(a['by'][0]), P(a['by'][1]), P(a['by'][2]), P(a['resolves'][2]),
                  P(a['resolvesNecro'][2]), P(a['resolvesBreach'][2]), P(a['breach'][2]), P(a['onspot']), P(a['stuck']), P(a['necro_model']),
                  '   '.join('%6.2f +/- %.2f' % (P(x['win']), P(x['se'])) for x in r.values())))
