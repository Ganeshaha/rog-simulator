# Tools

| File | What it does |
|---|---|
| `kinds.js` | The card kinds: every card the Rograkh / Silas engine knows, its type, colours and what it counts as. The one place to add a card. |
| `gen_tables.js` | Writes `src/sim/tables.rs` from `kinds.js` (`npm run tables`). |
| `scryfall.js` | Looks a card up on Scryfall and stores it in `data/cards.json`. Only the card name is sent. |
| `fetch_all_cards.js` | Downloads the name and rules text of every Magic card from Scryfall's bulk file into `data/all_cards.json` and `.txt`. Nothing about the project is sent. |
| `import_edhtop16.js` | Reads a commander page saved from edhtop16.com and fetches the lists it links to into `decks/tournament/`. |
| `poly_core.txt` | Cards of the polymorph list that are never cut (`optimize ... --keep tools/poly_core.txt`). |
| `poly_keep.txt` | The smaller set the list needs to win after the attempt. |
| `poly_candidates.txt`, `speed_candidates.txt` | Candidate cards for `optimize adds` and `climb`. |
