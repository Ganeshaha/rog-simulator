# Card data

- `cards.json` - every card the Rograkh / Silas lists and the candidate pools use, as returned by the
  [Scryfall](https://scryfall.com) API (name, mana cost, type line, rules text, colours), plus a few entries written by
  hand for cards the tools could not fetch. `tools/scryfall.js` adds a card the first time a list names it.
- `cards_dack.json` - the same for the Dack Fayden list.
- `all_cards.json`, `all_cards.txt` (not in the repository) - the name and rules text of every Magic card, about
  35,000, from Scryfall's bulk file. Make them with `node tools/fetch_all_cards.js`; run it again to refresh.
- `grixis_noncreature.json`, `.txt` (not in the repository) - the 9,100 of those a Rograkh / Silas polymorph list may
  play: legal in Commander, colour identity within blue / black / red, front face not a creature. Same script.
- `cache/` (not in the repository) - results the deck lab has already computed; safe to delete.

Card names and rules text are property of Wizards of the Coast.
