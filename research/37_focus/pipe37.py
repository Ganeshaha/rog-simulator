"""research/37_focus: copy of research/30_engine_fixes/pipe30.py with the standard switches of 2026-12-18 (+ --caverns0 true,
convert + --led-loop; CONV_EXTRA overrides the extra convert flags). Pods: research/30_engine_fixes/pods (typed model)."""
"""research/21_exploration copy of research/20_adversarial/pipe.py (paths only; the conversions now carry the necro_cycle tally).
research/20_adversarial copy of research/18_overnight/pipe.py: pod tables from $PODS (default research/20_adversarial/pods_otacost:
Otawara with its channel cost, and the class of the other reanimation spells), results in $RUNS (default research/20_adversarial/runs).
Glue only (no rules here): the win-rate pipeline of research/17_audit_fixes for one list, at quick or full size.
  python research/18_overnight/pipe.py <quick|full> <label> <list.txt> [engine options ...]      (from the repository root)

quick: optimize stats 1 seed (101) x 100,000 games per pod table; run.exe traces 5 seeds x 2,000 games (20261217 + 1000 i)
full:  optimize stats 4 seeds (101, 202, 303, 404) x 100,000;    run.exe traces 10 seeds x 4,000 games
Every run uses --powderLondon true (the owner's ruling). Pod tables: research/18_overnight/pods_ota/scn_<pod>.json (the research/17 tables, one per kind of attempt, plus the
warned-Staff rows, plus Otawara as removal; optimize --staffWarned central is the default). A run dir holds staff_model.txt with the Staff model used. The games are played once per seed
(optimize stats on the first pod); the other two pods are scored from the same result words by `optimize rescore` (the same
numbers as a stats run of their own, checked). Traces are converted with rogsim-after convert --with-necro, 30 samples, then
deleted. Every list uses the same seeds (paired). A run.exe summary (mulligans, kept hand sizes) of the first stats seed's
size is kept as summary.txt. Results: research/18_overnight/runs/<mode>/<label>/; a step whose result exists is skipped.
Then: rogsim-after rate <mode> <labels...> --runs-dir research/18_overnight/runs [--necro-factor 0.65]."""
# research/30_engine_fixes: research/21's pipe.py with the engine fixes switched on (see research/30_engine_fixes/README.md):
#   engine (run.exe, optimize): --tutorProt true --splitKinds true --wordExtra true (ENGINE30=0 leaves them out)
#   optimize only: --typed true --symGift $SYMGIFT (default 0.5): the typed opponents' model; dumps get a .bow file
#   convert: --gris2 --adn-own --necro-gris
#   pod tables: research/30_engine_fixes/pods (scenarios --otawara --otawara-cost --typed), runs: research/30_engine_fixes/runs
import sys, os, subprocess
from concurrent.futures import ThreadPoolExecutor
mode, label, deck = sys.argv[1], sys.argv[2], sys.argv[3]
extra = ['--powderLondon', 'true'] + (['--tutorProt', 'true', '--splitKinds', 'true', '--wordExtra', 'true', '--caverns0', 'true'] if os.environ.get('ENGINE30', '1') != '0' else []) + sys.argv[4:]
oextra = ['--typed', 'true', '--symGift', os.environ.get('SYMGIFT', '0.5')] if os.environ.get('TYPED', '1') != '0' else []   # TYPED=0: the untyped model (give PODS / FIELD_PODS of before)   # the owner's ruling: Serum Powder as the London mulligan is played (exile 7, draw 7, bottom on keeping)
assert mode in ('quick', 'full'), mode
D = os.environ.get('RUNS', 'research/37_focus/runs') + '/%s/%s' % (mode, label)
T = 'research/37_focus/tmp'
os.makedirs(D, exist_ok=True); os.makedirs(T, exist_ok=True)
STATS_SEEDS = [101] if mode == 'quick' else [101, 202, 303, 404]
# rough screens (as research/21's pipe.py): STATS_GAMES / TRACE_N / TRACE_GAMES override the sizes (defaults unchanged); use a separate RUNS
STATS_GAMES = os.environ.get('STATS_GAMES', '100000')
TRACE_SEEDS = [20261217 + 1000 * i for i in range(int(os.environ.get('TRACE_N', 5 if mode == 'quick' else 10)))]
TRACE_GAMES = int(os.environ.get('TRACE_GAMES', 2000 if mode == 'quick' else 4000))
PODS = ['3farm_removal', '2farm_removal', '3farm']
POD_DIR = os.environ.get('PODS', 'research/30_engine_fixes/pods')   # research/18_overnight/pods (research/17 + warned-Staff rows) with Otawara counted as removal (scenarios --otawara)
# research/28_field: the field pods (observed TopDeck tables; rogsim-after scenarios --field [--field-extra]), rescored from the same
# games as the others; their tables live in FIELD_PODS. FIELD=0 leaves them out (the pipeline of before).
FIELD_DIR = os.environ.get('FIELD_PODS', 'research/30_engine_fixes/pods')
if os.environ.get('FIELD', '1') != '0': PODS += ['field_removal', 'field_removal_x']
def pod_dir(pod): return FIELD_DIR if pod.startswith('field_') else POD_DIR
OPT = os.path.abspath(os.environ.get('OPT', 'target/release/optimize.exe'))   # env overrides: binaries built elsewhere
RUN = os.path.abspath(os.environ.get('RUN', 'target/release/run.exe'))
AFTER = os.path.abspath(os.environ.get('AFTER', 'after/target/release/rogsim-after.exe'))
THREADS = os.environ.get('THREADS', '24')
TTHREADS = os.environ.get('TTHREADS', '4')
if not os.path.exists(D + '/list.txt'):
    open(D + '/list.txt', 'w', encoding='utf-8').write(open(deck, encoding='utf-8').read() + ('\n# engine options: %s\n' % ' '.join(extra) if extra else ''))

