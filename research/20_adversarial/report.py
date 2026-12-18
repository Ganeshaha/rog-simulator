"""Glue: tables from the runs (no rules here; win rates come from rogsim-after rate).
  python research/18_overnight/report.py <quick|full> [--nf 0.65] [--runs DIR] [--base LABEL] LABEL ...
Prints, per list: win rate in the three pods (rogsim-after rate), the paired difference against --base, attempts by
turn, resolved attempts by turn (main pod), kept hands of five cards or fewer (run.exe summary of 100,000 games)."""
import sys, os, re, json, subprocess
AFTER = os.path.abspath('after/target/release/rogsim-after.exe')
RUNS = 'research/20_adversarial/runs'
a = sys.argv[1:]
mode = a.pop(0)
nf = '1'
base = None
if '--nf' in a: i = a.index('--nf'); nf = a[i + 1]; del a[i:i + 2]
if '--runs' in a: i = a.index('--runs'); RUNS = a[i + 1]; del a[i:i + 2]
if '--base' in a: i = a.index('--base'); base = a[i + 1]; del a[i:i + 2]
labels = a

def rate_rows(labels):
    out = subprocess.run([AFTER, 'rate', mode] + labels + ['--runs-dir', RUNS, '--necro-factor', nf], capture_output=True, text=True, check=True).stdout
    rows = {}
    for l in out.splitlines()[1:]:
        p = l.split()
        if not p: continue
        cells = re.findall(r'([-\d.]+) \+/- ([\d.]+)', l)
        rows[p[0]] = [(float(x), float(y)) for x, y in cells]
    return rows

def diffs(labels):
    if not base: return {}
    args = []
    for l in labels:
        if l != base: args += [l, base]
    if not args: return {}
    out = subprocess.run([AFTER, 'rate', mode, '--diff'] + args + ['--runs-dir', RUNS, '--necro-factor', nf], capture_output=True, text=True, check=True).stdout
    d = {}
    for l in out.splitlines()[1:]:
        m = re.match(r'(\S+) - (\S+)\s+(.*)', l)
        if m: d[m.group(1)] = [(float(x), float(y)) for x, y in re.findall(r'([-+\d.]+) \+/- ([\d.]+)', m.group(3))]
    return d

def stats(label):
    D = '%s/%s/%s' % (RUNS, mode, label)
    f = sorted(x for x in os.listdir(D) if x.startswith('stats_3farm_removal_'))
    b = [json.load(open(D + '/' + x))['base'] for x in f]
    avg = lambda k, i: sum(x[k][i] for x in b) / len(b)
    s = {'by': [avg('by', i) for i in range(3)], 'res': [avg('resolves', i) for i in range(3)], 'necro': [avg('necro', i) for i in range(3)]}
    sm = D + '/summary.txt'
    s['le5'] = None
    if os.path.exists(sm):
        t = open(sm, encoding='utf-8', errors='replace').read()
        m = re.search(r'kept hand:(.*)', t)
        if m:
            parts = dict((k.strip(), float(v)) for k, v in re.findall(r'(\d[^:]*?):\s*([\d.]+)%', m.group(1)))
            s['le5'] = sum(v for k, v in parts.items() if k.strip()[0] in '012345')
    return s

rows = rate_rows(labels)
dd = diffs(labels)
print('Necropotence x%s. Win rate %% (3farm_removal / 2farm_removal / 3farm), +/- 1 SE; d = paired difference to %s (main pod first)' % (nf, base))
print('%-22s %-16s %-16s %-16s | %-26s | T1  byT2 byT3 | resolved T1 byT2 byT3 | kept<=5' % ('list', 'main', '2farm+passive', 'counters only', 'd main / 2farm / 3farm'))
for l in labels:
    r = rows[l]; s = stats(l)
    d = dd.get(l)
    ds = ' '.join('%+.2f(%.2f)' % x for x in d) if d else ''
    print('%-22s %6.2f +/- %.2f  %6.2f +/- %.2f  %6.2f +/- %.2f  | %-26s | %4.1f %4.1f %4.1f | %5.1f %5.1f %5.1f      | %s' % (
        l, r[0][0], r[0][1], r[1][0], r[1][1], r[2][0], r[2][1], ds, 100 * s['by'][0], 100 * s['by'][1], 100 * s['by'][2],
        100 * s['res'][0], 100 * s['res'][1], 100 * s['res'][2], '%.1f' % s['le5'] if s['le5'] is not None else '-'))
