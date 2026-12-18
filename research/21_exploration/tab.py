"""Glue: tabulate a cut screen's raw lines (worth = -(d)), sorted by worth in the main pod."""
import sys, re
rows = []
for l in open(sys.argv[1], encoding='utf-8'):
    m = re.match(r'^(\S+)\s+vs \S+\s+cycle (\S+) (\S+) (\S+)\s+\(se (\S+)\) \| flat (\S+)', l)
    if m: rows.append((m.group(1)[2:], -float(m.group(2)), -float(m.group(3)), -float(m.group(4)), m.group(5), -float(m.group(6))))
rows.sort(key=lambda r: r[1])
print(sys.argv[2] if len(sys.argv) > 2 else '')
for r in rows: print('%-32s %6.2f %6.2f %6.2f  (se %s)  flat %6.2f' % r)
