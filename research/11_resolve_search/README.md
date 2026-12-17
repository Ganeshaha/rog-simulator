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
