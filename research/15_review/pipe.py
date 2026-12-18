"""The whole pipeline for one list:  python research/15_review/pipe.py <label> <list.txt> [full]    (from the repository root)

  1. optimize stats, 4 seeds x 100,000 games, for each pod table (3farm_removal, 2farm_removal, 3farm; with "full"
     also the qhigh / qlow tables of 3farm_removal, for the range)
  2. run.exe traces, 10 seeds x 4,000 games (single-threaded each, so they run side by side), then conv.py on each
     (convert_test.py and necro_model.py, 5 samples per position), without (conv_*.json) and with GRASP=1 (convg_*.json);
     the traces are deleted afterwards
Results go to research/15_review/runs/<label>/; a step whose result file exists is skipped."""
import sys, os, subprocess, json
from concurrent.futures import ThreadPoolExecutor
label, deck = sys.argv[1], sys.argv[2]
# a list with "Peer into the Abyss" ("Yawgmoth's Will") in it stands for a Demonic Consultation (Tainted Pact) held back for after Griselbrand
# (the simulator plays the stand-in as a blank black card); conv.py reads it as Consultation (STANDIN)
full = len(sys.argv) > 3 and sys.argv[3] == 'full'
D = 'research/15_review/runs/' + label
os.makedirs(D, exist_ok=True)
STATS_SEEDS = [101, 202, 303, 404]
TRACE_SEEDS = [20261217 + 1000 * i for i in range(10)]
TRACE_GAMES = 4000
PODS = ['3farm_removal', '2farm_removal', '3farm'] + (['3farm_removal_qhigh', '3farm_removal_qlow'] if full else [])
OPT, RUN = os.path.abspath('target/release/optimize.exe'), os.path.abspath('target/release/run.exe')
open(D + '/list.txt', 'w').write(open(deck).read()) if not os.path.exists(D + '/list.txt') else None

def trace(seed):
    out = '%s/conv_%d.json' % (D, seed)
    if os.path.exists(out): return
    tr = 'research/15_review/tmp/%s_%d.txt' % (label, seed)
    with open(tr, 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(TRACE_GAMES), '--seed', str(seed)], stdout=f, stderr=subprocess.DEVNULL, check=True)
    for g, o in (('0', out), ('1', '%s/convg_%d.json' % (D, seed))):        # without and with the Praetor's Grasp rule
        subprocess.run(['python', 'research/15_review/conv.py', tr, o, '5'], check=True, stdout=subprocess.DEVNULL, env={**os.environ, 'PYTHONIOENCODING': 'utf-8', 'GRASP': g, 'STANDIN': "Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact"})
    os.remove(tr)

os.makedirs('research/15_review/tmp', exist_ok=True)
with ThreadPoolExecutor(10) as ex: list(ex.map(trace, TRACE_SEEDS))
for pod in PODS:
    for s in STATS_SEEDS:
        out = '%s/stats_%s_%d.json' % (D, pod, s)
        if os.path.exists(out): continue
        subprocess.run([OPT, 'stats', '--deck', deck, '--weights', '1,1,0.1', '--keepProt', '1000', '--resist', 'research/10_opponents/scn_%s.json' % pod,
                        '--threads', '20', '--games', '100000', '--seed', str(s), '--json', out], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print(label, 'done')
