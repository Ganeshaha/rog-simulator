# research/19_web: web evidence for the Poly Rog list (no simulation was run)

Everything here was fetched in December 2026 with the User-Agent `rog-simulator/1.0`; only card and commander names were sent. Scripts are in `scripts/`, raw pages in `raw/`.

## Files
- `lists/` : 276 Rograkh tournament decklists (`1 Card` format, first line `# source:` URL, second line event/date/place/commanders; the 98 non-commander cards). Prefixes: `rs` Rog+Silas (48), `rt` Rog+Tymna (48), `rv` Rog+Tevesh Szat (48), `rh` Rog+Thrasios (48), `ri` Rog+Ishai (48), `ry` Rog+Reyhan (36), `rd` Dargo (6), `ra` Ardenn (3), `rj` Jeska (1). `index_*.json` has the metadata. Player names are not kept in the files.
- `bf_lists/` : 48 Blue Farm (Tymna + Kraum) winners, same format. `blue_farm.md` analyses them.
- `candidates.md` : ranked cards that Rograkh turbo/poly lists play and we do not (non-creature, U/B/R), plus cards we play that nobody does.
- `primers.md` : what the written guides say, and where they differ from our list.
- `scripts/` : parse and tabulate (python only as glue).

## What was found
1. **Only one Rograkh pairing is a polymorph deck: Rog + Tevesh Szat (B/R).** 43 of 48 top lists play Transmogrify, Reality Scramble, Lukka, 42 Divergent Transformations, plus Gamble 48, Diabolic Intent 47, Seething Song 42, Pyretic Ritual 42, Desperate Ritual 36, Tainted Pact 34, Red Elemental Blast 46, Deflecting Swat 46, Redirect Lightning 31. That is our polymorph package almost card for card, so the owner's package is the field's package. The differences: they polymorph into Sire of Insanity / Valgavoth (creatures), they are red/black only (no Polymorph or Chaos Mutation; Necropotence in only 5 of 48), and they play stax and value (Blood Moon, Trinisphere, The One Ring, Urza's Saga, Mount Doom, Thran Dynamo, Karn) that is not part of our plan. Nobody plays Griselbrand or Proteus Staff in a tournament list (0 of 276).
2. **Rog + Silas (U/B/R) is the Breach/Necropotence/Oracle deck**: Necropotence 48/48, Breach 48/48, LED, Brain Freeze, Thassa's Oracle 48/48. It never plays polymorph. Its non-creature extras: Flare of Duplication 48, Arcane Signet 48, Rhystic Study 48, Mystic Remora 48, Chain of Vapor 48, Ad Nauseam 47, Otawara 46, Vexing Bauble 44, Mindbreak Trap 42, Infernal Plunge 41, Grinding Station 40, Wheel of Fortune 38, Yawgmoth's Will 38, Gitaxian Probe 36, Talisman of Dominance 34, Necrodominance 33, Demonic Counsel 32, Last Chance 32.
3. **The field plays about 23 lands (Silas 23.4, range 22-26); our recommended list plays 34.** Mox, rocks and rituals cover the rest. Worth a sanity check against the simulator, not a finding by itself.
4. **No tournament list plays Jeweled Amulet** (1 of 48 Silas) and Paradise Mantle is standard (41/48 Silas, 48/48 Ishai): agrees with our choice.
5. Every card of ours that no fetched list plays: Griselbrand, Polymorph, Chaos Mutation, Ricochet Trap, Personal Tutor, Underground River, Ebon Stronghold (Peat Bog and Thran Quarry 1 each, Serum Powder 2).
6. Only the Blue Farm group needed comparison (below). Primers: nothing on polymorph; RogSi guides stress mulligans to five or fewer, free protection and Mantle (primers.md).

## The 10 most promising untested cards or packages
"Untested" means not in the earlier optimiser pools (research/01-02 cands) unless marked. Counts are lists out of 48 (Tymna/Ishai/Tevesh as named).
1. **Yawgmoth's Will** (Silas 38, Tevesh 42): replays rituals, LED, Petal after the attempt. Research/14 says it belongs after the attempt and was not modelled, so it needs the after-model; the Tevesh poly decks are the only decks that combine polymorph and Will.
2. **Emergence Zone** (Tymna 31, Reyhan 13): colourless land, {1}, T, sacrifice: spells have flash this turn. Lets Polymorph / Transmogrify / Reality Scramble / Divergent be cast at the end of the opponent's turn, so the polymorph is not cast into an open mana and tapped-out blockers matter less. Never in a pool. Costs a land and mana.
3. **B/R multi-colour lands: Blightstep Pathway (Tevesh 36), Blazemire Verge (22), Raucous Theater (14 Tevesh + 12 Tymna)**: untested; fit the owner's "prefer multi-colour lands" rule against Ebon Stronghold / Thran Quarry / Peat Bog / Crystal Vein (zero or one list plays them). Spire of Industry (28, any colour with an artifact) is the rainbow candidate.
4. **Ad Nauseam** (Silas 47, Tymna 35): not in a pool; burst draw. Likely competes with Necropotence for the 5-mana-ish slot; test it as a replacement for the weakest Necropotence-shell card only.
5. **Wheel of Fortune / Timetwister / Windfall** (Silas 38 / 24 / 28; Tymna Wheel 42): refill after LED and Breach emptied the hand; not in a pool; post-attempt only.
6. **Intuition** (Ishai 48, Blue Farm 30/48): never in a pool; an instant that fetches Breach / Brain Freeze / LED / a polymorph spell into the yard-hand pile. Probably too slow at 3 mana, but it is the most-played blue tutor we lack.
7. **Snapback** (Silas 25): free bounce of a creature; could save Rograkh from an answer or re-buy him for a second polymorph. Not in a pool; Blue Farm plays it too (38/48) so it appears in the removal tables.
8. **Infernal Plunge** (Silas 41, Tymna 42, Tevesh 47, Ishai 31): in the 01-02 pools; the engine already models it (research/16 notes its exclusivity with Culling the Weak). Verify its last measured value after the research/17 fixes; it is the card the field plays most that we do not, besides Flare (measured negative) and Arcane Signet (below the cut).
9. **Force of Negation** (Silas 22, Ishai 48) and **Mindbreak Trap** (Silas 42, Ishai 48): both in the pools; field protection staples, and Blue Farm plays them in 46/48 and 45/48 lists. Re-check against the 3farm_removal pod.
10. **Gitaxian Probe / Chromatic Star** (Silas 36 / 19): in the pools; free spells (counting toward Flusterstorm and keeping Breach loops fed). Re-check only if the counts in the sim say spell count matters.
Also in the field but skipped: Silence / Orim's Chant (white, uncastable), Vexing Bauble (Silas 44, removed for Gamble in research/15), Arcane Signet and talismans (below the cut, research/06).

## Blue Farm interaction (48 lists: 26 new, 22 equal to research/10 lists; details and URLs in blue_farm.md)
| Group | Cards per list (mean) | Range |
|---|---|---|
| A free counters | 6.7 | 3-9 |
| B one-mana counters | 5.4 | 3-7 |
| C other counters | 1.7 | 1-4 |
| D instant bounce/removal that can hit a creature | 4.7 | 3-8 |
| E answers to an artifact | 2.8 | 1-4 |
| F tutors that can find an instant | 8.4 | 6-10 |
- New-26 versus old-22 differ by less than 1 card in every group.
- **Every one of the 48 lists has at least one instant-speed artifact answer and one creature answer.** The E cards are Chain of Vapor (48/48 lists), Otawara (45/48; also in D), Into the Flood Maw (41/48) and one Cyclonic Rift: i.e. a Staff left on the battlefield for a turn meets these three if drawn or tutored. No Abrade, Fragmentize, Nature's Claim or Boseiju exists in any of the 48 lists.
- D is mostly the same three plus Orcish Bowmasters (31/48), Snapback (38/48), Swords (13/48).
- Tutors: Vampiric, Demonic Tutor, Imperial Seal, Gamble, Diabolic Intent in 47/48; Mystical Tutor 44/48; Wishclaw 44/48; Beseech the Mirror 40/48; Intuition 30/48. Consultation/Pact average 1.9.
- A quick hypergeometric (not a simulation, no mulligans or tutors): with 3 distinct artifact answers in 99 cards, an opponent that has seen 14-16 cards holds at least one with probability 37-41 %.
- The owner's pods in research/10 treat Chain of Vapor, Into the Flood Maw, Swords, Path as removal; Otawara (channel, a land) is not in `scenarios.py`'s REMOVAL sets and is in 45/48 of these lists: it adds a fourth bounce answer to Rograkh and to Staff.

## Sources
Worked: EDHTop16 commander pages and decklist pages (HTML; the public GraphQL endpoint refuses plain queries: "Only persisted queries are allowed"); Scryfall collection API (types, colours); EDHREC articles; Commander's Herald articles; cedh-decklist-database.com loaded (lists six Rograkh pairings and their Moxfield links, not followed).
Failed or not used: Reddit (HTTP 403), Moxfield (not tried: blocked before, links only), cardsrealm Rograkh/Reyhan article (DNS error), TopDeck.gg (not tried), edhtop16 Rog+Kraum (no page: no tournament list exists for it).
