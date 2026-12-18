"""Pull recent cEDH events from the TopDeck API (rounds, tables, decklists).

The API key is read from the Windows Credential Manager entry that the owner's
Tournament Scouter keeps; it is only placed in the Authorization header of
requests to topdeck.gg and is never printed or written anywhere.
Output: raw/listing.json and raw/events/<TID>.json (gitignored: they hold
TopDeck player ids). Usage: python fetch.py <days> <min_players>
"""
import json, os, sys, time
import requests

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.join(HERE, "..", "raw")
SCOUTER_WEB = os.path.join(os.path.expanduser("~"), "Documents", "Tournament Tool", "src", "web")
sys.path.insert(0, SCOUTER_WEB)
import secure_store  # read-only use: get_topdeck_key()
sys.path.pop(0)

URL = "https://topdeck.gg/api/v2/tournaments"
days = int(sys.argv[1]) if len(sys.argv) > 1 else 61
min_players = int(sys.argv[2]) if len(sys.argv) > 2 else 32

key, backend, err = secure_store.get_topdeck_key()
if not key:
    sys.exit(f"no TopDeck key available (backend {backend}, error {err})")
s = requests.Session()
s.headers.update({"Authorization": key, "Content-Type": "application/json",
                  "Accept": "application/json", "User-Agent": "rog-simulator/1.0"})
del key

def post(body, timeout=60):
    for attempt in range(5):
        r = s.post(URL, json=body, timeout=timeout)
        if r.status_code == 429:
            time.sleep(15 * (attempt + 1)); continue
        return r
    return r

r = post({"game": "Magic: The Gathering", "format": "EDH", "last": days,
          "participantMin": min_players, "columns": ["id"]})
if r.status_code != 200:
    sys.exit(f"listing HTTP {r.status_code}")
listing = []
now = time.time()
for t in r.json():
    start = t.get("startDate")
    if isinstance(start, (int, float)) and start > now - 86400:
        continue
    st = t.get("standings")
    listing.append({"TID": t.get("TID"), "name": t.get("tournamentName"),
                    "start": start, "size": len(st) if isinstance(st, list) else None})
os.makedirs(os.path.join(RAW, "events"), exist_ok=True)
json.dump(listing, open(os.path.join(RAW, "listing.json"), "w", encoding="utf-8"), indent=1)
print(f"listing: {len(listing)} events with >= {min_players} players in the last {days} days")

done = fail = 0
for i, t in enumerate(listing):
    tid = t["TID"]
    path = os.path.join(RAW, "events", f"{tid}.json")
    if os.path.exists(path):
        continue
    time.sleep(0.7)
    try:
        r = post({"TID": tid, "rounds": True, "tables": True, "standings": True,
                  "columns": ["id", "decklist", "wins", "losses", "draws", "byes"]}, timeout=60)
    except Exception as exc:
        print("fail", tid, type(exc).__name__); fail += 1; continue
    if r.status_code != 200:
        print("fail", tid, r.status_code); fail += 1; continue
    try:
        payload = r.json()
    except ValueError:
        print("fail", tid, "json"); fail += 1; continue
    ev = payload[0] if isinstance(payload, list) and payload else payload
    if not isinstance(ev, dict):
        print("fail", tid, "shape"); fail += 1; continue
    # keep only what the study needs: no player names
    out = {"TID": tid, "name": ev.get("tournamentName"), "start": ev.get("startDate"),
           "standings": [{k: p.get(k) for k in ("id", "decklist", "wins", "losses", "draws", "byes")}
                         for p in (ev.get("standings") or []) if isinstance(p, dict)],
           "rounds": [{"round": rd.get("round"),
                       "tables": [{"table": tb.get("table"), "winner_id": tb.get("winner_id"),
                                   "winner": "Draw" if tb.get("winner") == "Draw" else (None if not tb.get("winner") else "player"),
                                   "players": [(p or {}).get("id") for p in (tb.get("players") or [])]}
                                  for tb in (rd.get("tables") or []) if isinstance(tb, dict)]}
                      for rd in (ev.get("rounds") or []) if isinstance(rd, dict)]}
    json.dump(out, open(path, "w", encoding="utf-8"))
    done += 1
    if done % 25 == 0:
        print(f"{done} fetched ({i+1}/{len(listing)})", flush=True)
print(f"fetched {done}, failed {fail}")
