"""Glue: write a simulated list as a deck file with the real card names back (stand-ins of the held tutors) and a header.
  python research/21_exploration/final.py <list.txt> <out.txt> <header.txt>
"""
import sys, re
REAL = {"Peer into the Abyss": "Demonic Consultation", "Yawgmoth's Will": "Tainted Pact"}
src, out, hdr = sys.argv[1:4]
body = [l.rstrip('\n') for l in open(src, encoding='utf-8') if not l.startswith('#')]
cmd, main, sec = [], [], None
for l in body:
    s = l.strip()
    if s.startswith('~~'): sec = s; continue
    m = re.match(r'^(\d+)\s+(.*)$', s)
    if not m: continue
    c = REAL.get(m.group(2).strip(), m.group(2).strip())
    (cmd if sec == '~~Commanders~~' else main).append('%s %s' % (m.group(1), c))
main.sort(key=lambda x: x.split(' ', 1)[1].lower())
head = [l.rstrip('\n') for l in open(hdr, encoding='utf-8')]
with open(out, 'w', encoding='utf-8', newline='\n') as f:
    f.write('\n'.join(head + ['~~Commanders~~'] + cmd + ['', '~~Mainboard~~'] + main) + '\n')
print(out, len(main), 'cards')
