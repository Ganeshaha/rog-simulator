"""Glue only (no rules here): score finished runs under the opponents' models, with optimize rescore.
  python research/18_overnight/restaff.py <quick|full> [--variants old,noota,low,high] LABEL ... | --all      (from the repository root)

The result words of a run do not depend on the opponents' table, so `optimize rescore` scores the same games again.
Models (pod tables, optimize --staffWarned):
  ota_central  research/18_overnight/pods_ota, central   the main model: research/18_overnight/runs/<mode>/<label>/
  old          research/18_overnight/pods, false         research/17: an in-play Staff only faces creature removal on the attempt turn; no Otawara
  noota        research/18_overnight/pods, central       the warned Staff, Otawara not counted
  low / high   research/18_overnight/pods_ota, low / high  sensitivity of the warned answer rates
  qlow / qhigh research/18_overnight/pods_ota _qlow / _qhigh tables (the chance a one-mana counter is live x0.6 / x1.4;
               the two removal pods only, 3farm as in the main model)
The other models go to research/18_overnight/runs_staff/<model>/<mode>/<label>/. A main run made under an earlier model
(staff_model.txt absent: old; "central": noota) is first copied there, then rescored in place under ota_central.
Trace conversions (convg_*.json), list.txt and summary.txt are copied: they do not depend on the opponents' model."""
import sys, os, shutil, subprocess
a = sys.argv[1:]
mode = a.pop(0)
variants = ['old', 'noota', 'low', 'high']
if '--variants' in a: i = a.index('--variants'); variants = [v for v in a[i + 1].split(',') if v]; del a[i:i + 2]
OPT = os.path.abspath('target/release/optimize.exe')
RUNS, ALT = 'research/18_overnight/runs', 'research/18_overnight/runs_staff'
PODS = ['3farm_removal', '2farm_removal', '3farm']
labels = sorted(os.listdir('%s/%s' % (RUNS, mode))) if a == ['--all'] else a
MODEL = {'old': ('pods', 'false'), 'noota': ('pods', 'central'), 'ota_central': ('pods_ota', 'central'), 'low': ('pods_ota', 'low'), 'high': ('pods_ota', 'high'),
         'qlow': ('pods_ota', 'central', '_qlow'), 'qhigh': ('pods_ota', 'central', '_qhigh')}
LEGACY = {'central': 'noota'}   # markers written before Otawara was counted

def seeds(D):
    return sorted(int(f[len('stats_3farm_removal_'):-5]) for f in os.listdir(D) if f.startswith('stats_3farm_removal_'))

def complete(D):
    s = seeds(D)
    return s and all(os.path.exists('%s/stats_%s_%d.json' % (D, p, x)) and os.path.exists('%s/dump_%s_%d.bin' % (D, p, x)) for p in PODS for x in s) \
        and any(f.startswith('convg_') for f in os.listdir(D))

def copy_static(src, dst):
    os.makedirs(dst, exist_ok=True)
    for f in os.listdir(src):
        if f.startswith('convg_') or f in ('list.txt', 'summary.txt'): shutil.copy2('%s/%s' % (src, f), '%s/%s' % (dst, f))

def rescore(src, dst, model):
    deck = '%s/list.txt' % src
    pd, sw = MODEL[model][:2]
    suf = MODEL[model][2] if len(MODEL[model]) > 2 else ''
    for s in seeds(src):
        dump0 = '%s/dump_3farm_removal_%d.bin' % (src, s)
        tmp = '%s/dump_words_%d.bin' % (dst, s)
        if os.path.abspath(src) == os.path.abspath(dst): shutil.copy2(dump0, tmp); dump0 = tmp
        for p in PODS:
            subprocess.run([OPT, 'rescore', '--from', dump0, '--deck', deck, '--weights', '1,1,0.1', '--resist', 'research/18_overnight/%s/scn_%s%s.json' % (pd, p, suf if p != '3farm' else ''),
                            '--staffWarned', sw, '--seed', str(s), '--powderLondon', 'true',
                            '--dump', '%s/dump_%s_%d.bin' % (dst, p, s), '--json', '%s/stats_%s_%d.json' % (dst, p, s)],
                           check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if dump0 == tmp: os.remove(tmp)
    open('%s/staff_model.txt' % dst, 'w').write(model + '\n')

for l in labels:
    D = '%s/%s/%s' % (RUNS, mode, l)
    if not os.path.isdir(D) or not complete(D): print(l, 'not finished, skipped'); continue
    model = open(D + '/staff_model.txt').read().strip() if os.path.exists(D + '/staff_model.txt') else 'old'
    model = LEGACY.get(model, model)
    if model != 'ota_central':
        if model not in MODEL: print(l, 'has model', model, '- left as it is'); continue
        O = '%s/%s/%s/%s' % (ALT, model, mode, l)
        if not os.path.exists(O + '/staff_model.txt'):
            copy_static(D, O)
            for f in os.listdir(D):
                if f.startswith('stats_') or f.startswith('dump_'): shutil.copy2('%s/%s' % (D, f), '%s/%s' % (O, f))
            open(O + '/staff_model.txt', 'w').write(model + '\n')
        rescore(O, D, 'ota_central')
    for v in variants:
        V = '%s/%s/%s/%s' % (ALT, v, mode, l)
        if os.path.exists(V + '/staff_model.txt'): continue
        copy_static(D, V)
        rescore(D, V, v)
    print(l, 'ok', flush=True)
