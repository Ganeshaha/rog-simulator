"""Tally the TopDeck field: blue decks per pod, Blue Farm per pod, and the interaction each deck plays.
Input raw/parsed.json and raw/scry.json; output ../results.md and ../field_summary.json."""
import json, os, collections, statistics as stt
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, "..", "raw"); OUT = os.path.join(HERE, "..")
ev = [e for e in json.load(open(os.path.join(RAW, "parsed.json"), encoding="utf-8")) if e["share"] >= 0.5]
T = json.load(open(os.path.join(RAW, "scry.json"), encoding="utf-8"))
BF = "Kraum, Ludevic's Opus / Tymna the Weaver"
G = {
 "A": ("free counters", ["Force of Will", "Force of Negation", "Fierce Guardianship", "Pact of Negation", "Mindbreak Trap", "Misdirection",
       "Deflecting Swat", "Commandeer", "Daze", "Disrupting Shoal", "Flare of Denial"]),
 "B": ("one-mana counters", ["Mental Misstep", "Flusterstorm", "An Offer You Can't Refuse", "Swan Song", "Dispel", "Red Elemental Blast", "Pyroblast",
       "Redirect Lightning", "Spell Pierce", "Miscast", "Spell Snare", "Stern Scolding", "Annul", "Louisoix's Sacrifice", "Consign to Memory", "Stifle"]),
 "C": ("other spell-stoppers", ["Silence", "Orim's Chant", "Permission Denied", "Trickbind", "Abeyance", "Hope of Ghirapur"]),
 "G": ("two-plus-mana counters", ["Counterspell", "Mana Drain", "Tibalt's Trickery", "Muddle the Mixture", "Arcane Denial", "Memory Lapse", "Remand",
       "Lose Focus", "Delay", "Negate", "Dovin's Veto", "Ertai Resurrected", "Aven Interrupter", "Untimely Malfunction", "Bolt Bend", "Saw It Coming"]),
 "D": ("instant removal or bounce for Rograkh", ["Chain of Vapor", "Snapback", "Snap", "Into the Flood Maw", "Otawara, Soaring City", "Orcish Bowmasters",
       "Swords to Plowshares", "Path to Exile", "Deadly Rollick", "Snuff Out", "Fire Covenant", "Saw in Half", "Cyclonic Rift", "Lightning Bolt", "Gut Shot",
       "Lava Dart", "Thunderclap", "Abrade", "Abrupt Decay", "Retraction Helix", "This Town Ain't Big Enough", "Dwarven Scorcher", "Walking Ballista",
       "Twinshot Sniper", "Colossal Skyturtle", "Fatal Push", "Dismember", "Mayhem Devil", "Solitude", "Soul Partition", "Banishing Knack"]),
 "E": ("answers to an artifact in play", ["Chain of Vapor", "Into the Flood Maw", "Otawara, Soaring City", "Cyclonic Rift", "Boseiju, Who Endures",
       "Abrupt Decay", "Abrade", "Untimely Malfunction", "Mogg Salvage", "Touch the Spirit Realm", "This Town Ain't Big Enough", "Force of Vigor",
       "Nature's Claim", "Soul Partition", "Banishing Knack", "Retraction Helix", "Red Elemental Blast", "Pyroblast"]),
 "F": ("tutors that find an instant", ["Mystical Tutor", "Vampiric Tutor", "Demonic Tutor", "Imperial Seal", "Gamble", "Grim Tutor", "Final Parting",
       "Diabolic Intent", "Beseech the Mirror", "Intuition", "Gifts Ungiven", "Lim-Dul's Vault", "Wishclaw Talisman", "Spellseeker", "Solve the Equation"]),
 "H": ("stax that hurts our lines", ["Drannith Magistrate", "Grafdigger's Cage", "Deafening Silence", "Vexing Bauble", "Lavinia, Azorius Renegade",
       "Archon of Emeria", "Eidolon of Rhetoric", "Ethersworn Canonist", "Opposition Agent", "Rule of Law", "Disruptor Flute", "Damping Sphere",
       "Hullbreaker Horror", "Collector Ouphe", "Null Rod", "Stony Silence", "Sphere of Resistance", "Thalia, Guardian of Thraben",
       "Aven Mindcensor", "Soulless Jailer", "Containment Priest"]),
 "R": ("graveyard hate (reanimation, Breach)", ["Endurance", "Deathrite Shaman", "Dauthi Voidwalker", "Grafdigger's Cage", "Soulless Jailer",
       "Tormod's Crypt", "Soul-Guide Lantern", "Bojuka Bog", "Rest in Peace", "Leyline of the Void", "Faerie Macabre", "Relic of Progenitus", "Containment Priest"]),
}
# Red Elemental Blast / Pyroblast in E: they destroy a blue permanent only; Proteus Staff is colourless, so they are not E. Keep E honest:
G["E"] = (G["E"][0], [c for c in G["E"][1] if c not in ("Red Elemental Blast", "Pyroblast")])
GK = list(G)

