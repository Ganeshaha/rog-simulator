# Re-check of the best list with fixed-size measurements

`optimize cuts --stop` and `adds --stop` stop measuring a card early once its value is clear, which is fast but biases
the cards at the bottom of the table low. `recheck.py` repeats the end of the search without that shortcut:

1. survey every card and every candidate (early stopping, 60,000 games),
2. measure the weak cards and the best candidates again on a fixed 120,000 games each,
3. play the ten swaps those values predict to be best on 300,000 other games; a swap that wins by two standard errors
   is played again on a third set,
4. make the best swap that won twice, and start over.

`python research/04_recheck/recheck.py <start list> <threads>` (from the repository root) writes `report.txt` and
`final.txt`. `rN_*` files are the steps of round N.

Result: one swap, Strike It Rich -> Vexing Bauble (+0.18, twice, at the cost of 0.46 points of "by turn 2").
`final.txt`: turn 1 8.2%, by turn 2 88.8%, by turn 3 93.4%; protection in hand for 29.7% of the attempts by turn 2.
