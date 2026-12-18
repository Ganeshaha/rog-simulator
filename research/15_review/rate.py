"""Win rate of a list from the files pipe.py wrote, with a standard error.
  python research/15_review/rate.py <label> [<label> ...]        (from the repository root)

Same sum as research/13_win_rate/winrate.py (rate()):
  win = sum over turns t of  (Griselbrand resolves on t) x G_t  +  (Necropotence resolves on t) x necro
        + (1 - resolves by turn 3) x late
  G_t = wins x after + stuck x stuck_value + short x short_value      (conv_*.json, pooled over the trace seeds)
with one change: necro is not a fixed judgment but the share of Necropotence games that necro_model.py wins for this
list (its own trace), times `necro_factor` (1 = the model as written: nobody interferes in the turn cycle between).
Optional `disc` = (d1, d2, d3) multiplies what is won early on turn t (the chance that nobody has won before then).
Standard error: the spread of the result over the 4 stats seeds and over the 10 trace seeds, combined."""
import json, os, sys, glob, statistics as stt
R = 'research/15_review/runs/'
CENTRAL = dict(after=0.95, stuck=0.55, short=0.35, late=0.08, necro_factor=1.0, necro=None, disc=(1, 1, 1))

CONV = 'convg_'          # with the Praetor's Grasp rule (GRASP=1), used for every result; 'conv_' without it
def load(label, conv=None):
    st = {}
    for f in glob.glob(R + label + '/stats_*.json'):
        pod, seed = os.path.basename(f)[6:-5].rsplit('_', 1)
        st.setdefault(pod, {})[int(seed)] = json.load(open(f))['base']
    pre = conv or CONV
    cv = {int(os.path.basename(f)[len(pre):-5]): json.load(open(f)) for f in glob.glob(R + label + '/' + pre + '*.json')}
    return st, cv

def pooled(cvs):
    g = {}
    for t in ('T1', 'T2', 'T3', 'all'):
        n = sum(c['gris'].get(t, {}).get('n', 0) for c in cvs); w = sum(c['gris'].get(t, {}).get('wins', 0) for c in cvs); s = sum(c['gris'].get(t, {}).get('stuck', 0) for c in cvs)
        g[t] = (w / n, s / n, 1 - (w + s) / n) if n else None
    nn = sum(c['necro']['n'] for c in cvs); nw = sum(c['necro'].get('wins', 0) for c in cvs)
    return g, (nw / nn if nn else None)

def win_one(b, g, necro_model, J):
    res, nec = b['resolves'], b['resolvesNecro']
    G = lambda t: (lambda o: o[0] * J['after'] + o[1] * J['stuck'] + o[2] * J['short'])(g['T%d' % t] or g['all'])
    nv = J['necro'] if J['necro'] is not None else (necro_model or 0) * J['necro_factor']
    tot = 0.0
    for t in (1, 2, 3):
        r = res[t - 1] - (res[t - 2] if t > 1 else 0); n = nec[t - 1] - (nec[t - 2] if t > 1 else 0)
        tot += J['disc'][t - 1] * ((r - n) * G(t) + n * nv)
    return tot + (1 - res[2]) * J['late']

def rate(label, pod, data=None, **kw):
    J = {**CENTRAL, **kw}
    st, cv = data or load(label)
    g, nm = pooled(list(cv.values()))
    per_seed = [win_one(b, g, nm, J) for b in st[pod].values()]
    mean = stt.mean(per_seed)
    se_s = stt.stdev(per_seed) / len(per_seed) ** 0.5 if len(per_seed) > 1 else 0
    bavg = {k: [stt.mean(b[k][i] for b in st[pod].values()) for i in range(3)] for k in ('by', 'resolves', 'resolvesNecro')}
    per_trace = [win_one(bavg, *pooled([c]), J) for c in cv.values()]
    se_c = stt.stdev(per_trace) / len(per_trace) ** 0.5 if len(per_trace) > 1 else 0
    return {'win': mean, 'se': (se_s ** 2 + se_c ** 2) ** 0.5, 'se_stats': se_s, 'se_conv': se_c, 'by': bavg['by'], 'resolves': bavg['resolves'],
            'resolvesNecro': bavg['resolvesNecro'], 'onspot': g['all'][0], 'stuck': g['all'][1], 'necro_model': nm,
            'positions': sum(c['positions'] for c in cv.values()), 'trace_games': sum(c['trace_games'] for c in cv.values()),
            'stats_games': 100000 * len(st[pod])}

if __name__ == '__main__':
    print('%-22s %6s %6s %6s | %6s %6s %6s | %5s %5s %5s | %-15s %-15s %-15s' % ('list', 'T1', 'byT2', 'byT3', 'res2', 'res3', 'necro', 'spot', 'stuck', 'Nmod', '3farm_removal', '2farm_removal', '3farm'))
    for label in sys.argv[1:]:
        d = load(label); r = {p: rate(label, p, d) for p in ('3farm_removal', '2farm_removal', '3farm') if p in d[0]}
        a = r['3farm_removal']; P = lambda x: 100 * x
        print('%-22s %6.2f %6.2f %6.2f | %6.2f %6.2f %6.2f | %5.1f %5.1f %5s | %s' % (label, P(a['by'][0]), P(a['by'][1]), P(a['by'][2]), P(a['resolves'][1]), P(a['resolves'][2]), P(a['resolvesNecro'][2]),
              P(a['onspot']), P(a['stuck']), '%.1f' % P(a['necro_model']) if a['necro_model'] else '-', ' '.join('%6.2f +/- %.2f' % (P(x['win']), P(x['se'])) for x in r.values())))