def ci(cmd):
    s = set()
    for c in cmd.split(" / "):
        v = T.get(c) or T.get(c.split(" // ")[0])
        if v: s |= set(v["ci"])
    return s

decks = {}   # (tid, pid) -> info
for e in ev:
    for pid, d in e["decks"].items():
        cards = set(d["cards"])
        decks[(e["TID"], pid)] = {"cmd": d["cmd"], "blue": "U" in ci(d["cmd"]), "bf": d["cmd"] == BF,
                                  "g": {k: sum(c in cards for c in G[k][1]) for k in GK}, "cards": cards}
def bucket(n): return "32-49" if n < 50 else "50-99" if n < 100 else "100+"
L = []; out = {}
def P(s=""): L.append(s)

P("# TopDeck field, last two months: blue decks per pod and the interaction they play\n")
dates = sorted(e["start"] for e in ev if e["start"])
import datetime
f = lambda t: datetime.datetime.utcfromtimestamp(t).strftime("%Y-%m-%d")
P(f"Events: {len(ev)} cEDH events on TopDeck with 32 or more players, {f(dates[0])} to {f(dates[-1])}, each with at least half the players' lists posted "
  f"({sum(len(e['decks']) for e in ev)} lists). By size: " + ", ".join(f"{b} players {n}" for b, n in sorted(collections.Counter(bucket(e['size']) for e in ev).items())) + ".\n")

# field shares
allD = list(decks.values()); N = len(allD)
P("## The field\n")
P("| Size | Events | Lists | Blue decks | Blue Farm | Blue decks other than Blue Farm |"); P("|---|---|---|---|---|---|")
for b in ["32-49", "50-99", "100+", "all"]:
    es = [e for e in ev if b == "all" or bucket(e["size"]) == b]
    ds = [decks[(e["TID"], p)] for e in es for p in e["decks"]]
    if not ds: continue
    P(f"| {b} | {len(es)} | {len(ds)} | {sum(d['blue'] for d in ds)/len(ds)*100:.1f}% | {sum(d['bf'] for d in ds)/len(ds)*100:.1f}% | {sum(d['blue'] and not d['bf'] for d in ds)/len(ds)*100:.1f}% |")
out["blue_share"] = sum(d["blue"] for d in allD) / N; out["bf_share"] = sum(d["bf"] for d in allD) / N
P("\nMost played commanders (share of lists; U = blue):\n")
P("| Commander | Lists | Share | Blue | A free | B 1-mana | G 2+ mana | D removal | E artifact | F tutors | H stax |"); P("|---|---|---|---|---|---|---|---|---|---|---|")
cc = collections.Counter(d["cmd"] for d in allD)
for c, n in cc.most_common(25):
    ds = [d for d in allD if d["cmd"] == c]
    m = {k: stt.mean(d["g"][k] for d in ds) for k in GK}
    P(f"| {c} | {n} | {n/N*100:.1f}% | {'U' if ds[0]['blue'] else ''} | {m['A']:.1f} | {m['B']:.1f} | {m['G']:.1f} | {m['D']:.1f} | {m['E']:.1f} | {m['F']:.1f} | {m['H']:.1f} |")

# pods
def podstats(filter_ev, swiss=True):
    res = {"pods": 0, "known": 0, "blue4": collections.Counter(), "opp_blue": collections.Counter(), "opp_bf": collections.Counter(),
           "opp_blue_any": collections.Counter(), "seat_g": collections.defaultdict(list), "table_A": collections.Counter()}
    for e in ev:
        if not filter_ev(e): continue
        for pod in e["pods"]:
            if pod["swiss"] != swiss: continue
            res["pods"] += 1
            ds = [decks.get((e["TID"], p)) for p in pod["players"]]
            if any(d is None for d in ds): continue
            res["known"] += 1
            nb = sum(d["blue"] for d in ds); res["blue4"][nb] += 1
            for i, d in enumerate(ds):
                opp = ds[:i] + ds[i+1:]
                res["opp_blue_any"][sum(o["blue"] for o in opp)] += 1
                if d["blue"]:
                    res["opp_blue"][sum(o["blue"] for o in opp)] += 1
                    res["opp_bf"][sum(o["bf"] for o in opp)] += 1
                    for k in GK: res["seat_g"][k].append(sum(o["g"][k] for o in opp))
                    res["table_A"][min(sum(o["g"]["A"] for o in opp), 20)] += 1
    return res
def dist(c, n):
    t = sum(c.values()) or 1
    return " | ".join(f"{c.get(k,0)/t*100:.1f}%" for k in range(n)), sum(k*v for k, v in c.items())/t
