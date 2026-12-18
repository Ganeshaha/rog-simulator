"""The quick review pipeline of research/16_engine_additions for one list, before and after the fixes of research/17_audit_fixes.
  python research/17_audit_fixes/pipe.py <before|after> <label> <list.txt> [engine options ...]      (from the repository root)

  after:  the engine as it is now (natural Breach fuel 3, Divergent Transformations' second target with the 30/70/90% odds,
          Peat Bog / Ebon Stronghold / Phyrexian Tower pay for Vampiric Tutor in the upkeep), the opponents' tables of
          research/17_audit_fixes/pods/ (one per kind of attempt), and after/target/release/rogsim-after.exe (the
          after-attempt fixes).
  before: the same engine with --breachFuel 6 --divergentOdds false --upkeepLands false and the tables of
          research/10_opponents/ (checked: the same games and numbers as the engine of before), and the after-attempt model
          of before: the rogsim-after.exe built from the after/ code of research/16, given by the environment variable
          AFTER_BEFORE (it is not kept in the repository).
  Serum Powder is used as the Comprehensive Rules have it in both (the default; --powderLondon true is the audit's what-if).

Sizes as research/16's quick pass: optimize stats 1 seed (101) x 100,000 games per pod table, --weights 1,1,0.1
--keepProt 1000, --dump for paired errors; run.exe traces 5 seeds x 2,000 games (20261217 + 1000 i), converted with
rogsim-after convert --with-necro, 30 samples, then deleted. Every list uses the same seeds (paired comparisons).
Results go to research/17_audit_fixes/runs/<before|after>/<label>/; a step whose result exists is skipped.
Then: rogsim-after rate <before|after> <labels...> --runs-dir research/17_audit_fixes/runs [--necro-factor 0.65]."""
import sys, os, subprocess
from concurrent.futures import ThreadPoolExecutor
mode, label, deck = sys.argv[1], sys.argv[2], sys.argv[3]
extra = sys.argv[4:]
assert mode in ('before', 'after'), mode
D = 'research/17_audit_fixes/runs/%s/%s' % (mode, label)
T = 'research/17_audit_fixes/tmp'
os.makedirs(D, exist_ok=True); os.makedirs(T, exist_ok=True)
STATS_SEEDS = [101]
TRACE_SEEDS = [20261217 + 1000 * i for i in range(5)]
TRACE_GAMES = 2000
PODS = ['3farm_removal', '2farm_removal', '3farm']
FLAGS = (['--breachFuel', '6', '--divergentOdds', 'false', '--upkeepLands', 'false'] if mode == 'before' else []) + extra
POD_DIR = 'research/10_opponents' if mode == 'before' else 'research/17_audit_fixes/pods'
OPT, RUN = os.path.abspath('target/release/optimize.exe'), os.path.abspath('target/release/run.exe')
AFTER = os.environ['AFTER_BEFORE'] if mode == 'before' else os.path.abspath('after/target/release/rogsim-after.exe')
THREADS = os.environ.get('THREADS', '24')
if not os.path.exists(D + '/list.txt'):
    open(D + '/list.txt', 'w', encoding='utf-8').write(open(deck, encoding='utf-8').read() + ('\n# engine options: %s\n' % ' '.join(FLAGS) if FLAGS else ''))

def trace(seed):
    out = '%s/convg_%d.json' % (D, seed)
    if os.path.exists(out): return
    tr = '%s/%s_%s_%d.txt' % (T, mode, label, seed)
    with open(tr, 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(TRACE_GAMES), '--seed', str(seed)] + FLAGS,
                       stdout=f, stderr=subprocess.DEVNULL, check=True)
    subprocess.run([AFTER, 'convert', tr, '--samples', '30', '--with-necro', '--threads', '4', '--out', out], check=True, stdout=subprocess.DEVNULL)
    os.remove(tr)

with ThreadPoolExecutor(len(TRACE_SEEDS)) as ex: list(ex.map(trace, TRACE_SEEDS))
for pod in PODS:
    for s in STATS_SEEDS:
        out = '%s/stats_%s_%d.json' % (D, pod, s)
        if os.path.exists(out): continue
        subprocess.run([OPT, 'stats', '--deck', deck, '--weights', '1,1,0.1', '--keepProt', '1000', '--resist', '%s/scn_%s.json' % (POD_DIR, pod),
                        '--threads', THREADS, '--games', '100000', '--seed', str(s), '--dump', '%s/dump_%s_%d.bin' % (D, pod, s), '--json', out] + FLAGS,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
subprocess.run([AFTER, 'rate', mode, label, '--runs-dir', 'research/17_audit_fixes/runs'], check=True)
print(mode, label, 'done')
