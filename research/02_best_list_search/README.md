# Search for the best polymorph list

The first full search. Result: `final/list.txt` (later re-checked in `../04_recheck`). `holdout.txt` ranks every list the search produced on 200,000 games that no search step had used; `final/certify.txt` tries every candidate card in the weakest slot, plays out the best single swaps and tests pairs of cards; `tier/` re-measures the cards near the cut line. The notes below are the ones written when it was set up.

```
Search for the best polymorph list (Rograkh + Silas, Griselbrand the only creature), set up 2026-12-16.

Measure: score = 1.25 x (attempt on turn 1) + 1 x (on turn 2) + 0.25 x (on turn 3); an attempt with no protection in hand
counts half (main measure), and the answer is also read with 0.75 and 0.33. Protection = counterspells, Deflecting Swat,
Misdirection, the red blasts and Redirect Lightning, and Defense Grid once it is on the battlefield. Chain of Vapor is not.

Fixed: the cards in tools/poly_core.txt are never cut. Candidates: cands.txt (no creatures, no Necrodominance, no plain
mono-coloured lands). Every comparison is paired: the lists play the same shuffles.

Steps (run.sh; finished steps are skipped when it is started again):
  A  three searches from three different starting lists (light, protected, fast)          a1, a2, a3
  B  two searches with protection weighted less (0.75) and more (0.33)                    b1, b2
  C  every list on 200,000 games no search used -> holdout.txt, best.txt
  D  the best list is searched again on new games with a much stricter test per swap      d1_polish
  E  final/: the final list (list.txt), its numbers on 500,000 new games, the value of every card (cuts.txt), and
     certify.txt: every candidate in the weakest slot, the best single swaps played out, and pairs of cards

progress.txt shows where it is. The file DONE appears when it has finished. It uses 20 of the 24 processor threads.
To stop it: close the terminal it runs in, or end the processes named optimize.exe and bash.
```
