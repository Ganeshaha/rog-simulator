"""Glue only (no rules here): convert the traces of finished runs again after a change of the Necropotence model in after/
(research/18_overnight: the hand that enters Final Fortune's extra turn keeps the cleanup step's hand size, necro_cap).
  python research/18_overnight/reconv.py <quick|full> LABEL ... | --all      (from the repository root)
Only lists with Necropotence (or Necrodominance) are converted again: the Griselbrand positions do not change. The run of
before is copied to research/18_overnight/runs_staff/nocap/<mode>/<label>/; the traces are played again with the same seeds
(the same games), converted into convg_<seed>.json in place, and deleted."""
import sys, os, shutil, subprocess
from concurrent.futures import ThreadPoolExecutor
a = sys.argv[1:]
mode = a.pop(0)
RUNS, ALT, T = 'research/18_overnight/runs', 'research/18_overnight/runs_staff/nocap', 'research/18_overnight/tmp'
RUN, AFTER = os.path.abspath('target/release/run.exe'), os.path.abspath('after/target/release/rogsim-after.exe')
TRACE_GAMES = 2000 if mode == 'quick' else 4000
TTHREADS = os.environ.get('TTHREADS', '4')
labels = sorted(os.listdir('%s/%s' % (RUNS, mode))) if a == ['--all'] else a
os.makedirs(T, exist_ok=True)
for l in labels:
    D = '%s/%s/%s' % (RUNS, mode, l)
    if os.path.exists(D + '/necro_cap.txt'): continue
    lst = open(D + '/list.txt', encoding='utf-8').read()
    if 'Necropotence' not in lst and 'Necrodominance' not in lst: continue
    seeds = sorted(int(f[6:-5]) for f in os.listdir(D) if f.startswith('convg_'))
    if not seeds: print(l, 'no traces yet, skipped'); continue
    O = '%s/%s/%s' % (ALT, mode, l)
    if not os.path.exists(O):
        os.makedirs(O)
        for f in os.listdir(D): shutil.copy2('%s/%s' % (D, f), '%s/%s' % (O, f))
    extra = ['--powderLondon', 'true']
    for line in lst.splitlines():
        if line.startswith('# engine options:'): extra = line.split(':', 1)[1].split()
    deck = D + '/list.txt'
    def one(seed):
        tr = '%s/re_%s_%s_%d.txt' % (T, mode, l, seed)
        with open(tr, 'w') as f:
            subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(TRACE_GAMES), '--seed', str(seed), '--threads', TTHREADS] + extra,
                           stdout=f, stderr=subprocess.DEVNULL, check=True)
        subprocess.run([AFTER, 'convert', tr, '--samples', '30', '--with-necro', '--threads', TTHREADS, '--out', '%s/convg_%d.json' % (D, seed)], check=True, stdout=subprocess.DEVNULL)
        os.remove(tr)
    with ThreadPoolExecutor(len(seeds)) as ex: list(ex.map(one, seeds))
    open(D + '/necro_cap.txt', 'w').write('on\n')
    print(l, 'reconverted', flush=True)
