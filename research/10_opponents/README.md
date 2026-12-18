# What do three opponents hold when we go for it?

The earlier searches counted an attempt without protection as half an attempt. This study measures that number: three
Blue Farm (Tymna / Kraum) decks, taken at random from the 48 best-placed lists of September to December 2026 on
EDHTop16 (`lists/`, no player names; `index.json` has date and standing), mulligan by a simple rule and draw their
cards, and we count what they can stop a win with on our turn 1, 2 and 3.

- `pod.py` - the lists, the mulligan rules and the counting (shared).
- `analyze.py` -> `report.txt`: how often the pod holds a free counterspell, by mulligan rule and by seat.
- `resist.py` -> `resist.json`: the table the optimiser reads with `--resist`. `resist_mana_*.json` and
  `resist_answer_*.json` are the same table with the two judgment values at their ends.
- `scenarios.py` -> `scn_*.json`: the same table for other pods (two or one Blue Farm deck, the others never
  interacting) and with creature removal on Rograkh counted as a stop. Used by `../13_win_rate`.
  They also hold four corrections from the review of 2026-12-17 that `resist.json` does not (Commandeer and
  Misdirection as free stops, Silence only in response to an earlier spell, the red blasts against blue polymorphs);
  the searches ran on `resist.json` and were not repeated. See the top of `scenarios.py`.
  `pods_unc` in each file is the same table for an attempt that cannot be countered (Boseiju, Mistrise Village): only
  removal on Rograkh, Mindbreak Trap, Silence and the like still stop it (`../14_card_scan`).
- `cards_extra.json`: Scryfall data for the cards of those lists that `data/cards.json` does not have.
- `our_logs.txt`: how many spells our own list casts in the turn of the attempt (for Mindbreak Trap).

Run from the repository root: `python research/10_opponents/analyze.py 100000`, `python research/10_opponents/resist.py`.

Result: with the middle mulligan rule the three opponents have no free counterspell (Force of Will, Force of Negation,
Pact of Negation, a live Mindbreak Trap) on our turn 1 in 53% of pods and exactly one in 35%; on turn 2 54% and 35%.
One counterspell of ours therefore turns a 53% chance into 88%: an unprotected attempt is worth about 0.6 of a
protected one. Counting one-mana stops whose mana is held it is 0.4 to 0.5.

The optimiser's `--resist` uses the whole table instead of one number: each attempt scores the chance that it
resolves, given the free counterspells, one-mana stops and Mental Missteps in the pod and what we hold (see
`resist_table` in `src/bin/optimize.rs`). Its judgment values: a one-mana stop is live 30% of the time on our turn 1,
50% on turn 2, 60% on turn 3; a Pact of Negation is used half the time (its owner cannot pay for it this early); our
Daze works 75% of the time; an opponent who can counters our Defense Grid, Conqueror's Flail or Vexing Bauble when it
is cast half the time.
