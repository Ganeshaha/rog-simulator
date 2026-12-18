# Deck lists

One card per line (`1 Dark Ritual`), `#` for comments, `~~Commanders~~` and `~~Mainboard~~` as section headers: the
text format Moxfield and Archidekt export.

| File | What it is |
|---|---|
| `rogsi_classic.txt` | Deck A: Rograkh / Silas Renn, Ad Nauseam and Necropotence. |
| `poly_rog.txt` | Deck B, "THE BIG G": Rograkh / Silas Renn, polymorph into Griselbrand. The hand-built list everything in `research/` starts from. |
| `dack.txt` | Deck C: Dack Fayden, Helping Hand, mono-white artifact ramp (its own engine, `src/dack/`). |
| `tournament/` | Rograkh / Silas Renn lists from EDHTop16 events, fetched by `tools/import_edhtop16.js`. `index.json` has event, date and standing. |
| `custom/` | Polymorph lists built here, by hand in the deck lab or by the searches. |

## custom/

| File | What it is |
|---|---|
| `poly_rog_speed.txt` | All-in speed: no protection. |
| `poly_rog_speed_reanimation.txt` | The same with the reanimation pair for a Griselbrand that is drawn. |
| `poly_rog_speed_free_counters.txt`, `..._reanimation.txt` | Speed with the free counterspells. |
| `poly_rog_no_necro.txt`, `poly_rog_no_necro_free_counters.txt` | Polymorph and reanimation only, without the Necropotence win. |
| `poly_rog_protected.txt` | Speed with backup. |
| `poly_rog_protected_light.txt`, `..._no_necrodominance.txt` | Protected with three red answers; the second without Necrodominance. |
| `poly_rog_best.txt` | Result of the first full search (`research/02_best_list_search`). |
| `poly_rog_resolve_best.txt` | Result of the third search (`research/11_resolve_search`): the list whose attempt most often resolves against three Blue Farm decks. Checked: 98 + 2 cards, no duplicates, blue / black / red, Griselbrand the only creature, the never-cut core intact. One change by hand: Mystical Dispute -> Dispel (the same card to the simulator; no tournament list runs Mystical Dispute). |
| `poly_rog_win_rate.txt` | The same list with Miscast -> Burnt Offering and Underground River -> Mox Opal (`research/14_card_scan`): the attempt is as fast and slightly less protected, and a resolved Griselbrand wins on the spot more often. Best estimated win rate. |
