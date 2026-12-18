"""Glue only (no rules here): score the games of finished research/18 runs (or research/20 runs) against other pod tables.
  python research/20_adversarial/rescore.py <quick|full> <pod_dir> <out_runs_dir> [--from RUNS_DIR] LABEL ...
The result words do not depend on the opponents' table (optimize rescore); convg_*.json, list.txt, summary.txt are copied.
--staffWarned central as in research/18."""
import sys, os, shutil, subprocess
from concurrent.futures import ThreadPoolExecutor
a = sys.argv[1:]
mode, pod_dir, out = a[0], a[1], a[2]; a = a[3:]
src_runs = 'research/18_overnight/runs'
if '--from' in a: i = a.index('--from'); src_runs = a[i + 1]; del a[i:i + 2]
OPT = os.path.abspath('target/release/optimize.exe')
PODS = ['3farm_removal', '2farm_removal', '3farm']
def one(label):
    S = '%s/%s/%s' % (src_runs, mode, label); D = '%s/%s/%s' % (out, mode, label)
    os.makedirs(D, exist_ok=True)
    for f in os.listdir(S):
        if f.startswith('convg_') or f in ('list.txt', 'summary.txt'): shutil.copy2(S + '/' + f, D + '/' + f)
    seeds = sorted(int(f[len('dump_3farm_removal_'):-4]) for f in os.listdir(S) if f.startswith('dump_3farm_removal_'))
    for s in seeds:
        for pod in PODS:
            subprocess.run([OPT, 'rescore', '--from', '%s/dump_3farm_removal_%d.bin' % (S, s), '--deck', S + '/list.txt', '--weights', '1,1,0.1',
                            '--resist', '%s/scn_%s.json' % (pod_dir, pod), '--seed', str(s), '--dump', '%s/dump_%s_%d.bin' % (D, pod, s),
                            '--json', '%s/stats_%s_%d.json' % (D, pod, s), '--staffWarned', 'central'], check=True, stdout=subprocess.DEVNULL)
    return label
with ThreadPoolExecutor(8) as ex:
    for l in ex.map(one, a): print('rescored', l, flush=True)
