# First overnight search (superseded)

The first attempt at an automatic search for the best polymorph list. It was stopped early and replaced by the wider search in `../02_best_list_search`, which uses the same idea with held-out games and a stricter final check. Kept for the record; the notes below are the ones written when it was set up.

```
Overnight search for the best polymorph list, started 2026-12-16.

What it does (run.sh):
  1. Six automatic re-tunes ("climbs"), each swapping weak cards for better candidates until nothing helps:
       c1 from the light list, c2 from the protected list, c3 from the fast list (all with an unprotected attempt
       counting half), c4 the light list again on other games, c5 and c6 the light list with an unprotected attempt
       counting 0.75 and 0.33.
     Cards in tools/poly_core.txt are never cut. Candidates are in cands.txt (no Necrodominance, no creatures, no plain
     one-mana mono-coloured lands). Protection = counterspells, Deflecting Swat, Redirect Lightning and the red blasts,
     and Defense Grid once it is on the battlefield.
  2. Every resulting list is checked on 300,000 games that no search used.
  3. summary.txt ranks them; the best one is copied to decks/custom/poly_rog_overnight_best.txt, compared with the
     light list (final/best_vs_start_light.txt) and its card values are measured (final/best_cuts.txt).

progress.txt shows where it is. The file DONE appears when it has finished.
```
