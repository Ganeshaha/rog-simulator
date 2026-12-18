"""Glue only: how the Necropotence model's value (Nmod) moves with two of its fixed choices (after/ --necro-early, --necro-main).
  python research/20_adversarial/necro_sens.py <label> <list.txt> [games per seed] [seeds]
Traces run.exe (the pipe.py settings, --powderLondon true), converts each with every variant (same samples, same seed), prints
the pooled share of Necropotence samples that win, then deletes the traces."""
import sys, os, json, subprocess
label, deck = sys.argv[1], sys.argv[2]
games = int(sys.argv[3]) if len(sys.argv) > 3 else 2000
nseeds = int(sys.argv[4]) if len(sys.argv) > 4 else 5
RUN, AFTER = os.path.abspath('target/release/run.exe'), os.path.abspath('after/target/release/rogsim-after.exe')
T = 'research/20_adversarial/tmp'; os.makedirs(T, exist_ok=True)
VARIANTS = [('default (8 cards, Borne/FF only)', []), ('early 2', ['--necro-early', '2']), ('early 4', ['--necro-early', '4']), ('early 6', ['--necro-early', '6']), ('early 12', ['--necro-early', '12']), ('early 16', ['--necro-early', '16']),
            ('early 20', ['--necro-early', '20']), ('main phase', ['--necro-main', '1']), ('main phase + early 12', ['--necro-main', '1', '--necro-early', '12']),
            ('main phase + early 16', ['--necro-main', '1', '--necro-early', '16']), ('main phase + early 4', ['--necro-main', '1', '--necro-early', '4'])]
tot = {v[0]: [0.0, 0.0] for v in VARIANTS}
for i in range(nseeds):
    seed = 20261217 + 1000 * i
    tr = '%s/sens_%s_%d.txt' % (T, label, seed)
    with open(tr, 'w') as f:
        subprocess.run([RUN, '--deck', deck, '--keepProt', '1000', '--kinds', '1', '--trace', str(games), '--seed', str(seed), '--threads', '20', '--powderLondon', 'true'], stdout=f, stderr=subprocess.DEVNULL, check=True)
    for name, fl in VARIANTS:
        out = '%s/sens_%s_%d.json' % (T, label, seed)
        subprocess.run([AFTER, 'convert', tr, '--samples', '30', '--with-necro', '--threads', '20', '--out', out] + fl, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        n = json.load(open(out))['necro']; tot[name][0] += n.get('wins', 0.0); tot[name][1] += n['n']
        os.remove(out)
    os.remove(tr)
for name, _ in VARIANTS:
    w, n = tot[name]; print('%-34s Nmod %.3f  (%d samples)' % (name, w / n, n))
