"""The opponents a blue deck met in the Swiss rounds, for the pod model (after/: scenarios --field).
Writes ../field/field.json: card names, decks (mainboard as [card index, count] pairs, commanders apart) and tables
(the three opponents of each blue seat in a Swiss pod of four with all four lists known). No player ids."""
import json, os
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, "..", "raw"); OUT = os.path.join(HERE, "..", "field")
ev = [e for e in json.load(open(os.path.join(RAW, "parsed.json"), encoding="utf-8")) if e["share"] >= 0.5]
T = json.load(open(os.path.join(RAW, "scry.json"), encoding="utf-8"))
def blue(cmd): return any("U" in (T.get(c) or {}).get("ci", "") for c in cmd.split(" / "))
names, nidx, decks, didx, tables = [], {}, [], {}, []
def deck(e, pid):
    k = (e["TID"], pid)
    if k not in didx:
        d = e["decks"][pid]
        pairs = []
        for c, n in sorted(d["n"].items()):
            if c not in nidx: nidx[c] = len(names); names.append(c)
            pairs.append([nidx[c], n])
        didx[k] = len(decks); decks.append({"cmd": d["cmd"], "cards": pairs, "size": e["size"]})
    return didx[k]
for e in ev:
    for pod in e["pods"]:
        if not pod["swiss"] or any(p not in e["decks"] for p in pod["players"]): continue
        for i, p in enumerate(pod["players"]):
            if not blue(e["decks"][p]["cmd"]): continue
            tables.append([deck(e, q) for j, q in enumerate(pod["players"]) if j != i])
os.makedirs(OUT, exist_ok=True)
json.dump({"note": "TopDeck cEDH events of 32+ players, last two months (research/27_topdeck); tables = the three opponents of each blue seat in a known Swiss pod",
           "names": names, "decks": decks, "tables": tables}, open(os.path.join(OUT, "field.json"), "w", encoding="utf-8"))
# card data for the pod model's card database (data/cards.json fields)
db = {}
for c in names:
    v = T.get(c)
    if v: db[c] = {"name": c, "type_line": v["t"], "oracle_text": v["o"], "cmc": v["cmc"], "colors": list(v.get("col", "")), "color_identity": list(v["ci"])}
json.dump(db, open(os.path.join(OUT, "cards_field.json"), "w", encoding="utf-8"))
missing = [c for c in names if c not in T]
print(f"{len(decks)} decks, {len(tables)} tables, {len(names)} card names, {len(missing)} without card data: {missing[:20]}")
