"""Glue: write a deck file from a simulated list. The stand-ins for the held cards become the real cards (Peer into the
Abyss -> Demonic Consultation, Yawgmoth's Will -> Tainted Pact); comment lines are replaced by the given header.
  python research/18_overnight/mkdeck.py <list.txt> <out.txt> "header line" ["header line" ...]"""
import sys
src, out, header = sys.argv[1], sys.argv[2], sys.argv[3:]
STAND = {"Peer into the Abyss": "Demonic Consultation", "Yawgmoth's Will": "Tainted Pact"}
body = []
for l in open(src, encoding='utf-8').read().split('\n'):
    if l.startswith('#'): continue
    for a, b in STAND.items():
        if l.strip() == '1 ' + a: l = '1 ' + b
    body.append(l)
while body and not body[0].strip(): body.pop(0)
while body and not body[-1].strip(): body.pop()
open(out, 'w', encoding='utf-8').write('\n'.join(['# ' + h for h in header] + body) + '\n')
