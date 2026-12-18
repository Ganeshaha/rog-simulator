"""Write a variant of a list, each card replaced in its own line (so the card order, and with it the paired shuffles of
optimize, stay the same):   python research/15_review/mklist.py <base.txt> <out.txt> "Out -> In" ["Out -> In" ...]"""
import sys
base, out, swaps = sys.argv[1], sys.argv[2], [s.split(' -> ') for s in sys.argv[3:]]
lines = open(base, encoding='utf-8').read().replace('\r\n', '\n').split('\n')
names = [l[2:] for l in lines if l.startswith('1 ')]
for o, i in swaps:
    assert ('1 ' + o) in lines, 'not in the list: ' + o
    assert i not in names, 'already in the list: ' + i
    lines[lines.index('1 ' + o)] = '1 ' + i
    names = [l[2:] for l in lines if l.startswith('1 ')]
head = '# %s: %s\n' % (base, '; '.join('%s -> %s' % (o, i) for o, i in swaps))
open(out, 'w', encoding='utf-8').write(head + '\n'.join(lines))
