# Third search: the list whose win attempt most often resolves

Same search as `../09_fast_list_search`, with the score from `../10_opponents`: turn 1 counts 1.5, turn 2 1, turn 3
0.1, and each attempt counts for the chance that it resolves against three Blue Farm decks given the backup in hand
(`--resist research/10_opponents/resist.json`).

`run.sh`: two climbs (`a1_fast` from the list of the second search, `a2_32` from the 32-land list with the most
backup), held-out check (`hold/`), polish (`d1_polish`), fixed-size check (`recheck.py` -> `recheck/report.txt`), then
the final list against the earlier ones under this measure and under others (`final/vs_*`): one-mana stops never or
always live, Grid / Bauble never or always countered, the old "counts half" rule at 0.5 and 0.6, speed only, turn 1
counted double or the same as turn 2, strict Divergent Transformations, a mulligan floor of five.

`progress.txt` shows where it is; `final/list.txt` is the result.

## Result

`a1_fast` found no swap. `a2_32` found four (Vexing Bauble -> Demonic Consultation, Spell Pierce -> Watery Grave,
Dispel -> Sulfurous Springs, Sandstone Needle -> Luxury Suite) and won the held-out check by 0.17 +/- 0.03 over the
list of the second search; polish and the fixed-size check changed nothing.

The final list against the list of `04_recheck` (300,000 paired games, `final/vs_previous__*.txt`): score +0.26 +/- 0.03,
turn 1 +0.30, by turn 2 -1.32, by turn 3 -1.94. It is the faster list on turn 1 and has the more backup, and gives up
consistency for it. It stays ahead when turn 1 counts double or the same as turn 2, when one-mana stops are always live
and with the Grid / Bauble values at either end. It falls behind when one-mana stops are never live (-0.46), under the old
"counts half" rule (-0.17 at 0.5, -0.38 at 0.6) and on speed alone (-1.23). Share of games with an attempt that resolves
by turn 3: 41.1% for both. The three lists are level within the uncertainty of the model; `../13_win_rate` says the same.

`final/cuts.txt` has what each card of the final list adds.
