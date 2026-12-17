# What do the two-mana lands that enter tapped cost?

Sandstone Needle, Peat Bog, Dwarven Ruins and Ebon Stronghold make two mana but enter tapped. Do they stop a
turn-1 Mana Vault and with it the turn-2 win?

- `packs.txt`, `packs_result.txt`: the four lands against four ordinary lands, 200,000 paired games.
- `whatif_*.txt`: the same list with the `tappedLands` setting letting them enter untapped (`optimize whatif`).
- `cmp_*.txt`, `classify.py`, `classified_*.txt`: the games that got slower (or faster) replayed and sorted by what
  the tapped land did. `cmp_nomull_*` repeats it without mulligans, so that both lists play the same seven cards.

Result: with them turn 1 is 0.3 points lower, "by turn 2" 0.7 higher and "by turn 3" 0.8 higher (score +0.61). They
make the game faster in 2.3% of games and slower in 1.7%. In the slower games an ordinary land would have won the same
turn a quarter of the time; "it would have cast a rock that the tapped land cannot" is about 0.24% of all hands. If
they entered untapped they would be worth another 3.3 points, so the cost is real, but it is smaller than what the
second mana gives back. Against Morphic Pool one at a time: Peat Bog +0.13, Ebon Stronghold +0.09, Sandstone Needle
+0.05, Dwarven Ruins -0.01.
