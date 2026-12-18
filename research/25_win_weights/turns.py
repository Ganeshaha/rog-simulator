"""Throwaway tally (glue, no model): from the stats dumps of a full run, the per-game worth split by attempt turn (rate's
`worth`, with G_t / Necro values from a `rogsim-after rate --values` file), and the factor on turn-3 resolve chances at which
two runs tie. usage: python turns.py <values.json>[,<valuesB.json>] <labelA> <labelB> [pod]"""
import sys, struct, json, os
R = 'research/21_exploration/runs/full'
vals, A, B = sys.argv[1], sys.argv[2], sys.argv[3]
pod = sys.argv[4] if len(sys.argv) > 4 else '3farm_removal'
VS = [json.load(open(f))['pods'][pod] for f in vals.split(',')]
V = VS[0]
def games(label):
    out = []
    for s in (101, 202, 303, 404):
        b = open('%s/%s/dump_%s_%d.bin' % (R, label, pod, s), 'rb').read()
        out += [struct.unpack_from('<If', b, 8 * i) for i in range(len(b) // 8)]
    return out
def worth(w, r, k3=1.0):
    t = w & 3; stuck = w & 8; necro = w & 4; breach = (w >> 16) & 1
    if t == 0 or stuck: return V['late'], 0
    if t == 3: r *= k3
    val = V['breach'] if breach else (V['necro'][t] if necro else V['gris'][t])
    return r * val + (1 - r) * V['late'], t
for li, lab in enumerate((A, B)):
    V = VS[min(li, len(VS) - 1)]
    g = games(lab); n = len(g)
    by = [0.0] * 4; cnt = [0] * 4
    for w, r in g:
        x, t = worth(w, r); by[t] += x; cnt[t] += 1
    print('%-10s total %.2f | by attempt turn (share of games, worth points): ' % (lab, 100 * sum(by) / n) + '  '.join('T%d %.1f%% %.2f' % (t, 100 * cnt[t] / n, 100 * by[t] / n) for t in (1, 2, 3)) + '  none %.1f%% %.2f' % (100 * cnt[0] / n, 100 * by[0] / n))
# the worth is linear in a factor k on turn-3 resolve chances: total(k) = fixed + k x slope
def parts(g):
    fixed = slope = 0.0
    for w, r in g:
        x0, t = worth(w, r, 0.0); x1, _ = worth(w, r, 1.0)
        fixed += x0; slope += x1 - x0
    return fixed / len(g), slope / len(g)
V = VS[0]; fa, sa = parts(games(A))
V = VS[-1]; fb, sb = parts(games(B))
d1 = (fb + sb) - (fa + sa)
k = (fa - fb) / (sb - sa) if sb != sa else float('nan')
print('%s - %s = %+.2f; the two tie when turn-3 resolve chances are x%.2f' % (B, A, 100 * d1, k))
