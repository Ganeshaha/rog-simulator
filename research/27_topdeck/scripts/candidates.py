"""List cards played in at least 2% of decks whose oracle text looks like interaction, for a hand review."""
import json, os, re, collections
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, "..", "raw")
ev = [e for e in json.load(open(os.path.join(RAW, "parsed.json"), encoding="utf-8")) if e["share"] >= 0.5]
T = json.load(open(os.path.join(RAW, "scry.json"), encoding="utf-8"))
cnt = collections.Counter(); n = 0
for e in ev:
    for d in e["decks"].values(): cnt.update(d["cards"]); n += 1
pat = re.compile(r"counter target|return target[^.]*to its owner's hand|return (?:up to )?(?:one|two|target)[^.]*owners' hands|exile target (?:creature|artifact|nonland|permanent)|destroy target (?:creature|artifact|nonland)|deals? \d+ damage to (?:any target|target creature)|can't cast|change the target|choose new targets|each opponent can't|players can't cast|search your library for (?:a|an|one) (?:card|instant)|split second|counter (?:it|that spell)|sacrifices? a creature|tap target|until end of turn, (?:your opponents|players) can't", re.I)
rows = []
for c, k in cnt.most_common():
    if k < 0.02 * n: break
    v = T.get(c)
    if not v or "Land" in v["t"] and "channel" not in v["o"].lower() and "Otawara" not in c: continue
    if pat.search(v["o"]) or "Flash" in (v.get("kw") or []):
        rows.append(f"{k/n*100:5.1f}%  {c}  [{v['t']}; mv {v['cmc']}; {v['ci']}]  {v['o'][:160].replace(chr(10),' ')}")
open(os.path.join(RAW, "candidates.txt"), "w", encoding="utf-8").write("\n".join(rows))
print(n, "decks;", len(rows), "candidates")
