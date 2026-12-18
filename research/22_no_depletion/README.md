# research/22_no_depletion: the final list without depletion lands

2026-12-18, ~07:10. NF = `decks/custom/poly_rog_final.txt` (research/21_exploration). Its depletion lands are Peat Bog and
Sandstone Needle; Ebon Stronghold was already cut. Two replacements were tried, both at full size with research/21's
`pipe.py` (RUNS=research/21_exploration/runs, so the seeds are paired with NF), and rated with `rogsim-after rate`.

| List | Swap | 3farm_removal (cycle) | 2farm_removal | 3farm | flat x1, main | attempts T1 / by T2 | Necro model value |
|---|---|---|---|---|---|---|---|
| NF | | 29.27 | 39.12 | 34.68 | 30.05 | 8.0 / 84.1 | 43.7 |
| ND_a | Peat Bog -> Glimmervoid, Sandstone Needle -> Underground River | 28.54 | 37.97 | 33.62 | 29.37 | 9.2 / 86.7 | 34.7 |
| ND_b | Peat Bog -> Glimmervoid, Sandstone Needle -> Arcane Signet | 28.55 | 38.00 | 33.67 | 29.38 | 9.2 / 86.5 | 35.2 |

Paired differences in the main pod: ND_a - NF -0.73 +/- 0.05 (cycle), -0.68 +/- 0.05 (flat x1); ND_b - NF -0.72 / -0.68.

The untapped replacements make more early attempts. Necropotence's value falls by a fifth, though, because Peat Bog and
Sandstone Needle each give two mana on the turn after Necropotence. The no-depletion list is `decks/custom/poly_rog_final_no_depletion.txt` (ND_a).

Caveat: the after-attempt model does not know Arcane Signet (it gets no mana on the big turn there), which slightly
understates ND_b.

**Correction (08:10): the numbers above are wrong.** ND_a and ND_b were built from the deck file with the real card names,
so the engine cast Demonic Consultation and Tainted Pact before the attempt. NF held both, using the stand-ins. The fair
comparison is research/23_consult_pact's ND_held (both held): **−0.16 ± 0.02** in the main pod (29.11 against 29.27).
