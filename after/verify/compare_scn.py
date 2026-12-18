"""Cell-by-cell comparison of two sets of scn_*.json tables.  python after/verify/compare_scn.py <dirA> <dirB> [trials]
z = (pA - pB) / sqrt(2 p(1-p) / N) with p the pooled share (binomial); cells absent in one file count as 0."""
import json, sys, glob, os, math
A, B = sys.argv[1], sys.argv[2]; N = int(sys.argv[3]) if len(sys.argv) > 3 else 200000
tot = bad = 0; worst = 0; sq = 0; files = 0
for f in sorted(glob.glob(os.path.join(A, 'scn_*.json'))):
    a = json.load(open(f)); b = json.load(open(os.path.join(B, os.path.basename(f)))); files += 1
    assert a['q'] == b['q'], (f, a['q'], b['q'])
    for part in ('pods', 'pods_unc'):
        for w in ('poly', 'necro'):
            for T in '123':
                ta = {tuple(r[:3]): r[3] for r in a[part][w][T]}; tb = {tuple(r[:3]): r[3] for r in b[part][w][T]}
                for c in set(ta) | set(tb):
                    pa, pb = ta.get(c, 0.0), tb.get(c, 0.0); p = (pa + pb) / 2
                    se = math.sqrt(2 * p * (1 - p) / N) if 0 < p < 1 else 0
                    z = (pa - pb) / se if se else 0.0
                    tot += 1; sq += z * z; worst = max(worst, abs(z)); bad += abs(z) > 3
print('%d files, %d cells, max |z| %.2f, cells over 3 SE: %d, mean z^2 %.3f (1.0 expected)' % (files, tot, worst, bad, sq / tot))
