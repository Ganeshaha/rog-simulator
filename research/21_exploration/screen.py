"""Glue (no model here): run a queue of list variants through research/21_exploration/pipe.py and score each against its base.
  python research/21_exploration/screen.py <quick|full> <queue.txt> [out.txt]
Queue lines:  label | base_label | swaps "Old=>New;Old=>New"   (the base's list is research/21_exploration/lists/<base>.txt; the variant
is written by research/20_adversarial/mk.py to lists/<label>.txt). A swap to '#BLANK_0' (a cut screen's blank, no card) skips the deck-rule check. Each result line: paired difference variant - base, main /
2farm / 3farm pods, under the Necropotence cycle model (central) and the flat model (x1), +/- 1 SE (rogsim-after rate)."""
import sys, os, subprocess
mode, q = sys.argv[1], sys.argv[2]
out = sys.argv[3] if len(sys.argv) > 3 else 'research/21_exploration/screen_%s.txt' % mode
L = 'research/21_exploration/lists'
AFTER = os.path.abspath('after/target/release/rogsim-after.exe')
RUNS = 'research/21_exploration/runs'
env = dict(os.environ, THREADS='20', SUMMARY=os.environ.get('SUMMARY', '0'))
def diff(a, b, extra):
    r = subprocess.run([AFTER, 'rate', mode, '--diff', a, b, '--runs-dir', RUNS, '--threads', '8'] + extra, capture_output=True, text=True)
    if r.returncode: return 'ERR ' + r.stderr.strip()[:200]
    cells = r.stdout.strip().split('\n')[-1][44:].split()
    return ' '.join('%s%s' % (cells[i], '' ) for i in (0, 3, 6)) + '  (se %s)' % cells[2]
for line in open(q, encoding='utf-8'):
    line = line.strip()
    if not line or line.startswith('#'): continue
    label, base, swaps = [x.strip() for x in line.split('|')]
    lst = '%s/%s.txt' % (L, label)
    if not os.path.exists(lst):
        r = subprocess.run(['python', 'research/20_adversarial/mk.py', '%s/%s.txt' % (L, base), lst] + [s for s in swaps.split(';') if s.strip()], capture_output=True, text=True)
        if r.returncode: open(out, 'a').write('%-28s MK ERROR %s\n' % (label, (r.stderr or r.stdout).strip()[:200])); continue
        c = subprocess.run(['python', 'research/20_adversarial/mk.py', '--check', lst], capture_output=True, text=True)
        if c.returncode and '#BLANK' not in swaps: open(out, 'a').write('%-28s RULES %s\n' % (label, c.stdout.strip()[:200])); continue
    p = subprocess.run(['python', 'research/21_exploration/pipe.py', mode, label, lst], env=env, capture_output=True, text=True)
    if p.returncode: open(out, 'a').write('%-28s PIPE ERROR %s\n' % (label, p.stderr.strip()[-300:])); continue
    cyc = diff(label, base, ['--necro-cycle', 'research/21_exploration/cycle'])
    flat = diff(label, base, [])
    open(out, 'a').write('%-28s vs %-6s cycle %s | flat %s | %s\n' % (label, base, cyc, flat, swaps))
    print(label, 'done', flush=True)
