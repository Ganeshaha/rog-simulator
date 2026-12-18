"""The decomposition of research/17_audit_fixes (run after pipe.py has made runs/before/ and runs/after/ for A2, B1, B1_nostaff).
  python research/17_audit_fixes/mix.py [necro factor]        (from the repository root)

In runs/mix/ (same seeds and sizes as pipe.py):
  A2_pods, B1_pods: the engine of before (--breachFuel 6 --divergentOdds false --upkeepLands false) with the opponents' tables
                    of after (pods/), and the after-attempt model of before (the conversions of runs/before/<list>)
  A2_eng, B1_eng:   the engine and tables of after (the stats of runs/after/<list>), the after-attempt model of before
  B1_staffcast:     B1 as in runs/after/, except that Proteus Staff already on the battlefield is scored with the table of
                    a Staff cast this turn (as if the opponents had had the same chance to counter it when it was cast)
A2b / B1b are runs/before/A2 and B1, A2 / B1 runs/after/. The copies made for `rate` are deleted afterwards; only the stats
and dump files of A2_pods, B1_pods and B1_staffcast are kept."""
import sys, os, json, shutil, subprocess
nf = sys.argv[1] if len(sys.argv) > 1 else '1'
R = 'research/17_audit_fixes/runs'
M = R + '/mix'
PODS = ['3farm_removal', '2farm_removal', '3farm']
OPT, AFTER = os.path.abspath('target/release/optimize.exe'), os.path.abspath('after/target/release/rogsim-after.exe')
LISTS = {'A2': 'research/15_review/lists/A2_gamble.txt', 'B1': 'research/15_review/lists/B1.txt'}
BEFORE = ['--breachFuel', '6', '--divergentOdds', 'false', '--upkeepLands', 'false']

def stats(label, deck, pod_file, flags):
    D = '%s/%s' % (M, label); os.makedirs(D, exist_ok=True)
    for pod in PODS:
        out = '%s/stats_%s_101.json' % (D, pod)
        if os.path.exists(out): continue
        subprocess.run([OPT, 'stats', '--deck', deck, '--weights', '1,1,0.1', '--keepProt', '1000', '--resist', pod_file(pod), '--threads',
                        os.environ.get('THREADS', '24'), '--games', '100000', '--seed', '101', '--dump', '%s/dump_%s_101.bin' % (D, pod), '--json', out] + flags,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

for l, deck in LISTS.items(): stats(l + '_pods', deck, lambda p: 'research/17_audit_fixes/pods/scn_%s.json' % p, BEFORE)
# the what-if tables for B1_staffcast (written next to its stats)
W = M + '/B1_staffcast/pods'; os.makedirs(W, exist_ok=True)
for pod in PODS:
    d = json.load(open('research/17_audit_fixes/pods/scn_%s.json' % pod))
    d['pods']['cls_staff_bf'] = d['pods']['cls_staff_cast']; d['pods_unc']['cls_staff_bf'] = d['pods']['cls_staff_cast']
    d['note'] += ' | what-if: Proteus Staff already in play scored as one cast this turn'
    json.dump(d, open('%s/scn_%s.json' % (W, pod), 'w'))
stats('B1_staffcast', LISTS['B1'], lambda p: '%s/scn_%s.json' % (W, p), [])

made = []
def put(src_dir, dst, pattern):
    os.makedirs('%s/%s' % (M, dst), exist_ok=True)
    for f in os.listdir(src_dir):
        if f.startswith(pattern) and not os.path.exists('%s/%s/%s' % (M, dst, f)):
            shutil.copy('%s/%s' % (src_dir, f), '%s/%s/%s' % (M, dst, f)); made.append('%s/%s/%s' % (M, dst, f))
for l in LISTS:
    for p in ('stats_', 'dump_', 'convg_'): put('%s/before/%s' % (R, l), l + 'b', p); put('%s/after/%s' % (R, l), l, p)
    put('%s/before/%s' % (R, l), l + '_pods', 'convg_')
    for p in ('stats_', 'dump_'): put('%s/after/%s' % (R, l), l + '_eng', p)
    put('%s/before/%s' % (R, l), l + '_eng', 'convg_')
put(R + '/after/B1', 'B1_staffcast', 'convg_')
for p in ('stats_', 'dump_', 'convg_'): put(R + '/after/B1_nostaff', 'B1_nostaff', p)
try:
    rd = ['--runs-dir', R, '--necro-factor', nf]
    subprocess.run([AFTER, 'rate', 'mix', 'A2b', 'A2_pods', 'A2_eng', 'A2', 'B1b', 'B1_pods', 'B1_eng', 'B1', 'B1_staffcast', 'B1_nostaff'] + rd, check=True)
    subprocess.run([AFTER, 'rate', 'mix', '--diff', 'A2_pods', 'A2b', 'A2_eng', 'A2_pods', 'A2', 'A2_eng', 'B1_pods', 'B1b', 'B1_eng', 'B1_pods',
                    'B1', 'B1_eng', 'B1_staffcast', 'B1_nostaff', 'A2', 'B1_staffcast'] + rd, check=True)
finally:
    for f in made: os.remove(f)
    for d in os.listdir(M):
        if not os.listdir('%s/%s' % (M, d)): os.rmdir('%s/%s' % (M, d))