CONV30 = (['--gris2', '--adn-own', '--necro-gris'] if os.environ.get('CONV30', '1') != '0' else []) + os.environ.get('CONV_EXTRA', '--led-loop --more-tutors --led-breach --breach-escape').split()   # research/37: + the Lion's Eye Diamond loop (research/34)   # CONV30=0: convert as before

def trace(seed):
    out = '%s/convg_%d.json' % (D, seed)
    if os.path.exists(out): return
    tr = '%s/%s_%s_%d.txt' % (T, mode, label, seed)
    with open(tr, 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(TRACE_GAMES), '--seed', str(seed), '--threads', TTHREADS] + extra,
                       stdout=f, stderr=subprocess.DEVNULL, check=True)
    subprocess.run([AFTER, 'convert', tr, '--samples', '30', '--with-necro', '--goryo-exile', '--adn-fix'] + CONV30 + ['--threads', TTHREADS, '--out', out], check=True, stdout=subprocess.DEVNULL)
    os.remove(tr)

with ThreadPoolExecutor(len(TRACE_SEEDS)) as ex: list(ex.map(trace, TRACE_SEEDS))
if not os.path.exists(D + '/necro_cap.txt'): open(D + '/necro_cap.txt', 'w').write('on\n')   # after/: the Final Fortune hand keeps the cleanup hand size
for s in STATS_SEEDS:
    first = PODS[0]
    out = '%s/stats_%s_%d.json' % (D, first, s)
    dump0 = '%s/dump_%s_%d.bin' % (D, first, s)
    if not os.path.exists(out):
        subprocess.run([OPT, 'stats', '--deck', deck, '--weights', '1,1,0.1', '--keepProt', '1000', '--resist', '%s/scn_%s.json' % (pod_dir(first), first),
                        '--threads', THREADS, '--games', STATS_GAMES, '--seed', str(s), '--dump', dump0, '--json', out] + extra + oextra,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for pod in PODS[1:]:
        o2 = '%s/stats_%s_%d.json' % (D, pod, s)
        if os.path.exists(o2): continue
        subprocess.run([OPT, 'rescore', '--from', dump0, '--deck', deck, '--weights', '1,1,0.1', '--resist', '%s/scn_%s.json' % (pod_dir(pod), pod),
                        '--seed', str(s), '--dump', '%s/dump_%s_%d.bin' % (D, pod, s), '--json', o2] + extra + oextra,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
sw = extra[extra.index('--staffWarned') + 1] if '--staffWarned' in extra else 'central'
if not os.path.exists(D + '/staff_model.txt'): open(D + '/staff_model.txt', 'w').write('ota_' + sw + '\n')
if not os.path.exists(D + '/summary.txt') and os.environ.get('SUMMARY', '0') == '1':
    with open(D + '/summary.txt', 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--games', '100000', '--seed', '101', '--threads', THREADS] + extra,
                       stdout=f, stderr=subprocess.DEVNULL, check=True)
subprocess.run([AFTER, 'rate', mode, label, '--runs-dir', os.environ.get('RUNS', 'research/37_focus/runs')], check=True)
print(mode, label, 'done', flush=True)
