"""Dumps pod.py's card flags and its London mulligan (with the shuffles recorded) for `rogsim-after verify-pod`.
   PYTHONIOENCODING=utf-8 python after/verify/dump_pod.py <out.json> [cases]     (from the repository root; pod.py is imported, not edited)"""
import sys, json, random
sys.dont_write_bytecode = True
sys.path.insert(0, 'research/10_opponents')
import pod
out, NC = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 20000
names = []; ix = {}
def I(n):
    if n not in ix: ix[n] = len(names); names.append(n)
    return ix[n]
cards = [dict(name=n, land=bool(v[0]), fast=bool(v[1]), blue=bool(v[2]), prio=pod.prio(n)) for n, v in pod.INFO.items()]
rules = list(pod.KEEP.values())
rng = random.Random(3)
class Shim:                      # replaces the random module inside pod.py: shuffle takes the next recorded permutation
    def __init__(s): s.perms = []
    def shuffle(s, l):
        p = l[:]; rng.shuffle(p); l[:] = p; s.perms.append(p[:])
shim = Shim(); pod.random = shim
cases = []
for _ in range(NC):
    deck = rng.choice(pod.decks); r = rng.randrange(3); shim.perms = []
    hand, lib, m = pod.mulligan(deck, rules[r])
    cases.append(dict(rule=r, perms=[[I(c) for c in p] for p in shim.perms], out=[[I(c) for c in hand], [I(c) for c in lib], m]))
json.dump(dict(cards=cards, names=names, cases=cases), open(out, 'w'))
print(len(cards), 'cards', len(cases), 'cases', sum(1 for c in cases if c['out'][2] > 0), 'with a mulligan')
