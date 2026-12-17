# Adversarial review of the best list

A second pass whose only job was to find what is wrong with `../04_recheck/final.txt` and with the way it was found.
The scripts here are the reviewer's probes (`pl.sh` prints game logs that match a pattern, `cmp.sh` compares two
lists, `probe/` is a small program that calls the engine directly, `packs_*.txt` are its group tests, `untested*.txt`
the cards no search had tried).

What it found, and what was done:

1. **Divergent Transformations with one target on turn 1 as the starting player** was counted as a win (0.27% of
   games). Fixed in the engine: it now needs two creatures of ours there.
2. **Exotic Orchard and Fellwar Stone on turn 1 as the starting player** made coloured mana with no opposing land in
   play. Fixed.
3. **Ricochet Trap** for Swan Song or Flusterstorm gains 0.15: it was not in the candidate pool of the re-check.
   Added to the pool of the later searches.
4. The Vexing Bauble swap only pays if a Bauble is worth about 0.72 of a counterspell; the best list depends on how
   much an unprotected attempt is worth. This is what `../10_opponents` then measured.
5. If Mental Misstep, Vexing Bauble, Defense Grid and Daze are not counted as backup, attempts with backup by turn 2
   fall from 29.7% to 21.9%.
6. 63% of games mulligan and 12% keep three cards: fine for counting attempts, costly in a real game. A mulligan
   floor of five costs 0.72 points of score.
7. About forty cards are worth 0.4 to 0.6 points each; the order among them is within noise.
8. Not modelled: life (Ancient Tomb, Necropotence, fetchlands), opposing hate (Grafdigger's Cage, Containment Priest),
   and what real Rograkh / Silas lists play for the long game (Mystic Remora, Rhystic Study and Chain of Vapor are in
   all 17 tournament lists).

About 75 game logs were read play by play; apart from point 1 every play was legal.
