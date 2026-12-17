# Card data

- `cards.json` - every card the Rograkh / Silas lists and the candidate pools use, as returned by the
  [Scryfall](https://scryfall.com) API (name, mana cost, type line, rules text, colours), plus a few entries written by
  hand for cards the tools could not fetch. `tools/scryfall.js` adds a card the first time a list names it.
- `cards_dack.json` - the same for the Dack Fayden list.
- `cache/` (not in the repository) - results the deck lab has already computed; safe to delete.

Card names and rules text are property of Wizards of the Coast.
