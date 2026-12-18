"""raw/events/*.json -> raw/parsed.json: per event its decks (commanders, cards) and pods.
Only events where at least half the players posted a parseable list are kept."""
import json, os, re, glob, unicodedata
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, "..", "raw")

def canon(name):
    s = " ".join(str(name).split())
    if "//" in s: s = s.split("//")[0].strip()
    for a, b in (("’", "'"), ("‘", "'"), ("`", "'"), ("´", "'"), ("—", "-"), ("–", "-"), ("Æ", "Ae"), ("æ", "ae")):
        s = s.replace(a, b)
    return s.strip()

def section(text, name, counts=False):
    s = str(text).replace("\\n", "\n").replace("\\'", "'")
    m = re.search(r"~~\s*" + name + r"\s*~~(.*?)(?:~~|$)", s, re.I | re.S)
    if not m: return None
    out = []; cnt = {}
    for line in m.group(1).splitlines():
        line = line.strip()
        if not line: continue
        mm = re.match(r"^(\d+)\s*x?\s+", line); k = int(mm.group(1)) if mm else 1
        line = re.sub(r"^\d+\s*x?\s+", "", line).strip()
        line = re.sub(r"\s*\[[^\]]*\]\s*$", "", line)
        line = re.sub(r"\s*\*[A-Za-z]+\*\s*$", "", line)
        line = re.sub(r"\s*\([^)]*\)(?:\s+[0-9A-Za-z\-]+)?\s*$", "", line).strip()
        line = canon(line)
        if line:
            if line not in out: out.append(line)
            cnt[line] = cnt.get(line, 0) + k
    if counts: return cnt or None
    return out or None

events = []
for path in sorted(glob.glob(os.path.join(RAW, "events", "*.json"))):
    e = json.load(open(path, encoding="utf-8"))
    st = e.get("standings") or []
    decks = {}
    for p in st:
        dl = p.get("decklist")
        if not p.get("id") or not dl or "~~" not in str(dl): continue
        cmd = section(dl, "Commanders?"); main = section(dl, "Mainboard", counts=True)
        if cmd and main and len(main) >= 60:
            decks[p["id"]] = {"cmd": " / ".join(sorted(cmd)), "cards": sorted(main), "n": main}
    share = len(decks) / len(st) if st else 0
    pods = []
    for rd in e.get("rounds") or []:
        r = rd.get("round"); swiss = isinstance(r, int)
        for tb in rd.get("tables") or []:
            ps = [x for x in tb.get("players") or [] if x]
            if len(ps) == 4:
                pods.append({"round": r, "swiss": swiss, "players": ps,
                             "winner": tb.get("winner_id") if tb.get("winner") == "player" else None,
                             "draw": tb.get("winner") == "Draw"})
    events.append({"TID": e["TID"], "name": e.get("name"), "start": e.get("start"), "size": len(st),
                   "share": round(share, 3), "decks": decks, "pods": pods})
json.dump(events, open(os.path.join(RAW, "parsed.json"), "w", encoding="utf-8"))
kept = [x for x in events if x["share"] >= 0.5]
print(f"{len(events)} events parsed, {len(kept)} with >= 50% lists; decks {sum(len(x['decks']) for x in kept)}; pods {sum(len(x['pods']) for x in kept)}")
