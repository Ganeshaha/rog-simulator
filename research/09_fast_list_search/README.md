# Second search: speed first

The same method as `../02_best_list_search` with a measure that leans on the early turns: turn 1 counts 1.5, turn 2
1, turn 3 only 0.1; an attempt without protection counts half; protection is held when a mulligan puts cards on the
bottom. The candidate pool (`cands.txt`) gained Vexing Bauble, Conqueror's Flail, the zero-mana Baubles, Ricochet Trap
and Mystical Dispute.

`run.sh` climbs from three starting lists (`start_*.txt` -> `a1_best`, `a2_35`, `a3_fast`), checks every list on
held-out games (`hold/`), polishes the best one with a stricter test (`d1_polish`) and hands it to `recheck2.py`.

Result: `final/climbed.txt`, the earlier best list with Dwarven Ruins -> Jeweled Amulet and Swan Song -> Ricochet Trap
(turn 1 8.2%, by turn 2 88.8%). Mox Opal and Hidden Strings were tried as a starting point and swapped out again. The
fixed-size check (`recheck/`) was stopped in its first round, because `../10_opponents` replaced the "counts half"
rule with a measured one; `../11_resolve_search` carries on from this list.
