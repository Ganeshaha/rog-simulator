"""The review pipeline of research/15_review for one list, on the engine with the natural Breach win, --consultSafe and Flare.
  python research/16_engine_additions/pipe.py <quick|full> <label> <list.txt> [off]        (from the repository root)

  quick: optimize stats on 1 seed x 100,000 games per pod table; run.exe traces 5 seeds x 2,000 games
  full:  4 seeds x 100,000 games;                                    traces 10 seeds x 4,000 games (as research/15_review)
  mode quick_fixed: as quick, in runs/quick_fixed/; the stats and dump files of runs/quick/<label> (they do not depend on after/) are copied, not rerun
  off:   --breachWin false --consultSafe false, the engine as it was (checked: same games, same numbers)
Every list uses the same seeds, so two lists are compared on the same shuffles (paired).
For each stats run the result of every game is also written (optimize --dump: result word and chance to resolve), so
rate.py can give standard errors from one seed and paired errors between lists. The traces are converted with
after/target/release/rogsim-after convert --with-necro (the verified Rust port of research/15_review/conv.py, same rules:
GRASP=1 and the same stand-ins), 30 samples per position, then deleted. CONV=py uses conv.py itself (5 samples), as
the first runs did; RECONV=1 redoes the conversion of a list whose conversions exist (old files kept as pyconv_*.json).
Results go to research/16_engine_additions/runs/<quick|full>/<label>/; a step whose result exists is skipped."""
import sys, os, subprocess
from concurrent.futures import ThreadPoolExecutor
mode, label, deck = sys.argv[1], sys.argv[2], sys.argv[3]
off = len(sys.argv) > 4 and sys.argv[4] == 'off'
D = 'research/16_engine_additions/runs/%s/%s' % (mode, label)
T = 'research/16_engine_additions/tmp'
os.makedirs(D, exist_ok=True); os.makedirs(T, exist_ok=True)
STATS_SEEDS = [101] if mode.startswith('quick') else [101, 202, 303, 404]
TRACE_SEEDS = [20261217 + 1000 * i for i in range(5 if mode.startswith('quick') else 10)]
TRACE_GAMES = 2000 if mode.startswith('quick') else 4000
PODS = ['3farm_removal', '2farm_removal', '3farm']
FLAGS = ['--breachWin', 'false', '--consultSafe', 'false'] if off else []
OPT, RUN = os.path.abspath('target/release/optimize.exe'), os.path.abspath('target/release/run.exe')
if mode == 'quick_fixed':
    import shutil
    Q = 'research/16_engine_additions/runs/quick/' + label
    for f in os.listdir(Q):
        if (f.startswith('stats_') or f.startswith('dump_') or f == 'list.txt') and not os.path.exists(D + '/' + f): shutil.copy(Q + '/' + f, D + '/' + f)
if not os.path.exists(D + '/list.txt'): open(D + '/list.txt', 'w').write(open(deck).read() + ('\n# run with --breachWin false --consultSafe false\n' if off else ''))

CONV = os.environ.get('CONV', 'rust')
AFTER = os.path.abspath('after/target/release/rogsim-after.exe')
if os.environ.get('RECONV') == '1':
    for seed in TRACE_SEEDS:
        f = '%s/convg_%d.json' % (D, seed)
        if os.path.exists(f): os.replace(f, '%s/pyconv_%d.json' % (D, seed))

def trace(seed):
    out = '%s/convg_%d.json' % (D, seed)
    if os.path.exists(out): return
    tr = '%s/%s_%s_%d.txt' % (T, mode, label, seed)
    with open(tr, 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(TRACE_GAMES), '--seed', str(seed)] + FLAGS,
                       stdout=f, stderr=subprocess.DEVNULL, check=True)
    if CONV == 'py':
        subprocess.run(['python', 'research/15_review/conv.py', tr, out, '5'], check=True, stdout=subprocess.DEVNULL,
                       env={**os.environ, 'PYTHONIOENCODING': 'utf-8', 'GRASP': '1', 'STANDIN': "Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact"})
    else:
        subprocess.run([AFTER, 'convert', tr, '--samples', '30', '--with-necro', '--threads', '4', '--out', out], check=True, stdout=subprocess.DEVNULL)   # stderr shown: unreadable attempts are reported there
    os.remove(tr)

with ThreadPoolExecutor(len(TRACE_SEEDS)) as ex: list(ex.map(trace, TRACE_SEEDS))
for pod in PODS:
    for s in STATS_SEEDS:
        out = '%s/stats_%s_%d.json' % (D, pod, s)
        if os.path.exists(out): continue
        subprocess.run([OPT, 'stats', '--deck', deck, '--weights', '1,1,0.1', '--keepProt', '1000', '--resist', 'research/10_opponents/scn_%s.json' % pod,
                        '--threads', os.environ.get('THREADS', '24'), '--games', '100000', '--seed', str(s), '--dump', '%s/dump_%s_%d.bin' % (D, pod, s), '--json', out] + FLAGS,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
subprocess.run([AFTER, 'rate', mode, label], check=True)   # was rate.py; the row of this list
print(mode, label, 'done')
