"""Card data (type, mana value, colour identity, oracle text) from Scryfall for every
commander and every card in at least MIN decks. Cache: raw/scry.json (seeded from research/19)."""
import json, os, sys, time, collections, requests
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, "..", "raw")
MIN = int(sys.argv[1]) if len(sys.argv) > 1 else 3
cache = os.path.join(RAW, "scry.json")
T = json.load(open(cache, encoding="utf-8")) if os.path.exists(cache) else {}
seed = os.path.join(HERE, "..", "..", "19_web", "raw", "scry_types.json")
ev = json.load(open(os.path.join(RAW, "parsed.json"), encoding="utf-8"))
cnt = collections.Counter(); cmds = set()
for e in ev:
    for d in e["decks"].values():
        cnt.update(d["cards"]); cmds.update(d["cmd"].split(" / "))
names = sorted(cmds | {c for c, n in cnt.items() if n >= MIN})
todo = [n for n in names if n not in T or "col" not in T[n]]
s = requests.Session(); s.headers.update({"User-Agent": "rog-simulator/1.0", "Accept": "application/json"})
nf = []
for i in range(0, len(todo), 75):
    ch = todo[i:i+75]
    r = s.post("https://api.scryfall.com/cards/collection", json={"identifiers": [{"name": n} for n in ch]}, timeout=60)
    j = r.json()
    for c in j.get("data", []):
        faces = c.get("card_faces") or []
        v = dict(t=c.get("type_line") or " // ".join(f.get("type_line", "") for f in faces), cmc=c.get("cmc"),
                 ci="".join(c.get("color_identity", [])), kw=c.get("keywords", []),
                 col="".join(c.get("colors") or (faces[0].get("colors", []) if faces else [])),
                 o=c.get("oracle_text") or " // ".join(f.get("oracle_text", "") for f in faces))
        full = c["name"]; front = full.split(" // ")[0]
        for k in {full, front}: T[k] = v
    nf += [x.get("name") for x in j.get("not_found", [])]
    time.sleep(0.12)
json.dump(T, open(cache, "w", encoding="utf-8"))
print(f"{len(names)} names, fetched {len(todo)}, cached {len(T)}, not found {len(nf)}: {nf[:30]}")