P("\n## Blue decks per pod (Swiss rounds, pods of four with all four lists known)\n")
P("| Size | Pods | Lists known | 0 blue | 1 | 2 | 3 | 4 | Mean |"); P("|---|---|---|---|---|---|---|---|---|")
for b in ["32-49", "50-99", "100+", "all"]:
    r = podstats(lambda e: b == "all" or bucket(e["size"]) == b)
    if not r["known"]: continue
    s, m = dist(r["blue4"], 5)
    P(f"| {b} | {r['pods']} | {r['known']/r['pods']*100:.0f}% | {s} | {m:.2f} |")
    if b == "all": out["pod_blue4"] = {k: v / r["known"] for k, v in sorted(r["blue4"].items())}
r = podstats(lambda e: True, swiss=False)
if r["known"]:
    s, m = dist(r["blue4"], 5); P(f"| top cut, all sizes | {r['pods']} | {r['known']/r['pods']*100:.0f}% | {s} | {m:.2f} |")
p = out["blue_share"]
from math import comb
P(f"\nIf seats were filled at random from the field (blue share {p*100:.1f}%): " + ", ".join(f"{k} blue {comb(4,k)*p**k*(1-p)**(4-k)*100:.1f}%" for k in range(5)) + ".\n")

P("## What a blue deck (like ours) sits with: the three opponents\n")
P("| Size | Seats | 0 blue opponents | 1 | 2 | 3 | Mean | 0 Blue Farm | 1 | 2 | 3 | Mean |"); P("|---|---|---|---|---|---|---|---|---|---|---|---|")
for b in ["32-49", "50-99", "100+", "all"]:
    r = podstats(lambda e: b == "all" or bucket(e["size"]) == b)
    t = sum(r["opp_blue"].values())
    if not t: continue
    s1, m1 = dist(r["opp_blue"], 4); s2, m2 = dist(r["opp_bf"], 4)
    P(f"| {b} | {t} | {s1} | {m1:.2f} | {s2} | {m2:.2f} |")
    if b == "all":
        out["opp_blue"] = {k: v / t for k, v in sorted(r["opp_blue"].items())}; out["opp_bf"] = {k: v / t for k, v in sorted(r["opp_bf"].items())}
        out["table_interaction_mean"] = {k: stt.mean(r["seat_g"][k]) for k in GK}
        seat_g = r["seat_g"]; tA = r["table_A"]
P("\nInteraction the three opponents of a blue deck hold between them (cards in their 99s, summed over the three):\n")
P("| Group | Mean at the table | 10th pct | Median | 90th pct | Three Blue Farm lists (research/19 averages x 3) |"); P("|---|---|---|---|---|---|")
bf19 = {"A": 6.69, "B": 5.42, "C": 1.67, "D": 4.71, "E": 2.81, "F": 8.42}
for k in GK:
    v = sorted(seat_g[k]); q = lambda x: v[int(x * (len(v) - 1))]
    P(f"| {k} {G[k][0]} | {stt.mean(v):.1f} | {q(.1)} | {q(.5)} | {q(.9)} | {bf19[k]*3:.1f} |" if k in bf19 else f"| {k} {G[k][0]} | {stt.mean(v):.1f} | {q(.1)} | {q(.5)} | {q(.9)} | |")

P("\n## Interaction per list, by kind of deck\n")
P("| Decks | Lists | A free | B 1-mana | C other | G 2+ mana | D removal | E artifact | F tutors | H stax | R graveyard hate |"); P("|---|---|---|---|---|---|---|---|---|---|---|")
for name, sel in [("Blue Farm", lambda d: d["bf"]), ("Blue, not Blue Farm", lambda d: d["blue"] and not d["bf"]), ("Not blue", lambda d: not d["blue"]), ("All", lambda d: True)]:
    ds = [d for d in allD if sel(d)]
    P(f"| {name} | {len(ds)} | " + " | ".join(f"{stt.mean(d['g'][k] for d in ds):.2f}" for k in "ABCGDEFHR") + " |")
    out.setdefault("per_list", {})[name] = {k: stt.mean(d["g"][k] for d in ds) for k in GK}

P("\n## How often each interaction card is played (share of all lists, and of blue lists)\n")
P("| Group | Card | All lists | Blue lists | Blue Farm lists |"); P("|---|---|---|---|---|")
bl = [d for d in allD if d["blue"]]; bfl = [d for d in allD if d["bf"]]
seen = set()
for k in GK:
    rows = sorted(((sum(c in d["cards"] for d in allD) / N, c) for c in G[k][1]), reverse=True)
    for sh, c in rows:
        if sh < 0.01 or (c, k) in seen: continue
        seen.add((c, k))
        P(f"| {k} | {c} | {sh*100:.1f}% | {sum(c in d['cards'] for d in bl)/max(1,len(bl))*100:.1f}% | {sum(c in d['cards'] for d in bfl)/max(1,len(bfl))*100:.1f}% |")
P("\n## Group definitions\n")
for k in GK: P(f"- **{k} {G[k][0]}**: " + ", ".join(G[k][1]))
open(os.path.join(OUT, "results.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")
json.dump(out, open(os.path.join(OUT, "field_summary.json"), "w"), indent=1)
print("\n".join(L[:60]))
